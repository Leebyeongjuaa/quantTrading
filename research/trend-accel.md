# Alpha note: trend acceleration add-on (pyramiding into a 48h trend)

Status: research, no edge from acceleration itself; the exit rule matters more than the entry.
Last updated 2026-12-02. Session branch `claude/analysis-trend-accel`.

## Idea

Base book = 48h directional trend following (`research/trend-48h.md`). When a name in the book
is accelerating in the trend direction, add to the position (pyramid). The opposite of
`research/trend-shock.md`, which buys counter-trend dips inside a trend.

```
P     = log(close)
base  = keep_if(ts_slope(P,48), ts_r2(P,48) >= 0.3)                      # directional, no neutralization
accel = ts_slope(P,12) * ts_slope(P,48) > 0 && abs(ts_slope(P,12)) > abs(ts_slope(P,48))
        && ts_resid_z(P,48) * ts_slope(P,48) > 0 && 0.5 <= abs(ts_resid_z(P,48)) < 2
alpha = base * (1 + k * accel)                     # k = 1: accelerating names at 2x weight
alpha = base * (1 + k * ts_max(accel, 12))         # slow exit: keep the add-on 12 bars after the flag clears
```

Add-on terms are written with `if_else`/multiplication, not `keep_if`: a false condition must
give 0, not NaN (NaN drops the name). Comparisons with NaN inputs return NaN, so a regime gate
built from a long window (e.g. 720 bars) drops the first 720 bars of the book; compare such runs
with a baseline masked over the same window.

Settings: 1h panel crypto30, 2024-09-22 .. 2026-12-01 (800 days, Binance backfill before Lighter
listing), delay 0, decay 0, truncation 0.1, book 1,000,000, cost 0. Sharpe from UTC-daily PnL;
1/2 bps columns subtract per-bar turnover x bps. Daily-aggregated Sharpe of the base is 1.19
(the trend-48h note's 1.26 is bar-level on a panel ending 2026-11-24).

## Results

### 1. Acceleration add-on, immediate exit

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 종목 L/S | 연도별 Sharpe |
|---|---|---|---|---|---|---|---|---|---|
| 기준 trend48(R²≥0.3, 방향성) | 1.19 | 1.03 | 0.87 | 82.13 | 302 | 7.45 | 99.67 | 8.1/8.9 |
| 가산A ×1.5 (k=0.5) | 1.23 | 1.03 | 0.83 | 84.94 | 375 | 6.21 | 56.35 | 8.1/8.9 | 2.80/1.34/0.48 |
| 가산A ×2 (k=1) | 1.25 | 1.02 | 0.78 | 86.64 | 444 | 5.34 | 53.43 | 8.1/8.9 | 2.86/1.39/0.44 |
| 가산A ×3 (k=2) | 1.26 | 0.97 | 0.69 | 87.29 | 540 | 4.43 | 50.76 | 8.1/8.9 | 2.89/1.43/0.37 |
| 가산B +1·S12 | 1.22 | 0.92 | 0.62 | 84.83 | 572 | 4.06 | 50.54 | 8.1/8.9 | 2.95/1.39/0.33 |
| 가산B +2·S12 | 1.22 | 0.87 | 0.52 | 85.31 | 669 | 3.49 | 49.08 | 8.1/8.9 | 3.03/1.44/0.22 |
| 가산A k=1, 2σ 캡 없음 | 1.22 | 1.00 | 0.78 | 84.91 | 417 | 5.58 | 99.67 | 8.1/8.9 |
| 가산A k=1, 기울기 조건만 | 1.18 | 0.96 | 0.74 | 81.69 | 409 | 5.47 | 99.67 | 8.1/8.9 |
| 가산A k=1, z 구간 조건만 | 1.24 | 0.99 | 0.74 | 85.53 | 469 | 5.00 | 99.67 | 8.1/8.9 |
| 가속 단독 | 0.25 | -0.45 | -1.15 | 23.31 | 1777 | 0.36 | 94.56 | 1.4/1.6 | 1.17/0.75/-0.66 |
| 과열(2σ↑) 단독 추종 | 0.66 | 0.27 | -0.11 | 52.76 | 848 | 1.70 | 129 | 0.4/0.4 | -0.37/1.17/0.66 |
| 가산A k=1, 과열만 가산 | 1.14 | 0.96 | 0.77 | 79.12 | 350 | 6.19 | 99.67 | 8.1/8.9 |

- The add-on moves Sharpe by +0.02 .. +0.07 at 0 bps and loses after costs because the flag
  toggles (turnover 302 -> 444-670%/day). Acceleration alone (no base) is 0.25: no signal.
- Neither half of the condition (slope-only, z-band-only) is better than the whole.
- Following 2σ with-trend blow-offs is 0.66 (same as the trend-shock control).

### 2. Exit rule (acceleration x2)

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 종목 L/S | 연도별 Sharpe |
|---|---|---|---|---|---|---|---|---|---|
| 기준 trend48 | 1.19 | 1.03 | 0.87 | 82.13 | 302 | 7.45 | 59.82 | 8.1/8.9 | 2.72/1.25/0.53 |
| 가속 ×2, 즉시 해제(기존) | 1.25 | 1.02 | 0.78 | 86.64 | 444 | 5.34 | 99.67 | 8.1/8.9 |
| 가속 ×2, 6봉 유지 | 1.29 | 1.08 | 0.88 | 88.96 | 385 | 6.33 | 99.66 | 8.1/8.9 |
| 가속 ×2, 12봉 유지 | 1.37 | 1.18 | 0.99 | 94.02 | 354 | 7.29 | 99.65 | 8.1/8.9 |
| 가속 ×2, 24봉 유지 | 1.21 | 1.04 | 0.87 | 83.23 | 315 | 7.25 | 99.62 | 8.1/8.9 |
| 가속 ×2, 6봉 선형 언와인드 | 1.29 | 1.09 | 0.89 | 89.19 | 370 | 6.61 | 99.66 | 8.1/8.9 |
| 가속 ×2, 12봉 언와인드 | 1.31 | 1.13 | 0.95 | 90.58 | 343 | 7.24 | 99.65 | 8.1/8.9 |
| 가속 ×2, 24봉 언와인드 | 1.23 | 1.06 | 0.89 | 84.48 | 314 | 7.37 | 99.62 | 8.1/8.9 |
| 가속 ×2, 48봉 언와인드 | 1.19 | 1.02 | 0.86 | 81.55 | 303 | 7.38 | 99.55 | 8.1/8.9 |
| 가속 ×2, 12봉 이동평균 | 1.31 | 1.15 | 0.98 | 90.95 | 314 | 7.93 | 99.65 | 8.1/8.9 |
| 가속 ×2, 24봉 이동평균 | 1.24 | 1.08 | 0.92 | 85.68 | 304 | 7.73 | 99.62 | 8.1/8.9 |
| 가속 ×3, 24봉 언와인드 | 1.24 | 1.07 | 0.89 | 85.38 | 324 | 7.21 | 99.62 | 8.1/8.9 |
| 가속 ×2, 24봉 언와인드, 리밸런스 4h | 1.23 | 1.10 | 0.97 | 83.95 | 243 | 0.74 | 95.53 |
| 24h 가속 ×2, 24봉 언와인드 | 1.25 | 1.08 | 0.91 | 85.63 | 310 | 7.58 | 99.62 | 8.1/8.9 |

- Holding the add-on 6-12 bars after the flag clears is what makes it work: 12-bar hold is
  1.37 / 1.18 / 0.99 vs 1.19 / 1.03 / 0.87 for the base and 1.25 / 1.02 / 0.78 for immediate
  exit. The forward-return table below shows why: acceleration is negative at 1-4h and
  positive only at 8-24h.
- 24 bars or more and the add-on is on for most names most of the time, so the book converges
  to the base. 6 -> 12 -> 24 is 1.29 -> 1.37 -> 1.21: one peak, so treat 12 as sample fit
  until the 5m panel confirms it.

### 3. Deceleration, counter-move (dip) and overheat variants

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 종목 L/S | 연도별 Sharpe |
|---|---|---|---|---|---|---|---|---|---|
| 기준 trend48 | 1.19 | 1.03 | 0.87 | 82.13 | 302 | 7.45 | 59.82 | 8.1/8.9 | 2.72/1.25/0.53 |
| 감속 가산 ×2 (같은 부호, 완만) | 1.09 | 0.83 | 0.57 | 75.08 | 485 | 4.24 | 99.67 | 8.1/8.9 |
| 비가속 전체 ×2 | 1.26 | 1.05 | 0.83 | 86.24 | 402 | 5.87 | 59.64 | 8.1/8.9 | 2.84/1.30/0.63 |
| 역행 가산 ×1.5 (12h 기울기 반대) | 1.28 | 1.08 | 0.89 | 87.37 | 364 | 6.58 | 59.08 | 8.1/8.9 | 2.88/1.29/0.67 |
| 역행 가산 ×2 | 1.33 | 1.10 | 0.87 | 90.68 | 423 | 5.87 | 58.09 | 8.1/8.9 | 3.00/1.31/0.75 |
| 역행 가산 ×3 | 1.41 | 1.14 | 0.86 | 95.79 | 505 | 5.20 | 55.66 | 8.1/8.9 | 3.12/1.36/0.87 |
| 역행∧z역추세 0.5~2 ×2 | 1.22 | 0.97 | 0.73 | 83.56 | 461 | 4.97 | 60.20 | 8.1/8.9 | 2.73/1.25/0.61 |
| 역행∧z역추세 ≥2 ×3 | 1.29 | 1.06 | 0.83 | 88.19 | 424 | 5.70 | 58.17 | 8.1/8.9 | 3.00/1.30/0.62 |
| 24h 기울기 가속 ×2 | 1.35 | 1.15 | 0.95 | 93.03 | 374 | 6.82 | 49.69 | 8.1/8.9 | 2.84/1.39/0.74 |
| 과열(z≥2 추세방향) 제외 | 1.25 | 1.00 | 0.76 | 86.61 | 470 | 5.05 | 53.26 | 7.7/8.5 | 3.30/1.34/0.35 |
| 과열 절반 | 1.21 | 1.03 | 0.85 | 83.09 | 341 | 6.68 | 56.91 | 8.1/8.9 | 2.87/1.24/0.55 |
| 가속 절반 | 1.20 | 0.98 | 0.75 | 82.76 | 426 | 5.33 | 63.66 | 8.1/8.9 | 2.67/1.21/0.66 |

- Slowing in the same direction (deceleration) is worse than the base. The 12h slope turning
  against the trend ("역행", a pullback inside the trend) is the best add-on condition: x3 gives
  1.41 and beats the base in every year, and keeps the lead under 4h rebalancing (1.47 vs 1.25,
  2 bps 1.11 vs 1.00). It is the trend-shock idea with a wider trigger (12h slope sign instead of
  a 2σ residual).
- 12h acceleration hurts, 24h acceleration helps (1.35): the sign flips with the window, so
  acceleration carries no stable information.
- Dropping with-trend 2σ names (overheat) is +0.06 at 0 bps and -0.11 at 2 bps, consistent with
  the trend-48h finding that the 2σ exclusion hurts.
- Market neutral: base 0.39, counter-move x3 1.02, 24h acceleration x2 0.70, all negative at 2 bps.

### 4. Event study: forward trend-direction return of base name-bars (bp, hit rate)

| 상태 (base 종목-봉) | n | 비중 % | +1h bp (승률) | +2h bp (승률) | +4h bp (승률) | +8h bp (승률) | +24h bp (승률) |
|---|---|---|---|---|---|---|---|
| base 전체 | 179050 | 100.0 | +0.1 (49%) | +0.2 (49%) | +0.4 (49%) | +1.3 (48%) | -1.7 (48%) |
| 가속 (기울기∧z 0.5~2) | 31541 | 17.6 | -1.5 (47%) | -1.9 (47%) | -0.6 (47%) | +3.9 (47%) | +6.2 (48%) |
| 비가속 (나머지) | 147509 | 82.4 | +0.5 (50%) | +0.7 (50%) | +0.6 (49%) | +0.8 (49%) | -3.3 (48%) |
| 기울기 조건만 | 66447 | 37.1 | -1.2 (48%) | -2.3 (47%) | -4.5 (46%) | -3.6 (47%) | -4.6 (47%) |
| 기울기 조건 거짓 (감속) | 112603 | 62.9 | +0.9 (50%) | +1.7 (50%) | +3.3 (50%) | +4.2 (50%) | +0.1 (48%) |
| z 추세방향 0.5~1 | 17463 | 9.8 | +0.2 (48%) | +1.8 (48%) | +2.5 (48%) | +4.1 (48%) | -5.9 (47%) |
| z 추세방향 1~2 | 20022 | 11.2 | -2.3 (47%) | -3.2 (46%) | -1.5 (46%) | +2.4 (47%) | +9.0 (48%) |
| z 추세방향 ≥2 (과열) | 8702 | 4.9 | +0.8 (47%) | +2.2 (46%) | -4.1 (44%) | -22.6 (44%) | -30.9 (44%) |
| z 역추세 0.5~2 | 73526 | 41.1 | +0.4 (50%) | +0.4 (50%) | +0.5 (50%) | +2.4 (49%) | -1.8 (48%) |
| z 역추세 ≥2 | 12902 | 7.2 | +0.9 (53%) | +3.3 (53%) | +8.0 (54%) | +15.0 (53%) | +20.9 (52%) |

| 상태 (base 종목-봉) | n | 비중 % | +1h bp (승률) | +2h bp (승률) | +4h bp (승률) | +8h bp (승률) | +24h bp (승률) |
|---|---|---|---|---|---|---|---|
| 감속: 같은 부호, | S12 | < | S48 |  | 42604 | 23.8 | +0.2 (49%) | +0.1 (49%) | +1.1 (49%) | +2.5 (49%) | -7.8 (47%) |
| 역행: S12 부호 반대 | 69999 | 39.1 | +1.4 (51%) | +2.7 (51%) | +4.6 (51%) | +5.3 (50%) | +4.8 (49%) |
| 감속 ∧ z 역추세 0.5~2 | 20695 | 11.6 | +0.2 (50%) | -0.6 (49%) | +1.3 (50%) | +5.8 (49%) | -5.8 (47%) |
| 역행 ∧ z 역추세 0.5~2 | 46641 | 26.0 | +1.2 (50%) | +2.0 (51%) | +2.7 (51%) | +3.1 (50%) | +1.9 (49%) |
| 역행 ∧ z 역추세 ≥2 | 11637 | 6.5 | +1.5 (54%) | +4.1 (54%) | +10.0 (54%) | +15.8 (53%) | +22.2 (52%) |
| 24h 기울기 기준 가속 | 80396 | 44.9 | +0.7 (49%) | +1.3 (49%) | +2.1 (48%) | +3.9 (48%) | +0.6 (48%) |
| 24h 기울기 기준 감속/역행 | 98654 | 55.1 | -0.3 (49%) | -0.6 (49%) | -1.0 (49%) | -0.8 (49%) | -3.5 (48%) |

- Acceleration: -1.5 bp at 1h, +6 bp at 24h. Counter-trend 2σ dips: +21 bp at 24h. With-trend 2σ
  blow-offs: -31 bp at 24h. Short-term acceleration inside a trend mean-reverts within hours.

### 5. Long-term market regime

Daily PnL split by the regime known at the start of the day (equal-weight universe index or BTC):

| 국면 (전일까지) | 일수 | 기준 Sharpe / 일평균 bp | 가속×2 12봉유지 Sharpe / 일평균 bp | 가산 증분 (마지막−기준) |
|---|---|---|---|---|
| 유니버스 30d 상승 | 368 | 1.23 / +22 | 1.52 / +27 | 2.80 / +5.0 |
| 유니버스 30d 하락 | 402 | 1.05 / +21 | 1.11 / +23 | 0.57 / +1.3 |
| 유니버스 7d 상승 | 364 | 2.56 / +41 | 2.72 / +44 | 1.46 / +2.9 |
| 유니버스 7d 하락 | 429 | 0.30 / +6 | 0.47 / +10 | 1.65 / +3.4 |
| BTC 30d 상승 | 408 | 1.62 / +31 | 1.89 / +37 | 2.66 / +5.3 |
| BTC 30d 하락 | 362 | 0.56 / +10 | 0.58 / +11 | 0.23 / +0.5 |
| BTC 90d 상승 | 336 | 1.58 / +31 | 1.92 / +38 | 3.02 / +6.6 |
| BTC 90d 하락 | 374 | 0.44 / +8 | 0.50 / +9 | 0.61 / +1.1 |

| 연도 | 일수 | 유니버스 수익 % | 7d 상승일 비중 % | 30d 상승일 비중 % | 기준 Sharpe 전체 | 7d 상승일 | 7d 하락일 | 가산 증분 Sharpe 전체 | 7d 상승일 | 7d 하락일 |
|---|---|---|---|---|---|---|---|---|---|---|
| 2024 | 93 | +46 | 62 | 66 | 2.69 | 4.42 | 0.42 | -0.79 | -1.79 | 1.44 |
| 2025 | 365 | -78 | 44 | 35 | 1.25 | 2.32 | 0.75 | 1.60 | 0.83 | 2.17 |
| 2026 | 335 | -17 | 44 | 54 | 0.53 | 1.90 | -0.47 | 2.45 | 4.70 | 0.95 |

Regime gates in the expression (baseline masked over the same window):

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 % | turn/일 % | margin bps | MDD % | 종목 L/S | 연도별 Sharpe |
|---|---|---|---|---|---|---|---|---|---|
| 기준 (7d 창 맞춤) | 1.16 | 1.00 | 0.84 | 79.93 | 300 | 7.29 | 59.82 | 8.1/8.9 | 2.49/1.25/0.53 |
| 기준: 7d 상승일 때만 거래 | 1.09 | 0.96 | 0.84 | 46.33 | 147 | 8.64 | 31.98 | 4.6/3.5 | 2.10/0.72/1.16 |
| 기준: 7d 상승일 때만 거래 + 가산 | 1.18 | 1.03 | 0.88 | 50.11 | 171 | 8.04 | 32.00 | 4.6/3.5 | 1.83/0.81/1.40 |
| 기준: 7d 국면과 같은 방향만 | 0.77 | 0.63 | 0.50 | 66.93 | 320 | 5.74 | 81.40 | 4.6/5.4 | 1.18/1.23/0.07 |
| 기준: 7d 상승일 때 롱만 | 0.94 | 0.85 | 0.76 | 56.75 | 145 | 10.75 | 83.60 | 4.6/0.0 | 2.85/0.55/0.71 |
| 기준: 7d 국면 방향 종목 ×2 | 1.05 | 0.88 | 0.72 | 72.68 | 308 | 6.47 | 58.67 | 8.1/8.9 | 2.43/1.11/0.43 |
| 기준: 7d 상승일 때만, 리밸런스 4h | 0.87 | 0.77 | 0.67 | 36.23 | 116 | 8.59 | 44.41 | 4.4/3.3 |
| 기준: 30d 상승일 때만, 리밸런스 4h | 0.49 | 0.39 | 0.30 | 19.09 | 98.80 | 5.29 | 39.83 | 3.5/3.6 |

- The base book earns on days after a rising week (Sharpe 2.6 vs 0.3) but a 30-day regime does
  not separate it (1.23 vs 1.05): the 48h slope already carries the week-scale regime.
- The add-on increment is concentrated in rising regimes (30d up 2.8 vs down 0.6) but stays
  non-negative in falling ones, so gating the add-on to bull regimes loses (1.21 vs 1.25).
- Trading the base only after a rising week keeps Sharpe (1.09), halves drawdown (60 -> 32%)
  and halves deployment (gross 47%): same risk-adjusted result, no free lunch. Direction-matched
  books (long only in up regimes etc.) are worse (0.6-0.9) because the short leg is weak.
- Yearly decay 2.7 / 1.25 / 0.5 is not a bull-share story: 2025 and 2026 both had 44% rising-week
  days, yet Sharpe halved. 2024 (3.5 months) had 62%.

## Artifact

https://claude.ai/artifact/2DCMmAoa47VDRXrAX3G9Zp (base, accel x2 immediate exit, accel x2 12-bar
hold, counter-move x3, 24h accel x2, accel alone; tables above as cards). Built with
`tools/wq-report/build.py --intro/--table/--note` from runs under the session scratchpad
(`analysis/runs*.sh`, `metrics.py`, `event.py`, `regime.py`).

## Verdict

Pyramiding on acceleration adds nothing by itself. With a 12-bar hold after the flag clears it
is worth +0.1-0.2 Sharpe over the base (0.99 vs 0.87 at 2 bps) but all variants stay within ±0.2
of the base with the same 50-60% drawdowns and yearly decay. If anything is kept, it is the
counter-move (dip) add-on, which is the trend-shock strategy in another form. A long-term regime
filter does not help.

## Open items

1. 5m panel (180 days, hourly rebalance, 5-minute fill) for base vs accel x2 12-bar hold vs
   counter-move x3.
2. Counter-move add-on with the 12-bar hold; window 6/24h for the counter-move condition.
3. Hold length 8/10/16 around the 12-bar peak to see whether it is a plateau.
