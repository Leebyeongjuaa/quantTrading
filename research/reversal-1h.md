# Alpha note: 1h cross-sectional reversal (`-returns`)

Status: research, not tradeable as a taker. Last updated 2026-12-08 (all numbers recomputed on the
crypto-only panel; see "Panel refresh").

## Signal

- Expression: `-returns` on 1h bars. `returns = close_t / close_{t-1} - 1` per instrument, so the
  signal is "short the names that rose over the last hour, long the ones that fell".
- No decay (`--decay 0`): the raw previous-bar signal is what we want. Linear decay 4 was tested
  early and dropped; it halves Sharpe at delay 0.
- Positions: market neutral (cross-sectional demean), scaled to the book, truncation 0.1.
- Timing: `--delay 0` = signal from bar t's close, filled at bar t's close, earns `r_{t+1}`.
  Not look-ahead, but it assumes a fill at the close price the moment the bar closes.
  `--delay 1` = one full hour late.

## Data

- Universe: 30 Lighter crypto perps, crypto only. The original top-30 list (2026-11-24) held
  PAXG (tokenized gold, filed under crypto by Lighter); on 2026-12-08 it was swapped for STRK,
  the next crypto name by volume. This is a today's-top-30 universe, so the 2024-2025 part carries
  survivorship bias.
- Period: 2024-09-22 .. 2026-12-08, 1h bars (19,366 bars, 807 trading days). Lighter history
  starts 2025-01-17; earlier bars come from Binance USDT-M futures archives spliced by the median
  close ratio. Snapshot on the `data` branch (`tools/fetch-data.sh`).
- Median per-name |1h return|: 0.50% per bar.

## Headline numbers (bar-level Sharpe from the backtester, cost 0 unless stated)

| setting | Sharpe | annual return | turnover/day | margin | max DD |
|---|---|---|---|---|---|
| delay 0, no gate | 6.28 | +192% | 3359% | 1.56 bps | 17% |
| delay 1, no gate | 1.92 | +56% | 3359% | 0.46 bps | 26% |
| delay 0, 3 bps cost | -5.86 | -176% | | | |
| delay 0, mean IC / ICIR | 0.045 / 15.8 | | | | |

The delay-0 vs delay-1 gap says the signal decays within the hour. Execution latency is the
main unknown; see "Open items".

## What was tried for turnover

All with delay 0, decay 0, full-trade-or-nothing (`--entry-speed 1 --exit-speed 0`). Sharpe here
is daily-aggregated (√365); the 3 bps column subtracts bar turnover × 3 bps.

| gate | threshold | Sharpe 0 / 3 bps | turnover/day | margin |
|---|---|---|---|---|
| none | | 6.59 / -6.16 | 3359% | 1.56 |
| price, universe-mean sum\|ret\| (`--gate price --distance-scope portfolio`) | 1% | 4.29 / -1.51 | 1555% | 2.22 |
| same | 5% | 1.02 / -0.47 | 419% | 2.06 |
| signal gap target vs held, per name (`--gate signal --distance-scope instrument`) | 2 | 5.73 / -0.90 | 1837% | 2.60 |
| signal change since last trade, per name (`--gate signal-change --distance-scope instrument`) | 5 | 3.79 / +0.53 | 1045% | 3.48 |
| same | 12 | 1.59 / +0.03 | 468% | 3.06 |

- Every gate raises margin (to 2-3.5 bps) at the cost of Sharpe; nothing clears 3 bps with room.
  Break-even one-way cost is about 2-3.5 bps depending on the gate.
- Price distance and signal distance behave alike here because for `-returns` the price move
  is the signal. Signal-change (accumulated) degrades a little more gracefully.
- Gradual entry (`--entry-speed 0.1`) looked great on a 90-day window and failed on 26 months:
  it was a window artefact. Exit fade (`--exit-speed`) never helped except as "exit at once"
  (0.5), which trades Sharpe for low exposure.
- Per-name signal gap D=3 only opens when a name flips from the +10% cap to the -10% cap and
  never opened before 2025-10 (fewer than 30 names); ignore that cell.
- Position smoothing (`--smooth 8`, delay 0): Sharpe 3.79 (daily), turnover 414%, margin 2.26,
  avg gross 32%. Decent Sharpe but exposure is not rescaled.

## Universe size (delay 0, no gate, bar-level Sharpe, `--universe-window 24`)

| N | dynamic (re-rank each bar) | static (fixed at start) |
|---|---|---|
| 5 | 2.23 | 2.72 |
| 10 | 2.59 | 3.11 |
| 15 | 3.81 | 4.22 |
| 20 | 4.78 | 5.25 |
| 30 | 6.28 | 6.28 |

Sharpe rises with N (diversification of a cross-sectional edge; IC drifts 0.033 -> 0.045, ICIR
5.6 -> 15.8). On this panel the static universe is slightly ahead at zero cost, the dynamic one
after costs (see the deep-dive table). Small static universes collapse at delay 1 (5-10 names:
Sharpe <= 0). Go wide and small per name; test N=50 next, with per-name costs.

## Other observations

- Bar-level win ratio is 54% for every variant; the edge is breadth and repetition, not hit rate.
- Net exposure is not zero: truncation after neutralization and names leaving the universe
  leave +0.6..3.9% average and +-10% on a day. Re-neutralize after truncation in production.
- Monthly PnL is uneven; 2026-02 and 2026-03 are the worst months for most settings.

## Latency test on 5m bars (added 2026-11-25, corrected 2026-11-26, recomputed 2026-12-08)

Panel: same 30 names, 5m bars, 2026-06-04 .. 2026-12-08 (53,823 bars). Signal
`-ts_returns(close, 12)` (trailing 1h return) computed at the hour close, executed `delay`
5m bars later and held until the next hour (`--rebalance 1h`), so turnover matches the 1h panel.
Sharpe daily-aggregated; mean IC from the backtester.

| execution delay | Sharpe 0 / 1 / 2 bps | annual return | turnover/day | margin | mean IC |
|---|---|---|---|---|---|
| 0 min | 10.54 / 6.58 / 2.57 | +328% | 3410% | 2.63 bps | 0.051 |
| 5 min | 9.24 / 4.84 / 0.37 | +259% | 3410% | 2.08 bps | 0.021 |
| 15 min | 5.86 / 1.40 / -3.10 | +163% | 3409% | 1.31 bps | 0.011 |
| 60 min | 0.02 / -4.27 / -8.55 | +1% | 3410% | 0.01 bps | 0.005 |

- Re-trading every 5m (the first version of this test) gave Sharpe 40 / 17 / 9 / 4 with
  turnover 12,936%/day; that was a different strategy, not the intended "hourly signal,
  late fill". Numbers above supersede it.
- The 180-day window is a strong one for the alpha (the 1h panel's 2026 Sharpe is 8.4 vs 6.6
  over 26 months), so compare rows, not levels.
- Delay 0 on 5m closes is inflated by bid-ask bounce. Realistic expectation sits between the
  5 and 15 minute rows: margin 1.3-2 bps, which no taker fee schedule clears.
- On the window ending 2026-12-08 a 60-minute delay is worth nothing (Sharpe 0.0, was 1.6 on the
  window ending 11-25): the signal is fully gone after an hour.
- Per-symbol contribution: almost all PnL comes from thin alts; BTC/ETH/SOL contribute little.
  Those names also have the widest spreads.
- Conclusion unchanged: a liquidity-provision signal; harvestable only by resting orders.

## Signal-level turnover filter (added 2026-11-26, recomputed 2026-12-08)

The intended filter, implemented as `--min-signal θ` with `--min-signal-scope instrument` (names
with |alpha| < θ keep their previous weight and stay out of the new book) and
`--min-signal-change δ` (skip the rebalance when the mean |alpha − alpha at the last trade| over
the significant names is below δ). Alpha units are 1h return fractions. Full-trade-or-nothing,
delay 0 on the 1h panel; hourly rebalance with a 5-minute fill on the 5m panel. Daily Sharpe.

| panel | θ | δ | Sharpe 0 bps | turnover/day | margin | Sharpe 2 bps |
|---|---|---|---|---|---|---|
| 1h, 26.5 months | 0 | 0 | 6.59 | 3359% | 1.56 | -1.86 |
| | 0.25% | 1% | 4.78 | 1430% | 2.30 | +0.64 |
| | 0.5% | 0 | 4.26 | 1507% | 1.99 | -0.01 |
| | 0.5% | 1% | 3.59 | 1241% | 2.02 | +0.04 |
| | 1% | 1% | 2.05 | 645% | 2.16 | +0.15 |
| | 2% | 0 | 0.33 | 193% | 1.01 | -0.32 |
| 5m, 187 days, 5-min fill | 0 | 0 | 9.24 | 3410% | 2.08 | +0.37 |
| | 0.25% | 1% | 6.42 | 1423% | 2.99 | +2.17 |
| | 0.5% | 1% | 3.77 | 1214% | 2.03 | +0.05 |
| | 0.5% | 0.5% | 5.31 | 1418% | 2.34 | +0.78 |
| | 1% | 1% | 1.09 | 625% | 1.17 | -0.78 |
| | 2% | 0 | -0.67 | 191% | -2.28 | -1.27 |

- The noise floor θ does most of the work: 0.25-0.5% removes 55-57% of turnover and lifts
  margin from 1.6 to 2.0-2.3 bps while keeping 65-73% of the Sharpe. At 2% the signal is gone.
- θ 0.25% + δ 1% is the best cell on both panels and the most stable one across panel changes
  (1h: 4.72 -> 4.78, 2 bps Sharpe 0.64 -> 0.64). The 5m cells with θ 0.5% moved a lot between the
  11-25 and 12-08 windows (5.95 -> 3.77 at δ 1%), so do not lean on them.
- Break-even cost moves from 1.6 to about 2.3 bps (26 months) / 3 bps (recent 187 days).
  Still below a taker's cost on the alt names that produce the PnL.

## Deep-dive artifact (added 2026-12-01, recomputed 2026-12-08)

https://claude.ai/artifact/3GAxD5VjsbE9ogc12v5QFz — one page: intro card (intent / where it
works / where it fails), six chart series (baseline, 2h lookback, per-name θ 0.25% + δ 1%,
portfolio θ 1% + δ 1%, smooth 8h, delay 1) and the sweep tables below. Rebuild with the
`--table` option of `tools/wq-report/build.py`.

Sharpe in these tables is daily-aggregated (√365); the backtester's bar-level Sharpe is about 5%
lower (6.59 vs 6.28 for the baseline). After-cost columns subtract bar turnover × bps.

Lookback `-ts_returns(close, k)` (1h panel, delay 0, neutral):

| k | Sharpe 0 / 1 / 2 bps | annual ret | turnover/day | margin | max DD |
|---|---|---|---|---|---|
| 1 (baseline) | 6.59 / 2.39 / -1.86 | +192% | 3359% | 1.56 | 17% |
| 2 | 6.28 / 3.20 / 0.08 | +176% | 2375% | 2.03 | 18% |
| 3 | 5.33 / 2.83 / 0.31 | +152% | 1955% | 2.12 | 16% |
| 6 | 2.89 / 1.09 / -0.73 | +82% | 1394% | 1.60 | 18% |
| 12 | 2.69 / 1.42 / 0.14 | +76% | 989% | 2.11 | 18% |

Delay and universe size:

| setting | Sharpe 0 / 2 bps | annual ret | turnover/day | margin | max DD | names L/S |
|---|---|---|---|---|---|---|
| delay 0, 30 names | 6.59 / -1.86 | +192% | 3359% | 1.56 | 17% | 14.9 / 13.9 |
| delay 1 | 2.03 / -6.80 | +56% | 3359% | 0.46 | 26% | 14.9 / 13.9 |
| universe 20 dynamic / static | 4.95 / 5.15 | +148% / +132% | 3257% | 1.25 / 1.11 | 27% / 27% | 10.4 / 9.6 |
| universe 10 dynamic / static | 2.75 / 3.04 | +84% / +75% | 2472% | 0.93 / 0.83 | 25% / 25% | 5.1 / 4.9 |

Noise floor θ × change gate δ, portfolio scope (mean |alpha| over the universe):

| θ / δ | Sharpe 0 / 1 / 2 bps | turnover/day | margin | max DD |
|---|---|---|---|---|
| 0 / 0 | 6.59 / 2.39 / -1.86 | 3359% | 1.56 | 17% |
| 0 / 0.5% | 5.90 / 2.21 / -1.54 | 2939% | 1.59 | 17% |
| 0 / 1% | 2.99 / 1.32 / -0.39 | 1296% | 1.78 | 27% |
| 0.5% / 0 | 4.61 / 2.22 / -0.19 | 1925% | 1.92 | 20% |
| 0.5% / 0.5% | 4.55 / 2.26 / -0.06 | 1863% | 1.97 | 19% |
| 1% / 0 | 1.76 / 1.12 / 0.47 | 535% | 2.73 | 23% |
| 1% / 1% | 1.85 / 1.34 / 0.84 | 426% | 3.64 | 16% |
| smooth 8h | 3.79 / 2.12 / 0.44 | 414% | 2.26 | 5% (gross 32%) |

Same, instrument scope (per-name |alpha| < θ keeps the previous weight):

| θ / δ | Sharpe 0 / 1 / 2 bps | turnover/day | margin | max DD |
|---|---|---|---|---|
| 0.25% / 1% | 4.78 / 2.72 / 0.64 | 1430% | 2.30 | 15% |
| 0.5% / 0 | 4.26 / 2.13 / -0.01 | 1507% | 1.99 | 19% |
| 0.5% / 1% | 3.59 / 1.82 / 0.04 | 1241% | 2.02 | 17% |
| 1% / 0 | 1.86 / 0.84 / -0.18 | 709% | 1.82 | 19% |
| 1% / 1% | 2.05 / 1.10 / 0.15 | 645% | 2.16 | 21% |
| 2% / 0 | 0.33 / 0.00 / -0.32 | 193% | 1.01 | 29% |
| k=2 + 0.25% / 1% | 4.43 / 2.44 / 0.43 | 1391% | 2.21 | 13% |

Regime split (baseline, daily, 807 days):

| bucket | days | mean daily PnL | Sharpe 0 bps | Sharpe 2 bps | daily hit rate |
|---|---|---|---|---|---|
| all | 807 | +0.52% | 6.57 | -1.90 | 65% |
| BTC up days | 404 | +0.55% | 6.97 | -1.52 | 64% |
| BTC down days | 403 | +0.49% | 6.17 | -2.27 | 66% |
| BTC > +2% | 115 | +0.56% | 6.00 | -1.22 | 63% |
| BTC < -2% | 122 | +0.40% | 4.73 | -3.25 | 61% |
| dispersion bottom third (std ≤ 2.7%) | 270 | +0.74% | 11.88 | 1.07 | 76% |
| dispersion middle third | 269 | +0.59% | 8.43 | -1.15 | 65% |
| dispersion top third (std > 3.6%) | 268 | +0.23% | 2.34 | -4.42 | 54% |

Concentration (baseline): top 5 names (ZRO, MON, XMR, STRK, LIT) = 46% of PnL, top 10 = 74%,
STRK alone +32% of book, BTC / ETH / SOL = +2.8 / +4.0 / +5.9%, 4 of 30 names lose (ARB, WLD,
BNB, UNI). Best 1% of bars = 54% of PnL, worst 1% = -56%. Bar hit rate 54%, daily 65%. Avg
gross 100%, net +2.3%. Daily PnL vs BTC daily return: corr 0.04.

Drawdowns (baseline, 0 bps): 16.5% 2024-11-26 → 12-03 → 12-18 (BTC +4.2% over the fall);
14.7% 2026-02-09 → 03-02 → 04-13 (21 days down, 42 to recover; BTC -1.9%); 7.2% 2024-11-09 →
11-17 → 11-20 (BTC +17.2%).

Yearly Sharpe (daily, 0 / 2 bps): 2024 2.43 / -5.39, 2025 6.15 / -2.88, 2026 8.39 / +0.18.

Findings:

- A 2h lookback beats 1h once any cost is charged (1 bps 3.20 vs 2.39, 2 bps +0.08 vs -1.86,
  turnover 2375% vs 3359%, margin 2.03 vs 1.56 bps) but is slightly behind at zero cost
  (6.28 vs 6.59). Longer than 3h halves the signal.
- Per-name noise floors dominate portfolio-mean floors at equal turnover (θ 0.25% + δ 1%:
  4.78 at 1430%/day vs portfolio δ 1%: 2.99 at 1296%). The portfolio mean cannot tell quiet
  names from loud ones.
- Nothing clears 2 bps with Sharpe above 1: per-name θ 0.25% + δ 1% 0.64, portfolio θ 1% +
  δ 1% 0.84 (426%/day), smooth 8h 0.44, k=2 0.08, k=3 0.31. Conclusion unchanged: maker-only.
- Edge is independent of BTC direction (corr 0.04) but strongly dependent on cross-sectional
  dispersion: calm days Sharpe 11.9 (positive even at 2 bps), noisy days 2.3 and -4.4 after
  costs. Big moves are information, not overreaction. Both large drawdowns happened with BTC
  within ±5%.
- Tail-dependent: the best 1% of bars carry 54% of the PnL. Missing those fills (which are the
  moments the book is widest) invalidates the average margin.
- Open item added: scale exposure by the previous day's dispersion (low → full, high → reduced).

## Panel refresh (2026-12-08)

PAXG out, STRK in, both panels extended to 2026-12-08 06:00 UTC. Everything above was rerun.

| metric (baseline, daily Sharpe unless noted) | 11-24 panel | 12-08 panel |
|---|---|---|
| Sharpe 0 / 1 / 2 bps | 6.24 / 2.00 / -2.29 | 6.59 / 2.39 / -1.86 |
| bar-level Sharpe / annual return | 5.93 / +180% | 6.28 / +192% |
| turnover/day / margin | 3354% / 1.47 bps | 3359% / 1.56 bps |
| max DD | 19% | 17% |
| delay 1 Sharpe | 2.44 | 2.03 |
| k=2 Sharpe 0 / 2 bps | 6.41 / 0.04 | 6.28 / 0.08 |
| per-name θ 0.25% + δ 1%, 0 / 2 bps | 4.72 / 0.64 | 4.78 / 0.64 |
| top-5 share / BTC+ETH+SOL | 49% / +3.3% | 46% / +12.7% |
| 5m, 60-min delay Sharpe | 1.58 | 0.02 |

What changed:

- Levels are up because STRK is a high-volatility alt (it is the 4th contributor at +32% of
  book over the backtest) and PAXG, a gold token, contributed nothing to a crypto reversal.
  The STRK gain is survivorship: it was picked because it is big today.
- The "2h lookback beats 1h on every axis" finding is softened: 2h is now slightly behind at
  zero cost and ahead only after costs. Since costs are the binding constraint, the practical
  recommendation (2h or per-name floor) does not change.
- The static universe is now marginally ahead of the dynamic one at zero cost (5.25 vs 4.78 at
  N=20, bar-level); after costs the dynamic one wins. Treat the two as equivalent.
- Everything else moved by less than the panel-to-panel noise: regime split, concentration,
  tail dependence, drawdown episodes and the maker-only conclusion are unchanged.
- Week of 12-01 .. 12-08 (BTC -10% on 12-03, -14% on 12-04, +8% on 12-06; STRK +37% on 12-03
  and +97% on 12-05): daily PnL +1.1, +1.5, -5.3, +2.2, -1.5, +6.0, +3.0, +0.3% = +7.4% for the
  week. The two losses fell on the two highest-dispersion days of the whole sample (cross-
  sectional std 9.6% and 18.3%), exactly the regime the dispersion split flags.

## Artifacts

- Deep-dive (sweeps, regime, concentration, drawdowns): https://claude.ai/artifact/3GAxD5VjsbE9ogc12v5QFz
- Gate comparison, 1h panel (decay-4 era, 11-24 panel): https://claude.ai/artifact/GxAnRXwTUhuTA8rivmXRFn
- Latency test, 5m panel with hourly rebalance (11-25 panel): https://claude.ai/artifact/4UGt1Qg18FequA6jXw4pTT
- Successor strategy (24h trend residual): `reversal-24h-trend.md`

## Open items

1. Maker execution model (resting limit orders, fill probability), which is the only path left.
2. Wider universe (50) with liquidity-dependent costs.
3. Re-neutralization step after truncation / gating.
4. Dispersion-scaled exposure (previous day's cross-sectional return std).

## Reproduce

```bash
tools/fetch-data.sh                       # data/crypto30_long (1h) and data/crypto30_5m (5m) from the data branch
wq-bt run "-returns" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/k1
wq-bt run "-ts_returns(close,2)" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/k2
wq-bt run "-returns" --data-dir data/crypto30_long --delay 0 --decay 0 --min-signal 0.0025 --min-signal-change 0.01 --min-signal-scope instrument --out runs/i_0.0025_0.01
wq-bt run "-returns" --data-dir data/crypto30_long --delay 0 --decay 0 --min-signal 0.01 --min-signal-change 0.01 --min-signal-scope portfolio --out runs/p_0.01_0.01
wq-bt run "-returns" --data-dir data/crypto30_long --delay 0 --decay 0 --smooth 8 --out runs/smooth8
wq-bt run "-returns" --data-dir data/crypto30_long --delay 1 --decay 0 --out runs/delay1
wq-bt run "-ts_returns(close,12)" --data-dir data/crypto30_5m --delay 1 --decay 0 --rebalance 1h --out runs/m_d1
wq-bt run "-returns" --data-dir data/crypto30_long --delay 0 --decay 0 --universe 15 --universe-window 24 --universe-mode static
# after-cost Sharpe: sum pnl.csv per UTC day, subtract turnover x bps / 1e4 x book per bar, mean/std x sqrt(365)
```
