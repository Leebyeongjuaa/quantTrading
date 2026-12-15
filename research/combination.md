# Strategy combination: resid24 + counter-trend shock + trend48

Status: research. Last updated 2026-12-15 (crypto-only panel: PAXG replaced by STRK on 12-08, data to 2026-12-15). Owned by the integration session.

Artifact: https://claude.ai/artifact/QAWcfxHnkYNyk4ZQGdE5Ti

## Method

Each strategy's hourly target weights (`weights.csv` from `wq-bt run --out`) are scaled by an
allocation and summed into one book, so opposite positions in the same name net out. PnL is
linear in weights, so the combined bar PnL is the allocation-weighted sum of the inputs at zero
cost; turnover is recomputed from the netted weights. Allocations are fractions of one
1,000,000 USD book. Tool: `tools/wq-report/combine.py --out <dir> <alloc>=<run> ...`, whose
output directory is chartable with `build.py` like any run.

Inputs (1h panel, crypto-only 30 names, 2024-09-22 .. 2026-12-15, delay 0, decay 0):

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
| ret1h | 1 | 0.51 | 0.26 | -0.06 | 0.09 | 0.09 |
| resid24 |  | 1 | 0.75 | 0.03 | 0.12 | 0.15 |
| resid24δ |  |  | 1 | 0.02 | 0.08 | 0.11 |
| trend48 |  |  |  | 1 | 0.08 | 0.15 |
| shock2 |  |  |  |  | 1 | 0.49 |
| shock1.5 |  |  |  |  |  | 1 |

## Allocations (daily-aggregated Sharpe at 0 / 1 / 2 bps one-way)

| mix | alloc | Sh 0 | Sh 1 | Sh 2 | ann ret | max DD | turnover/day | avg gross | yearly Sh @2 bps |
|---|---|---|---|---|---|---|---|---|---|
| resid24 alone | 1 | 4.72 | 3.05 | 1.36 | 133% | 19% | 1304% | 100% | -0.8 / 1.1 / 2.3 |
| shock2 alone | 1 | 2.56 | 1.56 | 0.55 | 65% | 13% | 705% | 21% | -0.6 / 1.2 / 0.1 |
| trend48 alone | 1 | 1.18 | 1.03 | 0.87 | 84% | 51% | 301% | 100% | 2.3 / 1.0 / 0.2 |
| ret1h alone | 1 | 6.54 | 2.34 | -1.90 | 190% | 16% | 3355% | 100% | -5.4 / -2.9 / 0.0 |
| resid24 + shock2 equal | 0.50/0.50 | 4.93 | 3.16 | 1.38 | 99% | 14% | 983% | 60% | -0.9 / 1.6 / 1.7 |
| resid24 + trend48 inv-vol | 0.72/0.28 | 4.11 | 2.90 | 1.69 | 119% | 12% | 963% | 83% | 1.3 / 1.5 / 2.0 |
| 3-way equal | 0.33/0.33/0.33 | 3.36 | 2.44 | 1.52 | 94% | 12% | 705% | 59% | 1.8 / 1.7 / 1.3 |
| 3-way inv-vol | 0.40/0.44/0.16 | 4.55 | 3.10 | 1.66 | 96% | 11% | 831% | 54% | 0.9 / 1.9 / 1.6 |
| 3-way (resid24δ) inv-vol | 0.41/0.44/0.16 | 3.92 | 2.85 | 1.78 | 80% | 10% | 597% | 55% | 1.9 / 2.4 / 0.9 |
| 4-way (+ret1h) inv-vol | 0.29/0.32/0.11/0.28 | 6.38 | 3.65 | 0.91 | 122% | 10% | 1433% | 56% | -1.5 / 0.9 / 1.6 |
| 6-way inv-vol | 0.19/0.19/0.21/0.15/0.08/0.18 | 6.12 | 3.83 | 1.53 | 112% | 9% | 1150% | 55% | 0.2 / 1.8 / 1.6 |

Weight sweeps: resid24 : shock2 is flat between 6:4 and 8:2 (Sh 2 bps 1.46-1.50); adding
trend48 to the equal core peaks at 10-20% (Sh 2 bps 1.64 / 1.67) and falls to 1.30 at 50%
while max DD rises from 11% to 17%.

Netting: combined turnover is only 2-9% below the allocation-weighted sum of the inputs
(15% for the 6-way mix). The strategies rarely hold opposite positions in the same name.

## Regime split (3-way inv-vol vs resid24 alone)

| regime | days | resid24 Sh | resid24 daily | 3-way Sh | 3-way daily | 3-way hit |
|---|---|---|---|---|---|---|
| BTC up days | 406 | 4.27 | 0.33% | 3.65 | 0.21% | 63% |
| BTC down days | 408 | 5.17 | 0.40% | 5.41 | 0.32% | 63% |
| BTC abs return ≥ 3% | 123 | 3.18 | 0.27% | 5.00 | 0.40% | 64% |
| dispersion bottom third | 271 | 9.76 | 0.58% | 5.57 | 0.24% | 65% |
| dispersion middle third | 271 | 6.79 | 0.47% | 4.96 | 0.26% | 61% |
| dispersion top third | 272 | 0.49 | 0.05% | 3.89 | 0.28% | 64% |

## Reading

- At zero cost resid24 + shock2 at 7:3 (5.12) is the best book; adding trend48 dilutes
  (3-way inv-vol 4.55). At 2 bps the 3-way mix wins: 1.5-1.8 vs resid24 alone 1.36, with max
  DD cut from 19% to 10-12% and no negative year.
- The real gain is regime diversification. resid24 earns almost nothing on high-dispersion
  days (Sh 0.49) and less on big-BTC-move days (3.18); the 3-way mix holds 3.9 and 5.0 there
  because shock2 and trend48 earn exactly on those days.
- trend48 belongs at 10-20%. Above 30% net exposure grows and after-cost Sharpe and drawdown
  deteriorate.
- resid24δ makes the most stable book (turnover 597%, Sh 2 bps 1.78, DD 10%) at the price of
  raw Sharpe (3.92). Choice depends on the maker/taker mix achievable live.
- ret1h lifts zero-cost Sharpe to 6.4 but collapses to 0.91 at 2 bps; leave it out unless fills
  are maker-only. Same-family variants (resid24δ, shock1.5) add turnover, not diversification.
- Annual return per book looks lower for mixes (96% vs 133%) because shock2 deploys only 21% of
  its allocation, so the mixed book averages 54-60% gross. Compare on Sharpe and DD and lever
  to the desired risk.
- Panel change 2026-12-08: PAXG (tokenized gold) out, STRK in. Data now to 2026-12-15; the week
  of 12-08 (market −7%) lost on every series (3-way −1.35%, resid24 −1.49%, trend48 −3.44%) and
  shaved 0.05-0.1 off every Sharpe. Conclusions unchanged.
- Caveat: allocations were chosen in sample. Equal weights give nearly the same result, which
  is the main reassurance. 5m-panel latency effects (resid24 degrades with 15-min fills, shock2
  with any delay) are not in these numbers.

## Best-at-1 bp variants (second page)

Artifact: https://claude.ai/artifact/7D3pCaYLH9fNHHA9dHPCZg

Instead of the baseline variants, pick per strategy the variant with the highest daily Sharpe
after 1 bp one-way cost on the 1h panel (5m-panel runs excluded, different period). The pick
table is from the pre-swap panel (PAXG, to 2026-11-24); the mixes below are on the crypto-only
panel to 2026-12-15:

| strategy | pick | Sh 0 | Sh 1 | Sh 2 | turnover/day | margin | max DD |
|---|---|---|---|---|---|---|---|
| 1h reversal | lookback 2h `-ts_returns(close, 2)` | 6.41 (6.16) | 3.24 (3.08) | 0.04 (-0.03) | 2371% | 2.01 | 19% |
| 24h residual | baseline | 4.43 (4.72) | 2.72 (3.05) | 1.00 (1.36) | 1301% | 2.58 | 22% |
| 48h trend | universe 10 static, R² ≥ 0.3, directional | 2.09 (2.12) | 1.93 (1.96) | 1.77 (1.81) | 328% | 13.2 | 36% |
| counter-trend shock | directional 24h z ≥ 2 | 3.07 (2.76) | 2.31 (2.05) | 1.55 (1.34) | 1244% | 4.05 | 41% |

Sharpe in parentheses: the same variant on the crypto-only panel to 2026-12-15.

Daily PnL correlation: rev1h-2h vs resid24 0.62; everything else 0.25 or below (trend48-u10 vs
rev1h -0.08).

| mix | alloc | Sh 0 | Sh 1 | Sh 2 | ann ret | max DD | turnover/day | avg abs net | yearly Sh @1 bp |
|---|---|---|---|---|---|---|---|---|---|
| 4-way inv-vol (on 1 bp PnL) | 0.36/0.35/0.13/0.16 | 6.26 | 4.21 | 2.16 | 157% | 16% | 1411% | 15% | 6.1 / 3.8 / 4.2 |
| 4-way equal | 0.25/0.25/0.25/0.25 | 5.23 | 3.80 | 2.37 | 160% | 17% | 1193% | 25% | 6.7 / 3.3 / 3.7 |
| 3-way (no rev1h) inv-vol | 0.55/0.20/0.25 | 4.93 | 3.67 | 2.41 | 149% | 17% | 1040% | 22% | 5.2 / 3.1 / 3.9 |
| 3-way (no rev1h) equal | 0.33/0.33/0.33 | 4.15 | 3.26 | 2.37 | 155% | 18% | 910% | 33% | 5.7 / 2.7 / 3.2 |

- At 1 bp the 4-way inverse-vol mix (4.21) beats the best single (rev1h-2h 3.08) by 1.1 and
  the baseline-variant 3-way mix (3.10) by 1.1; every year is above 3.8.
- Above about 1.5 bps drop rev1h: the 3-way mixes hold 2.4 at 2 bps while the 4-way falls
  to 2.2-2.4 and rev1h-2h itself is -0.03.
- Fresh listings that spike are a weak spot: in the week of 2026-12-01 STRK rose 107% and both
  reversal legs lost on 12-03, leaving the 4-way mix at +0.6% for the week versus +2.2% for
  the baseline 3-way mix. The following week (12-08, market −7%) every series lost: 4-way −1.4%,
  3-way −1.35%, rev1h-2h alone −3.8%.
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
