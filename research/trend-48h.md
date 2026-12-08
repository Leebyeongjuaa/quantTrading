# Alpha note: 48h linear trend following

Status: research, weak as a neutral alpha; directional version is a market-timing book (not beta, see deep-dive). Last updated 2026-12-08 (recomputed on the crypto-only panel: PAXG → STRK, data to 2026-12-08 06:00 UTC).

## Signal

`keep_if(ts_slope(log(close), 48), ts_r2(log(close), 48) >= R2 && abs(ts_resid_z(log(close), 48)) < 2)`

- Slope of the OLS line through the last 48 hourly log closes (log return per bar).
- Confidence filter: names whose fit has R² below `R2` are dropped (NaN → out of the book,
  weight 0). Outlier filter: a name whose latest close sits more than 2σ (residual std) from its
  line is dropped for that bar.
- Dropping names re-scales the rest of the book, so every entry/exit from the filters is a
  trade: the filters raise turnover from 157% to 450-800%/day.

## Baseline

`wq-bt run "keep_if(ts_slope(log(close), 48), ts_r2(log(close), 48) >= 0.3)" --data-dir data/crypto30_long --delay 0 --decay 0 --neutralization none`
(truncation 0.1, book 1,000,000, cost 0). 1h panel, 30 crypto names, 2024-09-24 .. 2026-12-08.

| | Sharpe | annual return | turnover/day | margin | max DD | 2 bps Sharpe | yearly Sharpe 24/25/26 |
|---|---|---|---|---|---|---|---|
| directional R² ≥ 0.3 (baseline) | 1.17 | +87% | 302% | 7.85 | 52% | 0.90 | 2.34 / 1.24 / 0.64 |
| equal-weight long benchmark | 0.33 | +24% | 0% | | 83% | 0.34 | 2.71 / -0.28 / 0.18 |

Previous panel (with PAXG, data to 2026-11-24): 1.26 / 1.00 at 2 bps, benchmark 0.52. The two
extra weeks (BTC -20%) cost the strategy -10% of book and the benchmark more.

## Reading

- Cross-sectional 48h momentum in this universe is close to zero (market-neutral Sharpe 0.6,
  2 bps -0.3 to 0.2) with 50-75% drawdowns; reversing the sign is equally bad. There is no 2-day
  trend edge between names.
- The directional version works because it times the market: Sharpe 1.17 with a 52% drawdown,
  decaying 2.3 → 1.2 → 0.6 by year. It beats equal-weight long (0.33), but the 2025 number is
  one bull run and the 2026 number includes a 44% unrecovered drawdown.
- The 2σ outlier filter hurts everywhere. Large residuals are where trend PnL is made; removing
  them removes the signal.
- Filters that drop names create turnover through re-scaling; a version that holds a dropped
  name's weight at zero without re-scaling would trade less (not implemented).

## Artifact

https://claude.ai/artifact/RCwgarDDUK6pGN5UVaVtuE (first comparison page, previous panel:
directional R² 0.3 / no filter / R² 0.5 + 2σ, neutral R² 0.3, equal-weight long benchmark).

## Verdict

Not a tradeable neutral alpha at 48h. If a directional trend sleeve is wanted, use the plain
slope with a mild R² floor (0.3), rebalance every 4h or execute one bar late, and accept 50%
drawdowns and extreme tail dependence. The jagged window curve (36h 0.50, 48h 1.17, 60h 1.45,
72h 0.78) means the 48h result should be discounted as partly sample fit; test longer horizons
on daily bars where crypto trend effects are better documented.

## Deep-dive artifact

https://claude.ai/artifact/V58QNfW9Yohy6uJ9c29quS (built with `tools/wq-report/build.py --intro/--table`;
runs and the analysis script under the session scratchpad `analysis/trend48/`)

Directional R² ≥ 0.3 baseline, 1h panel, 2024-09-24 .. 2026-12-08, delay 0, cost 0 unless stated.
Sharpe at 1/2 bps is recomputed from daily PnL minus turnover × cost.

Window (R² ≥ 0.3, directional):

| 창 (R²≥0.3, 방향성) | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| 24h | 0.94 | 0.43 | 70 | 537 | 3.55 | 65 | 0.21 | 8.3/9.0 |
| 36h | 0.50 | 0.12 | 37 | 391 | 2.56 | 95 | 0.35 | 8.3/9.0 |
| 48h (기준) | 1.17 | 0.90 | 87 | 302 | 7.85 | 52 | -0.03 | 8.1/9.1 |
| 60h | 1.45 | 1.31 | 109 | 245 | 12.18 | 55 | -0.03 | 8.1/9.1 |
| 72h | 0.78 | 0.61 | 59 | 210 | 7.65 | 58 | -0.81 | 8.1/9.2 |
| 96h | -0.39 | -0.59 | -29 | 169 | -4.63 | 117 | -3.01 | 7.9/9.4 |
| 168h | 0.41 | 0.34 | 30 | 99 | 8.25 | 77 | -7.41 | 7.5/9.5 |

R² filter and 2σ outlier exclusion (48h, directional):

| R² 필터 (48h, 방향성) | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| R² 0 (필터 없음) | 0.92 | 0.79 | 61 | 158 | 10.59 | 48 | -0.64 | 13.6/14.7 |
| R² 0.2 | 1.05 | 0.83 | 74 | 244 | 8.30 | 49 | -0.66 | 9.3/10.3 |
| R² 0.3 (기준) | 1.17 | 0.90 | 87 | 302 | 7.85 | 52 | -0.03 | 8.1/9.1 |
| R² 0.5 | 1.17 | 0.87 | 98 | 409 | 6.60 | 55 | 1.89 | 5.7/6.5 |
| R² 0.7 | 0.86 | 0.52 | 85 | 498 | 4.66 | 110 | 3.24 | 3.1/3.5 |
| R² 0.3 + 2σ 제외 | 0.76 | 0.06 | 59 | 747 | 2.16 | 57 | 0.31 | 7.1/7.9 |
| R² 0.5 + 2σ 제외 | 0.58 | -0.12 | 50 | 824 | 1.68 | 90 | 1.92 | 5.0/5.7 |

Structure:

| 구조 변형 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| 방향성 R²0.3 (기준) | 1.17 | 0.90 | 87 | 302 | 7.85 | 52 | -0.03 | 8.1/9.1 |
| 시장중립 R²0.3 | 0.59 | -0.28 | 23 | 464 | 1.38 | 75 | -6.28 | 7.9/9.3 |
| 시장중립 필터 없음 | 0.61 | 0.24 | 19 | 157 | 3.25 | 53 | -4.39 | 13.1/15.7 |
| 동일가중 롱 벤치마크 | 0.33 | 0.34 | 24 | 0.2 | 3275 | 83 | 100 | 28.8/0.0 |
| 리밸런스 4h | 1.21 | 1.00 | 88 | 236 | 10.16 | 46 | 0.02 | 7.7/8.7 |
| 리밸런스 1d | 0.57 | 0.45 | 35 | 136 | 7.05 | 52 | -0.83 | 5.5/6.3 |
| delay 1봉 | 1.22 | 0.97 | 91 | 302 | 8.25 | 51 | -0.03 | 8.1/9.1 |

Universe size:

| 유니버스 | Sharpe 0bp | Sharpe 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 순노출 % | 종목 L/S |
|---|---|---|---|---|---|---|---|---|
| 30 (기준) | 1.17 | 0.90 | 87 | 302 | 7.85 | 52 | -0.03 | 8.1/9.1 |
| 20 동적 | 1.34 | 1.04 | 105 | 383 | 7.52 | 55 | 3.19 | 6.0/6.3 |
| 20 정적 | 0.99 | 0.69 | 77 | 339 | 6.24 | 66 | -1.30 | 5.6/6.5 |
| 10 동적 | 1.12 | 0.90 | 107 | 369 | 7.96 | 92 | 8.82 | 3.2/3.0 |
| 10 정적 | 2.08 | 1.85 | 164 | 321 | 13.94 | 38 | -0.30 | 2.9/3.2 |

Static sets on this panel: 10 = AAVE BNB BTC DOGE ETH SOL SUI TAO WLD XRP; 20 adds ARB AVAX ENA
LINK LTC NEAR ONDO STRK UNI ZRO.

Beta decomposition of daily PnL:

| 회귀 대상 | beta | alpha (연, %) | R² | 설명되는 수익 비중 % |
|---|---|---|---|---|
| 동일가중 롱 벤치마크 일 PnL | -0.12 | 89 | 0.01 | -3 |
| BTC 일 수익률 | -0.24 | 86 | 0.02 | 1 |

Regimes (daily PnL of the baseline):

| 구간 | 일수 | 평균 일수익 % | Sharpe | 일 승률 % | 누적 % |
|---|---|---|---|---|---|
| BTC 당일 상승 | 404 | -0.12 | -0.63 | 48 | -48 |
| BTC 당일 하락 | 402 | 0.60 | 2.95 | 58 | 239 |
| BTC 당일 +2% 이상 | 115 | -0.33 | -1.24 | 45 | -38 |
| BTC 당일 -2% 이하 | 122 | 1.64 | 5.99 | 65 | 200 |
| BTC 7일 추세 상승 (전일까지) | 396 | 0.49 | 2.78 | 57 | 195 |
| BTC 7일 추세 하락 (전일까지) | 404 | -0.02 | -0.07 | 49 | -6 |
| 종목간 분산 하위 1/3 | 269 | -0.40 | -3.16 | 43 | -108 |
| 분산 중위 1/3 | 268 | -0.12 | -0.64 | 53 | -33 |
| 분산 상위 1/3 | 269 | 1.24 | 5.17 | 62 | 332 |

Concentration and leg split:

| 항목 | 값 |
|---|---|
| 상위 5종목 PnL 비중 % | 76 (VVV 23%, ZEC 19%, WLD 16%, XRP 10%, JUP 8%) |
| 상위 1% 봉의 PnL 비중 % | 324 |
| 최고 5일의 PnL 비중 % | 42 |
| 상위 1% 봉 제외 시 Sharpe | -2.93 |
| 평균 보유 종목 롱/숏 | 8.1 / 9.1 |
| 평균 gross / net % | 100 / 0 |
| 일 승률 % | 53 |
| 봉 승률 % (PnL≠0) | 51 |
| 일 수익 왜도 | 0.35 |
| 롱 레그 누적 / Sharpe | +147% / 1.26 |
| 숏 레그 누적 / Sharpe | +44% / 0.36 |
| 순노출 분포 (봉 기준) | +30% 초과 44%, -30% 미만 44%, ±10% 이내 4% (표준편차 79%) |
| 연도별 롱/숏 레그 누적 | 2024 +58/-6 · 2025 +61/+42 · 2026 +28/+9 |
| 평균 보유 기간 (같은 방향 유지) | 31봉 (중앙값 27시간) |

Largest drawdowns:

| 순위 | 시작(고점) | 저점 | 회복 | 깊이 % | 기간(일) | 저점까지 BTC % | 구간 BTC % |
|---|---|---|---|---|---|---|---|
| 1 | 2026-08-23 | 2026-11-26 | 미회복 (현재 -44%) | 47.3 | 107 | -22 | -39 |
| 2 | 2025-06-29 | 2025-09-05 | 2025-11-03 | 44.7 | 127 | +2 | -2 |
| 3 | 2026-03-22 | 2026-05-01 | 2026-06-03 | 39.6 | 73 | +15 | -5 |

Monthly, 2026-07 .. 2026-12 (strategy / BTC, %): -2.8/+7.3, +2.7/+24.9, -2.8/+6.4, -10.3/-7.2,
-16.8/-23.1, +1.3/-20.2. Daily mean net exposure in the last three weeks of November flipped
between -98% and +88% almost every day.

Findings:

- The directional book is **not** long beta. Average net exposure is 0%, beta to the
  equal-weight long benchmark is -0.12 (R² 0.01) and to BTC -0.24 (R² 0.02). It is a
  market-timing book: net exposure exceeds +30% on 44% of bars and -30% on 44%, following
  whichever way the universe is trending. The long leg makes most of the money (+147%, Sharpe
  1.26); the short leg is small (+44%, Sharpe 0.36).
- On average it pays on BTC-down days (Sharpe 3.0; BTC ≤ -2%: +1.6%/day, Sharpe 6.0) and on
  high-dispersion days (top tercile 5.2, bottom tercile -3.2); it loses on BTC-up days (-0.6)
  when weak alts squeeze. But the 2026-10/11 crash (BTC -30% in two months) cost -27%: daily
  reversals flipped the book between -98% and +88% net. The edge is in persistent trends, not in
  the direction of the move; a volatile crash is as hostile as a flat market.
- Tail dependence is extreme: the top 1% of bars hold 324% of total PnL and the best 5 days
  42%; without the top 1% of bars the Sharpe is -2.9. Hit rates are 53% daily / 51% per bar.
- Slow signal: delay 1 bar (1.22) and 4h rebalancing (1.21, turnover 236%, MDD 46%) beat the
  baseline; 1d rebalancing is too slow (0.57). Costs barely matter (margin 7.9 bps).
- Window sensitivity is the main warning and got worse with the finer ladder: 24h 0.94, 36h
  0.50, 48h 1.17, 60h 1.45, 72h 0.78, 96h -0.39, 168h 0.41. The curve is jagged rather than a
  plateau, so the 48h (or 60h) number is partly sample fit. R² 0.3 and 0.5 tie (1.17); the 2σ
  exclusion hurts at every R².
- Universe 10 static (2.08) is ten majors and not trusted; 10 dynamic has a 92% drawdown; 20
  dynamic (1.34) is in line with the baseline.
- Yearly Sharpe 2.3 / 1.2 / 0.6 (2024 is 3.5 months) keeps decaying.

Changes against the previous panel (PAXG instead of STRK, data to 2026-11-24): baseline 1.26 →
1.17 and 2026 Sharpe 0.73 → 0.64 (the extra two weeks lost 10% of book); benchmark 0.52 → 0.33;
R² 0.5 no longer beats 0.3 (1.31 → 1.17); 24h improved (0.65 → 0.94) and 96h worsened (-0.16 →
-0.39); the new 36h/60h/72h points show the window curve is jagged; the short leg doubled
(+21% → +44%) and the long leg shrank (+179% → +147%); drawdown 1 is now a crash episode (BTC
-39%) rather than a flat one. Conclusions are unchanged: directional timing book, cost
insensitive, window-fragile, tail-dependent, decaying.
