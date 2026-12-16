//! Portfolio rebalance: move many positions (e.g. a 30-name cross-sectional book) to signed
//! target notionals with batched IOC orders.
//!
//! Each round diffs the targets against the current positions at the live mid, prices every
//! difference as a marketable IOC limit with a slippage cap, and submits the orders in
//! `sendTxBatch` chunks (largest notional first). Order creation is paced by a rolling
//! one-minute budget so a rebalance plus its retries stays under Lighter's per-type limit;
//! unfilled remainders are re-planned from the updated positions for a bounded number of
//! rounds. The report carries fills, cost against the arrival mid and the residual per symbol.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use rust_decimal::Decimal;
use tokio::time::Instant;
use tracing::{info, warn};

use crate::error::{Error, Result};
use crate::exec::pair::ioc_price;
use crate::gateway::{MarketCatalog, NewOrder, OrderGateway, OrderKind, Submitted};
use crate::rest::RestClient;
use crate::signer::{now_ms, TimeInForce};
use crate::types::{MarketInfo, Order, Side};
use crate::ws::{self, Position, WsConfig, WsEvent, WsHandle};

/// `sendTxBatch` accepts at most this many transactions.
const MAX_BATCH: usize = 50;
/// Waits before re-sending a chunk the API refused for rate limiting.
const RATE_LIMIT_BACKOFF: [Duration; 3] = [
    Duration::from_secs(2),
    Duration::from_secs(15),
    Duration::from_secs(60),
];

#[derive(Debug, Clone)]
pub struct PortfolioConfig {
    /// Signed target notional in USD per symbol (+long / -short).
    pub targets: Vec<(String, Decimal)>,
    /// Max adverse distance from the current marketable price, in basis points.
    pub slippage_bps: u32,
    /// Extra rounds for whatever the first round left unfilled.
    pub max_retries: u32,
    /// How long to wait for fills after each round.
    pub fill_timeout: Duration,
    /// Leave a symbol alone while `|target - current|` is below this many USD.
    pub min_trade_usd: Decimal,
    /// Order creations allowed per rolling minute (Lighter's per-type default is 40).
    pub max_orders_per_min: usize,
    /// Also flatten open positions in symbols that are not in `targets`.
    pub close_unlisted: bool,
}

/// One symbol's target, resolved against the market catalog.
#[derive(Debug, Clone)]
pub struct Target {
    pub market: MarketInfo,
    pub target_usd: Decimal,
}

/// One order the plan wants to send.
#[derive(Debug, Clone, PartialEq)]
pub struct Trade {
    pub market_id: i64,
    pub symbol: String,
    pub side: Side,
    pub size: Decimal,
    /// Price the size was derived from (mid or mark).
    pub ref_price: Decimal,
    /// The trade only shrinks an existing position.
    pub reduce_only: bool,
}

impl Trade {
    pub fn notional(&self) -> Decimal {
        self.size * self.ref_price
    }
}

/// Diffs targets against positions. A symbol is skipped when it has no price, when the
/// difference is below `min_trade_usd`, or when the rounded order would be under the market's
/// minimums. Largest notional first, so a tight rate budget spends itself on what matters.
pub fn plan_trades(
    targets: &[Target],
    positions: &HashMap<i64, Decimal>,
    prices: &HashMap<i64, Decimal>,
    min_trade_usd: Decimal,
) -> Vec<Trade> {
    let mut trades = Vec::new();
    for t in targets {
        let m = &t.market;
        let Some(&price) = prices.get(&m.market_id).filter(|p| **p > Decimal::ZERO) else {
            continue;
        };
        let pos = positions
            .get(&m.market_id)
            .copied()
            .unwrap_or(Decimal::ZERO);
        let delta = t.target_usd / price - pos;
        let size = m.round_size(delta.abs());
        if size.is_zero() || size * price < min_trade_usd || m.validate_min(size, price).is_err() {
            continue;
        }
        let side = if delta > Decimal::ZERO {
            Side::Buy
        } else {
            Side::Sell
        };
        let shrinks = (pos > Decimal::ZERO && side == Side::Sell)
            || (pos < Decimal::ZERO && side == Side::Buy);
        trades.push(Trade {
            market_id: m.market_id,
            symbol: m.symbol.clone(),
            side,
            size,
            ref_price: price,
            reduce_only: shrinks && size <= pos.abs(),
        });
    }
    trades.sort_by_key(|t| std::cmp::Reverse(t.notional()));
    trades
}

/// Rolling-window counter for order creations. Time is passed in, so it is a pure structure.
#[derive(Debug)]
pub struct RateWindow {
    limit: usize,
    window_ms: i64,
    sent: VecDeque<(i64, usize)>,
}

impl RateWindow {
    pub fn new(limit: usize, window: Duration) -> Self {
        RateWindow {
            limit: limit.max(1),
            window_ms: window.as_millis() as i64,
            sent: VecDeque::new(),
        }
    }

    fn prune(&mut self, now_ms: i64) {
        while matches!(self.sent.front(), Some((t, _)) if now_ms - *t >= self.window_ms) {
            self.sent.pop_front();
        }
    }

    /// Orders that may be sent right now.
    pub fn available(&mut self, now_ms: i64) -> usize {
        self.prune(now_ms);
        let used: usize = self.sent.iter().map(|(_, n)| n).sum();
        self.limit.saturating_sub(used)
    }

    pub fn record(&mut self, now_ms: i64, n: usize) {
        if n > 0 {
            self.sent.push_back((now_ms, n));
        }
    }

    /// Milliseconds until at least one order may be sent (0 = now).
    pub fn wait_ms(&mut self, now_ms: i64) -> i64 {
        if self.available(now_ms) > 0 {
            return 0;
        }
        self.sent
            .front()
            .map_or(0, |(t, _)| (t + self.window_ms - now_ms).max(0))
    }
}

#[derive(Debug, Clone, Default)]
pub struct SymbolReport {
    pub symbol: String,
    pub market_id: i64,
    pub target_usd: Decimal,
    pub start_position: Decimal,
    /// Current signed position: start plus stream fills, overwritten by the REST check.
    pub position: Decimal,
    /// Signed base amount filled (+bought / -sold).
    pub filled: Decimal,
    /// Quote amount traded, unsigned.
    pub notional: Decimal,
    /// What the fills cost against the arrival mid, in USD (positive = paid).
    pub cost_usd: Decimal,
    /// Mid when the symbol was first planned.
    pub arrival_mid: Option<Decimal>,
    pub last_mid: Option<Decimal>,
    pub orders_sent: u32,
}

impl SymbolReport {
    pub fn cost_bps(&self) -> Option<Decimal> {
        (self.notional > Decimal::ZERO)
            .then(|| self.cost_usd / self.notional * Decimal::from(10_000))
    }

    /// Target minus held notional at the last mid seen.
    pub fn residual_usd(&self) -> Option<Decimal> {
        self.last_mid.map(|p| self.target_usd - self.position * p)
    }
}

#[derive(Debug, Clone, Default)]
pub struct PortfolioReport {
    pub symbols: Vec<SymbolReport>,
    pub rounds: u32,
    pub orders_sent: u32,
    /// `position` was re-read from REST after the last round.
    pub positions_verified: bool,
    /// Set when execution stopped early after orders had already gone out.
    pub error: Option<String>,
}

impl PortfolioReport {
    pub fn traded_notional(&self) -> Decimal {
        self.symbols.iter().map(|s| s.notional).sum()
    }

    pub fn cost_usd(&self) -> Decimal {
        self.symbols.iter().map(|s| s.cost_usd).sum()
    }

    pub fn cost_bps(&self) -> Option<Decimal> {
        let n = self.traded_notional();
        (n > Decimal::ZERO).then(|| self.cost_usd() / n * Decimal::from(10_000))
    }

    /// Sum of `|target - held|` over symbols with a known price.
    pub fn residual_usd(&self) -> Decimal {
        self.symbols
            .iter()
            .filter_map(|s| s.residual_usd())
            .map(|r| r.abs())
            .sum()
    }
}

/// Resolves symbols against the catalog; with `close_unlisted`, open positions outside the
/// target list get a zero target.
fn resolve_targets(
    catalog: &MarketCatalog,
    cfg: &PortfolioConfig,
    positions: &[Position],
) -> Result<Vec<Target>> {
    let mut seen = HashSet::new();
    let mut targets = Vec::with_capacity(cfg.targets.len());
    for (symbol, usd) in &cfg.targets {
        let market = catalog.get(symbol)?.clone();
        if !seen.insert(market.market_id) {
            return Err(Error::InvalidOrder(format!("{symbol}: duplicate target")));
        }
        targets.push(Target {
            market,
            target_usd: *usd,
        });
    }
    if cfg.close_unlisted {
        for p in positions {
            if p.position.is_zero() || !seen.insert(p.market_id) {
                continue;
            }
            let market = catalog
                .by_id(p.market_id)
                .ok_or_else(|| Error::UnknownMarket(p.symbol.clone()))?
                .clone();
            targets.push(Target {
                market,
                target_usd: Decimal::ZERO,
            });
        }
    }
    if targets.is_empty() {
        return Err(Error::InvalidOrder("no targets".into()));
    }
    Ok(targets)
}

fn position_map(positions: &[Position]) -> HashMap<i64, Decimal> {
    positions
        .iter()
        .map(|p| (p.market_id, p.signed_size()))
        .collect()
}

/// What a rebalance would send right now, priced at the catalog's mark (or last trade) price
/// instead of the live book. No stream, no signing, nothing sent.
pub async fn preview(
    rest: &RestClient,
    catalog: &MarketCatalog,
    account_index: i64,
    cfg: &PortfolioConfig,
) -> Result<Vec<Trade>> {
    let positions = rest.positions(account_index).await?;
    let targets = resolve_targets(catalog, cfg, &positions)?;
    let prices = targets
        .iter()
        .filter_map(|t| {
            let m = &t.market;
            m.mark_price
                .or(m.last_trade_price)
                .map(|p| (m.market_id, p))
        })
        .collect();
    Ok(plan_trades(
        &targets,
        &position_map(&positions),
        &prices,
        cfg.min_trade_usd,
    ))
}

/// Fill bookkeeping for orders sent by the executor.
#[derive(Default)]
struct Live {
    /// client order index -> (index into the report, side).
    orders: HashMap<i64, (usize, Side)>,
    seen_fill: HashMap<i64, Decimal>,
    /// Orders of the current round that are not terminal yet.
    open: HashSet<i64>,
}

impl Live {
    fn track(&mut self, s: &Submitted, idx: usize, side: Side) {
        self.orders.insert(s.client_order_index, (idx, side));
        self.open.insert(s.client_order_index);
    }

    /// Applies an order update; repeated updates for the same fill are ignored.
    fn apply(&mut self, o: &Order, symbols: &mut [SymbolReport]) {
        let Some(&(idx, side)) = self.orders.get(&o.client_order_index) else {
            return;
        };
        let prev = self
            .seen_fill
            .get(&o.client_order_index)
            .copied()
            .unwrap_or(Decimal::ZERO);
        let now = o.filled();
        if now > prev {
            let delta = now - prev;
            let price = if o.filled_quote_amount > Decimal::ZERO {
                o.filled_quote_amount / now
            } else {
                o.price
            };
            let s = &mut symbols[idx];
            let signed = if side == Side::Buy { delta } else { -delta };
            s.filled += signed;
            s.position += signed;
            s.notional += delta * price;
            if let Some(mid) = s.arrival_mid {
                s.cost_usd += signed * (price - mid);
            }
            self.seen_fill.insert(o.client_order_index, now);
        }
        if o.is_terminal() {
            self.open.remove(&o.client_order_index);
        }
    }
}

pub struct PortfolioExecutor<'a> {
    gateway: &'a OrderGateway,
    ws_url: String,
}

impl<'a> PortfolioExecutor<'a> {
    pub fn new(gateway: &'a OrderGateway, ws_url: impl Into<String>) -> Self {
        PortfolioExecutor {
            gateway,
            ws_url: ws_url.into(),
        }
    }

    pub async fn run(&self, cfg: PortfolioConfig) -> Result<PortfolioReport> {
        let gw = self.gateway;
        let acct = gw.account_index();
        let start = gw.rest().positions(acct).await?;
        let targets = resolve_targets(gw.markets(), &cfg, &start)?;
        let start = position_map(&start);

        let mut report = PortfolioReport {
            symbols: targets
                .iter()
                .map(|t| {
                    let pos = start
                        .get(&t.market.market_id)
                        .copied()
                        .unwrap_or(Decimal::ZERO);
                    SymbolReport {
                        symbol: t.market.symbol.clone(),
                        market_id: t.market.market_id,
                        target_usd: t.target_usd,
                        start_position: pos,
                        position: pos,
                        ..Default::default()
                    }
                })
                .collect(),
            ..Default::default()
        };

        let mut ws_cfg = WsConfig::new(self.ws_url.clone());
        ws_cfg.order_books = targets.iter().map(|t| t.market.market_id).collect();
        ws_cfg.account_index = Some(acct);
        ws_cfg.account_orders = true;
        ws_cfg.auth_token = Some(gw.auth_token(Duration::from_secs(3600))?);
        let mut ws = ws::spawn(ws_cfg);

        let result = self.execute(&cfg, &targets, &mut ws, &mut report).await;
        ws.shutdown();
        if let Err(e) = result {
            if report.orders_sent == 0 {
                return Err(e);
            }
            warn!(error = %e, "rebalance stopped early");
            report.error = Some(e.to_string());
        }
        if report.orders_sent > 0 && !gw.dry_run {
            match gw.rest().positions(acct).await {
                Ok(p) => {
                    set_positions(&mut report.symbols, &position_map(&p));
                    report.positions_verified = true;
                }
                Err(e) => warn!(error = %e, "could not re-read positions after the rebalance"),
            }
        }
        Ok(report)
    }

    async fn execute(
        &self,
        cfg: &PortfolioConfig,
        targets: &[Target],
        ws: &mut WsHandle,
        report: &mut PortfolioReport,
    ) -> Result<()> {
        let gw = self.gateway;
        let index: HashMap<i64, usize> = targets
            .iter()
            .enumerate()
            .map(|(i, t)| (t.market.market_id, i))
            .collect();
        let all_ids: Vec<i64> = targets.iter().map(|t| t.market.market_id).collect();
        let mut live = Live::default();
        let mut rate = RateWindow::new(cfg.max_orders_per_min, Duration::from_secs(60));

        for round in 0..=cfg.max_retries {
            wait_books(ws, &all_ids, &mut live, &mut report.symbols).await?;
            let mut prices = HashMap::new();
            {
                let books = ws.books.read().await;
                for s in report.symbols.iter_mut() {
                    if let Some(mid) = books.get(&s.market_id).and_then(|b| b.mid()) {
                        prices.insert(s.market_id, mid);
                        s.arrival_mid.get_or_insert(mid);
                        s.last_mid = Some(mid);
                    }
                }
            }
            let positions = report
                .symbols
                .iter()
                .map(|s| (s.market_id, s.position))
                .collect();
            let mut queue: VecDeque<Trade> =
                plan_trades(targets, &positions, &prices, cfg.min_trade_usd).into();
            if queue.is_empty() {
                break;
            }
            report.rounds = round + 1;
            info!(round, n = queue.len(), "rebalance round");

            while !queue.is_empty() {
                let n = queue.len().min(MAX_BATCH).min(rate.available(now_ms()));
                if n == 0 {
                    let wait = rate.wait_ms(now_ms()).max(50) as u64;
                    info!(
                        wait_ms = wait,
                        queued = queue.len(),
                        "order budget used up; waiting"
                    );
                    let until = Instant::now() + Duration::from_millis(wait);
                    pump(ws, until, false, &mut live, &mut report.symbols).await?;
                    continue;
                }
                let chunk: Vec<Trade> = queue.drain(..n).collect();
                let ids: Vec<i64> = chunk.iter().map(|t| t.market_id).collect();
                wait_books(ws, &ids, &mut live, &mut report.symbols).await?;
                let mut orders = Vec::with_capacity(chunk.len());
                for t in &chunk {
                    let price = ws
                        .book(t.market_id)
                        .await
                        .and_then(|b| ioc_price(&b, t.side, t.size, cfg.slippage_bps));
                    let Some(price) = price else {
                        warn!(symbol = %t.symbol, "empty book; skipped this round");
                        continue;
                    };
                    let order = NewOrder {
                        symbol: t.symbol.clone(),
                        side: t.side,
                        size: t.size,
                        price,
                        kind: OrderKind::Limit {
                            tif: TimeInForce::Ioc,
                            expiry: Duration::ZERO,
                        },
                        reduce_only: t.reduce_only,
                        client_order_index: Some(gw.next_client_order_index()),
                    };
                    // One invalid order would abort the whole batch, so drop it here.
                    match gw.build_order(&order) {
                        Ok(_) => orders.push(order),
                        Err(e) => warn!(symbol = %t.symbol, error = %e, "order skipped"),
                    }
                }
                if orders.is_empty() {
                    continue;
                }
                rate.record(now_ms(), orders.len());
                let submitted = self.submit(&orders, ws, &mut live, report).await?;
                report.orders_sent += submitted.len() as u32;
                for (s, o) in submitted.iter().zip(&orders) {
                    let market_id = gw.markets().get(&o.symbol)?.market_id;
                    let idx = index[&market_id];
                    report.symbols[idx].orders_sent += 1;
                    live.track(s, idx, o.side);
                }
            }
            if gw.dry_run {
                break;
            }
            let deadline = Instant::now() + cfg.fill_timeout;
            pump(ws, deadline, true, &mut live, &mut report.symbols).await?;
            if !live.open.is_empty() {
                // A missed fill would make the next round trade the same size again, so take
                // the positions from REST instead of the stream.
                warn!(
                    n = live.open.len(),
                    "orders without a final update; re-reading positions"
                );
                let until = Instant::now() + Duration::from_secs(1);
                pump(ws, until, true, &mut live, &mut report.symbols).await?;
                let p = gw.rest().positions(gw.account_index()).await?;
                set_positions(&mut report.symbols, &position_map(&p));
                live.open.clear();
            }
        }
        Ok(())
    }

    /// `submit_batch`, re-sent after a pause while the API answers "rate limited".
    async fn submit(
        &self,
        orders: &[NewOrder],
        ws: &mut WsHandle,
        live: &mut Live,
        report: &mut PortfolioReport,
    ) -> Result<Vec<Submitted>> {
        let mut backoff = RATE_LIMIT_BACKOFF.iter();
        loop {
            match self.gateway.submit_batch(orders).await {
                Err(e) if e.is_rate_limited() => {
                    let Some(wait) = backoff.next() else {
                        return Err(e);
                    };
                    warn!(wait_secs = wait.as_secs(), "rate limited; backing off");
                    pump(ws, Instant::now() + *wait, false, live, &mut report.symbols).await?;
                }
                other => return other,
            }
        }
    }
}

fn set_positions(symbols: &mut [SymbolReport], positions: &HashMap<i64, Decimal>) {
    for s in symbols {
        s.position = positions
            .get(&s.market_id)
            .copied()
            .unwrap_or(Decimal::ZERO);
    }
}

/// Drains stream events until `until`, or until no tracked order is open when `stop_when_idle`.
/// The stream task blocks while its channel is full, so every wait in the executor goes
/// through here to keep the books fresh.
async fn pump(
    ws: &mut WsHandle,
    until: Instant,
    stop_when_idle: bool,
    live: &mut Live,
    symbols: &mut [SymbolReport],
) -> Result<()> {
    loop {
        if stop_when_idle && live.open.is_empty() {
            return Ok(());
        }
        let ev = tokio::select! {
            ev = ws.events.recv() => ev,
            _ = tokio::time::sleep_until(until) => return Ok(()),
        };
        match ev {
            None => return Err(Error::Ws("stream closed".into())),
            Some(WsEvent::Orders { orders, .. }) => {
                for o in &orders {
                    live.apply(o, symbols);
                }
            }
            Some(_) => {}
        }
    }
}

/// Waits until every listed market has a two-sided book.
async fn wait_books(
    ws: &mut WsHandle,
    market_ids: &[i64],
    live: &mut Live,
    symbols: &mut [SymbolReport],
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let missing = {
            let books = ws.books.read().await;
            market_ids
                .iter()
                .filter(|id| books.get(id).and_then(|b| b.mid()).is_none())
                .count()
        };
        if missing == 0 {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(Error::Ws(format!(
                "{missing} order books did not arrive in time"
            )));
        }
        let until = Instant::now() + Duration::from_millis(50);
        pump(ws, until, false, live, symbols).await?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn market(id: i64, symbol: &str) -> MarketInfo {
        MarketInfo {
            symbol: symbol.into(),
            market_id: id,
            market_type: "perp".into(),
            status: "active".into(),
            size_decimals: 2,
            price_decimals: 2,
            min_base_amount: dec!(0.05),
            min_quote_amount: dec!(10),
            taker_fee: None,
            maker_fee: None,
            last_trade_price: None,
            mark_price: None,
            index_price: None,
            is_frozen: false,
            daily_quote_volume: 0.0,
            strategy_index: 2,
        }
    }

    fn target(id: i64, symbol: &str, usd: Decimal) -> Target {
        Target {
            market: market(id, symbol),
            target_usd: usd,
        }
    }

    #[test]
    fn plan_diffs_targets_against_positions() {
        let targets = [
            target(0, "ETH", dec!(1000)),  // flat -> long
            target(1, "BTC", dec!(-500)),  // long -> short (flip)
            target(2, "SOL", dec!(100)),   // long, trim
            target(3, "DOGE", dec!(0)),    // short -> flat
            target(4, "XRP", dec!(200)),   // already there
            target(5, "LINK", dec!(1000)), // no price
        ];
        let positions: HashMap<i64, Decimal> =
            [(1, dec!(2)), (2, dec!(3)), (3, dec!(-40)), (4, dec!(2.01))]
                .into_iter()
                .collect();
        let prices: HashMap<i64, Decimal> = [
            (0, dec!(2000)),
            (1, dec!(100)),
            (2, dec!(100)),
            (3, dec!(10)),
            (4, dec!(100)),
        ]
        .into_iter()
        .collect();
        let plan = plan_trades(&targets, &positions, &prices, dec!(20));
        let by: HashMap<&str, &Trade> = plan.iter().map(|t| (t.symbol.as_str(), t)).collect();
        assert_eq!(plan.len(), 4);
        assert_eq!(
            (by["ETH"].side, by["ETH"].size, by["ETH"].reduce_only),
            (Side::Buy, dec!(0.5), false)
        );
        // 2 long -> 5 short: sells 7, which is more than the position, so not reduce-only.
        assert_eq!(
            (by["BTC"].side, by["BTC"].size, by["BTC"].reduce_only),
            (Side::Sell, dec!(7), false)
        );
        assert_eq!(
            (by["SOL"].side, by["SOL"].size, by["SOL"].reduce_only),
            (Side::Sell, dec!(2), true)
        );
        assert_eq!(
            (by["DOGE"].side, by["DOGE"].size, by["DOGE"].reduce_only),
            (Side::Buy, dec!(40), true)
        );
        // Largest notional first.
        let notionals: Vec<Decimal> = plan.iter().map(Trade::notional).collect();
        assert_eq!(notionals, [dec!(1000), dec!(700), dec!(400), dec!(200)]);
    }

    #[test]
    fn plan_skips_dust_and_sub_minimum_orders() {
        let positions = HashMap::new();
        let prices: HashMap<i64, Decimal> = [(0, dec!(100))].into_iter().collect();
        // Below the trade band.
        assert!(
            plan_trades(&[target(0, "ETH", dec!(19))], &positions, &prices, dec!(20)).is_empty()
        );
        // Above the band but under min_quote_amount (10 USD) / min_base_amount (0.05).
        assert!(plan_trades(&[target(0, "ETH", dec!(4))], &positions, &prices, dec!(0)).is_empty());
        // Size is rounded toward zero to the market's size step.
        let plan = plan_trades(
            &[target(0, "ETH", dec!(-123.99))],
            &positions,
            &prices,
            dec!(20),
        );
        assert_eq!((plan[0].side, plan[0].size), (Side::Sell, dec!(1.23)));
    }

    #[test]
    fn rate_window_rolls() {
        let mut r = RateWindow::new(40, Duration::from_secs(60));
        assert_eq!(r.available(0), 40);
        r.record(0, 30);
        assert_eq!(r.available(1_000), 10);
        r.record(1_000, 10);
        assert_eq!(r.available(2_000), 0);
        assert_eq!(r.wait_ms(2_000), 58_000);
        // The first 30 leave the window at t = 60 s, the other 10 a second later.
        assert_eq!(r.available(60_000), 30);
        assert_eq!(r.wait_ms(60_000), 0);
        assert_eq!(r.available(61_000), 40);
    }

    #[test]
    fn fills_update_position_and_cost() {
        let mut symbols = vec![
            SymbolReport {
                symbol: "ETH".into(),
                target_usd: dec!(2000),
                arrival_mid: Some(dec!(2000)),
                last_mid: Some(dec!(2000)),
                ..Default::default()
            },
            SymbolReport {
                symbol: "BTC".into(),
                market_id: 1,
                target_usd: dec!(0),
                start_position: dec!(0.1),
                position: dec!(0.1),
                arrival_mid: Some(dec!(50000)),
                last_mid: Some(dec!(50000)),
                ..Default::default()
            },
        ];
        let mut live = Live::default();
        live.orders.insert(1, (0, Side::Buy));
        live.orders.insert(2, (1, Side::Sell));
        live.open.extend([1, 2]);

        let partial = Order {
            client_order_index: 1,
            initial_base_amount: dec!(1),
            remaining_base_amount: dec!(0.6),
            filled_base_amount: dec!(0.4),
            filled_quote_amount: dec!(800.8),
            status: "open".into(),
            ..Default::default()
        };
        live.apply(&partial, &mut symbols);
        live.apply(&partial, &mut symbols); // duplicate update is idempotent
        assert_eq!(symbols[0].position, dec!(0.4));
        assert_eq!(symbols[0].notional, dec!(800.8));
        assert_eq!(symbols[0].cost_usd, dec!(0.8)); // bought 0.4 at 2002 vs mid 2000
        assert_eq!(symbols[0].cost_bps().unwrap().round_dp(2), dec!(9.99));
        assert_eq!(symbols[0].residual_usd(), Some(dec!(1200)));
        assert!(live.open.contains(&1));

        let sold = Order {
            client_order_index: 2,
            initial_base_amount: dec!(0.1),
            remaining_base_amount: dec!(0),
            filled_base_amount: dec!(0.1),
            filled_quote_amount: dec!(4995),
            status: "filled".into(),
            ..Default::default()
        };
        live.apply(&sold, &mut symbols);
        assert_eq!(symbols[1].position, dec!(0));
        assert_eq!(symbols[1].filled, dec!(-0.1));
        assert_eq!(symbols[1].cost_usd, dec!(5)); // sold 0.1 at 49950 vs mid 50000
        assert!(!live.open.contains(&2));

        // An IOC order canceled with no fill closes without changing anything.
        let canceled = Order {
            client_order_index: 1,
            initial_base_amount: dec!(1),
            remaining_base_amount: dec!(0.6),
            filled_base_amount: dec!(0.4),
            filled_quote_amount: dec!(800.8),
            status: "canceled".into(),
            ..Default::default()
        };
        live.apply(&canceled, &mut symbols);
        assert!(live.open.is_empty());
        assert_eq!(symbols[0].position, dec!(0.4));

        let report = PortfolioReport {
            symbols,
            ..Default::default()
        };
        assert_eq!(report.traded_notional(), dec!(5795.8));
        assert_eq!(report.cost_usd(), dec!(5.8));
        assert_eq!(report.residual_usd(), dec!(1200));
    }

    #[test]
    fn targets_resolve_and_close_unlisted() {
        let catalog = MarketCatalog::from_markets(vec![market(0, "ETH"), market(1, "BTC")]);
        let mut cfg = PortfolioConfig {
            targets: vec![("eth".into(), dec!(100))],
            slippage_bps: 10,
            max_retries: 0,
            fill_timeout: Duration::from_secs(1),
            min_trade_usd: dec!(20),
            max_orders_per_min: 40,
            close_unlisted: false,
        };
        let held = [Position {
            market_id: 1,
            symbol: "BTC".into(),
            sign: -1,
            position: dec!(0.5),
            ..Default::default()
        }];
        assert_eq!(resolve_targets(&catalog, &cfg, &held).unwrap().len(), 1);
        cfg.close_unlisted = true;
        let t = resolve_targets(&catalog, &cfg, &held).unwrap();
        assert_eq!(
            (t[1].market.symbol.as_str(), t[1].target_usd),
            ("BTC", dec!(0))
        );
        assert_eq!(position_map(&held)[&1], dec!(-0.5));

        cfg.targets.push(("ETH".into(), dec!(1)));
        assert!(resolve_targets(&catalog, &cfg, &held).is_err());
        cfg.targets = vec![("NOPE".into(), dec!(1))];
        assert!(resolve_targets(&catalog, &cfg, &held).is_err());
    }
}
