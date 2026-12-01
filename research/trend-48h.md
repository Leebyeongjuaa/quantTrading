# Alpha note: 48h linear trend following

Status: research, weak as a neutral alpha; directional version is a market-timing book (not beta, see deep-dive). Last updated 2026-12-01.

## Signal

`keep_if(ts_slope(log(close), 48), ts_r2(log(close), 48) >= R2 && abs(ts_resid_z(log(close), 48)) < 2)`

- Slope of the OLS line through the last 48 hourly log closes (log return per bar).
- Confidence filter: names whose fit has R² below `R2` are dropped (NaN → out of the book,
  weight 0). Outlier filter: a name whose latest close sits more than 2σ (residual std) from its
  line is dropped for that bar.
- Dropping names re-scales the rest of the book, so every entry/exit from the filters is a
  trade: the filters raise turnover from 157% to 600-1000%/day.

## Results (1h panel, 26 months, delay 0, cost 0)

Market neutral (long strongest trends / short weakest):

| variant | Sharpe | turnover/day | margin | max DD | 2 bps Sharpe |
|---|---|---|---|---|---|
| slope48, no filters | 0.48 | 157% | 2.52 | 54% | 0.10 |
| R² ≥ 0.3 | 0.51 | 455% | 1.17 | 68% | -0.36 |
| R² ≥ 0.5 + outlier | 0.10 | 992% | 0.14 | 83% | -1.35 |
| R² ≥ 0.85 + outlier | 0.21 | 400% | 0.48 | 41% | -0.67 |
| 24h / 96h / 168h (R² ≥ 0.5 + outlier) | -0.19 / 0.24 / 0.01 | | | | |

Directional (no neutralization; long up-trends, short down-trends):

| variant | Sharpe | annual return | turnover/day | margin | max DD | 2 bps Sharpe | yearly Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|
| slope48, no filters | 0.94 | +61% | 158% | 10.6 | 53% | 0.76 | |
| R² ≥ 0.3 | 1.26 | +91% | 302% | 8.3 | 56% | 0.95 | 2.77 / 1.22 / 0.68 |
| R² ≥ 0.85 + outlier | 1.19 | +101% | 543% | 5.1 | 61% | 0.72 | 2.02 / 1.30 / 0.79 |
| R² ≥ 0.5 + outlier | 0.76 | +65% | 827% | 2.2 | 90% | 0.05 | |
| equal-weight long benchmark | 0.52 | +36% | 1% | | 78% | | 2.96 / -0.24 / 0.45 |

## Reading

- Cross-sectional 48h momentum in this universe is close to zero (Sharpe 0.1-0.5) with 50-80%
  drawdowns; reversing the sign is equally bad. There is no 2-day trend edge between names.
- The directional version works only because it is long crypto during up-moves: Sharpe 1.26
  with a 56% drawdown, decaying 2.8 → 1.2 → 0.7 by year. It beats equal-weight long (0.52),
  so the slope filter adds timing value, but it is not market neutral and the 2025 number is
  one bull run.
- The 2σ outlier filter hurts everywhere. Large residuals are where trend PnL is made; removing
  them removes the signal. R² ≥ 0.85 keeps only ~1-2 names at a time (avg 0.8 long / 0.8 short).
- Filters that drop names create turnover through re-scaling; a version that holds a dropped
  name's weight at zero without re-scaling would trade less (not implemented).

## Artifact

https://claude.ai/artifact/RCwgarDDUK6pGN5UVaVtuE (directional R² 0.3 / no filter / R² 0.5 + 2σ,
neutral R² 0.3, equal-weight long benchmark).

## Verdict

Not a tradeable neutral alpha at 48h. If a directional trend sleeve is wanted, use the plain
slope with a mild R² floor (0.3) and accept beta-sized drawdowns; test longer horizons on daily
bars where crypto trend effects are better documented.

## Deep-dive artifact

https://claude.ai/artifact/V58QNfW9Yohy6uJ9c29quS (built with `tools/wq-report/build.py --intro/--table`; sweep runs under the session scratchpad `analysis/trend48/runs`)

Directional R² ≥ 0.3 baseline, 1h panel, 26 months, delay 0, cost 0 unless stated. Sharpe at
2 bps is recomputed from daily PnL minus turnover × cost.

Window (R² ≥ 0.3, directional):

| 창 (R²≥0.3, 방향성) | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| 24h | 0.65 | 0.10 | 47 | 542 | 2.36 | 67 | 1.08 | 8.3/8.8 |
| 48h (기준) | 1.26 | 1.00 | 91 | 302 | 8.27 | 56 | 1.18 | 8.2/8.8 |
| 96h | -0.16 | -0.36 | -12 | 168 | -1.90 | 110 | -1.08 | 8.1/9.1 |
| 168h | 0.48 | 0.42 | 35 | 100 | 9.56 | 71 | -5.26 | 7.7/9.2 |

R² filter and 2σ outlier exclusion (48h, directional):

| R² 필터 (48h, 방향성) | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| R² 0 (필터 없음) | 0.94 | 0.81 | 61 | 158 | 11 | 53 | 0.51 | 13.6/14.4 |
| R² 0.2 | 1.08 | 0.86 | 75 | 244 | 8.40 | 55 | 0.60 | 9.3/10.1 |
| R² 0.3 (기준) | 1.26 | 1.00 | 91 | 302 | 8.27 | 56 | 1.18 | 8.2/8.8 |
| R² 0.5 | 1.31 | 1.00 | 107 | 412 | 7.14 | 64 | 3.70 | 5.8/6.3 |
| R² 0.7 | 0.87 | 0.51 | 83 | 504 | 4.49 | 99 | 5.07 | 3.1/3.3 |
| R² 0.3 + 2σ 제외 | 0.91 | 0.19 | 69 | 749 | 2.52 | 53 | 1.58 | 7.1/7.7 |
| R² 0.5 + 2σ 제외 | 0.76 | 0.06 | 65 | 827 | 2.15 | 90 | 3.69 | 5.1/5.5 |

Structure:

| 구조 변형 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| 방향성 R²0.3 (기준) | 1.26 | 1.00 | 91 | 302 | 8.27 | 56 | 1.18 | 8.2/8.8 |
| 시장중립 R²0.3 | 0.51 | -0.38 | 19 | 455 | 1.17 | 68 | -6.55 | 7.8/9.2 |
| 시장중립 필터 없음 | 0.48 | 0.11 | 14 | 157 | 2.52 | 54 | -4.44 | 13.0/15.5 |
| 동일가중 롱 벤치마크 | 0.52 | 0.54 | 36 | 0.21 | 4663 | 78 | 100 | 28.5/0.0 |
| 리밸런스 4h | 1.33 | 1.13 | 94 | 235 | 11 | 55 | 1.24 | 7.8/8.4 |
| 리밸런스 1d | 0.69 | 0.57 | 41 | 136 | 8.36 | 59 | 0.35 | 5.5/6.1 |
| delay 1봉 | 1.37 | 1.14 | 100 | 302 | 9.06 | 52 | 1.18 | 8.2/8.8 |

Universe size:

| 유니버스 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| 30 (기준) | 1.26 | 1.00 | 91 | 302 | 8.27 | 56 | 1.18 | 8.2/8.8 |
| 20 동적 | 1.45 | 1.13 | 112 | 384 | 7.96 | 63 | 4.22 | 6.1/6.2 |
| 20 정적 | 1.05 | 0.72 | 78 | 342 | 6.25 | 63 | 0.08 | 5.8/6.4 |
| 10 동적 | 1.36 | 1.13 | 127 | 366 | 9.47 | 76 | 11 | 3.2/2.9 |
| 10 정적 | 2.05 | 1.77 | 158 | 328 | 13 | 36 | 1.53 | 2.9/3.2 |

Beta decomposition of daily PnL:

| 회귀 대상 | beta | alpha (연, %) | R² | 설명되는 수익 비중 % |
|---|---|---|---|---|
| 동일가중 롱 벤치마크 일 PnL | -0.10 | 94 | 0.01 | -4 |
| BTC 일 수익률 | -0.21 | 94 | 0.02 | -0 |

Regimes (daily PnL of the baseline):

| 구간 | 일수 | 평균 일수익 % | Sharpe | 일 승률 % | 누적 % |
|---|---|---|---|---|---|
| BTC 당일 상승 | 402 | -0.16 | -0.86 | 47 | -63 |
| BTC 당일 하락 | 397 | 0.66 | 3.44 | 58 | 264 |
| BTC 당일 +2% 이상 | 112 | -0.26 | -1.00 | 46 | -29 |
| BTC 당일 -2% 이하 | 116 | 1.20 | 4.45 | 62 | 139 |
| BTC 7일 추세 상승 (전일까지) | 404 | 0.50 | 2.93 | 57 | 201 |
| BTC 7일 추세 하락 (전일까지) | 389 | -0.02 | -0.09 | 47 | -8 |
| 종목간 분산 하위 1/3 | 266 | -0.33 | -2.85 | 41 | -88 |
| 분산 중위 1/3 | 267 | -0.12 | -0.68 | 54 | -33 |
| 분산 상위 1/3 | 266 | 1.21 | 5.12 | 62 | 322 |

Concentration and leg split:

| 항목 | 값 |
|---|---|
| 상위 5종목 PnL 비중 % | 80 (VVV 25%, ZEC 20%, WLD 16%, JUP 10%, XRP 9%) |
| 상위 1% 봉의 PnL 비중 % | 302 |
| 최고 5일의 PnL 비중 % | 39 |
| 상위 1% 봉 제외 시 Sharpe | -2.73 |
| 평균 보유 종목 롱/숏 | 8.2 / 8.8 |
| 평균 gross / net % | 100 / 1 |
| 일 승률 % | 52 |
| 봉 승률 % (PnL≠0) | 51 |
| 일 수익 왜도 | 0.42 |
| 롱 레그 누적 / Sharpe | +179% / 1.56 |
| 숏 레그 누적 / Sharpe | +21% / 0.18 |
| 순노출 분포 (봉 기준) | +30% 초과 44%, -30% 미만 43%, ±10% 이내 4% (표준편차 78%) |
| 연도별 롱/숏 레그 누적 | 2024 +78/-12 · 2025 +57/+40 · 2026 +44/-8 |
| 평균 보유 기간 (같은 방향 유지) | 31봉 (중앙값 27시간) |

Largest drawdowns:

| 순위 | 시작(고점) | 저점 | 회복 | 깊이 % | 기간(일) | 저점까지 BTC % | 구간 BTC % |
|---|---|---|---|---|---|---|---|
| 1 | 2026-08-23 | 2026-11-07 | 미회복 | 52.9 | 93 | -2 | -21 |
| 2 | 2025-06-29 | 2025-09-05 | 2025-11-01 | 37.0 | 125 | +3 | +2 |
| 3 | 2026-03-22 | 2026-05-01 | 2026-06-01 | 35.0 | 71 | +11 | +7 |

Findings:

- Correction to the reading above: the directional book is **not** long beta. Average net
  exposure is 1%, beta to the equal-weight long benchmark is -0.10 (R² 0.01) and to BTC -0.21
  (R² 0.02). What it is instead is a market-timing book: net exposure exceeds +30% on 44% of
  bars and -30% on 43%, following whichever way the universe is trending. The long leg makes
  the money (+179%, Sharpe 1.56); the short leg is flat (+21%, Sharpe 0.18).
- It pays on BTC-down days (Sharpe 3.4; BTC ≤ -2%: +1.2%/day) and on high-dispersion days
  (top tercile Sharpe 5.1, bottom tercile -2.9); it loses on BTC-up days (-0.9) when weak alts
  squeeze. A rising 7-day BTC trend (2.9) beats a falling one (-0.1).
- Tail dependence is extreme: the top 1% of bars hold 302% of total PnL and the best 5 days
  39%; without the top 1% of bars the Sharpe is -2.7. Hit rates are 52% daily / 51% per bar.
- Slow signal: delay 1 bar (1.37) and 4h rebalancing (1.33, turnover 235%) beat the baseline;
  1d rebalancing is too slow (0.69). Costs barely matter (margin 8.3 bps).
- Window sensitivity is the main warning: 24h 0.65, 48h 1.26, 96h -0.16, 168h 0.48. A result
  that does not survive the neighbouring windows should be discounted as sample fit. R² 0.3-0.5
  is a plateau; the 2σ exclusion hurts at every R².
- Universe 10 static (2.05) is a handful of names and not trusted; 20 dynamic (1.45) is in line.
- The three largest drawdowns (53% unrecovered from 2026-08-23, 37%, 35%) all happened while
  BTC was flat to mildly up: the strategy loses to the absence of trend, not to its direction.
- Yearly Sharpe 3.0 / 1.25 / 0.73 (2024 is 3.5 months) keeps decaying.
