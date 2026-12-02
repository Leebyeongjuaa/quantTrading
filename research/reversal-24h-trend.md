# Alpha note: reversal to the 24h linear trend (`-ts_resid(log(close), 24)`)

Status: research. Last updated 2026-12-02. Successor to `reversal-1h.md`.

## Signal

- Fit an OLS line through the last 24 hourly log closes; the signal is minus the residual of
  the current close from that line (`ts_resid`). Units are log-price deviations, i.e. roughly
  percent. `ts_resid_z` divides by the residual standard deviation.
- Compared with the raw 1h return it trades 2.6x less (turnover 1301% vs 3354%/day) because
  the residual moves slowly; margin 2.58 vs 1.47 bps.

## Results (1h panel, 26 months, delay 0)

| signal | Sharpe 0 bps | turnover/day | margin | Sharpe 2 bps | delay 1 Sharpe |
|---|---|---|---|---|---|
| `-returns` | 5.93 | 3354% | 1.47 | -2.18 | 2.24 |
| `-ts_resid(log(close), 12)` | 3.87 | 1865% | 1.70 | -0.68 | 0.69 |
| **`-ts_resid(log(close), 24)`** | 4.04 | 1301% | 2.58 | +0.91 | 1.11 |
| `-ts_resid(log(close), 48)` | 2.88 | 904% | 2.65 | +0.71 | 0.90 |
| `-ts_resid(log(close), 168)` | 1.09 | 470% | 1.92 | -0.04 | 0.08 |
| `-ts_resid_z(log(close), 24)` | 2.87 | 1461% | 1.40 | -1.25 | 0.47 |
| `rank(-ts_resid(log(close), 24))` | 3.40 | 1239% | 1.84 | -0.29 | 1.05 |

- 24h is the sweet spot; 12h is closer to the raw return (fast, expensive), 48h+ loses the
  signal. Z-scoring and ranking both hurt: the dollar size of the deviation carries information.
- Still latency-sensitive (delay 1 halves it), but less than the raw return (-72% vs -62%).

5m panel, 180 days, hourly rebalance, 5-minute fill: `-ts_resid(log(close), 288)` Sharpe 5.84,
turnover 1320%, margin 3.63 bps, **+2.62 at 2 bps** (raw return: 8.85 / 3402% / 2.13 / +0.53).

## Noise floor on the residual (per name, 1h panel, delay 0)

Median |residual| is 0.69% (p25 0.30%, p75 1.38%).

| θ | δ | Sharpe 0 bps | turnover/day | margin | Sharpe 2 bps |
|---|---|---|---|---|---|
| 0 | 0 | 4.04 | 1301% | 2.58 | 0.91 |
| 0 | 1% | 2.73 | 635% | 3.54 | 1.19 |
| 1% | 1% | 2.41 | 486% | 3.69 | 1.10 |
| 0.5% | 1% | 2.47 | 584% | 3.06 | 0.86 |
| 2% | any | about 1 | 265-350% | 2.3 | about 0 |

The change floor δ = 1% does more than the noise floor here (the residual already suppresses
small moves). Break-even one-way cost: 2.6 bps unfiltered, 3.5-3.7 bps with δ 1%.

## Slope-conditioned variants (negative result, 2026-12-02)

Question: does the sign of the 24h trend slope (`ts_slope(log(close), 24)`) relative to the
residual sign carry information, e.g. is a pullback inside an uptrend a stronger long than an
undershoot inside a downtrend? Baseline PnL split by quadrant (1h panel, delay 0):

| state | gross share | PnL share | PnL per $ held (bps/bar) |
|---|---|---|---|
| uptrend, below line (long) | 30% | 29% | 1.38 |
| downtrend, above line (short) | 28% | 38% | 1.93 |
| uptrend, above line (short) | 21% | 3% | 0.23 |
| downtrend, below line (long) | 20% | 30% | 2.13 |

The trend-consistent pullback is not the strong quadrant; the only weak one is shorting names
above a rising line, and that quadrant is unstable by year (-3.2 / +1.4 / +0.1 bps in
2024 / 2025 / 2026). Re-weighting on it does not help (daily Sharpe at 0 / 1 / 2 bps):

| variant | 0 bps | 1 bps | 2 bps | turnover/day |
|---|---|---|---|---|
| baseline | 4.49 | 2.78 | 1.05 | 1302% |
| trend-consistent quadrants x1.5 | 4.13 | 2.42 | 0.70 | 1295% |
| trend-consistent only (`keep_if`) | 1.73 | -0.31 | -2.36 | 1966% |
| uptrend-overshoot short x0.5 | 4.32 | 2.57 | 0.80 | 1302% |
| uptrend-overshoot short dropped | 3.51 | 1.54 | -0.43 | 1547% |
| downtrend names x1.5 | 4.61 | 2.82 | 1.01 | 1331% |

Keep the symmetric residual. Dropping or down-weighting a quadrant narrows the book and adds
turnover whenever a name changes state, which costs more than the weak quadrant loses.

## Artifact

Comparison page (1h panel, 26 months, delay 0): https://claude.ai/artifact/Bmhzys8WASsoQPAQtGfPtq
Series: residual 24h, residual 24h + δ 1%, residual 48h, raw 1h return. Built with
`tools/wq-report/build.py` from `wq-bt run --out` directories:

```bash
wq-bt run "-ts_resid(log(close), 24)" --data-dir data/ --delay 0 --decay 0 --out runs/r24
wq-bt run "-ts_resid(log(close), 24)" --data-dir data/ --delay 0 --decay 0 --min-signal-change 0.01 --out runs/r24f
wq-bt run "-ts_resid(log(close), 48)" --data-dir data/ --delay 0 --decay 0 --out runs/r48
wq-bt run "-returns" --data-dir data/ --delay 0 --decay 0 --out runs/ret
python3 tools/wq-report/build.py --title "24h 추세잔차 리버설" --out report/ "잔차 24h=runs/r24" "잔차 24h + δ1%=runs/r24f" "잔차 48h=runs/r48" "1h 수익률 (기존)=runs/ret"
```

## Verdict

Better cost structure than the raw 1h return at the same horizon: break-even 2.6-3.7 bps vs
1.5-2.3. Still a fast signal that needs fills within minutes of the hour and the PnL still
comes from thin alts. Next: per-name cost model, maker fill model, and a combined signal
(`-ts_resid(log(close), 24)` filtered by `-returns` sign).

## Deep-dive artifact

https://claude.ai/artifact/7oT9gg8wctXbfYths7a8VK

Single-strategy analysis page (built with `tools/wq-report/build.py --table`): baseline vs δ1% / 48h / 1h returns / 5m 5-min fill on the charts, plus the tables below. Column key: Sharpe at 0 / 1 / 2 bps one-way cost, annual return, turnover per day, margin, max drawdown, average names long/short, average gross.

**Window length**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 12h | 3.87 | 1.62 | -0.69 | 116% | 1865% | 1.70 | 33% | 14.2/14.2 | 100% |
| 24h (기준) | 4.04 | 2.72 | 1.00 | 122% | 1301% | 2.58 | 22% | 14.3/14.2 | 100% |
| 36h | 3.21 | 2.14 | 0.77 | 98% | 1052% | 2.55 | 20% | 14.3/14.2 | 100% |
| 48h | 2.88 | 1.94 | 0.77 | 88% | 904% | 2.65 | 17% | 14.4/14.1 | 100% |
| 96h | 1.52 | 0.81 | 0.03 | 47% | 628% | 2.04 | 29% | 14.4/14.1 | 100% |
| 1h 수익률 (-returns) | 5.93 | 2.00 | -2.29 | 180% | 3354% | 1.47 | 19% | 14.8/13.7 | 100% |

**Noise gates (θ = floor on mean |signal|, δ = floor on mean |Δsignal| since last trade)**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 게이트 없음 (기준) | 4.04 | 2.72 | 1.00 | 122% | 1301% | 2.58 | 22% | 14.3/14.2 | 100% |
| δ 0.5% | 3.42 | 2.39 | 1.03 | 103% | 1024% | 2.76 | 22% | 14.3/14.2 | 100% |
| δ 1% | 2.73 | 2.19 | 1.33 | 82% | 635% | 3.54 | 17% | 14.2/14.3 | 100% |
| δ 2% | 1.22 | 0.98 | 0.62 | 36% | 263% | 3.72 | 25% | 14.1/14.4 | 100% |
| θ 0.5% | 3.82 | 2.60 | 1.01 | 116% | 1208% | 2.63 | 22% | 14.3/14.2 | 100% |
| θ 1% | 2.32 | 1.66 | 0.82 | 72% | 667% | 2.97 | 21% | 14.3/14.2 | 100% |
| θ 0.5% + δ 1% | 2.57 | 2.01 | 1.17 | 77% | 630% | 3.37 | 16% | 14.3/14.2 | 100% |

**Normalisation**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 잔차 원값 (기준) | 4.04 | 2.72 | 1.00 | 122% | 1301% | 2.58 | 22% | 14.3/14.2 | 100% |
| 잔차 z-score | 2.87 | 0.88 | -1.35 | 75% | 1461% | 1.40 | 21% | 14.6/13.9 | 100% |
| 잔차 rank | 3.40 | 1.68 | -0.31 | 83% | 1239% | 1.84 | 18% | 14.2/14.2 | 100% |

**Universe size (dynamic = re-ranked every bar, static = fixed at start)**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 30 (기준) | 4.04 | 2.72 | 1.00 | 122% | 1301% | 2.58 | 22% | 14.3/14.2 | 100% |
| 20 동적 | 3.33 | 2.03 | 0.36 | 103% | 1274% | 2.22 | 22% | 10.0/10.0 | 100% |
| 20 고정 | 2.67 | 0.83 | -1.13 | 65% | 1253% | 1.42 | 18% | 10.0/10.0 | 100% |
| 10 동적 | 1.93 | 0.97 | -0.19 | 61% | 910% | 1.84 | 31% | 5.0/5.0 | 100% |
| 10 고정 | 1.86 | 0.49 | -0.89 | 44% | 877% | 1.36 | 16% | 5.0/5.0 | 100% |

**Execution latency (5m rows: 180-day 5m panel, `-ts_resid(log(close), 288)`, hourly rebalance, N-minute fill)**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 1h봉 delay 0 (기준) | 4.04 | 2.72 | 1.00 | 122% | 1301% | 2.58 | 22% | 14.3/14.2 | 100% |
| 1h봉 delay 1 (60분 지연) | 1.11 | -0.54 | -2.31 | 33% | 1301% | 0.69 | 32% | 14.3/14.2 | 100% |
| 5m봉 0분 체결 | 7.57 | 7.16 | 5.28 | 228% | 1320% | 4.74 | 6% | 15.1/14.9 | 100% |
| 5m봉 5분 체결 | 5.84 | 5.15 | 3.21 | 175% | 1320% | 3.63 | 7% | 15.1/14.9 | 100% |
| 5m봉 15분 체결 | 4.01 | 2.94 | 0.95 | 119% | 1320% | 2.47 | 9% | 15.1/14.9 | 100% |

**Regime split (baseline, daily; BTC sign and tercile of the cross-sectional std of daily returns)**

| 구간 | 일수 | 평균 일 PnL | Sharpe | 일 승률 |
|---|---|---|---|---|
| 전체 | 801 | +0.334% | 4.43 | 62% |
| BTC 상승일 | 402 | +0.272% | 3.85 | 60% |
| BTC 하락일 | 397 | +0.405% | 5.05 | 63% |
| BTC +2% 이상 | 112 | +0.288% | 3.66 | 62% |
| BTC -2% 이하 | 116 | +0.288% | 3.37 | 59% |
| 종목 분산 하위 1/3 (<2.6%) | 266 | +0.577% | 10.03 | 73% |
| 종목 분산 중위 1/3 | 266 | +0.354% | 5.01 | 60% |
| 종목 분산 상위 1/3 (>3.6%) | 267 | +0.083% | 0.89 | 52% |

**Concentration (baseline)**

| 항목 | 값 |
|---|---|
| 상위 5 종목 PnL 비중 | 64% (MON, XMR, LIT, HYPE, PUMP) |
| 상위 10 종목 PnL 비중 | 92% |
| PnL 음수 종목 수 | 9 / 30 (SOL, PAXG, ETH, NEAR, AVAX, BNB, AAVE, TRX, UNI) |
| BTC·ETH·SOL 기여 | 1% |
| 상위 1% 봉의 PnL / 총 PnL | 84% |
| 상위 1% 봉의 PnL / 양수 봉 PnL 합 | 10% |
| 봉 승률 (PnL≠0 봉 중 양수) | 53.5% |
| 평균 보유 종목 롱/숏 | 14.3 / 14.2 |
| 평균 gross / 순노출 | 100% / 0% |
| 평균 IC / ICIR | 0.035 / 12.1 |

**Top 3 drawdowns (baseline)**

| 순위 | 고점 | 저점 | 회복 | 깊이 | 길이(일) | BTC 변화(고점→저점) | BTC 변화(고점→회복) |
|---|---|---|---|---|---|---|---|
| 1 | 2026-01-23 | 2026-03-02 | 2026-05-06 | 20.2% | 103 | -25.7% | -9.5% |
| 2 | 2024-11-23 | 2024-12-04 | 2025-01-10 | 17.0% | 48 | -2.9% | -4.2% |
| 3 | 2024-09-16 | 2024-09-26 | 2024-10-06 | 9.1% | 20 | +7.3% | +8.5% |

Findings:

- 24h is the peak of the window curve: 12h has Sharpe 3.9 but turnover 1865% (negative at 2 bps),
  48h 2.9, 96h 1.5. After costs 24h (1.0) and 24h + δ1% (1.3) are the best.
- δ (change floor) beats θ (level floor): δ1% halves turnover (635%), margin 3.5 bps, 2 bps
  Sharpe 1.33, DD 17%; θ1% at the same turnover gives 0.82. δ2% over-filters (1.2).
- Market direction is irrelevant (BTC up days 3.9, down days 5.1, ±2% days same mean PnL as
  average); cross-sectional dispersion is everything: low-dispersion tercile Sharpe 10.0 and
  73% daily hit rate, high-dispersion tercile 0.9 and 52%. Conditioning book size on the
  previous day's dispersion is the obvious next step.
- PnL is concentrated in a few alts: top 5 names 64%, top 10 92%, 9 of 30 names negative
  (SOL, ETH, BNB, AAVE, UNI...). Not bar-concentrated though: the best 1% of bars are only
  10% of positive-bar PnL; bar hit rate 53.5%, ICIR 12.
- Largest drawdown 20.2% (2026-01-23 → 03-02, 103 days to recover) in a BTC −26% leg; second
  17% (2024-11-23 → 12-04) in the high-dispersion alt season. Yearly Sharpe 1.4 / 4.4 / 5.6
  (2 bps: −1.8 / 1.1 / 1.9).
- Raw residual beats z-score (2.9) and rank (3.4); both are negative at 2 bps. The size of the
  deviation carries information.
- Universe 30 dynamic is best (20 dynamic 3.3, 10 dynamic 1.9, static worse still); the edge
  comes from newly listed alts entering the top-volume set.
- One-bar (60 min) delay destroys it (4.0 → 1.1); on the 5m panel a 5-minute fill keeps 5.8
  (2 bps: 3.2) and 15 minutes 4.0 (0.95). The 5m panel's last 180 days were a favourable
  period, so the 1h 26-month numbers are the conservative reference.
