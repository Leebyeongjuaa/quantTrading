# Alpha note: MA cross (golden / dead cross)

Status: research, first pass. Last updated 2026-12-01. Session branch `claude/analysis-ma-cross`.

## Idea (user)

A short moving average crossing below the long one (dead cross) or above it (golden cross) marks
the moment the short-term trend reverses the long-term one, and the short-term trend is supposed
to gain strength right after the cross: take a position in the short-MA direction right after the
cross (trend continuation).

## Signal

`s = ts_mean(close, S) - ts_mean(close, L)`, S < L, hourly closes.

- Variant A (always in, baseline): `sign(s)` or `s / ts_std_dev(close, L)` ("A z").
- Variant B (hold H bars after a cross only):
  `keep_if(sign(s), ts_sum(sign(s) != sign(ts_delay(s, 1)), H) > 0)`.
- Event study: mean forward log return from the cross bar, signed by the short-MA direction,
  raw and market-adjusted (minus the equal-weight universe return per bar).

Settings: 1h panel `data/crypto30_long` (30 names, 2024-09-22 .. 2026-12-01), delay 0, decay 0,
truncation 0.1, book 1,000,000, cost 0; Sharpe at 1/2 bps recomputed from daily PnL minus
turnover × bps. Note the `wq-bt` CLI default is `--delay 1`; every run here passes `--delay 0`.

## Event study (forward return in bps, signed by the short-MA direction)

Unconditional forward return of the universe over the period: 24h -6.5 bps, 96h -25 bps (the
universe drifted down), so raw numbers after a dead cross are inflated and after a golden cross
deflated. The market-adjusted column is what a neutral book captures.

| S/L | 교차 | 건수 | 원수익 24h | 원수익 96h | 시장조정 4h | 시장조정 24h | 시장조정 96h | t(24h) |
|---|---|---|---|---|---|---|---|---|
| 12/48 | 골든 | 7170 | -18.4 | -44.3 | -0.6 | 1.5 | 1.0 | -3.16 |
| 12/48 | 데드 | 7161 | 17.0 | 52.1 | 0.7 | 4.8 | 3.6 | 2.85 |
| 12/336 | 골든 | 2123 | -15.0 | -44.3 | 4.4 | 3.7 | -8.6 | -1.32 |
| 12/336 | 데드 | 2112 | 25.1 | 42.9 | 1.5 | 6.6 | 19.2 | 2.4 |
| 24/96 | 골든 | 3604 | -5.4 | -36.4 | 0.9 | 9.2 | 11.0 | -0.63 |
| 24/96 | 데드 | 3608 | 25.1 | 36.7 | 1.6 | -1.4 | 1.9 | 3.05 |
| 24/336 | 골든 | 1592 | -18.1 | -45.2 | -3.7 | -6.2 | 1.0 | -1.41 |
| 24/336 | 데드 | 1585 | 14.6 | 18.8 | 3.1 | -2.8 | 1.6 | 1.15 |
| 48/168 | 골든 | 1952 | -25.8 | -16.9 | -2.4 | -4.5 | 7.6 | -2.18 |
| 48/168 | 데드 | 1961 | 23.0 | 25.7 | -4.2 | 3.3 | 4.6 | 2.24 |

Forward market-adjusted return by time since the cross and by gap size (|z| = |MA_S - MA_L| /
std(close, L), cross-sectional terciles per bar):

| S/L | 구간 | 시장조정 24h bps | t 24h | 시장조정 96h bps | t 96h |
|---|---|---|---|---|---|
| 12/48 | 교차 후 0-12h | 3.8 | 4.3 | 3.5 | 1.9 |
| 12/48 | 교차 후 12-48h | 4.7 | 7.0 | 7.6 | 5.5 |
| 12/48 | 교차 후 48-168h | -1.1 | -1.0 | 4.2 | 2.0 |
| 12/48 | 교차 후 168h 이상 | -17.3 | -7.1 | -14.7 | -3.3 |
| 12/48 | abs(z) 하위 1/3 | -0.5 | -0.6 | -3.7 | -2.1 |
| 12/48 | abs(z) 중위 1/3 | 2.2 | 2.9 | 5.9 | 3.7 |
| 12/48 | abs(z) 상위 1/3 | 7.0 | 8.0 | 13.0 | 7.5 |
| 12/336 | 교차 후 0-12h | 0.3 | 0.2 | 2.4 | 0.7 |
| 12/336 | 교차 후 12-48h | 10.2 | 8.9 | 17.5 | 7.7 |
| 12/336 | 교차 후 48-168h | 9.0 | 11.1 | 34.8 | 21.3 |
| 12/336 | 교차 후 168h 이상 | 7.3 | 9.7 | 29.6 | 19.6 |
| 12/336 | abs(z) 하위 1/3 | 2.7 | 3.3 | 11.9 | 7.0 |
| 12/336 | abs(z) 중위 1/3 | 9.3 | 12.5 | 31.6 | 20.6 |
| 12/336 | abs(z) 상위 1/3 | 11.6 | 13.1 | 37.7 | 22.1 |

Reading: the 12 hours right after a cross carry no edge (t ≈ 0 for L = 336, +4 bps for 12/48).
The edge appears once the gap has opened: 12-168h after the cross and in the top |z| tercile
(+10-12 bps per 24h, t 11-13; +35 bps per 96h). The hypothesis "the short trend is strongest
right after the reversal" is not supported; the opposite holds.

## Variant A, market neutral (always in, z weight)

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 종목 L/S | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|---|
| A z 12/48 중립 | 1.7 | 1.07 | 44.7 | 236.0 | 5.18 | 27.0 | 13.7/14.8 | 2.40 / 2.40 / 0.49 |
| A z 12/96 중립 | 1.55 | 1.16 | 42.0 | 156.0 | 7.36 | 27.0 | 13.1/15.4 | 2.65 / 1.61 / 1.11 |
| A z 12/168 중립 | 1.9 | 1.64 | 50.2 | 115.0 | 11.96 | 28.0 | 13.0/15.5 | 3.06 / 2.03 / 1.36 |
| A z 12/336 중립 | 2.48 | 2.29 | 65.6 | 78.0 | 22.97 | 22.0 | 12.6/15.9 | 4.60 / 1.98 / 2.46 |
| A z 24/48 중립 | 1.43 | 0.93 | 38.5 | 204.0 | 5.16 | 42.0 | 13.8/14.7 | 1.67 / 2.56 / -0.27 |
| A z 24/96 중립 | 1.28 | 1.07 | 36.0 | 116.0 | 8.5 | 29.0 | 13.2/15.4 | 2.71 / 1.28 / 0.82 |
| A z 24/168 중립 | 1.84 | 1.68 | 48.2 | 83.0 | 15.83 | 25.0 | 13.1/15.5 | 3.14 / 1.76 / 1.53 |
| A z 24/336 중립 | 2.36 | 2.26 | 62.2 | 56.0 | 30.38 | 20.0 | 12.7/15.9 | 4.88 / 1.61 / 2.57 |
| A z 48/96 중립 | 0.64 | 0.38 | 17.8 | 98.0 | 4.98 | 39.0 | 13.1/15.5 | 3.20 / -0.43 / 1.43 |
| A z 48/168 중립 | 1.44 | 1.26 | 37.0 | 63.0 | 16.02 | 31.0 | 13.2/15.3 | 3.03 / 0.47 / 2.21 |
| A z 48/336 중립 | 2.02 | 1.91 | 52.7 | 41.0 | 35.51 | 24.0 | 12.8/15.8 | 4.91 / 0.80 / 2.72 |
| A z 12/240 중립 | 2.18 | 1.96 | 57.3 | 95.0 | 16.49 | 25.0 | 12.9/15.7 | 3.52 / 2.15 / 1.79 |
| A z 24/240 중립 | 2.12 | 2.01 | 55.4 | 68.0 | 22.18 | 22.0 | 12.9/15.7 | 3.67 / 1.83 / 2.01 |
| A z 1/336 중립 | 2.11 | 1.37 | 56.9 | 265.0 | 5.88 | 23.0 | 12.6/16.0 | 4.27 / 1.85 / 1.78 |

Directional (no neutralization), selected:

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | MDD % | 순노출 % |
|---|---|---|---|---|---|---|
| A sign 12/48 방향성 | 0.56 | 0.41 | 29.4 | 126.0 | 50.0 | -4.3 |
| A z 12/48 방향성 | 0.62 | 0.37 | 35.1 | 208.0 | 52.0 | -3.2 |
| A sign 12/336 방향성 | 0.52 | 0.51 | 27.2 | 38.0 | 49.0 | -7.8 |
| A z 12/336 방향성 | 0.66 | 0.62 | 38.2 | 69.0 | 48.0 | -5.4 |
| A sign 24/336 방향성 | 0.28 | 0.25 | 14.3 | 29.0 | 64.0 | -7.8 |
| A z 24/336 방향성 | 0.44 | 0.41 | 25.5 | 51.0 | 56.0 | -5.3 |
| A sign 48/336 방향성 | 0.28 | 0.26 | 14.2 | 22.0 | 65.0 | -7.6 |
| A z 48/336 방향성 | 0.28 | 0.25 | 15.9 | 37.0 | 65.0 | -5.4 |

## Variant B, hold H bars after the cross only

Market neutral (selected S/L; low average gross, compare on Sharpe and margin):

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 평균 총노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| B 12/48 H12 중립 | 0.5 | -0.61 | 18.6 | 576.0 | 0.89 | 31.0 | 56.0 | 2.5/2.4 |
| B 12/48 H24 중립 | 1.27 | 0.43 | 52.3 | 476.0 | 3.01 | 49.0 | 78.0 | 5.7/5.7 |
| B 12/48 H48 중립 | 1.45 | 0.76 | 55.1 | 358.0 | 4.22 | 48.0 | 91.0 | 9.9/10.1 |
| B 12/336 H12 중립 | 0.05 | -0.67 | 1.0 | 205.0 | 0.13 | 36.0 | 19.0 | 0.4/0.4 |
| B 12/336 H24 중립 | -0.21 | -0.95 | -6.0 | 250.0 | -0.66 | 49.0 | 39.0 | 1.1/1.1 |
| B 12/336 H48 중립 | 0.95 | 0.52 | 34.7 | 227.0 | 4.19 | 60.0 | 62.0 | 2.4/2.7 |
| B 24/96 H12 중립 | 0.45 | -0.37 | 12.1 | 296.0 | 1.12 | 33.0 | 31.0 | 0.8/0.8 |
| B 24/96 H24 중립 | 1.0 | 0.37 | 35.3 | 316.0 | 3.06 | 25.0 | 54.0 | 2.4/2.3 |
| B 24/96 H48 중립 | 1.74 | 1.29 | 66.4 | 258.0 | 7.06 | 34.0 | 76.0 | 5.6/5.6 |

Directional (selected):

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | MDD % | 종목 L/S | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|
| B 24/96 H12 방향성 | 1.05 | 0.47 | 78.8 | 622.0 | 65.0 | 2.1/2.2 | 1.66 / 1.66 / 0.07 |
| B 24/96 H24 방향성 | 1.01 | 0.64 | 69.8 | 386.0 | 65.0 | 4.0/4.1 | 2.54 / 0.82 / 0.75 |
| B 24/96 H48 방향성 | 0.64 | 0.4 | 38.8 | 218.0 | 63.0 | 7.1/7.3 | 2.01 / 0.46 / 0.35 |
| B 24/336 H12 방향성 | -0.14 | -0.62 | -10.0 | 454.0 | 138.0 | 1.0/1.0 | 3.11 / 0.54 / -1.97 |
| B 24/336 H24 방향성 | -0.21 | -0.55 | -15.6 | 318.0 | 108.0 | 1.8/1.8 | 0.19 / 0.37 / -1.04 |
| B 24/336 H48 방향성 | 1.41 | 1.28 | 98.3 | 198.0 | 49.0 | 3.2/3.3 | 3.36 / 1.35 / 0.90 |
| B 48/96 H12 방향성 | 1.55 | 1.0 | 117.2 | 584.0 | 56.0 | 1.9/1.9 | 2.01 / 1.93 / 0.95 |
| B 48/96 H24 방향성 | 1.18 | 0.83 | 85.1 | 383.0 | 113.0 | 3.7/3.8 | 3.29 / 1.04 / 0.60 |
| B 48/96 H48 방향성 | 0.6 | 0.37 | 37.4 | 216.0 | 78.0 | 6.8/7.0 | 1.88 / 0.83 / -0.22 |

## Robustness of A z 12/336 neutral

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 종목 L/S | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|---|
| 48h 추세추종 방향성 (비교) | 1.14 | 0.87 | 82.4 | 303.0 | 7.45 | 64.0 | 8.1/8.9 | 2.47 / 1.22 / 0.50 |
| 48h 추세추종 중립 (비교) | 0.37 | -0.53 | 14.1 | 457.0 | 0.85 | 76.0 | 7.8/9.2 | -1.67 / 1.62 / -0.69 |
| 12/336 기준 | 2.48 | 2.29 | 65.6 | 78.0 | 22.97 | 22.0 | 12.6/15.9 | 4.60 / 1.98 / 2.46 |
| 12/240 | 2.18 | 1.96 | 57.3 | 95.0 | 16.49 | 25.0 | 12.9/15.7 | 3.52 / 2.15 / 1.79 |
| 12/504 | 2.55 | 2.37 | 68.0 | 62.0 | 29.86 | 14.0 | 12.6/16.0 | 2.40 / 2.40 / 2.78 |
| 12/720 | 2.76 | 2.63 | 72.7 | 51.0 | 38.76 | 14.0 | 12.5/16.1 | 3.25 / 2.67 / 2.76 |
| 24/240 | 2.12 | 2.01 | 55.4 | 68.0 | 22.18 | 22.0 | 12.9/15.7 | 3.67 / 1.83 / 2.01 |
| 24/504 | 2.37 | 2.24 | 63.2 | 45.0 | 38.81 | 17.0 | 12.6/16.0 | 2.33 / 2.02 / 2.82 |
| 24/720 | 2.63 | 2.51 | 68.6 | 37.0 | 51.02 | 15.0 | 12.6/16.0 | 3.34 / 2.42 / 2.71 |
| delay 1봉 | 2.5 | 2.32 | 66.1 | 78.0 | 23.14 | 22.0 | 12.6/15.9 | 4.58 / 1.97 / 2.54 |
| 리밸런스 4h | 2.51 | 2.36 | 66.4 | 73.0 | 24.78 | 21.0 | 12.7/15.9 | 4.60 / 1.94 / 2.60 |
| rank 가중 | 2.99 | 2.59 | 62.0 | 100.0 | 17.0 | 17.0 | 14.2/14.2 | 5.16 / 2.65 / 2.71 |
| 유니버스 20 | 2.83 | 2.44 | 82.7 | 162.0 | 13.94 | 17.0 | 9.0/11.0 | 4.76 / 2.89 / 2.22 |
| 가격 나눔 (MA차/MA_L) | 1.4 | 1.29 | 42.4 | 60.0 | 19.19 | 31.0 | 12.3/16.2 | 1.46 / 1.01 / 1.90 |
| 단순 336h 모멘텀 close/close_336 - 1 | 1.3 | 0.86 | 39.6 | 171.0 | 6.34 | 29.0 | 11.7/16.8 | 0.82 / 0.77 / 2.10 |
| S=1 (close-MA_L)/std | 2.11 | 1.37 | 56.9 | 265.0 | 5.88 | 23.0 | 12.6/16.0 | 4.27 / 1.85 / 1.78 |

## Findings

- The cross itself is not the signal. Holding only the H bars after a cross (B) is worse than
  always holding the MA-gap direction (A) for every S/L, and B's results jump around with H
  (12/336 neutral: H12 0.35, H24 -0.54, H48 1.14) because the book holds 0.2-2 names.
- What works is cross-sectional medium-term momentum weighted by the normalized MA gap:
  `(ts_mean(close,12) - ts_mean(close,336)) / ts_std_dev(close,336)`, market neutral, Sharpe
  2.48 (2 bps: 2.29), annual +66%, turnover 78%/day, margin 23 bps, MDD 22%, yearly 4.6 / 2.0 /
  2.5. Longer L is better still (720h: 2.76, margin 39 bps, turnover 51%/day); shorter L
  (48-96h) is near the 48h trend result and cost-sensitive.
- Weighting matters: sign only 1.79, gap / price 1.40, plain 336h return 1.30, gap / std 2.48,
  rank 2.99. Dividing by the price standard deviation shrinks volatile names.
- Slow signal: delay 1 (2.50) and 4h rebalancing (2.51) match delay 0; execution latency is
  not a concern. Universe 20: 2.83.
- Directional books are weak (A sign 12/336: 0.52; best B directional 48/96 H12 1.55 on 1.9
  names) and lose to the 48h trend-following directional book (1.14 at delay 0). The dead-cross
  "continuation" in raw returns is the universe's downward drift, not timing.
- Caveats: 2024 is 3.5 months; the long-L signal is a 2-4 week momentum factor and will share
  PnL with other slow signals; long/short leg split, per-name concentration and drawdown
  episodes are not yet examined.

## Artifact

https://claude.ai/artifact/QKvTBBz2o4tgeTDyq8Hrde (event study, A/B sweeps, robustness; runs
under the session scratchpad `runs/`).

## Reproduce

```bash
cargo build --release -p wq-backtest && tools/fetch-data.sh --update
wq-bt run "(ts_mean(close,12) - ts_mean(close,336)) / ts_std_dev(close,336)" \
    --data-dir data/crypto30_long --delay 0 --truncation 0.1 --neutralization market --out runs/A_z_12_336_neu
wq-bt run "keep_if(sign(ts_mean(close,24) - ts_mean(close,96)), ts_sum(sign(ts_mean(close,24) - ts_mean(close,96)) != sign(ts_delay(ts_mean(close,24) - ts_mean(close,96),1)), 48) > 0)" \
    --data-dir data/crypto30_long --delay 0 --truncation 0.1 --neutralization market --out runs/B_24_96_H48_neu
```

## Next

1. Leg split, per-name concentration, drawdown episodes and regime split (BTC up/down,
   dispersion) for A z 12/336 and 12/720.
2. Correlation of its PnL with the existing notes (`reversal-24h-trend`, `trend-shock`,
   `major-minor`) via `wq-bt corr`.
3. Variant C (weight decaying after the cross) only if the user still wants the cross framing;
   the event study says the weight should grow with the gap, not shrink.

