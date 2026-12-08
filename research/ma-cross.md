# Alpha note: MA cross (golden / dead cross)

Status: research, four passes (cross variants, smoothing, noise floor, leg split / concentration); re-run on panel v2 (PAXG -> STRK, to 2026-12-08). Last updated 2026-12-08. Session branch `claude/analysis-ma-cross`.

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

Settings: 1h panel `data/crypto30_long` (30 names, 2024-09-22 .. 2026-12-01 for the first passes; panel v2 to 2026-12-08 with STRK instead of PAXG for the re-run section), delay 0, decay 0,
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

## Smoothing pass (2026-12-02)

User asked for more smoothing after the first pass. Six axes on S/L = 12/48, 24/96, 12/336:
signal decay (`--decay 24/72/168`), WMA / EMA instead of SMA, position smoothing
(`--smooth 24/72`), variant C = `sign(s) * ts_decay_linear(cross, H)` (weight largest right
after the cross, linear fade over H bars), dead-zone on B (`abs(z) > 0.1/0.25`), and crossing a
24-bar-averaged z instead of the raw gap.

Market neutral:

| S/L | 스무딩 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 평균 총노출 % | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|---|---|
| 12/48 | 기준 A z (스무딩 없음) | 1.7 | 1.07 | 44.7 | 236.0 | 5.18 | 27.0 | 100.0 | 2.40 / 2.40 / 0.49 |
| 12/48 | 신호 감쇠 decay 24봉 | 1.84 | 1.49 | 48.7 | 153.0 | 8.74 | 32.0 | 100.0 | 2.93 / 2.46 / 0.59 |
| 12/48 | 신호 감쇠 decay 72봉 | 1.17 | 0.95 | 29.3 | 90.0 | 8.93 | 33.0 | 100.0 | 2.45 / 1.01 / 0.95 |
| 12/48 | 신호 감쇠 decay 168봉 | 1.22 | 1.07 | 29.5 | 57.0 | 14.27 | 41.0 | 100.0 | 1.91 / 0.39 / 1.99 |
| 12/48 | 선형가중 이평(WMA)으로 교체 | 1.46 | 0.63 | 38.3 | 302.0 | 3.48 | 20.0 | 100.0 | 2.73 / 1.99 / 0.27 |
| 12/48 | EMA(factor 0.97)로 교체 | 1.59 | 0.88 | 41.8 | 263.0 | 4.35 | 23.0 | 100.0 | 2.33 / 2.16 / 0.52 |
| 12/48 | 포지션 스무딩 24봉 | 1.13 | 0.81 | 27.4 | 118.0 | 6.32 | 31.0 | 86.0 | 3.02 / 1.18 / 0.38 |
| 12/48 | C: sign × 교차 후 선형 감쇠 48봉 | 1.59 | 0.41 | 40.7 | 420.0 | 2.65 | 26.0 | 100.0 | 2.15 / 2.23 / 0.50 |
| 12/48 | C: sign × 교차 후 선형 감쇠 96봉 | 2.07 | 0.94 | 48.0 | 365.0 | 3.59 | 23.0 | 100.0 | 2.95 / 2.57 / 1.14 |
| 12/48 | C: sign × 교차 후 선형 감쇠 336봉 | 1.84 | 0.8 | 42.2 | 329.0 | 3.51 | 24.0 | 100.0 | 3.68 / 2.47 / 0.48 |
| 12/48 | 교차 후 비중 증가(ramp) 96봉 | 1.01 | 0.45 | 28.9 | 232.0 | 3.41 | 33.0 | 99.0 | -1.80 / 1.38 / 1.53 |
| 12/48 | B H48 + 데드존 abs(z) > 0.1 | 1.16 | 0.43 | 45.0 | 386.0 | 3.19 | 52.0 | 89.0 | 2.02 / 1.93 / -0.19 |
| 12/48 | z를 24봉 평균한 뒤 교차, H48 | 1.62 | 1.13 | 62.6 | 281.0 | 6.11 | 32.0 | 86.0 | 1.70 / 1.59 / 1.65 |
| 12/48 | z를 24봉 평균한 뒤 sign | 1.15 | 0.76 | 38.4 | 204.0 | 5.14 | 24.0 | 95.0 | 2.51 / 0.94 / 0.94 |
| 24/96 | 기준 A z (스무딩 없음) | 1.28 | 1.07 | 36.0 | 116.0 | 8.5 | 29.0 | 100.0 | 2.71 / 1.28 / 0.82 |
| 24/96 | 신호 감쇠 decay 24봉 | 0.92 | 0.71 | 25.0 | 93.0 | 7.41 | 33.0 | 100.0 | 2.85 / 0.35 / 1.13 |
| 24/96 | 신호 감쇠 decay 72봉 | 0.88 | 0.7 | 22.8 | 63.0 | 9.98 | 37.0 | 100.0 | 1.88 / -0.08 / 1.88 |
| 24/96 | 신호 감쇠 decay 168봉 | 1.29 | 1.18 | 33.6 | 40.0 | 22.99 | 34.0 | 100.0 | 2.18 / 0.30 / 2.41 |
| 24/96 | 선형가중 이평(WMA)으로 교체 | 1.79 | 1.43 | 47.4 | 150.0 | 8.63 | 29.0 | 100.0 | 2.96 / 2.06 / 1.05 |
| 24/96 | EMA(factor 0.97)로 교체 | 1.71 | 1.36 | 45.0 | 146.0 | 8.46 | 33.0 | 100.0 | 2.49 / 2.20 / 0.79 |
| 24/96 | 포지션 스무딩 24봉 | 1.03 | 0.83 | 27.9 | 82.0 | 9.27 | 31.0 | 95.0 | 2.29 / 0.62 / 1.31 |
| 24/96 | C: sign × 교차 후 선형 감쇠 48봉 | 2.29 | 1.61 | 63.4 | 277.0 | 6.26 | 20.0 | 100.0 | 3.19 / 1.70 / 2.78 |
| 24/96 | C: sign × 교차 후 선형 감쇠 96봉 | 2.12 | 1.53 | 50.9 | 224.0 | 6.22 | 14.0 | 100.0 | 3.31 / 2.24 / 1.51 |
| 24/96 | C: sign × 교차 후 선형 감쇠 336봉 | 2.0 | 1.48 | 46.8 | 183.0 | 7.0 | 16.0 | 100.0 | 4.66 / 1.50 / 1.72 |
| 24/96 | 교차 후 비중 증가(ramp) 96봉 | 1.17 | 0.69 | 30.1 | 179.0 | 4.61 | 30.0 | 100.0 | 0.28 / 1.55 / 1.06 |
| 24/96 | B H48 + 데드존 abs(z) > 0.1 | 1.86 | 1.38 | 70.4 | 268.0 | 7.2 | 30.0 | 72.0 | 3.96 / 1.26 / 1.95 |
| 24/96 | z를 24봉 평균한 뒤 교차, H48 | 0.04 | -0.43 | 1.3 | 225.0 | 0.16 | 53.0 | 71.0 | 2.41 / 0.63 / -1.48 |
| 24/96 | z를 24봉 평균한 뒤 sign | 0.09 | -0.18 | 3.3 | 129.0 | 0.69 | 44.0 | 95.0 | 2.23 / -0.55 / 0.20 |
| 12/336 | 기준 A z (스무딩 없음) | 2.48 | 2.29 | 65.6 | 78.0 | 22.97 | 22.0 | 100.0 | 4.60 / 1.98 / 2.46 |
| 12/336 | 신호 감쇠 decay 24봉 | 2.42 | 2.31 | 63.0 | 55.0 | 31.28 | 20.0 | 100.0 | 4.56 / 1.64 / 2.74 |
| 12/336 | 신호 감쇠 decay 72봉 | 2.05 | 1.94 | 52.7 | 35.0 | 40.73 | 23.0 | 100.0 | 3.97 / 0.99 / 2.81 |
| 12/336 | 신호 감쇠 decay 168봉 | 1.84 | 1.74 | 46.8 | 24.0 | 54.11 | 28.0 | 100.0 | 3.31 / 0.83 / 2.67 |
| 12/336 | 선형가중 이평(WMA)으로 교체 | 2.45 | 2.18 | 64.3 | 106.0 | 16.66 | 24.0 | 100.0 | 4.13 / 2.37 / 2.04 |
| 12/336 | EMA(factor 0.97)로 교체 | 2.18 | 1.7 | 56.5 | 167.0 | 9.26 | 24.0 | 100.0 | 1.75 / 2.81 / 1.55 |
| 12/336 | 포지션 스무딩 24봉 | 2.35 | 2.23 | 61.0 | 49.0 | 34.05 | 20.0 | 98.0 | 4.55 / 1.57 / 2.75 |
| 12/336 | C: sign × 교차 후 선형 감쇠 48봉 | 0.26 | -0.22 | 9.6 | 242.0 | 1.09 | 67.0 | 98.0 | 0.73 / 0.85 / -0.70 |
| 12/336 | C: sign × 교차 후 선형 감쇠 96봉 | 0.83 | 0.36 | 25.6 | 191.0 | 3.66 | 58.0 | 100.0 | -0.35 / 1.26 / 0.73 |
| 12/336 | C: sign × 교차 후 선형 감쇠 336봉 | 2.27 | 1.82 | 49.6 | 131.0 | 10.39 | 28.0 | 100.0 | 4.05 / 2.21 / 1.79 |
| 12/336 | 교차 후 비중 증가(ramp) 96봉 | 1.31 | 1.03 | 43.4 | 133.0 | 8.92 | 28.0 | 98.0 | 2.14 / 0.67 / 1.86 |
| 12/336 | B H48 + 데드존 abs(z) > 0.1 | 0.46 | -0.02 | 16.1 | 232.0 | 1.9 | 82.0 | 54.0 | 4.44 / 0.59 / -0.72 |
| 12/336 | z를 24봉 평균한 뒤 교차, H48 | 0.15 | -0.17 | 5.0 | 153.0 | 0.9 | 65.0 | 48.0 | 3.48 / -0.31 / -0.13 |
| 12/336 | z를 24봉 평균한 뒤 sign | 1.01 | 0.93 | 37.1 | 63.0 | 16.1 | 46.0 | 97.0 | 3.76 / -0.16 / 1.53 |
| 48/H48 | 기준 B H48 (교차 후 H봉 보유) | 1.45 | 0.76 | 55.1 | 358.0 | 4.22 | 48.0 | 91.0 | 3.38 / 2.33 / -0.43 |
| 336/H48 | 기준 B H48 (교차 후 H봉 보유) | 0.95 | 0.52 | 34.7 | 227.0 | 4.19 | 60.0 | 62.0 | 4.51 / 0.87 / 0.08 |
| 96/H48 | 기준 B H48 (교차 후 H봉 보유) | 1.74 | 1.29 | 66.4 | 258.0 | 7.06 | 34.0 | 76.0 | 2.45 / 1.22 / 2.14 |

Directional, rows with Sharpe >= 0.9 only (everything else is below):

| S/L | 스무딩 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 평균 총노출 % | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|---|---|
| 12/48 | 신호 감쇠 decay 24봉 | 1.03 | 0.9 | 58.9 | 147.0 | 10.96 | 42.0 | 100.0 | 2.82 / 0.78 / 0.63 |
| 12/48 | 교차 후 비중 증가(ramp) 96봉 | 1.02 | 0.7 | 72.8 | 321.0 | 6.21 | 67.0 | 99.0 | 2.02 / 1.60 / -0.17 |
| 12/48 | z를 24봉 평균한 뒤 교차, H48 | 1.59 | 1.41 | 93.7 | 200.0 | 12.83 | 41.0 | 100.0 | 2.53 / 1.73 / 1.06 |
| 12/48 | z를 24봉 평균한 뒤 sign | 0.95 | 0.9 | 50.0 | 86.0 | 15.93 | 35.0 | 100.0 | 2.25 / 0.86 / 0.54 |
| 24/96 | B H48 + 데드존 abs(z) > 0.1 | 0.91 | 0.66 | 57.0 | 259.0 | 6.02 | 48.0 | 100.0 | 2.27 / 0.91 / 0.37 |
| 12/336 | C: sign × 교차 후 선형 감쇠 48봉 | 1.02 | 0.8 | 72.5 | 269.0 | 7.39 | 70.0 | 98.0 | 2.52 / 1.29 / 0.25 |
| 12/336 | C: sign × 교차 후 선형 감쇠 96봉 | 1.29 | 1.17 | 78.1 | 164.0 | 13.03 | 47.0 | 100.0 | 4.23 / 1.47 / 0.23 |
| 336/H48 | 기준 B H48 (교차 후 H봉 보유) | 1.39 | 1.25 | 94.1 | 220.0 | 11.73 | 54.0 | 98.0 | 3.60 / 1.39 / 0.68 |

Reading:

- Smoothing makes the cross framing less bad but never beats the always-in A z book. The best
  cross-based form is C (linear fade after the cross): 24/96 H48 2.29 / H96 2.12 / H168 2.02 /
  H336 2.00, 12/336 H336 2.27. It is nearly flat in H, so the fade length (the "timing" part)
  does not matter; replacing B's hard cut with a smooth weight is what helps. After 2 bps it is
  1.5-1.8, versus 2.29 for A z 12/336.
- Smoothing an already slow signal costs Sharpe: A z 12/336 with decay 24/72/168 gives 2.42 /
  2.05 / 1.84 and position smoothing 24/72 gives 2.35 / 2.01, while turnover falls 78 → 24%/day
  and margin rises 23 → 54 bps. Worth it only if real costs are well above 2 bps.
- Smoothing helps the fast version: A z 12/48 with decay 24 goes 1.70 → 1.84 (2 bps: 1.07 →
  1.49); C H168 on 12/48 reaches 2.18 but with 343%/day turnover (2 bps: 1.10).
- SMA beats smoother averages at 12/336: WMA 2.45, EMA factor 0.97 2.18, factor 0.9 1.63 (the
  EMA default factor 0.5 is effectively the raw close and fails everywhere).
- Directional books do not become tradeable: every axis stays at or below 1.6, and the one
  outlier (24-bar-averaged z cross, 12/48, 1.59) collapses at 24/96 (0.32) and 12/336 (0.77).
- The "ramp" variant (weight growing with time since the cross) is not a clean test: it zeroes
  names whose last cross is older than H, i.e. exactly the long steady trends, and scores -1.4
  to 1.5. The event-study conclusion (edge grows with the gap) still stands via A z.

## Noise floor pass (2026-12-02)

User: ignore noise-level signals. Read as: treat names whose gap z is near zero as no signal.
Pooled |z| quantiles for 12/336: 20% 0.42, 50% 1.04, 80% 1.71 (24/96 and 12/48: 0.36 / 0.85 / 1.23).
Seven forms: hard cut (`keep_if(z, abs(z) > k)`), soft threshold (`sign(z)(abs(z)-k)`), sign
outside the band, cross-sectional top-50% / top-1/3 by |z|, and the engine's hold-instead-of-drop
floors (`--min-signal` per instrument, `hump`, `--min-signal-change`).

| S/L | 노이즈 처리 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 평균 총노출 % | 종목 L/S | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|---|---|---|
| 12/336 | 기준 A z (데드존 없음) | 2.48 | 2.29 | 65.6 | 78.0 | 22.97 | 22.0 | 100.0 | 12.6/15.9 | 4.60 / 1.98 / 2.46 |
| 12/336 | 하드 컷: abs(z) <= 0.25 종목 제외 | 1.95 | 1.6 | 54.9 | 144.0 | 10.45 | 25.0 | 100.0 | 11.2/14.3 | 3.63 / 1.77 / 1.68 |
| 12/336 | 소프트 임계: sign(z)(abs(z) - 0.25), 이하 제외 | 1.98 | 1.61 | 54.2 | 149.0 | 9.95 | 25.0 | 100.0 | 11.3/14.2 | 3.33 / 1.89 / 1.68 |
| 12/336 | abs(z) > 0.25 종목만 sign | 1.3 | 1.13 | 50.5 | 110.0 | 12.52 | 34.0 | 95.0 | 10.5/13.5 | 3.57 / 0.70 / 1.30 |
| 12/336 | 하드 컷: abs(z) <= 0.5 종목 제외 | 1.65 | 1.26 | 50.6 | 168.0 | 8.23 | 32.0 | 100.0 | 9.6/12.6 | 2.11 / 1.36 / 1.90 |
| 12/336 | 소프트 임계: sign(z)(abs(z) - 0.5), 이하 제외 | 1.7 | 1.25 | 48.1 | 181.0 | 7.26 | 29.0 | 100.0 | 9.9/12.4 | 0.96 / 1.77 / 1.86 |
| 12/336 | abs(z) > 0.5 종목만 sign | 1.19 | 0.99 | 49.5 | 126.0 | 10.74 | 39.0 | 91.0 | 8.6/11.5 | 3.88 / 0.41 / 1.32 |
| 12/336 | 하드 컷: abs(z) <= 0.75 종목 제외 | 1.43 | 0.99 | 50.1 | 213.0 | 6.43 | 33.0 | 100.0 | 8.1/10.7 | 1.69 / 1.27 / 1.57 |
| 12/336 | 소프트 임계: sign(z)(abs(z) - 0.75), 이하 제외 | 1.66 | 1.11 | 51.9 | 237.0 | 5.99 | 26.0 | 100.0 | 8.5/10.4 | 0.35 / 2.08 / 1.52 |
| 12/336 | abs(z) > 0.75 종목만 sign | 0.84 | 0.6 | 36.0 | 149.0 | 6.62 | 44.0 | 85.0 | 6.5/9.3 | 3.58 / -0.21 / 1.37 |
| 12/336 | 하드 컷: abs(z) <= 1.0 종목 제외 | 1.41 | 0.87 | 57.9 | 289.0 | 5.48 | 42.0 | 99.0 | 6.5/8.4 | 0.29 / 1.90 / 1.10 |
| 12/336 | 소프트 임계: sign(z)(abs(z) - 1.0), 이하 제외 | 1.43 | 0.8 | 53.5 | 315.0 | 4.65 | 32.0 | 99.0 | 6.8/8.1 | -0.66 / 2.32 / 0.91 |
| 12/336 | abs(z) > 1.0 종목만 sign | 0.93 | 0.63 | 38.4 | 175.0 | 6.0 | 30.0 | 72.0 | 4.2/6.0 | 1.33 / 0.63 / 1.20 |
| 12/336 | 하드 컷: abs(z) <= 1.5 종목 제외 | 0.38 | -0.22 | 18.7 | 409.0 | 1.25 | 67.0 | 89.0 | 3.7/4.3 | 2.09 / 0.18 / 0.18 |
| 12/336 | 소프트 임계: sign(z)(abs(z) - 1.5), 이하 제외 | 0.3 | -0.31 | 14.8 | 416.0 | 0.97 | 58.0 | 89.0 | 3.8/4.2 | 1.66 / 0.12 / 0.17 |
| 12/336 | abs(z) > 1.5 종목만 sign | 0.2 | -0.12 | 6.8 | 146.0 | 1.27 | 49.0 | 40.0 | 1.4/1.9 | 3.97 / -0.01 / -0.39 |
| 12/336 | 횡단면 abs(z) 상위 50%만 | 0.61 | 0.13 | 22.1 | 239.0 | 2.53 | 46.0 | 100.0 | 6.3/7.9 | 1.38 / 0.66 / 0.30 |
| 12/336 | 횡단면 abs(z) 상위 1/3만 | 0.57 | 0.07 | 22.9 | 275.0 | 2.28 | 57.0 | 100.0 | 4.4/5.2 | 0.67 / 0.46 / 0.67 |
| 12/336 | --min-signal 0.25 (조용한 종목은 보유 유지) | 2.28 | 2.0 | 58.8 | 96.0 | 16.75 | 22.0 | 100.0 | 12.6/16.0 | 3.77 / 2.05 / 2.12 |
| 12/336 | --min-signal 0.5 (조용한 종목은 보유 유지) | 2.15 | 1.84 | 56.2 | 100.0 | 15.45 | 21.0 | 100.0 | 12.6/16.0 | 1.59 / 2.21 / 2.24 |
| 12/336 | --min-signal 1.0 (조용한 종목은 보유 유지) | 1.43 | 1.2 | 43.3 | 109.0 | 10.86 | 32.0 | 100.0 | 12.7/15.8 | -0.98 / 2.35 / 1.19 |
| 12/336 | hump 0.05 (작은 변화 무시) | 2.45 | 2.17 | 64.8 | 110.0 | 16.13 | 22.0 | 100.0 | 12.7/15.9 | 4.50 / 1.95 / 2.46 |
| 12/336 | hump 0.1 (작은 변화 무시) | 2.5 | 2.16 | 66.0 | 132.0 | 13.73 | 21.0 | 100.0 | 12.7/15.9 | 4.53 / 1.99 / 2.53 |
| 12/336 | hump 0.2 (작은 변화 무시) | 2.56 | 2.19 | 67.0 | 140.0 | 13.12 | 21.0 | 100.0 | 12.8/15.8 | 4.41 / 2.06 / 2.63 |
| 12/336 | --min-signal-change 0.1 (신호 변화 작으면 리밸런스 생략) | 2.58 | 2.42 | 68.1 | 72.0 | 25.83 | 21.0 | 100.0 | 12.6/15.9 | 4.60 / 1.95 / 2.77 |
| 12/336 | --min-signal-change 0.25 (신호 변화 작으면 리밸런스 생략) | 2.41 | 2.28 | 63.1 | 60.0 | 28.68 | 20.0 | 100.0 | 12.7/15.9 | 4.68 / 1.68 / 2.64 |
| 24/96 | 기준 A z (데드존 없음) | 1.28 | 1.07 | 36.0 | 116.0 | 8.5 | 29.0 | 100.0 | 13.2/15.4 | 2.71 / 1.28 / 0.82 |
| 24/96 | 하드 컷: abs(z) <= 0.5 종목 제외 | 0.91 | 0.35 | 31.9 | 276.0 | 3.16 | 40.0 | 100.0 | 9.4/11.6 | 2.61 / 0.97 / 0.22 |
| 24/96 | 횡단면 abs(z) 상위 50%만 | -0.24 | -0.92 | -10.2 | 353.0 | -0.79 | 56.0 | 100.0 | 6.2/7.9 | 0.33 / -0.03 / -0.83 |
| 24/96 | hump 0.1 (작은 변화 무시) | 1.3 | 0.89 | 36.8 | 191.0 | 5.29 | 26.0 | 100.0 | 13.2/15.3 | 2.89 / 1.21 / 0.94 |
| 24/96 | --min-signal-change 0.1 (신호 변화 작으면 리밸런스 생략) | 1.25 | 1.06 | 34.8 | 109.0 | 8.73 | 28.0 | 100.0 | 13.2/15.4 | 2.63 / 1.10 / 1.04 |
| 12/48 | 기준 A z (데드존 없음) | 1.7 | 1.07 | 44.7 | 236.0 | 5.18 | 27.0 | 100.0 | 13.7/14.8 | 2.40 / 2.40 / 0.49 |
| 12/48 | 하드 컷: abs(z) <= 0.5 종목 제외 | 1.35 | 0.25 | 44.4 | 500.0 | 2.44 | 37.0 | 100.0 | 10.1/10.8 | 2.87 / 1.50 / 0.57 |
| 12/48 | 횡단면 abs(z) 상위 50%만 | 1.39 | 0.08 | 52.6 | 677.0 | 2.13 | 27.0 | 100.0 | 6.9/7.2 | 3.16 / 1.50 / 0.54 |
| 12/48 | hump 0.1 (작은 변화 무시) | 1.73 | 0.92 | 45.4 | 302.0 | 4.12 | 27.0 | 100.0 | 13.7/14.8 | 2.62 / 2.40 / 0.50 |
| 12/48 | --min-signal-change 0.1 (신호 변화 작으면 리밸런스 생략) | 1.82 | 1.22 | 47.5 | 223.0 | 5.84 | 28.0 | 100.0 | 13.7/14.8 | 2.34 / 2.52 / 0.68 |

Reading:

- Dropping small-|z| names hurts at every threshold and every S/L: 12/336 neutral falls
  2.48 → 1.95 (k 0.25) → 1.65 (0.5) → 1.41 (1.0) → 0.38 (1.5); keeping only the top half by |z|
  gives 0.61. Two reasons: the z weighting already gives near-zero names near-zero weight, so
  there is little noise to remove, and every entry/exit through the band re-scales the book
  (turnover 78 → 144-409%/day). The bottom |z| tercile is not noise either: +2.7 bps / 24h
  market-adjusted (gap study above).
- Holding instead of dropping is neutral to slightly positive: `--min-signal-change 0.1` gives
  2.58 (2 bps 2.42, turnover 72%/day), 0.25 gives 2.41 / 2.28 at 60%/day. `hump` keeps Sharpe
  (2.45-2.56) but raises turnover. `--min-signal` (hold quiet names) lowers Sharpe (2.28 / 2.15 /
  1.43 at 0.25 / 0.5 / 1.0).
- Same picture at 24/96 and 12/48 and in the directional 12/336 book (0.5-0.9 whatever the
  floor). The directional book stays a non-starter.
- Conclusion: the signal's noise is handled by the weighting, not by a gate. Keep A z 12/336
  as is, optionally with `--min-signal-change 0.1` for turnover.

## Leg split and concentration, A z 12/336 neutral (2026-12-03)

Per-bar per-name PnL rebuilt as `w_t x r_(t+1)` from `weights.csv` (matches the engine's
gross PnL exactly, correlation 1.000). Sharpe here is from daily PnL (2.51 vs the engine's
bar-level 2.48).

| 레그 | 누적 PnL % | 연수익 % | Sharpe | MDD % | 평균 노출 % | 일 승률 % | 2024 누적 % | 2024 Sharpe | 2025 누적 % | 2025 Sharpe | 2026 누적 % | 2026 Sharpe | 동일가중 롱 베타 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 롱 레그 | 123.1 | 56.2 | 1.65 | 35.1 | 48.0 | 52.0 | 45.8 | 3.96 | 24.5 | 0.8 | 52.9 | 1.65 | 0.42 |
| 숏 레그 | 18.1 | 8.3 | 0.23 | 42.3 | 50.0 | 49.0 | -14.6 | -1.48 | 30.4 | 0.75 | 2.3 | 0.08 | -0.48 |
| 합계 | 141.2 | 64.5 | 2.51 | 21.5 | 98.0 | 54.0 | 31.1 | 4.24 | 54.8 | 2.08 | 55.2 | 2.44 | -0.07 |

Per name (top 8 and bottom 4 of 30; full table on the artifact page):

| 종목 | PnL % | 비중 % | 롱 PnL % | 숏 PnL % | 평균 abs(w) % | 종목 Sharpe | 데이터 봉 |
|---|---|---|---|---|---|---|---|
| ZEC | 35.1 | 25.0 | 30.8 | 4.3 | 4.5 | 1.93 | 19201 |
| VVV | 27.5 | 19.0 | 25.9 | 1.6 | 3.8 | 1.52 | 16106 |
| HYPE | 12.6 | 9.0 | 15.0 | -2.4 | 3.2 | 1.28 | 15470 |
| PUMP | 12.4 | 9.0 | 5.6 | 6.8 | 2.8 | 0.94 | 14341 |
| DOGE | 11.0 | 8.0 | 11.2 | -0.2 | 2.8 | 1.3 | 19201 |
| XRP | 9.9 | 7.0 | 9.2 | 0.7 | 3.0 | 1.1 | 19201 |
| ARB | 7.8 | 6.0 | 2.1 | 5.7 | 2.7 | 0.97 | 19201 |
| SUI | 7.7 | 5.0 | 8.0 | -0.3 | 3.0 | 0.89 | 19201 |
| JUP | -3.2 | -2.0 | -5.2 | 2.0 | 3.4 | -0.32 | 19201 |
| TRX | -4.2 | -3.0 | -1.6 | -2.6 | 4.4 | -0.37 | 19201 |
| ZRO | -4.8 | -3.0 | -2.5 | -2.3 | 3.8 | -0.42 | 19201 |
| XMR | -7.4 | -5.0 | 0.8 | -8.1 | 4.4 | -0.71 | 19201 |

| 항목 | 값 |
|---|---|
| 상위 5종목 PnL 비중 % | 70 (ZEC 25%, VVV 19%, HYPE 9%, PUMP 9%, DOGE 8%) |
| PnL 양(+)인 종목 수 / 전체 | 21 / 30 |
| 양(+) PnL의 HHI (1/HHI = 유효 종목 수) | 0.098 (유효 10.2종목) |
| 상위 1% 봉의 PnL 비중 % | 145 |
| 상위 1% 봉 제외 시 Sharpe | -1.16 (기준 2.51) |
| 최고 5일 PnL 비중 % | 17 |
| 최악 5일 PnL 비중 % | -17 |
| 일 수익 왜도 / 봉 승률 % / 일 승률 % | 0.02 / 51 / 54 |
| 상위 종목 하나씩 제외한 Sharpe | ZEC 1.92, VVV 2.06, HYPE 2.30, PUMP 2.35, DOGE 2.38 |
| 짧은 히스토리 종목 제외 Sharpe (GRAM, HYPE, MON, PAXG, PUMP, VVV) | 1.44, 누적 78% |
| 평균 보유 종목 롱 / 숏, 평균 gross / net % | 12.4 / 15.6, 98 / -2.0 |

Extra exclusions: without ZEC and VVV Sharpe 1.46 (cumulative +79%); without the top 5 names
0.86 (+43%). Yearly top-3 share: 2024 XRP 31% / DOGE 25% / TRX 14%; 2025 ZEC 40% / PUMP 25% /
VVV 22%; 2026 VVV 28% / ZEC 19% / ARB 15%. Names with positive PnL per year: 15 / 16 / 20.

Reading:

- The long leg makes the money: +123% (Sharpe 1.65, MDD 35%) against +18% for the short leg
  (Sharpe 0.23, MDD 42%). The short leg's job is the hedge: its beta to the equal-weight
  universe is -0.48 against +0.42 for the long leg, so the book nets to -0.07. The short leg
  lost 15% in Q4 2024 (alt rally) and earned 30% in 2025.
- Concentration is high but not single-name: top 5 names carry 70% of PnL (ZEC 25%, VVV 19%),
  the effective number of positive contributors is 10, and 21 of 30 names are positive. Removing
  the best name leaves 1.92, the best two 1.46, the best five 0.86. The winners rotate by year
  (XRP/DOGE in 2024, ZEC/PUMP/VVV in 2025, VVV/ZEC/ARB in 2026), which is what a momentum
  factor should do, but the 2025-26 edge leans on newly listed, high-volatility names: dropping
  the six names with short histories (GRAM, HYPE, MON, PAXG, PUMP, VVV) leaves Sharpe 1.44.
- Tail dependence is as extreme as in the 48h trend note: the top 1% of bars hold 145% of PnL
  and the Sharpe without them is -1.16; hit rates are 51% per bar and 54% per day, daily skew
  0.02. Best and worst 5 days are symmetric (±17%). This is a trend book, paid in bursts.
- Honest Sharpe range for sizing: 1.4-1.5 (ex top-2 names or ex short-history names) rather
  than 2.5, with the long leg as the engine and the short leg as insurance.

## Panel v2 re-run (2026-12-08)

The integration session replaced the panel: PAXG (tokenised gold) out, STRK in, 1h bars extended
to 2026-12-08 06:00 UTC. Every run above was repeated on the new panel. Sharpe moved by 0.16 on
average (max 0.9, on the thin B variants); no conclusion changes. The sections above keep the
panel-v1 numbers; the tables below are the panel-v2 numbers that the artifact page now shows.

Variant A z, market neutral:

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|
| A z 12/48 중립 | 1.91 | 1.27 | 50.8 | 240.0 | 5.81 | 21.0 | 2.34 / 2.41 / 1.13 |
| A z 12/96 중립 | 1.82 | 1.42 | 50.2 | 158.0 | 8.69 | 27.0 | 2.50 / 1.64 / 1.86 |
| A z 12/168 중립 | 2.22 | 1.93 | 60.1 | 117.0 | 14.11 | 29.0 | 2.96 / 2.26 / 1.97 |
| A z 12/336 중립 | 2.58 | 2.35 | 70.3 | 80.0 | 24.19 | 21.0 | 4.45 / 2.19 / 2.52 |
| A z 24/48 중립 | 1.37 | 0.84 | 37.4 | 207.0 | 4.94 | 41.0 | 1.63 / 2.35 / 0.01 |
| A z 24/96 중립 | 1.45 | 1.21 | 41.4 | 117.0 | 9.68 | 27.0 | 2.61 / 1.31 / 1.29 |
| A z 24/168 중립 | 2.16 | 1.97 | 58.0 | 85.0 | 18.78 | 25.0 | 3.03 / 2.08 / 2.00 |
| A z 24/336 중립 | 2.43 | 2.28 | 65.7 | 57.0 | 31.52 | 19.0 | 4.80 / 1.78 / 2.54 |
| A z 48/96 중립 | 0.88 | 0.63 | 25.1 | 99.0 | 6.94 | 41.0 | 3.21 / -0.34 / 1.92 |
| A z 48/168 중립 | 1.73 | 1.53 | 45.8 | 64.0 | 19.56 | 31.0 | 2.95 / 0.77 / 2.58 |
| A z 48/336 중립 | 2.09 | 1.95 | 55.9 | 41.0 | 37.15 | 21.0 | 4.84 / 0.99 / 2.64 |
| A z 12/240 중립 | 2.38 | 2.13 | 64.4 | 97.0 | 18.21 | 24.0 | 3.37 / 2.36 / 2.13 |
| A z 24/240 중립 | 2.35 | 2.21 | 63.1 | 70.0 | 24.83 | 21.0 | 3.58 / 2.11 / 2.28 |
| A z 1/336 중립 | 2.28 | 1.51 | 63.1 | 270.0 | 6.39 | 22.0 | 4.12 / 2.06 / 2.03 |

Robustness of 12/336 neutral:

| 설정 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 연도별 Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|
| 48h 추세추종 방향성 (비교) | 1.17 | 0.9 | 86.7 | 302.0 | 7.85 | 52.0 | 2.34 / 1.24 / 0.64 |
| 48h 추세추종 중립 (비교) | 0.59 | -0.28 | 23.3 | 464.0 | 1.38 | 75.0 | -1.70 / 2.21 / -0.76 |
| 12/336 기준 | 2.58 | 2.35 | 70.3 | 80.0 | 24.19 | 21.0 | 4.45 / 2.19 / 2.52 |
| 12/240 | 2.38 | 2.13 | 64.4 | 97.0 | 18.21 | 24.0 | 3.37 / 2.36 / 2.13 |
| 12/504 | 2.63 | 2.4 | 71.9 | 64.0 | 30.99 | 15.0 | 2.29 / 2.57 / 2.79 |
| 12/720 | 2.85 | 2.67 | 76.8 | 52.0 | 40.14 | 17.0 | 3.08 / 2.82 / 2.84 |
| 24/240 | 2.35 | 2.21 | 63.1 | 70.0 | 24.83 | 21.0 | 3.58 / 2.11 / 2.28 |
| 24/504 | 2.41 | 2.23 | 65.8 | 45.0 | 39.7 | 16.0 | 2.28 / 2.18 / 2.70 |
| 24/720 | 2.7 | 2.54 | 72.1 | 37.0 | 52.72 | 18.0 | 3.19 / 2.59 / 2.73 |
| delay 1봉 | 2.59 | 2.37 | 70.3 | 80.0 | 24.18 | 21.0 | 4.43 / 2.16 / 2.58 |
| 리밸런스 4h | 2.59 | 2.39 | 70.2 | 75.0 | 25.76 | 20.0 | 4.48 / 2.12 / 2.61 |
| rank 가중 | 3.11 | 2.69 | 65.8 | 101.0 | 17.86 | 18.0 | 5.04 / 2.80 / 2.88 |
| 유니버스 20 | 2.76 | 2.31 | 81.9 | 162.0 | 13.86 | 20.0 | 4.82 / 2.61 / 2.38 |
| 가격 나눔 (MA차/MA_L) | 1.57 | 1.47 | 48.3 | 60.0 | 21.94 | 32.0 | 1.39 / 1.29 / 1.97 |
| 단순 336h 모멘텀 close/close_336 - 1 | 1.37 | 0.94 | 42.2 | 171.0 | 6.75 | 27.0 | 0.76 / 0.90 / 2.07 |
| S=1 (close-MA_L)/std | 2.28 | 1.51 | 63.1 | 270.0 | 6.39 | 22.0 | 4.12 / 2.06 / 2.03 |

Event study, market-adjusted forward return by time since cross and gap size (bps):

| S/L | 구간 | 시장조정 24h bps | t 24h | 시장조정 96h bps | t 96h |
|---|---|---|---|---|---|
| 24/96 | 교차 후 0-12h | 3.5 | 2.9 | 6.8 | 2.7 |
| 24/96 | 교차 후 12-48h | 8.3 | 10.4 | 11.9 | 7.3 |
| 24/96 | 교차 후 48-168h | 3.7 | 4.8 | 9.3 | 6.1 |
| 24/96 | 교차 후 168h 이상 | -2.1 | -1.1 | 26.7 | 7.4 |
| 24/96 | abs(z) 하위 1/3 | 2.0 | 2.3 | 0.4 | 0.2 |
| 24/96 | abs(z) 중위 1/3 | 5.3 | 6.9 | 11.1 | 7.1 |
| 24/96 | abs(z) 상위 1/3 | 6.7 | 7.6 | 18.3 | 10.5 |
| 12/336 | 교차 후 0-12h | 1.5 | 1.0 | 7.0 | 2.2 |
| 12/336 | 교차 후 12-48h | 14.8 | 12.5 | 16.4 | 7.2 |
| 12/336 | 교차 후 48-168h | 8.4 | 10.2 | 36.0 | 21.7 |
| 12/336 | 교차 후 168h 이상 | 7.5 | 9.7 | 25.7 | 16.4 |
| 12/336 | abs(z) 하위 1/3 | 3.8 | 4.5 | 10.9 | 6.3 |
| 12/336 | abs(z) 중위 1/3 | 11.4 | 15.3 | 32.2 | 20.9 |
| 12/336 | abs(z) 상위 1/3 | 11.0 | 12.3 | 35.6 | 20.2 |

Noise floors, 12/336 neutral (dropping small-|z| names still loses at every threshold):

| 노이즈 처리 | Sharpe 0bp | Sharpe 2bp | turn/일 % | MDD % |
|---|---|---|---|---|
| 기준 A z (데드존 없음) | 2.58 | 2.35 | 80.0 | 21.0 |
| 하드 컷: abs(z) <= 0.25 종목 제외 | 2.18 | 1.81 | 147.0 | 24.0 |
| 소프트 임계: sign(z)(abs(z) - 0.25), 이하 제외 | 2.2 | 1.8 | 151.0 | 24.0 |
| abs(z) > 0.25 종목만 sign | 1.43 | 1.28 | 111.0 | 31.0 |
| 하드 컷: abs(z) <= 0.5 종목 제외 | 1.8 | 1.4 | 173.0 | 31.0 |
| 소프트 임계: sign(z)(abs(z) - 0.5), 이하 제외 | 1.82 | 1.35 | 185.0 | 28.0 |
| abs(z) > 0.5 종목만 sign | 1.33 | 1.15 | 128.0 | 38.0 |
| 하드 컷: abs(z) <= 0.75 종목 제외 | 1.52 | 1.08 | 221.0 | 34.0 |
| 소프트 임계: sign(z)(abs(z) - 0.75), 이하 제외 | 1.7 | 1.17 | 242.0 | 26.0 |
| abs(z) > 0.75 종목만 sign | 0.64 | 0.4 | 149.0 | 39.0 |
| 하드 컷: abs(z) <= 1.0 종목 제외 | 1.4 | 0.88 | 302.0 | 37.0 |
| 소프트 임계: sign(z)(abs(z) - 1.0), 이하 제외 | 1.14 | 0.54 | 321.0 | 32.0 |
| abs(z) > 1.0 종목만 sign | 0.91 | 0.63 | 175.0 | 29.0 |
| 하드 컷: abs(z) <= 1.5 종목 제외 | 0.31 | -0.28 | 418.0 | 90.0 |
| 소프트 임계: sign(z)(abs(z) - 1.5), 이하 제외 | 0.24 | -0.36 | 422.0 | 76.0 |
| abs(z) > 1.5 종목만 sign | 0.39 | 0.12 | 139.0 | 44.0 |
| 횡단면 abs(z) 상위 50%만 | 0.51 | 0.02 | 245.0 | 48.0 |
| 횡단면 abs(z) 상위 1/3만 | 0.54 | 0.03 | 282.0 | 49.0 |
| --min-signal 0.25 (조용한 종목은 보유 유지) | 2.43 | 2.11 | 98.0 | 19.0 |
| --min-signal 0.5 (조용한 종목은 보유 유지) | 2.17 | 1.84 | 101.0 | 22.0 |
| --min-signal 1.0 (조용한 종목은 보유 유지) | 1.45 | 1.23 | 112.0 | 42.0 |
| hump 0.05 (작은 변화 무시) | 2.56 | 2.24 | 114.0 | 21.0 |
| hump 0.1 (작은 변화 무시) | 2.59 | 2.21 | 137.0 | 21.0 |
| hump 0.2 (작은 변화 무시) | 2.62 | 2.19 | 145.0 | 21.0 |
| --min-signal-change 0.1 (신호 변화 작으면 리밸런스 생략) | 2.66 | 2.45 | 73.0 | 20.0 |
| --min-signal-change 0.25 (신호 변화 작으면 리밸런스 생략) | 2.52 | 2.34 | 61.0 | 19.0 |

Smoothing, selected (C = fade after cross; 24/96 C is 2.4-2.5 on v2 but 1.8-1.9 after 2 bps):

| S/L | 스무딩 | Sharpe 0bp | Sharpe 2bp | turn/일 % | MDD % |
|---|---|---|---|---|---|
| 12/48 | 기준 A z (스무딩 없음) | 1.91 | 1.27 | 240.0 | 21.0 |
| 12/48 | 신호 감쇠 decay 168봉 | 1.29 | 1.14 | 56.0 | 38.0 |
| 12/48 | C: sign × 교차 후 선형 감쇠 48봉 | 1.57 | 0.43 | 421.0 | 24.0 |
| 12/48 | C: sign × 교차 후 선형 감쇠 96봉 | 2.08 | 0.95 | 369.0 | 18.0 |
| 12/48 | C: sign × 교차 후 선형 감쇠 336봉 | 1.88 | 0.85 | 332.0 | 19.0 |
| 24/96 | 기준 A z (스무딩 없음) | 1.45 | 1.21 | 117.0 | 27.0 |
| 24/96 | 신호 감쇠 decay 168봉 | 1.4 | 1.28 | 40.0 | 33.0 |
| 24/96 | C: sign × 교차 후 선형 감쇠 48봉 | 2.45 | 1.79 | 275.0 | 20.0 |
| 24/96 | C: sign × 교차 후 선형 감쇠 96봉 | 2.52 | 1.9 | 226.0 | 20.0 |
| 24/96 | C: sign × 교차 후 선형 감쇠 336봉 | 2.38 | 1.83 | 185.0 | 16.0 |
| 12/336 | 기준 A z (스무딩 없음) | 2.58 | 2.35 | 80.0 | 21.0 |
| 12/336 | 신호 감쇠 decay 168봉 | 1.85 | 1.75 | 24.0 | 25.0 |
| 12/336 | C: sign × 교차 후 선형 감쇠 48봉 | 0.55 | 0.08 | 242.0 | 47.0 |
| 12/336 | C: sign × 교차 후 선형 감쇠 96봉 | 1.24 | 0.76 | 191.0 | 45.0 |
| 12/336 | C: sign × 교차 후 선형 감쇠 336봉 | 2.49 | 2.06 | 131.0 | 25.0 |

Leg split, 12/336 neutral:

| 레그 | 누적 PnL % | 연수익 % | Sharpe | MDD % | 평균 노출 % | 일 승률 % | 2024 누적 % | 2024 Sharpe | 2025 누적 % | 2025 Sharpe | 2026 누적 % | 2026 Sharpe | 동일가중 롱 베타 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 롱 레그 | 125.9 | 57.0 | 1.56 | 37.9 | 48.0 | 52.0 | 44.7 | 3.87 | 27.3 | 0.82 | 53.9 | 1.5 | 0.43 |
| 숏 레그 | 26.7 | 12.1 | 0.32 | 44.2 | 50.0 | 49.0 | -14.8 | -1.48 | 33.8 | 0.81 | 7.6 | 0.24 | -0.49 |
| 합계 | 152.6 | 69.1 | 2.57 | 20.8 | 98.0 | 54.0 | 30.0 | 4.13 | 61.1 | 2.29 | 61.5 | 2.41 | -0.05 |

Concentration, 12/336 neutral (STRK takes PAXG's slot and is the third contributor):

| 항목 | 값 |
|---|---|
| 상위 5종목 PnL 비중 % | 71 (ZEC 23%, VVV 19%, STRK 13%, PUMP 8%, HYPE 8%) |
| PnL 양(+)인 종목 수 / 전체 | 21 / 30 |
| 양(+) PnL의 HHI (1/HHI = 유효 종목 수) | 0.095 (유효 10.5종목) |
| 상위 1% 봉의 PnL 비중 % | 141 |
| 상위 1% 봉 제외 시 Sharpe | -1.07 (기준 2.57) |
| 최고 5일 PnL 비중 % | 16 |
| 최악 5일 PnL 비중 % | -16 |
| 일 수익 왜도 / 봉 승률 % / 일 승률 % | 0.07 / 51 / 54 |
| 상위 종목 하나씩 제외한 Sharpe | ZEC 2.03, VVV 2.13, STRK 2.36, PUMP 2.42, HYPE 2.38 |
| 짧은 히스토리 종목 제외 Sharpe (GRAM, HYPE, MON, PUMP, VVV) | 1.60, 누적 91% |
| 평균 보유 종목 롱 / 숏, 평균 gross / net % | 12.4 / 15.9, 98 / -2.6 |

| 종목 | PnL % | 비중 % | 롱 PnL % | 숏 PnL % | 종목 Sharpe | 데이터 봉 |
|---|---|---|---|---|---|---|
| ZEC | 34.8 | 23.0 | 31.1 | 3.7 | 1.86 | 19366 |
| VVV | 28.4 | 19.0 | 27.1 | 1.4 | 1.53 | 16271 |
| STRK | 19.9 | 13.0 | 12.9 | 6.9 | 1.01 | 19366 |
| PUMP | 12.6 | 8.0 | 5.0 | 7.6 | 0.91 | 14506 |
| HYPE | 11.9 | 8.0 | 15.3 | -3.4 | 1.17 | 15635 |
| XRP | 9.6 | 6.0 | 8.5 | 1.1 | 1.04 | 19366 |
| DOGE | 9.2 | 6.0 | 10.1 | -0.9 | 1.09 | 19366 |
| SUI | 7.4 | 5.0 | 7.7 | -0.2 | 0.86 | 19366 |

Without ZEC and VVV: Sharpe 1.57 (+89%); without the top 5: 0.87 (+45%). Yearly top-3: 2024
XRP 31% / DOGE 24% / TRX 15%; 2025 ZEC 38% / PUMP 24% / VVV 20%; 2026 VVV 26% / STRK 22% / ZEC 15%.

Reading: the baseline is 2.58 (2 bps 2.35) instead of 2.48 / 2.29, 12/720 is 2.85, rank(z)
3.11. Long leg +126% (Sharpe 1.56), short leg +27% (0.32), beta hedge intact (-0.05). Top 5
names 71%, ex-top-2 Sharpe 1.57, ex short-history names 1.60: the sizing range stays 1.5-1.6.

## Artifact

https://claude.ai/artifact/QKvTBBz2o4tgeTDyq8Hrde (event study, A/B/C sweeps, smoothing, noise floors, leg split, per-name concentration, robustness; runs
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

1. Drawdown episodes and regime split (BTC up/down, dispersion) for A z 12/336 and 12/720.
2. Correlation of its PnL with the existing notes (`reversal-24h-trend`, `trend-shock`,
   `major-minor`) via `wq-bt corr`.
3. Variant C (weight decaying after the cross) only if the user still wants the cross framing;
   the event study says the weight should grow with the gap, not shrink.

