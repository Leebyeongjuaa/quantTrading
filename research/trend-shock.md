# Alpha note: counter-trend shock inside a trend (buy the dip / sell the rip)

Status: research, promising but sparse. Last updated 2026-12-08 (recomputed on the crypto-only
panel: PAXG → STRK, data to 2026-12-08; the previous version of this note used the 2026-11-24
panel with PAXG).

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
turnover × bps × book); summary.json's bar-level value is slightly different (2.64 vs 2.60 for
the baseline). Reproduce with `research/trend-shock/shock_runs.sh <runs>` (61 `wq-bt` runs,
one minute), `shock_tables.py <runs>` (summary CSV) and `shock_deepdive.py <runs>/base
data/crypto30_long 48` (event study, regimes, concentration, drawdowns).

## Results (1h panel, 26.5 months, delay 0)

| book | window | z | weight | Sharpe 0 bps | 2 bps | annual ret | turnover/day | margin | max DD | avg names L/S | yearly Sharpe |
|---|---|---|---|---|---|---|---|---|---|---|---|
| directional | 24h | 2 | slope | 2.75 | 1.33 | +172% | 1216% | 3.88 | 55% | 0.4 / 0.4 | 4.9 / 2.7 / 2.2 |
| directional | 48h | 2 | slope | 0.93 | -0.25 | +68% | 1179% | 1.57 | 92% | 0.6 / 0.7 | 3.8 / 0.3 / 0.8 |
| directional | 48h | 3 | slope | 0.71 | 0.25 | +29% | 259% | 3.11 | 61% | 0.1 / 0.1 | |
| neutral | 48h | 1.5 | slope | 2.44 | -0.21 | +85% | 1265% | 1.84 | 18% | 1.4 / 1.5 | 1.2 / 2.6 / 2.5 |
| **neutral** | **48h** | **2** | **residual** | **2.60** | **0.58** | +67% | 707% | 2.58 | 14% | 0.5 / 0.5 | 1.8 / 3.0 / 2.3 |
| neutral | 48h | 3 | slope | 0.95 | 0.40 | +11% | 87% | 3.48 | 8% | 0.0 / 0.0 | |
| reversal (bet the shock continues) | 48h | 2 | slope | -2.19 | | | | | 126% | | |

Does the trend condition matter? (neutral, residual weight, 48h, z ≥ 2)

| condition | Sharpe 0 bps | turnover/day | margin | max DD |
|---|---|---|---|---|
| shock against the trend (baseline) | 2.60 | 707% | 2.58 | 14% |
| shock with the trend (blow-off) | 0.29 | 428% | 0.52 | 49% |
| any 2σ deviation, no trend test | 0.66 | 1533% | 0.57 | 95% |
| plain 24h residual reversal (`reversal-24h-trend.md`) | 4.79 | 1308% | 2.84 | 21% |

## z threshold ladder (1h panel, neutral, residual weight, 48h, R² ≥ 0.3)

| z ≥ | Sharpe 0 bps | 1 bps | 2 bps | annual ret | turnover/day | margin | max DD | avg names L/S | avg gross | yearly Sharpe |
|---|---|---|---|---|---|---|---|---|---|---|
| 0.5 | 2.59 | 1.26 | -0.08 | +119% | 1676% | 1.94 | 50% | 4.0 / 4.2 | 89% | 5.2 / 2.2 / 2.5 |
| 1.0 | 2.22 | 0.91 | -0.42 | +103% | 1670% | 1.68 | 63% | 2.7 / 2.8 | 74% | 3.2 / 2.8 / 1.2 |
| 1.25 | 2.28 | 0.98 | -0.32 | +100% | 1560% | 1.75 | 37% | 2.0 / 2.1 | 63% | 4.4 / 2.4 / 1.4 |
| 1.5 | 2.54 | 1.19 | -0.17 | +90% | 1312% | 1.88 | 25% | 1.4 / 1.4 | 48% | 4.5 / 2.8 / 1.8 |
| 1.75 | 2.55 | 1.35 | 0.14 | +78% | 1017% | 2.11 | 23% | 0.9 / 0.9 | 33% | 7.4 / 3.3 / 0.8 |
| **2.0** | **2.60** | **1.59** | **0.58** | +67% | 707% | 2.58 | 14% | 0.5 / 0.5 | 21% | 1.8 / 3.0 / 2.3 |
| 2.5 | 0.75 | 0.13 | -0.49 | +12% | 270% | 1.21 | 12% | 0.2 / 0.2 | 7% | 0.7 / 1.3 / 0.3 |
| 3.0 | 0.43 | 0.18 | -0.08 | +5% | 88% | 1.68 | 14% | 0.0 / 0.0 | 2% | |
| 4.0 | 1.43 | 1.32 | 1.21 | +3% | 8% | 11.27 | 1% | ~0 | 0% | |

Bands instead of one-sided thresholds (Sharpe 0 bps): [1, 2) 1.00, [1.5, 2.5) 1.61, [2, 3) 2.36.

- On this panel z 2 is the best threshold before and after costs (previous panel: raw Sharpe
  peaked at z 1.5-1.75 with z 2 best after costs). z 1.5-2.0 remains the practical range;
  below 1.5 turnover is > 1300%/day and the 2 bps Sharpe is negative.
- Above z 2.5 the book holds well under one name on average (gross 7% → 0%) and the PnL is a
  handful of trades; the z 2.5 / 3 / 4 numbers are not meaningful.
- Bands still do not help: the extreme tail (z > 2.5) carries the margin even though it does not
  stand alone, so capping |z| removes the best trades.

## R² threshold ladder (1h panel, neutral, residual weight, 48h)

Sharpe at 0 bps / 2 bps:

| R² ≥ | z ≥ 2 | turn/day | avg names L/S | z ≥ 1.5 | turn/day | avg names L/S |
|---|---|---|---|---|---|---|
| 0 (no trend filter) | 1.36 / -0.71 | 991% | 0.9 / 0.8 | 1.76 / -1.04 | 1718% | 2.2 / 2.2 |
| 0.1 | 1.85 / -0.26 | 846% | 0.7 / 0.7 | 2.21 / -0.61 | 1524% | 1.8 / 1.8 |
| 0.2 | 2.29 / 0.21 | 778% | 0.6 / 0.6 | 2.31 / -0.39 | 1427% | 1.6 / 1.6 |
| **0.3** | **2.60 / 0.58** | 707% | 0.5 / 0.5 | 2.54 / -0.17 | 1312% | 1.4 / 1.4 |
| 0.4 | 1.99 / 0.03 | 636% | 0.5 / 0.5 | 2.85 / 0.19 | 1199% | 1.2 / 1.2 |
| 0.45 | 1.99 / 0.04 | 598% | 0.4 / 0.4 | 2.49 / -0.10 | 1130% | 1.1 / 1.1 |
| 0.5 | 1.77 / -0.22 | 555% | 0.4 / 0.4 | 2.92 / 0.38 | 1047% | 1.0 / 1.0 |
| 0.55 | 1.62 / -0.21 | 506% | 0.3 / 0.3 | 2.46 / 0.09 | 976% | 0.9 / 0.9 |
| 0.6 | 1.92 / 0.02 | 457% | 0.3 / 0.3 | 2.45 / 0.10 | 892% | 0.8 / 0.8 |
| 0.7 | 0.68 / -1.11 | 337% | 0.2 / 0.2 | 0.99 / -1.12 | 672% | 0.5 / 0.5 |

z ≥ 1.75: R² 0.3 2.55, 0.4 2.21, 0.5 2.42. 5m panel (180 d, hourly rebalance, 5 min fill):
z 2 R² 0.3 3.63 vs R² 0.5 1.87; z 1.5 R² 0.3 2.62 vs R² 0.5 2.15.

- Both ends are clearly worse: no trend filter loses 0.8-1.2 Sharpe and R² ≥ 0.7 leaves almost no
  names. The filter matters.
- Inside 0.2-0.6 the curve is bumpy and the two z levels disagree (z 2 peaks at 0.3, z 1.5 at
  0.4-0.5), exactly as on the previous panel. With 0.5-1.5 names in the book each step changes a
  handful of trades. The 5m panel now prefers 0.3 at both z levels.
- Keep R² 0.3: it is the best value for the baseline z 2, it has the most coverage within the flat
  region, and it is shared with the trend-following note. Do not tune further on this sample.

## Reading

- A sudden move against an established trend is a pullback to fade, not a reversal signal:
  continuation is positive in every variant and the reversal bet is its mirror image (-2.19).
- The trend condition is what makes it work. Fading any 2σ deviation is weak (0.66, MDD 95%) and
  fading with-trend blow-offs is weak (0.29); fading counter-trend shocks is 2.6. The gap widened
  on this panel (previously 0.79 / 0.66 vs 2.4).
- The book is very sparse: 0.5 names long and 0.5 short on average, 21% of the book deployed,
  empty 79% of the hours. Sharpe is per unit of deployed risk; the dollar PnL is small and
  concentrated in single names. Yearly numbers are consistent (1.8 / 3.0 / 2.3).
- Costs: break-even about 2.6 bps for the baseline, 3.9 bps for the directional 24h variant;
  turnover is high because names enter and exit the book abruptly.
- Compared with the unconditional 24h residual reversal (Sharpe 4.8, 21% DD), this is a subset
  with lower Sharpe but shallower drawdown (14%) and a clearer story.
- Intended use case: an established trend (R² ≥ 0.3) where the name gets knocked against the
  trend by a market-wide move, a liquidation cascade or a short-covering burst, and reverts to
  the trend line within hours. It fails when the shock is the first bar of a real reversal
  (fundamental news) and it is not designed for with-trend blow-offs.

## 5m panel (180 days, 2026-06-04 .. 2026-12-08, hourly rebalance, neutral)

| variant | fill | Sharpe 0 bps | annual ret | turnover/day | margin | max DD | 2 bps Sharpe |
|---|---|---|---|---|---|---|---|
| 48h, z ≥ 2, residual weight | +5 min | 3.63 | +100% | 1129% | 2.42 | 13% | 0.63 |
| 48h, z ≥ 2, residual weight | +15 min | 2.83 | +77% | 1129% | 1.86 | 15% | -0.21 |
| 48h, z ≥ 2, residual, R² ≥ 0.5 | +5 min | 1.87 | +39% | 874% | 1.23 | 20% | -1.16 |
| 48h, z ≥ 1.5, residual weight | +5 min | 2.62 | +92% | 1861% | 1.35 | 24% | -1.27 |
| 48h, z ≥ 1.5, slope weight | +5 min | 3.06 | +103% | 1845% | 1.54 | 25% | -0.94 |

The residual-weighted z 2 version holds up with a 5-minute fill (break-even about 2.6 bps) and
the slope-weighted one does not, as before. The whole 5m table is lower than on the previous
180-day window (May-November: 3.78 / 1.30 at 2 bps for the first row): the window now covers the
October-November drawdown, see below.

## Deep-dive (baseline)

Artifact: https://claude.ai/artifact/G6r1r7fPYyTtQTToQmSKvz (sensitivity, latency, universe,
event study, regimes, concentration, drawdowns). Comparison page (z 1.5 / 2 / 3, slope weight,
directional 24h, with-trend control): https://claude.ai/artifact/QRiwAXQtieriXQXE76SE3a.
Both rebuilt with `tools/wq-report/build.py --intro/--table` from `shock_runs.sh` output.

### Sensitivity (1h panel, Sharpe 0 / 1 / 2 bps)

| variant | Sharpe | annual | turn/day | margin | max DD | names L/S | gross |
|---|---|---|---|---|---|---|---|
| baseline: neutral, residual weight, 48h, z ≥ 2, R² ≥ 0.3 | 2.60 / 1.59 / 0.58 | +67% | 707% | 2.58 | 14% | 0.5 / 0.5 | 21% |
| window 24h | 1.78 / 0.63 / -0.52 | +33% | 588% | 1.54 | 23% | 0.3 / 0.3 | 14% |
| window 96h | 0.43 / -0.32 / -1.07 | +14% | 664% | 0.58 | 38% | 0.7 / 0.7 | 26% |
| slope weight | 2.19 / 1.17 / 0.14 | +54% | 689% | 2.13 | 17% | 0.5 / 0.5 | 21% |
| sign-only weight (±1) | 1.87 / 1.59 / 1.30 | +12% | 53% | 6.37 | 4% | 0.0 / 0.0 | 1% |
| directional 48h | 0.90 / 0.32 / -0.26 | +67% | 1179% | 1.55 | 94% | 0.6 / 0.7 | 43% |
| directional 24h (slope weight) | 2.75 / 2.04 / 1.33 | +172% | 1216% | 3.88 | 55% | 0.4 / 0.4 | 32% |
| control: with-trend shock | 0.29 / -0.27 / -0.83 | +8% | 428% | 0.52 | 49% | 0.3 / 0.3 | 13% |
| control: any 2σ, no trend filter | 0.66 / -0.50 / -1.66 | +32% | 1533% | 0.57 | 95% | 1.6 / 1.5 | 49% |
| delay 1 bar | 1.52 / 0.47 / -0.57 | +37% | 707% | 1.45 | 25% | 0.5 / 0.5 | 21% |
| 5m panel, fill +5 min | 3.63 / 2.14 / 0.63 | +100% | 1129% | 2.42 | 13% | 0.5 / 0.5 | 20% |
| 5m panel, fill +15 min | 2.83 / 1.32 / -0.21 | +77% | 1129% | 1.86 | 15% | 0.5 / 0.5 | 20% |

Sign-only weighting is nearly empty (gross 1%): same-sign names cancel under market
neutralization, so only opposite-sign pairs survive. The residual magnitude is the information.

Universe (top-N by trailing dollar volume):

| universe | Sharpe 0 / 1 / 2 bps | annual | turn/day | margin | max DD | gross |
|---|---|---|---|---|---|---|
| 30 (all, baseline) | 2.60 / 1.59 / 0.58 | +67% | 707% | 2.58 | 14% | 21% |
| 20 static | 1.29 / 0.09 / -1.11 | +20% | 498% | 1.07 | 19% | 15% |
| 20 dynamic | 2.37 / 1.47 / 0.58 | +54% | 556% | 2.64 | 14% | 17% |
| 10 static | 1.57 / 0.49 / -0.59 | +15% | 283% | 1.46 | 13% | 9% |
| 10 dynamic | 2.18 / 1.52 / 0.85 | +35% | 296% | 3.26 | 16% | 9% |

### Event study (11,302 entries; forward log return in the trend direction, hit rate)

Entry = the bar where the condition (R² ≥ 0.3, |z| ≥ 2, z against the slope) turns on for a
name; direction = sign of the slope; "names entering" = names whose condition turned on in the
same hour.

| bucket | n | +1h | +2h | +4h | +8h | +24h |
|---|---|---|---|---|---|---|
| \|z\| 2–2.5 | 8446 | +0.01% (54%) | +0.04% (52%) | +0.09% (53%) | +0.11% (50%) | +0.27% (52%) |
| \|z\| 2.5–3 | 2005 | +0.04% (55%) | +0.08% (54%) | +0.06% (53%) | +0.13% (53%) | +0.35% (53%) |
| \|z\| ≥ 3 | 851 | -0.02% (51%) | -0.00% (52%) | -0.03% (53%) | -0.07% (51%) | +0.04% (49%) |
| 1 name entering that hour | 3022 | +0.04% (54%) | +0.03% (53%) | +0.04% (52%) | +0.10% (51%) | +0.17% (50%) |
| 2–3 names | 2786 | +0.00% (54%) | +0.03% (53%) | +0.03% (52%) | +0.00% (50%) | +0.24% (51%) |
| ≥ 4 names (market-wide shock) | 5494 | +0.01% (54%) | +0.06% (53%) | +0.12% (54%) | +0.16% (51%) | +0.34% (53%) |
| long (uptrend dip) | 5423 | +0.06% (56%) | +0.08% (53%) | +0.13% (54%) | +0.14% (51%) | +0.18% (50%) |
| short (downtrend rip) | 5879 | -0.03% (53%) | +0.02% (52%) | +0.02% (52%) | +0.06% (51%) | +0.35% (53%) |

### Regimes (baseline, daily)

| regime | days | mean daily PnL | Sharpe 0 bps | Sharpe 2 bps | day hit |
|---|---|---|---|---|---|
| BTC up days | 404 | +0.207% | 2.94 | 0.91 | 53% |
| BTC down days | 403 | +0.156% | 2.25 | 0.25 | 52% |
| \|BTC daily\| ≥ 3% | 122 | +0.271% | 2.97 | 1.52 | 54% |
| \|BTC daily\| < 3% | 685 | +0.166% | 2.53 | 0.36 | 52% |
| dispersion low / mid / high tercile | 269 each | +0.20% / +0.17% / +0.17% | 3.95 / 2.89 / 1.86 | 1.20 / 0.45 / 0.37 | |
| days with ≥ 4 simultaneous entries | 437 | +0.197% | 2.54 | 0.06 | 58% |
| other days | 370 | +0.164% | 2.74 | 1.40 | 46% |

### Concentration and drawdowns

- Top-5 names (ENA 20%, WLD 17%, ZRO 12%, HYPE 9%, MON 9%) = 67% of PnL; the best 1% of bars
  (193 hours) = 187% of PnL; 8 of 30 names lose (worst ONDO -6%, BNB -5%, BTC -5%); book empty
  79% of hours; bar hit rate 54.2%. STRK (new) contributes +7% of book, about 5% of PnL; PAXG (removed) had contributed +0.9% of book.
- Drawdowns (daily, bar-level MDD is 14.4%): 12.8% 2026-10-07 → 2026-11-15 (39 days down,
  BTC -22%, **not recovered as of 2026-12-08**); 12.3% 2025-12-15 → 2026-02-15 (recovered
  2026-04-26, BTC -20%); 12.3% 2025-09-09 → 2025-10-08 (BTC +11%).

### Findings

- Window 48h and residual weighting are the load-bearing choices; 24h/96h windows lose 0.8-2.2
  Sharpe, slope weighting 0.4, and sign weighting empties the book.
- Latency is the main operational risk: one bar late drops 2.60 to 1.52 and turns 2 bps
  negative; on the 5m panel a 5-minute fill keeps 3.6 (0.6 at 2 bps), 15 minutes 2.8 (-0.2).
- |z| 2-3 shocks revert (+0.27-0.35% over 24h); |z| ≥ 3 do not (+0.04%, negative through 8h).
  This explains the z ladder: raising the threshold past 2.5 removes the reverting trades and
  keeps the ones that do not.
- Market-wide shocks (≥ 4 names entering in the same hour, 49% of entries) revert on average like
  idiosyncratic ones (+0.34% at 24h). The cost of such days is the problem: the book fills and
  empties at once, so after 2 bps those days are flat (0.06) while other days stay at 1.40.
- Uptrend dips (longs) pay off within 8 hours (+0.14%) and then fade; downtrend rips (shorts)
  take the full 24 hours (+0.35%).
- Big-BTC days (|daily| ≥ 3%) still help after costs (1.52 vs 0.36 at 2 bps) but the raw gap is
  smaller than on the previous panel (2.97 vs 2.53; previously 3.85 vs 2.04). Direction of BTC does
  not matter.
- Universe: the dynamic top-10/20 advantage shrank. 20 dynamic now equals the full universe after
  2 bps (0.58), only 10 dynamic is better (0.85, margin 3.3 bps). Static membership is still much
  worse (1.3-1.6). Follow the liquidity ranking, but do not expect the universe cut to pay for
  costs on its own.
- PnL is extremely concentrated (best 1% of bars > 100% of PnL) and the book is empty most of
  the time, so this is a sleeve to combine with other strategies, not a standalone book.

## What changed with the 2026-12-08 panel

PAXG (tokenised gold) out, STRK in, two more weeks of data (incl. the October-November drawdown).

- Baseline improved: Sharpe 2.60 (was 2.36), 2 bps 0.58 (0.33), margin 2.58 (2.32), max DD 14%
  (16%). PAXG had contributed under 1% of PnL and STRK adds about 5%, so most of the change is the extra two weeks and the refreshed splice, not the swap.
- Controls got weaker, so the core claim is stronger: with-trend shock 0.29 (was 0.67), no trend
  filter 0.66 (0.79), reversal -2.19 (-1.37), directional 48h 0.93 (1.37).
- z ladder: z 2 is now the best raw Sharpe as well (z 1.5 2.54 vs 2.76 before). Same practical
  range (1.5-2.0), same cliff above 2.5.
- Universe: the dynamic-universe edge after costs is mostly gone (20 dynamic 0.58 = baseline;
  before 0.81 vs 0.33). Conclusion softened from "use top-10/20 dynamic" to "dynamic ≥ static,
  the cut itself is not a cost fix".
- 5m panel (different 180-day window): 3.63 / 0.63 at 2 bps (was 4.27 / 1.49). Latency ordering
  unchanged.
- Event study, regimes, concentration: same shape (|z| 2-3 revert, ≥ 3 do not; market-wide days
  cost; top-5 names two thirds of PnL). The big-BTC-day effect is smaller.
- New: an open 12.8% drawdown since 2026-10-07 during a BTC -22% leg. Same pattern as the
  2025-12 episode (short-covering rallies in downtrends that do not fade).

## Open items

1. ~~5m panel with hourly rebalance and 5-minute fill.~~ Done above.
2. Ease entries: scale into the position over a few bars instead of the full jump, and hold a
   minimum number of bars after the shock clears, to cut the entry/exit churn.
3. Combine with the 24h residual reversal as a conviction overlay (larger weight when the shock
   is counter-trend). See `combination.md` for the netted-book version.
4. Understand the 2026-10/11 drawdown: which names, long or short side, and whether a BTC-regime
   gate (e.g. no shorts while BTC is in a 48h downtrend) would have helped.
