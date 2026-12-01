# Strategy combination: resid24 + counter-trend shock + trend48

Status: research. Last updated 2026-12-01. Owned by the integration session.

Artifact: https://claude.ai/artifact/QAWcfxHnkYNyk4ZQGdE5Ti

## Method

Each strategy's hourly target weights (`weights.csv` from `wq-bt run --out`) are scaled by an
allocation and summed into one book, so opposite positions in the same name net out. PnL is
linear in weights, so the combined bar PnL is the allocation-weighted sum of the inputs at zero
cost; turnover is recomputed from the netted weights. Allocations are fractions of one
1,000,000 USD book. Tool: `tools/wq-report/combine.py --out <dir> <alloc>=<run> ...`, whose
output directory is chartable with `build.py` like any run.

Inputs (1h panel, 2024-09-15 .. 2026-11-24, delay 0, decay 0):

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

| | ret1h | resid24 | resid24δ | trend48 | shock2 | shock1.5 |
|---|---|---|---|---|---|---|
| ret1h | 1 | 0.48 | 0.22 | -0.06 | 0.07 | 0.12 |
| resid24 | | 1 | 0.74 | 0.04 | 0.12 | 0.18 |
| resid24δ | | | 1 | 0.02 | 0.09 | 0.13 |
| trend48 | | | | 1 | 0.10 | 0.13 |
| shock2 | | | | | 1 | 0.47 |

## Allocations (daily-aggregated Sharpe at 0 / 1 / 2 bps one-way)

| mix | alloc | Sh 0 | Sh 1 | Sh 2 | ann ret | max DD | turnover/day | avg gross | yearly Sh @2 bps |
|---|---|---|---|---|---|---|---|---|---|
| resid24 alone | 1 | 4.43 | 2.72 | 1.00 | 122% | 20% | 1298% | 100% | -1.8 / 1.1 / 1.9 |
| shock2 alone | 1 | 2.36 | 1.35 | 0.33 | 60% | 15% | 713% | 22% | -1.3 / 1.1 / -0.1 |
| trend48 alone | 1 | 1.32 | 1.16 | 1.00 | 91% | 53% | 301% | 100% | 2.7 / 1.0 / 0.3 |
| ret1h alone | 1 | 6.24 | 2.00 | -2.29 | 179% | 18% | 3349% | 100% | -5.5 / -2.8 / -0.6 |
| resid24 + shock2 equal | .50/.50 | 4.58 | 2.78 | 0.98 | 91% | 15% | 984% | 60% | -2.0 / 1.6 / 1.2 |
| resid24 + trend48 inv-vol | .71/.29 | 3.98 | 2.76 | 1.53 | 113% | 13% | 957% | 83% | 0.9 / 1.5 / 1.8 |
| 3-way equal | .33 each | 3.31 | 2.36 | 1.43 | 91% | 12% | 706% | 59% | 1.7 / 1.6 / 1.1 |
| 3-way inv-vol | .40/.43/.16 | 4.31 | 2.86 | 1.40 | 90% | 11% | 832% | 55% | 0.2 / 1.8 / 1.3 |
| 3-way (resid24δ) inv-vol | .41/.43/.16 | 3.64 | 2.57 | 1.51 | 74% | 10% | 592% | 55% | 1.0 / 2.1 / 0.8 |
| 4-way (+ret1h) inv-vol | .28/.29/.31/.12 | 6.11 | 3.34 | 0.57 | 115% | 10% | 1431% | 57% | -2.0 / 0.8 / 1.2 |
| 6-way inv-vol | | 5.92 | 3.59 | 1.26 | 106% | 10% | 1148% | 55% | -0.4 / 1.8 / 1.2 |

Weight sweeps: resid24 : shock2 is flat between 6:4 and 8:2 (Sh 2 bps 1.06-1.11); adding
trend48 to the equal core peaks at 20-30% (Sh 2 bps 1.45 / 1.44) and falls to 1.31 at 50%
while max DD rises from 11% to 17%.

Netting: combined turnover is only 2-9% below the allocation-weighted sum of the inputs
(15% for the 6-way mix). The strategies rarely hold opposite positions in the same name.

## Regime split (3-way inv-vol vs resid24 alone)

| regime | days | resid24 Sh | resid24 daily | 3-way Sh | 3-way daily | 3-way hit |
|---|---|---|---|---|---|---|
| BTC up days | 404 | 3.60 | 0.27% | 2.90 | 0.16% | 60% |
| BTC down days | 397 | 5.24 | 0.40% | 5.72 | 0.33% | 63% |
| BTC abs return ≥ 3% | 120 | 1.96 | 0.17% | 4.47 | 0.38% | 63% |
| dispersion bottom third | 267 | 10.34 | 0.58% | 5.43 | 0.25% | 65% |
| dispersion middle third | 267 | 5.05 | 0.36% | 4.13 | 0.22% | 59% |
| dispersion top third | 267 | 0.62 | 0.06% | 3.88 | 0.27% | 61% |

## Reading

- At zero cost nothing beats resid24 alone (4.43); mixing in weaker signals dilutes it. At
  2 bps the mix wins: 1.4-1.5 vs 1.00, with max DD halved (20% → 10-12%) and no negative year.
- The real gain is regime diversification. resid24 earns almost nothing on high-dispersion
  days (Sh 0.62) and little on big-BTC-move days (1.96); the 3-way mix holds 3.9 and 4.5 there
  because shock2 and trend48 earn exactly on those days.
- trend48 belongs at 15-20%. Above 30% net exposure grows and after-cost Sharpe and drawdown
  deteriorate.
- resid24δ makes the most stable book (turnover 592%, Sh 2 bps 1.51, DD 10%) at the price of
  raw Sharpe (3.64). Choice depends on the maker/taker mix achievable live.
- ret1h lifts zero-cost Sharpe to 6.1 but collapses to 0.57 at 2 bps; leave it out unless fills
  are maker-only. Same-family variants (resid24δ, shock1.5) add turnover, not diversification.
- Annual return per book looks lower for mixes (90% vs 122%) because shock2 deploys only 22% of
  its allocation, so the mixed book averages 55-60% gross. Compare on Sharpe and DD and lever
  to the desired risk.
- Caveat: allocations were chosen in sample. Equal weights give nearly the same result, which
  is the main reassurance. 5m-panel latency effects (resid24 degrades with 15-min fills, shock2
  with any delay) are not in these numbers.

## Best-at-1 bp variants (second page)

Artifact: https://claude.ai/artifact/7D3pCaYLH9fNHHA9dHPCZg

Instead of the baseline variants, pick per strategy the variant with the highest daily Sharpe
after 1 bp one-way cost on the 1h panel (5m-panel runs excluded, different period):

| strategy | pick | Sh 0 | Sh 1 | Sh 2 | turnover/day | margin | max DD |
|---|---|---|---|---|---|---|---|
| 1h reversal | lookback 2h `-ts_returns(close, 2)` | 6.41 | 3.24 | 0.04 | 2371% | 2.01 | 19% |
| 24h residual | baseline | 4.43 | 2.72 | 1.00 | 1301% | 2.58 | 22% |
| 48h trend | universe 10 static, R² ≥ 0.3, directional | 2.09 | 1.93 | 1.77 | 328% | 13.2 | 36% |
| counter-trend shock | directional 24h z ≥ 2 | 3.07 | 2.31 | 1.55 | 1244% | 4.05 | 41% |

Daily PnL correlation: rev1h-2h vs resid24 0.61; everything else 0.3 or below (trend48-u10 vs
rev1h -0.10).

| mix | alloc | Sh 0 | Sh 1 | Sh 2 | ann ret | max DD | turnover/day | avg abs net | yearly Sh @1 bp |
|---|---|---|---|---|---|---|---|---|---|
| 4-way inv-vol (on 1 bp PnL) | .36/.35/.13/.16 | 6.35 | 4.24 | 2.12 | 155% | 17% | 1418% | 15% | 5.1 / 3.8 / 4.6 |
| 4-way equal | .25 each | 5.34 | 3.87 | 2.40 | 159% | 18% | 1200% | 25% | 6.2 / 3.1 / 4.1 |
| 3-way (no rev1h) inv-vol | .55/.20/.25 | 4.91 | 3.62 | 2.31 | 145% | 18% | 1051% | 22% | 4.6 / 3.0 / 4.1 |
| 3-way (no rev1h) equal | .33 each | 4.21 | 3.29 | 2.37 | 154% | 22% | 920% | 34% | 5.5 / 2.5 / 3.6 |

- At 1 bp the 4-way inverse-vol mix (4.24) beats the best single (3.24) by one Sharpe point and
  the baseline-variant 3-way mix (2.86) by 1.4; every year is above 3.8.
- Above about 1.5 bps drop rev1h: the 3-way mixes hold 2.3-2.4 at 2 bps while the 4-way falls
  to 2.1-2.4 and rev1h-2h itself is 0.04.
- Two of the picks are thin: trend48 universe-10 static holds ten names (selection luck, flagged
  low confidence in `trend-48h.md`) and shock dir24 averages 0.4 names with a 41% drawdown. Both
  are directional, so the mixed book carries 15-34% average absolute net exposure. For a neutral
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
