# Alpha note: counter-trend shock inside a trend (buy the dip / sell the rip)

Status: research, promising but sparse; in a 17% drawdown since 2026-10-07. Last updated
2026-12-23 (recomputed on the crypto-only panel, PAXG → STRK, data to 2026-12-23; earlier
versions used the 2026-11-24 panel with PAXG and the 2026-12-08 panel).

## Signal

Trend = OLS slope of the last 48 hourly log closes with R² ≥ 0.3. Shock = the latest close sits
≥ z residual standard deviations from the line **against** the trend direction. While both
hold, take a position in the trend direction (continuation) sized by the residual; otherwise the
name is out of the book (`keep_if` → NaN → weight 0).

```
keep_if(-ts_resid(log(close), 48),
        ts_r2(log(close), 48) >= 0.3 && abs(ts_resid_z(log(close), 48)) >= 2
        && ts_resid_z(log(close), 48) * ts_slope(log(close), 48) < 0)
```

Baseline settings: market neutral, delay 0, decay 0, truncation 0.1, book 1,000,000.
Variants: weight by the slope (`ts_slope(...)`) or its sign; 24h / 96h window; z 0.5-4; R² 0-0.7;
directional (no neutralization).

Sharpe below is from UTC-daily aggregation of `pnl.csv` (after-cost Sharpe subtracts per-bar
turnover × bps × book); summary.json's bar-level value is slightly different (2.42 vs 2.37 for
the baseline). Reproduce with `research/trend-shock/shock_runs.sh <runs>` (61 `wq-bt` runs,
one minute), `shock_tables.py <runs>` (summary CSV), `shock_deepdive.py <runs>/base
data/crypto30_long 48` (event study, regimes, concentration, drawdowns),
`side_split.py` / `week_attrib.py` (long/short attribution) and `shock_report_tables.py`
(CSV tables for the artifact pages).

## Results (1h panel, 27 months, delay 0)

| book | window | z | weight | Sharpe 0 bps | 2 bps | annual ret | turnover/day | margin | max DD | avg names L/S | yearly Sharpe |
|---|---|---|---|---|---|---|---|---|---|---|---|
| directional | 24h | 2 | slope | 2.71 | 1.29 | +170% | 1219% | 3.83 | 55% | 0.4 / 0.4 | 4.9 / 2.7 / 2.2 |
| directional | 48h | 2 | slope | 0.73 | -0.44 | +54% | 1181% | 1.25 | 120% | 0.6 / 0.7 | 3.8 / 0.3 / 0.4 |
| directional | 48h | 3 | slope | 0.57 | 0.12 | +24% | 261% | 2.54 | 72% | 0.1 / 0.1 | |
| neutral | 48h | 1.5 | slope | 2.46 | -0.17 | +87% | 1269% | 1.87 | 18% | 1.4 / 1.5 | 1.2 / 2.6 / 2.6 |
| **neutral** | **48h** | **2** | **residual** | **2.37** | **0.37** | +61% | 708% | 2.37 | 17% | 0.5 / 0.5 | 1.8 / 3.0 / 1.8 |
| neutral | 48h | 3 | slope | 0.90 | 0.36 | +11% | 87% | 3.32 | 8% | 0.0 / 0.0 | |
| reversal (bet the shock continues) | 48h | 2 | slope | -2.06 | | | | | 126% | | |

Does the trend condition matter? (neutral, residual weight, 48h, z ≥ 2)

| condition | Sharpe 0 bps | turnover/day | margin | max DD |
|---|---|---|---|---|
| shock against the trend (baseline) | 2.37 | 708% | 2.37 | 17% |
| shock with the trend (blow-off) | 0.22 | 429% | 0.40 | 49% |
| any 2σ deviation, no trend test | 0.64 | 1539% | 0.56 | 95% |
| plain 24h residual reversal (`reversal-24h-trend.md`) | 4.75 | 1308% | 2.82 | 21% |

## z threshold ladder (1h panel, neutral, residual weight, 48h, R² ≥ 0.3)

| z ≥ | Sharpe 0 bps | 1 bps | 2 bps | annual ret | turnover/day | margin | max DD | avg names L/S | avg gross | yearly Sharpe |
|---|---|---|---|---|---|---|---|---|---|---|
| 0.5 | 2.52 | 1.19 | -0.15 | +116% | 1677% | 1.89 | 50% | 4.0 / 4.2 | 89% | 5.2 / 2.2 / 2.3 |
| 1.0 | 2.14 | 0.83 | -0.49 | +99% | 1673% | 1.63 | 64% | 2.7 / 2.8 | 75% | 3.2 / 2.8 / 1.0 |
| 1.25 | 2.21 | 0.91 | -0.39 | +97% | 1563% | 1.70 | 40% | 2.0 / 2.1 | 63% | 4.4 / 2.4 / 1.3 |
| 1.5 | 2.51 | 1.17 | -0.18 | +90% | 1316% | 1.87 | 27% | 1.4 / 1.4 | 48% | 4.5 / 2.8 / 1.8 |
| 1.75 | 2.33 | 1.14 | -0.05 | +73% | 1020% | 1.96 | 32% | 0.9 / 0.9 | 34% | 7.4 / 3.3 / 0.5 |
| **2.0** | **2.37** | **1.37** | **0.37** | +61% | 708% | 2.37 | 17% | 0.5 / 0.5 | 21% | 1.8 / 3.0 / 1.8 |
| 2.5 | 0.78 | 0.17 | -0.44 | +13% | 271% | 1.28 | 12% | 0.2 / 0.2 | 7% | 0.7 / 1.3 / 0.4 |
| 3.0 | 0.35 | 0.10 | -0.16 | +4% | 87% | 1.38 | 16% | 0.1 / 0.0 | 2% | |
| 4.0 | 0.35 | 0.27 | 0.19 | +1% | 8% | 4.24 | 4% | ~0 | 0% | |

Bands instead of one-sided thresholds (Sharpe 0 bps): [1, 2) 0.97, [1.5, 2.5) 1.70, [2, 3) 2.11.

- z 1.5 and z 2 are close before costs (2.51 vs 2.37; the 12-08 panel had z 2 ahead, the
  11-24 panel z 1.5) and only z 2 is positive after 2 bps. z 1.5-2.0 remains the practical
  range; below 1.5 turnover is > 1300%/day and the 2 bps Sharpe is negative.
- Above z 2.5 the book holds well under one name on average (gross 7% → 0%) and the PnL is a
  handful of trades; the z 2.5 / 3 / 4 numbers are not meaningful.
- Bands still do not help: the extreme tail (z > 2.5) carries the margin even though it does not
  stand alone, so capping |z| removes the best trades.

## R² threshold ladder (1h panel, neutral, residual weight, 48h)

Sharpe at 0 bps / 2 bps:

| R² ≥ | z ≥ 2 | turn/day | avg names L/S | z ≥ 1.5 | turn/day | avg names L/S |
|---|---|---|---|---|---|---|
| 0 (no trend filter) | 1.17 / -0.90 | 995% | 0.9 / 0.8 | 1.70 / -1.12 | 1722% | 2.2 / 2.2 |
| 0.1 | 1.71 / -0.39 | 847% | 0.7 / 0.7 | 2.18 / -0.65 | 1529% | 1.8 / 1.8 |
| 0.2 | 2.06 / -0.01 | 779% | 0.6 / 0.6 | 2.26 / -0.43 | 1431% | 1.6 / 1.6 |
| **0.3** | **2.37 / 0.37** | 708% | 0.5 / 0.5 | 2.51 / -0.18 | 1316% | 1.4 / 1.4 |
| 0.4 | 1.84 / -0.11 | 637% | 0.5 / 0.5 | 2.80 / 0.16 | 1204% | 1.2 / 1.2 |
| 0.45 | 1.89 / -0.05 | 598% | 0.4 / 0.4 | 2.43 / -0.15 | 1132% | 1.1 / 1.1 |
| 0.5 | 1.64 / -0.33 | 555% | 0.4 / 0.4 | 2.83 / 0.31 | 1050% | 1.0 / 1.0 |
| 0.55 | 1.45 / -0.36 | 506% | 0.3 / 0.3 | 2.42 / 0.07 | 978% | 0.9 / 0.9 |
| 0.6 | 1.75 / -0.12 | 458% | 0.3 / 0.3 | 2.30 / -0.04 | 892% | 0.8 / 0.8 |
| 0.7 | 0.53 / -1.22 | 337% | 0.2 / 0.2 | 0.83 / -1.28 | 675% | 0.5 / 0.6 |

z ≥ 1.75: R² 0.3 2.33, 0.4 1.96, 0.5 2.21. 5m panel (200 d, hourly rebalance, 5 min fill):
z 2 R² 0.3 3.03 vs R² 0.5 1.46; z 1.5 R² 0.3 2.83 vs R² 0.5 2.76.

- Both ends are clearly worse: no trend filter loses 0.8-1.2 Sharpe and R² ≥ 0.7 leaves almost no
  names. The filter matters.
- Inside 0.2-0.6 the curve is bumpy and the two z levels disagree (z 2 peaks at 0.3, z 1.5 at
  0.4-0.5), on every panel so far. With 0.5-1.5 names in the book each step changes a handful
  of trades. The 5m panel prefers 0.3 at both z levels.
- Keep R² 0.3: it is the best value for the baseline z 2, it has the most coverage within the flat
  region, and it is shared with the trend-following note. Do not tune further on this sample.

## Reading

- A sudden move against an established trend is a pullback to fade, not a reversal signal:
  continuation is positive in every variant and the reversal bet is its mirror image (-2.06).
- The trend condition is what makes it work. Fading any 2σ deviation is weak (0.64, MDD 95%) and
  fading with-trend blow-offs is weak (0.22); fading counter-trend shocks is 2.4.
- The PnL comes from the uptrend-dip longs. Split by the held name's trend direction, dip longs
  made +80% of book (Sharpe 2.53) and downtrend-rip shorts +58% (1.27); in 2026 +36% (2.84) vs
  +10% (0.51). Split by weight sign the short side is +5% (0.08) over the whole sample. The
  short side is a hedge with a fat left tail, not a return source (see the drawdown section).
- The book is very sparse: 0.5 names long and 0.5 short on average, 21% of the book deployed,
  empty 79% of the hours. Sharpe is per unit of deployed risk; the dollar PnL is small and
  concentrated in single names. Yearly numbers: 1.8 / 3.0 / 1.8.
- Costs: break-even about 2.4 bps for the baseline, 3.8 bps for the directional 24h variant;
  turnover is high because names enter and exit the book abruptly.
- Compared with the unconditional 24h residual reversal (Sharpe 4.8, 21% DD), this is a subset
  with lower Sharpe, similar drawdown (17%) and a clearer story.
- Intended use case: an established trend (R² ≥ 0.3) where the name gets knocked against the
  trend by a market-wide move, a liquidation cascade or a short-covering burst, and reverts to
  the trend line within hours. It fails when the shock is the first bar of a real reversal
  (fundamental news) and it is not designed for with-trend blow-offs.

## 5m panel (200 days, 2026-06-04 .. 2026-12-23, hourly rebalance, neutral)

| variant | fill | Sharpe 0 bps | annual ret | turnover/day | margin | max DD | 2 bps Sharpe |
|---|---|---|---|---|---|---|---|
| 48h, z ≥ 2, residual weight | +5 min | 3.03 | +83% | 1124% | 2.03 | 13% | 0.04 |
| 48h, z ≥ 2, residual weight | +15 min | 2.02 | +57% | 1124% | 1.40 | 22% | -0.87 |
| 48h, z ≥ 2, residual, R² ≥ 0.5 | +5 min | 1.46 | +31% | 874% | 0.96 | 24% | -1.59 |
| 48h, z ≥ 1.5, residual weight | +5 min | 2.83 | +107% | 1870% | 1.57 | 24% | -0.78 |
| 48h, z ≥ 1.5, slope weight | +5 min | 3.29 | +119% | 1852% | 1.76 | 25% | -0.46 |

The residual-weighted z 2 version still leads with a 5-minute fill, but the window now covers the
October-December drawdown and the whole table is lower than on the May-November window
(3.78 / 1.30 at 2 bps for the first row then, 3.63 / 0.63 on the June-December-8 window).
Break-even is now about 2 bps on this window.

## Deep-dive (baseline)

Artifact: https://claude.ai/artifact/G6r1r7fPYyTtQTToQmSKvz (sensitivity, latency, universe,
event study, regimes, concentration, drawdowns). Comparison page (z 1.5 / 2 / 3, slope weight,
directional 24h, with-trend control): https://claude.ai/artifact/QRiwAXQtieriXQXE76SE3a.
Both rebuilt with `tools/wq-report/build.py --intro/--table` from `shock_runs.sh` output.

### Sensitivity (1h panel, Sharpe 0 / 1 / 2 bps)

| variant | Sharpe | annual | turn/day | margin | max DD | names L/S | gross |
|---|---|---|---|---|---|---|---|
| baseline: neutral, residual weight, 48h, z ≥ 2, R² ≥ 0.3 | 2.37 / 1.37 / 0.37 | +61% | 708% | 2.37 | 17% | 0.5 / 0.5 | 21% |
| window 24h | 1.87 / 0.72 / -0.43 | +35% | 592% | 1.63 | 23% | 0.3 / 0.3 | 14% |
| window 96h | 0.37 / -0.38 / -1.13 | +12% | 666% | 0.50 | 43% | 0.7 / 0.7 | 26% |
| slope weight | 2.06 / 1.04 / 0.01 | +51% | 690% | 2.01 | 17% | 0.5 / 0.5 | 21% |
| sign-only weight (±1) | 1.51 / 1.24 / 0.96 | +11% | 54% | 5.38 | 5% | 0.0 / 0.0 | 1% |
| directional 48h | 0.70 / 0.13 / -0.44 | +53% | 1182% | 1.22 | 121% | 0.6 / 0.7 | 43% |
| directional 24h (slope weight) | 2.71 / 2.00 / 1.29 | +170% | 1219% | 3.83 | 55% | 0.4 / 0.4 | 33% |
| control: with-trend shock | 0.22 / -0.34 / -0.90 | +6% | 429% | 0.40 | 49% | 0.3 / 0.3 | 13% |
| control: any 2σ, no trend filter | 0.64 / -0.51 / -1.66 | +31% | 1539% | 0.56 | 95% | 1.6 / 1.5 | 49% |
| delay 1 bar | 1.40 / 0.35 / -0.69 | +34% | 708% | 1.33 | 29% | 0.5 / 0.5 | 21% |
| 5m panel, fill +5 min | 3.03 / 1.54 / 0.04 | +83% | 1124% | 2.03 | 13% | 0.5 / 0.5 | 20% |
| 5m panel, fill +15 min | 2.02 / 0.58 / -0.87 | +57% | 1124% | 1.40 | 22% | 0.5 / 0.5 | 20% |

Sign-only weighting is nearly empty (gross 1%): same-sign names cancel under market
neutralization, so only opposite-sign pairs survive. The residual magnitude is the information.

Universe (top-N by trailing dollar volume):

| universe | Sharpe 0 / 1 / 2 bps | annual | turn/day | margin | max DD | gross |
|---|---|---|---|---|---|---|
| 30 (all, baseline) | 2.37 / 1.37 / 0.37 | +61% | 708% | 2.37 | 17% | 21% |
| 20 static | 1.31 / 0.11 / -1.08 | +20% | 497% | 1.09 | 19% | 15% |
| 20 dynamic | 2.24 / 1.36 / 0.47 | +52% | 557% | 2.54 | 14% | 17% |
| 10 static | 1.42 / 0.37 / -0.68 | +14% | 283% | 1.35 | 13% | 9% |
| 10 dynamic | 1.87 / 1.23 / 0.57 | +31% | 296% | 2.88 | 19% | 9% |

### Event study (11,518 entries; forward log return in the trend direction, hit rate)

Entry = the bar where the condition (R² ≥ 0.3, |z| ≥ 2, z against the slope) turns on for a
name; direction = sign of the slope; "names entering" = names whose condition turned on in the
same hour.

| bucket | n | +1h | +2h | +4h | +8h | +24h |
|---|---|---|---|---|---|---|
| \|z\| 2–2.5 | 8603 | +0.01% (55%) | +0.04% (53%) | +0.09% (53%) | +0.11% (50%) | +0.27% (51%) |
| \|z\| 2.5–3 | 2033 | +0.04% (55%) | +0.09% (54%) | +0.07% (53%) | +0.13% (53%) | +0.35% (53%) |
| \|z\| ≥ 3 | 882 | -0.06% (51%) | -0.06% (51%) | -0.03% (53%) | -0.08% (51%) | +0.02% (49%) |
| 1 name entering that hour | 3085 | +0.04% (55%) | +0.03% (53%) | +0.03% (52%) | +0.08% (51%) | +0.19% (50%) |
| 2–3 names | 2841 | +0.01% (54%) | +0.04% (53%) | +0.03% (53%) | -0.00% (50%) | +0.24% (51%) |
| ≥ 4 names (market-wide shock) | 5592 | -0.00% (54%) | +0.05% (53%) | +0.12% (54%) | +0.16% (51%) | +0.32% (52%) |
| long (uptrend dip) | 5502 | +0.07% (56%) | +0.08% (53%) | +0.13% (54%) | +0.14% (51%) | +0.18% (49%) |
| short (downtrend rip) | 6016 | -0.03% (53%) | +0.01% (52%) | +0.02% (52%) | +0.06% (51%) | +0.34% (53%) |

### Regimes (baseline, daily)

| regime | days | mean daily PnL | Sharpe 0 bps | Sharpe 2 bps | day hit |
|---|---|---|---|---|---|
| BTC up days | 410 | +0.190% | 2.65 | 0.65 | 53% |
| BTC down days | 412 | +0.145% | 2.09 | 0.09 | 52% |
| \|BTC daily\| ≥ 3% | 128 | +0.207% | 2.23 | 0.77 | 53% |
| \|BTC daily\| < 3% | 694 | +0.160% | 2.44 | 0.27 | 52% |
| dispersion low / mid / high tercile | 274 each | +0.20% / +0.15% / +0.15% | 3.83 / 2.52 / 1.62 | 1.16 / 0.08 / 0.14 | |
| days with ≥ 4 simultaneous entries | 446 | +0.188% | 2.42 | -0.05 | 58% |
| other days | 376 | +0.143% | 2.35 | 1.01 | 46% |

### Concentration and drawdowns

- Top-5 names (ENA 22%, WLD 15%, ZRO 12%, MON 11%, HYPE 10%) = 70% of PnL; the best 1% of bars
  (197 hours) = 203% of PnL; 10 of 30 names lose (worst ONDO -7%, BNB -6%, BTC -5%); book empty
  79% of hours; bar hit rate 54.1%. STRK (new in the panel) contributes about 5% of PnL; PAXG
  (removed) had contributed under 1%.
- Drawdowns (daily, bar-level MDD is 17.0%): **16.8% 2026-10-07 → 2026-12-22 (76 days down,
  BTC -42%, not recovered as of 2026-12-23)**; 12.3% 2025-12-15 → 2026-02-15 (recovered
  2026-04-26, BTC -20%); 12.3% 2025-09-09 → 2025-10-08 (BTC +11%).

### The 2026-10 .. 12 drawdown (and the week of 2026-12-15)

The integration session flagged -8.65% of book in the week 2026-12-15 06:00 .. 12-23 05:00 UTC
(12-18 -3.27%, 12-22 -4.36%) while the market rebounded about +10%. Attribution of the
baseline's held weights (`week_attrib.py`, `side_split.py`):

| day (UTC) | PnL | long-weight side | short-weight side | BTC day |
|---|---|---|---|---|
| 12-15 | -0.22% | +0.78% | -1.00% | -3.1% |
| 12-16 | -1.43% | +0.49% | -1.93% | -0.6% |
| 12-17 | +0.28% | +0.48% | -0.20% | +1.8% |
| 12-18 | -3.27% | +0.06% | -3.33% | +2.0% |
| 12-20 | +0.13% | +0.30% | -0.18% | -1.4% |
| 12-21 | +0.11% | +0.66% | -0.55% | -3.0% |
| 12-22 | -4.36% | +1.18% | -5.53% | +6.7% |

- Every losing day is the short side; the long side was positive on all of them. 12-18: VVV
  short (-50% of book) +2.5% next bar, ZRO short +1.1% / +1.3% twice (VVV -1.26%, ZRO -1.24%,
  ARB -0.67%). 12-22: ZEC short (-33% of book) jumped +11.1% in the 20:00 bar (ZEC -4.50%),
  plus WLD -1.45%, ONDO -0.73%, MON -0.66%; a BTC long at 05:00 lost -0.66%.
- This is the strategy's standing left tail, not a new failure mode. The eight worst short-side
  bars of the whole sample are all single-hour squeezes of +8-17% (UNI 2026-02-11 -8.3%, VVV
  2025-02-03 -7.3%, ONDO 2025-04-09 -7.1%, MON 2025-12-01 -5.2%, ZEC 2026-12-22 -4.5%, STRK
  2026-10-08 -4.2%, MON 2025-12-16 -4.1%, ZEC 2025-10-08 -3.8%). With 0.5 names a side the book is
  one pair, so one such bar costs 4-8% of book.
- Side split over the whole sample (daily Sharpe): by weight sign, long +133% (2.71) and short
  +5% (0.08); by the held name's trend direction, uptrend dips +80% (2.53) and downtrend rips
  +58% (1.27). Since 2026-10-07 both are negative (dips -6% / -2.60, rips -10% / -2.52); in the
  week of 12-15, dips -2% and rips -7%. Note that market neutralization flips the sign of 52% of
  held name-bars (two same-direction dips become a long/short pair), so "short side" by weight
  mixes real rip shorts with hedges.
- Market-regime gates do not help (Sharpe 0 / 2 bps): drop downtrend names when the universe's
  mean 24h return > +3% 1.85 / -0.11; > +5% 2.18 / 0.17; > 0 1.06 / -0.62; drop uptrend names
  when < -3% 1.87 / -0.13; both ±3% 1.29 / -0.66; baseline 2.37 / 0.37. On 12-22 the +3% gate
  only trims the day from -4.36% to -4.06%: the squeeze happens inside one bar, before any 24h
  market filter can react.
- Dropping the short side: dips only, neutralised among themselves 2.16 / 1.31 / 0.47, MDD 8%,
  gross 10%; dips only directional 1.69 / 1.24 / 0.79, margin 3.76, MDD 57%; rips only
  directional -0.31. The shorts are not a return source but they are the hedge: without them the
  dip book carries the market's drawdown. The right fix is a cap on a single name's weight or an
  intrabar stop on the short side, both of which need engine support (open item 4).

### Per-name weight cap (`--max-weight`, added by the integration session 2026-12-23)

`--truncation 0.1` is skipped when fewer than 1/truncation names are active, so with 1-3 names
in this book it never bound (hence a -33% ZEC weight). `--max-weight c` hard-clips |w| ≤ c · book
and does not redistribute, so gross falls.

| variant | Sharpe 0 / 1 / 2 bps | annual | turn/day | margin | max DD | gross | 12-15..23 week | worst short bar |
|---|---|---|---|---|---|---|---|---|
| baseline (no cap) | 2.37 / 1.37 / 0.37 | +61% | 708% | 2.37 | 17% | 21% | -8.65% | -8.3% (UNI) |
| cap 0.25 | 2.49 / 1.40 / 0.29 | +39% | 470% | 2.27 | 13% | 15% | -6.2% | -4.2% (UNI) |
| cap 0.15 | 2.59 / 1.42 / 0.23 | +27% | 337% | 2.20 | 10% | 11% | | |
| cap 0.10 | 2.49 / 1.32 / 0.13 | +20% | 255% | 2.11 | 9% | 9% | | |
| z ≥ 1.5, cap 0.25 | 2.72 / 1.22 / -0.28 | +60% | 905% | 1.81 | 13% | 35% | | |
| z ≥ 1.5, cap 0.15 | 2.59 / 1.00 / -0.59 | +40% | 668% | 1.63 | 10% | 27% | | |
| 20 dynamic, cap 0.25 | 2.22 / 1.27 / 0.31 | +30% | 357% | 2.33 | 11% | 11% | | |
| dips only neutral, cap 0.25 | 1.69 / 0.88 / 0.06 | +16% | 218% | 2.07 | 8% | 7% | | |

- The cap scales the tail with the gross: max DD / average gross is 0.81 without a cap, 0.87 at
  0.25, 0.9 at 0.15. Sharpe is flat (2.4-2.6), margin slips 0.1-0.3 bps because the clipped
  bars were the high-margin ones, and the 12-22 ZEC squeeze still costs 2.8% (was 4.5%). Per
  deployed dollar nothing improves; the cap is a position-size rule, not an edge.
- It helps z 1.5 more (2.51 → 2.72, MDD 27% → 13%) because with 1.4 names a side the clip binds
  selectively, but z 1.5 stays negative after 2 bps.
- Use: for a sleeve in a combined book, cap 0.25 at z 2 is the sane default (same Sharpe, MDD
  13%, one pair cannot hold the whole book). Do not expect it to fix the short-side tail.

Reproduction (baseline flags: `--delay 0 --decay 0`, neutral, book 1,000,000):

```
C='ts_r2(log(close), 48) >= 0.3 && abs(ts_resid_z(log(close), 48)) >= 2 && ts_resid_z(log(close), 48) * ts_slope(log(close), 48) < 0'
wq-bt run "keep_if(-ts_resid(log(close), 48), $C)" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/base
wq-bt run "keep_if(-ts_resid(log(close), 48), $C)" --data-dir data/crypto30_long --delay 0 --decay 0 --max-weight 0.25 --out runs/cap25
wq-bt run "keep_if(-ts_resid(log(close), 48), $C && ts_slope(log(close), 48) > 0)" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/dips_neutral
```

### Findings

- Window 48h and residual weighting are the load-bearing choices; 24h/96h windows lose 0.5-2.0
  Sharpe, slope weighting 0.3, and sign weighting empties the book.
- Latency is the main operational risk: one bar late drops 2.37 to 1.40 and turns 2 bps
  negative; on the 5m panel a 5-minute fill keeps 3.0 (0.0 at 2 bps), 15 minutes 2.0 (-0.9).
- |z| 2-3 shocks revert (+0.27-0.35% over 24h); |z| ≥ 3 do not (+0.02%, negative through 8h).
  This explains the z ladder: raising the threshold past 2.5 removes the reverting trades and
  keeps the ones that do not.
- Market-wide shocks (≥ 4 names entering in the same hour, 49% of entries) revert on average like
  idiosyncratic ones (+0.32% at 24h). The cost of such days is the problem: the book fills and
  empties at once, so after 2 bps those days are flat (-0.05) while other days stay at 1.01.
- Uptrend dips (longs) pay off within 8 hours (+0.14%) and then fade; downtrend rips (shorts)
  take the full 24 hours (+0.34%) and carry the squeeze tail described above.
- Big-BTC days (|daily| ≥ 3%) help after costs (0.77 vs 0.27 at 2 bps) but the raw gap has
  closed (2.23 vs 2.44; it was 3.85 vs 2.04 on the 11-24 panel). Direction of BTC does not matter.
- Universe: 20 dynamic 2.24 (0.47 at 2 bps), 10 dynamic 1.87 (0.57), baseline 2.37 (0.37). The
  dynamic-universe edge after costs is small; static membership is still much worse (1.3-1.4).
- PnL is extremely concentrated (best 1% of bars > 100% of PnL) and the book is empty most of
  the time, so this is a sleeve to combine with other strategies, not a standalone book.

## What changed with the 2026-12-08 and 2026-12-23 panels

2026-12-08: PAXG (tokenised gold) out, STRK in, two more weeks of data. 2026-12-23: two more
weeks including the 12-15 .. 12-23 loss week; the 5m snapshot now starts 2026-06-04.

| | 11-24 panel | 12-08 panel | 12-23 panel |
|---|---|---|---|
| baseline Sharpe 0 / 2 bps | 2.36 / 0.33 | 2.60 / 0.58 | 2.37 / 0.37 |
| margin, max DD | 2.32, 16% | 2.58, 14% | 2.37, 17% |
| with-trend control / no trend filter | 0.67 / 0.79 | 0.29 / 0.66 | 0.22 / 0.64 |
| z 1.5 / z 2 | 2.76 / 2.36 | 2.54 / 2.60 | 2.51 / 2.37 |
| 20 dynamic at 2 bps vs baseline | 0.81 vs 0.33 | 0.58 vs 0.58 | 0.47 vs 0.37 |
| 5m, +5 min fill, 0 / 2 bps | 4.27 / 1.49 | 3.63 / 0.63 | 3.03 / 0.04 |
| 2026 Sharpe (bar level) | | 2.36 | 1.87 |

- The 12-08 gain was mostly the extension and refreshed splice (PAXG < 1% of PnL, STRK about 5%);
  the 12-23 give-back is one week of short-side squeezes, which took the open drawdown from 12.8%
  to 16.8% and 2026's Sharpe from 2.4 to 1.9.
- Controls got weaker on both panels, so the core claim (only counter-trend shocks revert) is
  stronger than first written. z range, R² choice, event-study shape, concentration and the
  market-wide-day cost problem are unchanged.
- Softened: the dynamic-universe advantage after costs (now 0.1-0.2 Sharpe) and the big-BTC-day
  effect. New: the short side is a hedge with a fat left tail, not a return source.

## Open items

1. ~~5m panel with hourly rebalance and 5-minute fill.~~ Done above.
2. Ease entries: scale into the position over a few bars instead of the full jump, and hold a
   minimum number of bars after the shock clears, to cut the entry/exit churn.
3. Combine with the 24h residual reversal as a conviction overlay (larger weight when the shock
   is counter-trend). See `combination.md` for the netted-book version.
4. ~~Understand the 2026-10/11 drawdown.~~ Done: short-side squeezes, market-regime gates do
   not help. ~~Per-name weight cap.~~ Tested (`--max-weight`): scales the tail with gross, no
   change per deployed dollar. Still untested: asymmetric short sizing (`--short-scale`, not in
   the engine yet; expected to land between the baseline 2.37 / 0.37 and dips-only 2.16 / 0.47)
   and an intrabar stop, which the bar simulator cannot express.
