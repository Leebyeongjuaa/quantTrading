# Strategy combination: resid24 + counter-trend shock + trend48

Status: research. Last updated 2026-12-23 (crypto-only panel: PAXG replaced by STRK on 12-08, data to 2026-12-23). Owned by the integration session.

Artifact: https://claude.ai/artifact/QAWcfxHnkYNyk4ZQGdE5Ti

## Method

Each strategy's hourly target weights (`weights.csv` from `wq-bt run --out`) are scaled by an
allocation and summed into one book, so opposite positions in the same name net out. PnL is
linear in weights, so the combined bar PnL is the allocation-weighted sum of the inputs at zero
cost; turnover is recomputed from the netted weights. Allocations are fractions of one
1,000,000 USD book. Tool: `tools/wq-report/combine.py --out <dir> <alloc>=<run> ...`, whose
output directory is chartable with `build.py` like any run.

Inputs (1h panel, crypto-only 30 names, 2024-09-22 .. 2026-12-23, delay 0, decay 0):

| key | strategy | note |
|---|---|---|
| resid24 | `-ts_resid(log(close), 24)`, market neutral | `reversal-24h-trend.md` |
| resid24δ | same + `--min-signal-change 0.01` | |
| shock2 | counter-trend shock, neutral, residual weight, z ≥ 2, R² ≥ 0.3 | `trend-shock.md` |
| shock1.5 | same with z ≥ 1.5 | |
| trend48 | `keep_if(ts_slope(log(close), 48), ts_r2 >= 0.3)`, directional | `trend-48h.md` |
| ret1h | `-returns`, market neutral | `reversal-1h.md` |

Inverse-vol allocation = proportional to 1 / std(daily PnL), normalised to sum to one.

## Daily PnL correlation

|  | ret1h | resid24 | resid24δ | trend48 | shock2 | shock1.5 |
|---|---|---|---|---|---|---|
| ret1h | 1 | 0.51 | 0.26 | -0.07 | 0.08 | 0.09 |
| resid24 |  | 1 | 0.75 | 0.04 | 0.12 | 0.15 |
| resid24δ |  |  | 1 | 0.02 | 0.08 | 0.10 |
| trend48 |  |  |  | 1 | 0.08 | 0.15 |
| shock2 |  |  |  |  | 1 | 0.48 |
| shock1.5 |  |  |  |  |  | 1 |

## Allocations (daily-aggregated Sharpe at 0 / 1 / 2 bps one-way)

| mix | alloc | Sh 0 | Sh 1 | Sh 2 | ann ret | max DD | turnover/day | avg gross | yearly Sh @2 bps |
|---|---|---|---|---|---|---|---|---|---|
| resid24 alone | 1 | 4.75 | 3.08 | 1.39 | 134% | 19% | 1305% | 100% | -0.8 / 1.1 / 2.4 |
| shock2 alone | 1 | 2.37 | 1.37 | 0.37 | 61% | 17% | 705% | 21% | -0.6 / 1.2 / -0.3 |
| trend48 alone | 1 | 1.21 | 1.05 | 0.90 | 86% | 51% | 300% | 100% | 2.3 / 1.0 / 0.3 |
| ret1h alone | 1 | 6.55 | 2.33 | -1.93 | 190% | 16% | 3354% | 100% | -5.4 / -2.9 / -0.0 |
| resid24 + shock2 equal | 0.50/0.50 | 4.83 | 3.07 | 1.29 | 98% | 14% | 983% | 60% | -0.9 / 1.6 / 1.5 |
| resid24 + trend48 inv-vol | 0.72/0.28 | 4.14 | 2.94 | 1.73 | 120% | 12% | 963% | 83% | 1.3 / 1.5 / 2.1 |
| 3-way equal | 0.33/0.33/0.33 | 3.34 | 2.41 | 1.49 | 94% | 12% | 705% | 59% | 1.8 / 1.7 / 1.2 |
| 3-way inv-vol | 0.40/0.44/0.16 | 4.48 | 3.03 | 1.59 | 94% | 11% | 831% | 55% | 0.9 / 1.9 / 1.5 |
| 3-way (resid24δ) inv-vol | 0.41/0.44/0.16 | 3.83 | 2.76 | 1.69 | 78% | 10% | 597% | 55% | 2.0 / 2.4 / 0.8 |
| 4-way (+ret1h) inv-vol | 0.29/0.32/0.11/0.28 | 6.33 | 3.60 | 0.85 | 121% | 10% | 1436% | 56% | -1.5 / 0.9 / 1.5 |
| 6-way inv-vol | 0.19/0.19/0.21/0.15/0.08/0.18 | 6.09 | 3.79 | 1.49 | 111% | 9% | 1152% | 55% | 0.2 / 1.8 / 1.5 |

Weight sweeps: resid24 : shock2 is flat between 6:4 and 8:2 (Sh 2 bps 1.40-1.49); adding
trend48 to the equal core peaks at 10-20% (Sh 2 bps 1.57 / 1.62) and falls to 1.30 at 50%
while max DD rises from 11% to 17%.

Netting: combined turnover is only 2-9% below the allocation-weighted sum of the inputs
(15% for the 6-way mix). The strategies rarely hold opposite positions in the same name.

## Regime split (3-way inv-vol vs resid24 alone)

| regime | days | resid24 Sh | resid24 daily | 3-way Sh | 3-way daily | 3-way hit |
|---|---|---|---|---|---|---|
| BTC up days | 410 | 4.26 | 0.33% | 3.48 | 0.20% | 63% |
| BTC down days | 412 | 5.25 | 0.40% | 5.44 | 0.32% | 64% |
| BTC abs return ≥ 3% | 125 | 3.45 | 0.30% | 4.75 | 0.39% | 64% |
| dispersion bottom third | 274 | 9.63 | 0.57% | 5.47 | 0.24% | 65% |
| dispersion middle third | 274 | 7.16 | 0.50% | 5.21 | 0.27% | 61% |
| dispersion top third | 274 | 0.35 | 0.03% | 3.61 | 0.26% | 63% |

## Reading

- At zero cost resid24 + shock2 at 7:3 (5.09) is the best book; adding trend48 dilutes
  (3-way inv-vol 4.48). At 2 bps the 3-way mix wins: 1.5-1.7 vs resid24 alone 1.39, with max
  DD cut from 19% to 10-12% and no negative year.
- The real gain is regime diversification. resid24 earns almost nothing on high-dispersion
  days (Sh 0.35) and less on big-BTC-move days (3.45); the 3-way mix holds 3.6 and 4.8 there
  because shock2 and trend48 earn exactly on those days.
- trend48 belongs at 10-20%. Above 30% net exposure grows and after-cost Sharpe and drawdown
  deteriorate.
- resid24δ makes the most stable book (turnover 597%, Sh 2 bps 1.69, DD 10%) at the price of
  raw Sharpe (3.83). Choice depends on the maker/taker mix achievable live.
- ret1h lifts zero-cost Sharpe to 6.3 but collapses to 0.85 at 2 bps; leave it out unless fills
  are maker-only. Same-family variants (resid24δ, shock1.5) add turnover, not diversification.
- Annual return per book looks lower for mixes (94% vs 134%) because shock2 deploys only 21% of
  its allocation, so the mixed book averages 54-60% gross. Compare on Sharpe and DD and lever
  to the desired risk.
- Panel change 2026-12-08: PAXG (tokenized gold) out, STRK in. Data now to 2026-12-23. December
  has been poor for the mix: the week of 12-08 (market −7%) lost on every series, and the week
  of 12-15 (market +10%) saw shock2 lose 8.7% (−3.3% on 12-18, −4.4% on 12-22), taking the 3-way
  mix to −1.0% while resid24 (+4.7%) and trend48 (+5.9%) earned. shock2's max DD rose from 13%
  to 17% and its 2026 Sharpe at 2 bps turned negative (−0.3). Other conclusions unchanged.
- Caveat: allocations were chosen in sample. Equal weights give nearly the same result, which
  is the main reassurance. 5m-panel latency effects (resid24 degrades with 15-min fills, shock2
  with any delay) are not in these numbers.

## Best-at-1 bp variants (second page)

Artifact: https://claude.ai/artifact/7D3pCaYLH9fNHHA9dHPCZg

Instead of the baseline variants, pick per strategy the variant with the highest daily Sharpe
after 1 bp one-way cost on the 1h panel (5m-panel runs excluded, different period). The pick
table is from the pre-swap panel (PAXG, to 2026-11-24); the mixes below are on the crypto-only
panel to 2026-12-23:

| strategy | pick | Sh 0 | Sh 1 | Sh 2 | turnover/day | margin | max DD |
|---|---|---|---|---|---|---|---|
| 1h reversal | lookback 2h `-ts_returns(close, 2)` | 6.41 (6.17) | 3.24 (3.09) | 0.04 (-0.03) | 2371% | 2.01 | 19% |
| 24h residual | baseline | 4.43 (4.75) | 2.72 (3.08) | 1.00 (1.39) | 1301% | 2.58 | 22% |
| 48h trend | universe 10 static, R² ≥ 0.3, directional | 2.09 (2.15) | 1.93 (1.99) | 1.77 (1.83) | 328% | 13.2 | 36% |
| counter-trend shock | directional 24h z ≥ 2 | 3.07 (2.71) | 2.31 (2.00) | 1.55 (1.29) | 1244% | 4.05 | 41% |

Sharpe in parentheses: the same variant on the crypto-only panel to 2026-12-23.

Daily PnL correlation: rev1h-2h vs resid24 0.62; everything else 0.25 or below (trend48-u10 vs
rev1h -0.08).

| mix | alloc | Sh 0 | Sh 1 | Sh 2 | ann ret | max DD | turnover/day | avg abs net | yearly Sh @1 bp |
|---|---|---|---|---|---|---|---|---|---|
| 4-way inv-vol (on 1 bp PnL) | 0.36/0.35/0.13/0.16 | 6.28 | 4.23 | 2.17 | 157% | 16% | 1412% | 15% | 6.1 / 3.8 / 4.2 |
| 4-way equal | 0.25/0.25/0.25/0.25 | 5.24 | 3.81 | 2.38 | 160% | 17% | 1194% | 25% | 6.7 / 3.3 / 3.7 |
| 3-way (no rev1h) inv-vol | 0.55/0.20/0.25 | 4.95 | 3.69 | 2.42 | 149% | 17% | 1041% | 22% | 5.2 / 3.1 / 3.9 |
| 3-way (no rev1h) equal | 0.33/0.33/0.33 | 4.16 | 3.27 | 2.37 | 155% | 18% | 910% | 33% | 5.7 / 2.7 / 3.2 |

- At 1 bp the 4-way inverse-vol mix (4.23) beats the best single (rev1h-2h 3.09) by 1.1 and
  the baseline-variant 3-way mix (3.03) by 1.2; every year is above 3.8.
- Above about 1.5 bps drop rev1h: the 3-way mixes hold 2.4 at 2 bps while the 4-way falls
  to 2.2-2.4 and rev1h-2h itself is -0.03.
- Fresh listings that spike are a weak spot: in the week of 2026-12-01 STRK rose 107% and both
  reversal legs lost on 12-03, leaving the 4-way mix at +0.6% for the week versus +2.2% for
  the baseline 3-way mix. The following week (12-08, market −7%) every series lost: 4-way −1.4%,
  3-way −1.35%, rev1h-2h alone −3.8%. The week of 12-15 (market +10%) recovered: 4-way +3.6%,
  rev1h-2h +4.1%.
- Two of the picks are thin: trend48 universe-10 static holds ten names (selection luck, flagged
  low confidence in `trend-48h.md`) and shock dir24 averages 0.4 names with a 41% drawdown. Both
  are directional, so the mixed book carries 15-33% average absolute net exposure. For a neutral
  book use the baseline-variant mix above.
- Variant choice and allocation are both in-sample; the equal-weight mix (3.87) is the sanity
  check.

## Open items

1. Dispersion-aware sizing: scale resid24's allocation down on high-dispersion days and
   shock2/trend48 up (all three per-strategy notes flag the same thing).
2. Run the mix on the 5m panel with hourly rebalance and 5-min fills.
3. Engine side: `wq-bt` could take several alphas with allocations and simulate the netted book
   directly (with gates and costs applied to the combined turnover) instead of post-hoc
   combination.
