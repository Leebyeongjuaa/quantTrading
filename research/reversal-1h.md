# Alpha note: 1h cross-sectional reversal (`-returns`)

Status: research, not tradeable as a taker. Last updated 2026-12-01.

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

- Universe: Lighter crypto perps, top 30 by daily quote volume as of 2026-11-24
  (`lighter-cli candles-universe --top 30 --asset-class crypto`). This is a today's-top-30
  universe, so the 2024-2025 part carries survivorship bias.
- Period: 2024-09-15 .. 2026-11-24, 1h bars (19,196 bars). Lighter history starts 2025-01-17;
  earlier bars come from Binance USDT-M futures archives spliced by the median close ratio.
- Mean |1h return| across the universe: median 0.54% per bar.

## Headline numbers (cost 0 unless stated)

| setting | Sharpe | annual return | turnover/day | margin | max DD |
|---|---|---|---|---|---|
| delay 0, no gate | 5.93 | +180% | 3354% | 1.47 bps | 19% |
| delay 1, no gate | 2.24 | +66% | 3354% | 0.54 bps | 24% |
| delay 0, 3 bps cost | -6.30 | -188% | | | |
| delay 0, mean IC / ICIR | 0.044 / 14.8 | | | | |

The delay-0 vs delay-1 gap says the signal decays within the hour. Execution latency is the
main unknown; see "Open items".

## What was tried for turnover

All with delay 0, decay 0, full-trade-or-nothing (`--entry-speed 1 --exit-speed 0`):

| gate | best threshold | Sharpe | turnover/day | margin | 3 bps Sharpe |
|---|---|---|---|---|---|
| none | | 5.93 | 3354% | 1.47 | -6.30 |
| price, universe-mean sum\|ret\| (`--gate price --distance-scope portfolio`) | 1% | 4.20 | 1519% | 2.33 | -1.22 |
| same | 5% | 1.75 | 407% | 3.57 | +0.28 |
| signal gap target vs held, per name (`--gate signal --distance-scope instrument`) | 2 | 5.36 | 1831% | 2.40 | -1.36 |
| signal change since last trade, per name (`--gate signal-change --distance-scope instrument`) | 5 | 3.42 | 1022% | 3.10 | +0.11 |
| same | 12 | 1.68 | 463% | 3.27 | +0.14 |

- Every gate raises margin (to 2-3.6 bps) at the cost of Sharpe; nothing clears 3 bps with room.
  Break-even one-way cost is about 2-3.5 bps depending on the gate.
- Price distance and signal distance behave alike here because for `-returns` the price move
  is the signal. Signal-change (accumulated) degrades a little more gracefully.
- Gradual entry (`--entry-speed 0.1`) looked great on a 90-day window and failed on 26 months:
  it was a window artefact. Exit fade (`--exit-speed`) never helped except as "exit at once"
  (0.5), which trades Sharpe for low exposure.
- Per-name signal gap D=3 only opens when a name flips from the +10% cap to the -10% cap and
  never opened before 2025-10 (fewer than 30 names); ignore that cell.
- Position smoothing (`--smooth 8`, delay 0): Sharpe 3.30, turnover 413%, margin 2.28, avg gross 32%.
  Decent Sharpe but exposure is not rescaled.

## Universe size (delay 0, no gate)

| N | dynamic (re-rank each bar) | static (fixed at start) |
|---|---|---|
| 5 | 2.28 | 2.45 |
| 10 | 2.86 | 2.82 |
| 15 | 3.65 | 4.10 |
| 20 | 4.47 | 4.61 |
| 30 | 5.86 | 5.88 |

Sharpe rises with N (diversification of a cross-sectional edge; IC is flat at 0.044, ICIR rises
5.6 -> 14.8). Small static universes collapse at delay 1 (5-10 names: Sharpe <= 0). Go wide and
small per name; test N=50 next, with per-name costs.

## Other observations

- Bar-level win ratio is 51% for every variant; the edge is breadth and repetition, not hit rate.
- Net exposure is not zero: truncation after neutralization and names leaving the universe
  leave +0.6..3.9% average and +-10% on a day. Re-neutralize after truncation in production.
- Monthly PnL is uneven; 2026-01 and 2026-02 are the worst months for most settings.

## Latency test on 5m bars (added 2026-11-25, corrected 2026-11-26)

Panel: same 30 names, 5m bars, 2026-05-29 .. 2026-11-25 (51,840 bars). Signal
`-ts_returns(close, 12)` (trailing 1h return) computed at the hour close, executed `delay`
5m bars later and held until the next hour (`--rebalance 1h`), so turnover matches the 1h panel.

| execution delay | Sharpe | annual return | turnover/day | margin | mean IC | 3 bps Sharpe |
|---|---|---|---|---|---|---|
| 0 min | 10.4 | +314% | 3402% | 2.53 bps | 0.051 | -1.9 |
| 5 min | 8.9 | +264% | 3402% | 2.13 bps | 0.022 | -3.6 |
| 15 min | 4.7 | +138% | 3402% | 1.11 bps | 0.012 | -7.9 |
| 60 min | 1.4 | +39% | 3402% | 0.32 bps | 0.006 | |

- Re-trading every 5m (the first version of this test) gave Sharpe 40 / 17 / 9 / 4 with
  turnover 12,936%/day; that was a different strategy, not the intended "hourly signal,
  late fill". Numbers above supersede it.
- The 180-day window is a strong one for the alpha (the 1h panel's 2026 Sharpe is 8.4 vs 5.9
  over 26 months), so compare rows, not levels.
- Delay 0 on 5m closes is inflated by bid-ask bounce. Realistic expectation sits between the
  5 and 15 minute rows: margin 1-2 bps, which no taker fee schedule clears.
- Per-symbol contribution: almost all PnL comes from thin alts (XPL, ZRO, MON, VVV, 1000PEPE);
  BTC/ETH/SOL contribute about zero. Those names also have the widest spreads.
- Conclusion unchanged: a liquidity-provision signal; harvestable only by resting orders.

## Signal-level turnover filter (added 2026-11-26)

The intended filter, implemented as `--min-signal θ` (names with |alpha| < θ keep their previous
weight and stay out of the new book) and `--min-signal-change δ` (skip the rebalance when the
mean |alpha − alpha at the last trade| over the significant names is below δ). Alpha units are
1h return fractions. Full-trade-or-nothing, delay 0 on the 1h panel; hourly rebalance with a
5-minute fill on the 5m panel.

| panel | θ | δ | Sharpe 0 bps | turnover/day | margin | Sharpe 2 bps |
|---|---|---|---|---|---|---|
| 1h, 26 months | 0 | 0 | 5.93 | 3354% | 1.47 | -2.18 |
| | 0.25% | 1% | 4.50 | 1374% | 2.31 | +0.61 |
| | 0.5% | 0 | 4.02 | 1447% | 1.97 | -0.06 |
| | 1% | 0.5% | 2.43 | 660% | 2.51 | +0.50 |
| | 2% | 0 | 0.51 | 183% | 1.68 | -0.10 |
| 5m, 180 days, 5-min fill | 0 | 0 | 8.85 | 3402% | 2.13 | +0.53 |
| | 0.25% | 1% | 6.28 | 1405% | 3.15 | +2.28 |
| | 0.5% | 1% | 5.95 | 1218% | 3.31 | +2.35 |
| | 0.5% | 0.5% | 6.03 | 1408% | 2.88 | +1.83 |
| | 1% | 1% | 2.99 | 616% | 3.21 | +1.13 |
| | 2% | 0 | -0.35 | 181% | -1.18 | -0.95 |

- The noise floor θ does most of the work: 0.25-0.5% removes 35-57% of turnover and lifts
  margin from 1.5 to 2.0-2.3 bps while keeping 70-90% of the Sharpe. At 2% the signal is gone.
- The change floor δ alone barely trades less until 1% (where it also halves the Sharpe); it
  pays off in combination: θ 0.25% + δ 1% is the best cell on both panels.
- Break-even cost moves from 1.5 to about 2.3 bps (26 months) / 3.2 bps (recent 180 days).
  Still below a taker's cost on the alt names that produce the PnL.

## Deep-dive artifact (added 2026-12-01)

https://claude.ai/artifact/3GAxD5VjsbE9ogc12v5QFz — one page: intro card (intent / where it
works / where it fails), six chart series (baseline, 2h lookback, per-name θ 0.25% + δ 1%,
portfolio θ 1% + δ 1%, smooth 8h, delay 1) and the sweep tables below. Rebuild with the
`--table` option of `tools/wq-report/build.py`.

Sharpe in these tables is daily-aggregated (√365); the backtester's bar-level Sharpe is about 5%
lower (6.24 vs 5.93 for the baseline). After-cost columns subtract bar turnover × bps.

Lookback `-ts_returns(close, k)` (1h panel, delay 0, neutral):

| k | Sharpe 0 / 1 / 2 bps | annual ret | turnover/day | margin | max DD |
|---|---|---|---|---|---|
| 1 (baseline) | 6.24 / 2.00 / -2.29 | +180% | 3354% | 1.47 | 19% |
| 2 | 6.41 / 3.24 / 0.04 | +174% | 2371% | 2.01 | 19% |
| 3 | 5.26 / 2.72 / 0.15 | +147% | 1952% | 2.06 | 17% |
| 6 | 2.85 / 0.98 / -0.91 | +77% | 1390% | 1.52 | 19% |
| 12 | 2.74 / 1.43 / 0.11 | +75% | 985% | 2.08 | 18% |

Delay and universe size:

| setting | Sharpe 0 / 2 bps | annual ret | turnover/day | margin | max DD | names L/S |
|---|---|---|---|---|---|---|
| delay 0, 30 names | 6.24 / -2.29 | +180% | 3354% | 1.47 | 19% | 14.8 / 13.7 |
| delay 1 | 2.44 / -6.65 | +66% | 3354% | 0.54 | 24% | 14.8 / 13.7 |
| universe 20 dynamic / static | 4.88 / 4.59 | +144% / +113% | 3261% | 1.21 / 0.95 | 28% / 25% | 10.4 / 9.6 |
| universe 10 dynamic / static | 2.97 / 2.81 | +86% / +66% | 2484% | 0.95 / 0.73 | 27% / 24% | 5.1 / 4.9 |

Noise floor θ × change gate δ, portfolio scope (mean |alpha| over the universe):

| θ / δ | Sharpe 0 / 1 / 2 bps | turnover/day | margin | max DD |
|---|---|---|---|---|
| 0 / 0 | 6.24 / 2.00 / -2.29 | 3354% | 1.47 | 19% |
| 0 / 0.5% | 5.50 / 1.85 / -1.86 | 2878% | 1.50 | 18% |
| 0 / 1% | 2.79 / 1.19 / -0.45 | 1236% | 1.73 | 24% |
| 0.5% / 0 | 3.74 / 1.44 / -0.88 | 1850% | 1.62 | 20% |
| 0.5% / 0.5% | 3.83 / 1.63 / -0.60 | 1781% | 1.73 | 19% |
| 1% / 0 | 1.77 / 1.17 / 0.57 | 495% | 2.93 | 22% |
| 1% / 1% | 1.77 / 1.30 / 0.83 | 396% | 3.72 | 23% |
| smooth 8h | 3.98 / 2.23 / 0.48 | 413% | 2.28 | 5% (gross 32%) |

Same, instrument scope (per-name |alpha| < θ keeps the previous weight):

| θ / δ | Sharpe 0 / 1 / 2 bps | turnover/day | margin | max DD |
|---|---|---|---|---|
| 0.25% / 1% | 4.72 / 2.69 / 0.64 | 1374% | 2.31 | 15% |
| 0.5% / 0 | 4.24 / 2.10 / -0.06 | 1447% | 1.97 | 21% |
| 0.5% / 1% | 3.55 / 1.76 / -0.05 | 1189% | 1.97 | 17% |
| 1% / 0 | 2.34 / 1.31 / 0.28 | 675% | 2.27 | 15% |
| 1% / 1% | 2.34 / 1.38 / 0.42 | 613% | 2.44 | 14% |
| 2% / 0 | 0.52 / 0.21 / -0.10 | 183% | 1.68 | 29% |

Regime split (baseline, daily, 800 days):

| bucket | days | mean daily PnL | Sharpe 0 bps | Sharpe 2 bps | daily hit rate |
|---|---|---|---|---|---|
| all | 800 | +0.49% | 6.26 | -2.28 | 65% |
| BTC up days | 403 | +0.51% | 6.51 | -2.11 | 63% |
| BTC down days | 397 | +0.48% | 6.00 | -2.44 | 66% |
| BTC > +2% | 115 | +0.47% | 5.13 | -2.19 | 62% |
| BTC < -2% | 118 | +0.36% | 4.41 | -3.77 | 62% |
| dispersion bottom third (std ≤ 2.6%) | 267 | +0.76% | 12.14 | 1.40 | 77% |
| dispersion middle third | 266 | +0.52% | 7.14 | -2.09 | 64% |
| dispersion top third (std > 3.6%) | 267 | +0.20% | 2.06 | -4.99 | 54% |

Concentration (baseline): top 5 names (MON, ZRO, XMR, PUMP, HYPE) = 49% of PnL, top 10 = 76%,
BTC / ETH / SOL = +0.6 / +0.9 / +1.8%, 4 of 30 names lose (ARB, WLD, BNB, UNI). Best 1% of
bars = 57% of PnL, worst 1% = -59%. Bar hit rate 54%, daily 65%. Avg gross 100%, net +2.3%.

Drawdowns (baseline, 0 bps): 17.9% 2024-11-20 → 12-03 → 12-19 (BTC +1.7% over the fall);
17.0% 2026-02-09 → 03-05 → 04-13 (24 days down, 63 to recover; BTC +1.1%); 6.9% 2025-10-02 →
10-10 → 10-16 (BTC -6.3%).

Findings:

- A 2h lookback beats 1h on every axis (Sharpe 6.41 vs 6.24, turnover 2371% vs 3354%, margin
  2.01 vs 1.47 bps, 2 bps Sharpe +0.04 vs -2.29). Longer than 3h halves the signal.
- Per-name noise floors dominate portfolio-mean floors at equal turnover (θ 0.25% + δ 1%:
  4.72 vs 2.79 at ~1370%/day). The portfolio mean cannot tell quiet names from loud ones.
- Nothing clears 2 bps with Sharpe above 1: per-name θ 0.25% + δ 1% 0.64, portfolio θ 1% +
  δ 1% 0.83 (396%/day), smooth 8h 0.48. Conclusion unchanged: maker-only.
- Edge is independent of BTC direction (corr 0.01) but strongly dependent on cross-sectional
  dispersion: calm days Sharpe 12, noisy days 2 and negative after costs. Big moves are
  information, not overreaction. Both large drawdowns happened with BTC flat.
- Tail-dependent: the best 1% of bars carry 57% of the PnL. Missing those fills (which are the
  moments the book is widest) invalidates the average margin.
- Open item added: scale exposure by the previous day's dispersion (low → full, high → reduced).

## Artifacts

- Deep-dive (sweeps, regime, concentration, drawdowns): https://claude.ai/artifact/3GAxD5VjsbE9ogc12v5QFz
- Gate comparison, 1h panel (decay-4 era): https://claude.ai/artifact/GxAnRXwTUhuTA8rivmXRFn
- Latency test, 5m panel with hourly rebalance: https://claude.ai/artifact/4UGt1Qg18FequA6jXw4pTT
- Successor strategy (24h trend residual): `reversal-24h-trend.md`

## Open items

1. Maker execution model (resting limit orders, fill probability), which is the only path left.
2. Wider universe (50) with liquidity-dependent costs.
3. Re-neutralization step after truncation / gating.
4. Dispersion-scaled exposure (previous day's cross-sectional return std).

## Reproduce

```bash
lighter-cli candles-universe --top 30 --asset-class crypto --resolution 1h --days 800 --fallback binance --out-dir data/
wq-bt run "-returns" --data-dir data/ --delay 0 --decay 0
wq-bt grid "-returns" --data-dir data/ --delay 0 --decays 0 --gate price --distance-scope portfolio --distances 0.01,0.02,0.03,0.05 --speeds 1 --exits 0 --cost-bps 3
wq-bt grid "-returns" --data-dir data/ --delay 0 --decays 0 --gate signal-change --distance-scope instrument --distances 2,5,8,12 --speeds 1 --exits 0 --cost-bps 3
wq-bt run "-returns" --data-dir data/ --delay 0 --decay 0 --universe 15 --universe-window 24 --universe-mode static
```
