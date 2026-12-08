# Alpha note: reversal to the 24h linear trend (`-ts_resid(log(close), 24)`)

Status: research. Last updated 2026-12-08. Successor to `reversal-1h.md`.

Panel: crypto-only top 30 (PAXG dropped, STRK added on 2026-12-08), 1h bars 2024-09-22 .. 2026-12-08
(26.5 months, Binance backfill before 2025-01-17), restored with `tools/fetch-data.sh`. All numbers
below are on this panel; the 2026-11-26 version of this note used the PAXG panel ending 2026-11-24
and every conclusion carried over (baseline Sharpe 4.04 -> 4.43, 2 bps 1.00 -> 1.32; STRK's +107% week
of 2026-12-01 cost one losing day on 12-03 but did not change any ranking).

## Signal

- Fit an OLS line through the last 24 hourly log closes; the signal is minus the residual of
  the current close from that line (`ts_resid`). Units are log-price deviations, i.e. roughly
  percent. `ts_resid_z` divides by the residual standard deviation.
- Compared with the raw 1h return it trades 2.6x less (turnover 1308% vs 3359%/day) because
  the residual moves slowly; margin 2.84 vs 1.56 bps.
- Median |residual| per name is 0.79% (p25 0.33%, p75 1.56%).

## Results (1h panel, delay 0, decay 0, market neutral, truncation 0.1, book 1,000,000)

Sharpe columns are bar-level with one-way cost 0 / 1 / 2 bps charged on traded dollars.

| signal | Sharpe 0 bps | 1 bps | 2 bps | turnover/day | margin |
|---|---|---|---|---|---|
| `-returns` | 6.28 | 2.27 | -1.77 | 3359% | 1.56 |
| `-ts_resid(log(close), 12)` | 4.13 | 1.87 | -0.40 | 1871% | 1.82 |
| **`-ts_resid(log(close), 24)`** | 4.43 | 2.88 | 1.32 | 1308% | 2.84 |
| `-ts_resid(log(close), 48)` | 2.96 | 1.88 | 0.80 | 910% | 2.74 |
| `-ts_resid(log(close), 96)` | 1.36 | 0.61 | -0.13 | 631% | 1.82 |
| `-ts_resid_z(log(close), 24)` | 3.25 | 1.19 | -0.88 | 1475% | 1.57 |
| `rank(-ts_resid(log(close), 24))` | 4.05 | 2.18 | 0.30 | 1243% | 2.16 |

- 24h is the sweet spot; 12h is closer to the raw return (fast, expensive), 48h+ loses the
  signal. Z-scoring and ranking both hurt: the dollar size of the deviation carries information.
- Still latency-sensitive (delay 1: Sharpe 1.28, 2 bps -1.91), but less than the raw return.

5m panel (2026-06-05 .. 2026-12-08), hourly rebalance, 5-minute fill: `-ts_resid(log(close), 288)`
Sharpe 6.01, turnover 1325%, margin 3.73 bps, **+2.79 at 2 bps**.

## Verdict

Better cost structure than the raw 1h return at the same horizon: break-even 2.8-4.0 bps vs
1.6. Still a fast signal that needs fills within minutes of the hour and the PnL still
comes from thin alts. Turnover cannot be reduced further without losing alpha one-for-one
(see "Turnover reduction"); the remaining levers are cost per trade (maker fills), fill speed,
and conditioning the book on cross-sectional dispersion.

## Artifact

Comparison page (1h panel, delay 0): https://claude.ai/artifact/Bmhzys8WASsoQPAQtGfPtq
Series: residual 24h, residual 24h + δ 1%, residual 48h, raw 1h return. Built with
`tools/wq-report/build.py` from `wq-bt run --out` directories:

```bash
wq-bt run "-ts_resid(log(close), 24)" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/r24
wq-bt run "-ts_resid(log(close), 24)" --data-dir data/crypto30_long --delay 0 --decay 0 --min-signal-change 0.01 --out runs/r24f
wq-bt run "-ts_resid(log(close), 48)" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/r48
wq-bt run "-returns" --data-dir data/crypto30_long --delay 0 --decay 0 --out runs/ret
python3 tools/wq-report/build.py --title "24h 추세잔차 리버설" --out report/ "잔차 24h=runs/r24" "잔차 24h + δ1%=runs/r24f" "잔차 48h=runs/r48" "1h 수익률 (기존)=runs/ret"
```

## Deep-dive artifact

https://claude.ai/artifact/7oT9gg8wctXbfYths7a8VK

Single-strategy analysis page (built with `tools/wq-report/build.py --table`): baseline vs δ1% / 48h /
1h returns / 5m 5-min fill on the charts, plus the tables below. Column key: Sharpe at 0 / 1 / 2 bps
one-way cost, annual return, turnover per day, margin, max drawdown, average names long/short,
average gross.

**Window length**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 12h | 4.13 | 1.87 | -0.40 | 125% | 1871% | 1.82 | 30% | 14.4/14.4 | 100% |
| 24h (기준) | 4.43 | 2.88 | 1.32 | 136% | 1308% | 2.84 | 21% | 14.4/14.3 | 100% |
| 36h | 3.49 | 2.24 | 0.98 | 108% | 1059% | 2.78 | 20% | 14.5/14.3 | 100% |
| 48h | 2.96 | 1.88 | 0.80 | 91% | 910% | 2.74 | 17% | 14.5/14.2 | 100% |
| 96h | 1.36 | 0.61 | -0.13 | 42% | 631% | 1.82 | 27% | 14.6/14.2 | 100% |
| 1h 수익률 (-returns) | 6.28 | 2.27 | -1.77 | 192% | 3359% | 1.56 | 17% | 14.9/13.9 | 100% |

**Noise gates (θ = floor on mean |signal|, δ = floor on mean |Δsignal| since last trade)**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 게이트 없음 (기준) | 4.43 | 2.88 | 1.32 | 136% | 1308% | 2.84 | 21% | 14.4/14.3 | 100% |
| δ 0.5% | 3.81 | 2.57 | 1.32 | 116% | 1042% | 3.05 | 24% | 14.4/14.3 | 100% |
| δ 1% | 3.18 | 2.40 | 1.61 | 96% | 652% | 4.04 | 15% | 14.4/14.4 | 100% |
| δ 2% | 1.78 | 1.45 | 1.12 | 53% | 271% | 5.32 | 16% | 14.3/14.5 | 100% |
| θ 0.5% | 4.25 | 2.79 | 1.33 | 130% | 1229% | 2.90 | 21% | 14.5/14.3 | 100% |
| θ 1% | 2.66 | 1.84 | 1.02 | 83% | 702% | 3.25 | 20% | 14.5/14.3 | 100% |
| θ 0.5% + δ 1% | 3.11 | 2.34 | 1.56 | 95% | 648% | 4.00 | 15% | 14.4/14.3 | 100% |

**Normalisation**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 잔차 원값 (기준) | 4.43 | 2.88 | 1.32 | 136% | 1308% | 2.84 | 21% | 14.4/14.3 | 100% |
| 잔차 z-score | 3.25 | 1.19 | -0.88 | 85% | 1475% | 1.57 | 20% | 14.7/14.1 | 100% |
| 잔차 rank | 4.05 | 2.18 | 0.30 | 98% | 1243% | 2.16 | 17% | 14.3/14.3 | 100% |

**Universe size (dynamic = re-ranked every bar, static = fixed at start)**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 30 (기준) | 4.43 | 2.88 | 1.32 | 136% | 1308% | 2.84 | 21% | 14.4/14.3 | 100% |
| 20 동적 | 3.59 | 2.11 | 0.62 | 113% | 1278% | 2.41 | 19% | 10.0/10.0 | 100% |
| 20 고정 | 3.64 | 1.79 | -0.08 | 90% | 1265% | 1.96 | 22% | 10.0/10.0 | 100% |
| 10 동적 | 2.30 | 1.28 | 0.27 | 75% | 910% | 2.26 | 31% | 5.0/5.0 | 100% |
| 10 고정 | 1.24 | -0.08 | -1.41 | 30% | 882% | 0.94 | 21% | 5.0/5.0 | 100% |

**Execution latency (5m rows: 5m panel 2026-06-05 .. 2026-12-08, `-ts_resid(log(close), 288)`, hourly rebalance, N-minute fill)**

| 변형 | Sharpe 0bp | 1bp | 2bp | 연수익 | turn/일 | margin bps | MDD | 종목 L/S | gross |
|---|---|---|---|---|---|---|---|---|---|
| 1h봉 delay 0 (기준) | 4.43 | 2.88 | 1.32 | 136% | 1308% | 2.84 | 21% | 14.4/14.3 | 100% |
| 1h봉 delay 1 (60분 지연) | 1.28 | -0.32 | -1.91 | 38% | 1308% | 0.80 | 28% | 14.4/14.3 | 100% |
| 5m봉 0분 체결 | 7.98 | 6.37 | 4.76 | 240% | 1325% | 4.97 | 10% | 15.1/14.9 | 100% |
| 5m봉 5분 체결 | 6.01 | 4.40 | 2.79 | 181% | 1325% | 3.73 | 12% | 15.1/14.9 | 100% |
| 5m봉 15분 체결 | 4.86 | 3.23 | 1.60 | 144% | 1325% | 2.98 | 13% | 15.1/14.9 | 100% |

**Regime split (baseline, daily; BTC sign and tercile of the cross-sectional std of daily returns)**

| 구간 | 일수 | 평균 일 PnL | Sharpe | 일 승률 |
|---|---|---|---|---|
| 전체 | 807 | +0.371% | 4.79 | 62% |
| BTC 상승일 | 404 | +0.334% | 4.30 | 61% |
| BTC 하락일 | 403 | +0.408% | 5.29 | 63% |
| BTC +2% 이상 | 115 | +0.337% | 4.12 | 59% |
| BTC -2% 이하 | 122 | +0.381% | 4.53 | 61% |
| 종목 분산 하위 1/3 (<2.7%) | 269 | +0.574% | 9.68 | 71% |
| 종목 분산 중위 1/3 | 269 | +0.491% | 7.06 | 65% |
| 종목 분산 상위 1/3 (>3.7%) | 269 | +0.047% | 0.49 | 49% |

**Concentration (baseline)**

| 항목 | 값 |
|---|---|
| 상위 5 종목 PnL 비중 | 58% (MON, XMR, LIT, STRK, HYPE) |
| 상위 10 종목 PnL 비중 | 88% |
| PnL 음수 종목 수 | 8 / 30 (ZEC, ETH, AVAX, SOL, BNB, AAVE, TRX, UNI) |
| BTC·ETH·SOL 기여 | 0% |
| 상위 1% 봉의 PnL / 총 PnL | 76% |
| 상위 1% 봉의 PnL / 양수 봉 PnL 합 | 10% |
| 봉 승률 (PnL≠0 봉 중 양수) | 53.4% |
| 평균 보유 종목 롱/숏 | 14.4 / 14.3 |
| 평균 gross / 순노출 | 100% / 0% |
| 평균 IC / ICIR | 0.037 / 13.1 |

**Top 3 drawdowns (baseline, daily cumulative PnL)**

| 순위 | 고점 | 저점 | 회복 | 깊이 | 길이(일) | BTC 변화(고점→저점) | BTC 변화(고점→회복) |
|---|---|---|---|---|---|---|---|
| 1 | 2026-01-23 | 2026-03-02 | 2026-04-27 | 18.9% | 94 | -23.2% | -13.7% |
| 2 | 2024-11-23 | 2024-12-04 | 2024-12-24 | 15.5% | 31 | +1.0% | +0.9% |
| 3 | 2026-10-06 | 2026-10-10 | 2026-10-15 | 9.0% | 9 | -3.0% | -3.9% |

Findings:

- 24h is the peak of the window curve: 12h has Sharpe 4.1 but turnover 1871% (negative at 2 bps),
  48h 3.0, 96h 1.4. After costs 24h (1.3) and 24h + δ1% (1.6) are the best of this table; the
  per-name no-trade band below (1.8) is better still.
- δ (change floor) beats θ (level floor): δ1% halves turnover (652%), margin 4.0 bps, 2 bps
  Sharpe 1.61, DD 15%; θ1% at the same turnover gives 1.02. δ2% over-filters (1.8).
- Market direction is irrelevant (BTC up days 4.3, down days 5.3, ±2% days same mean PnL as
  average); cross-sectional dispersion is everything: low-dispersion tercile Sharpe 9.7 and
  71% daily hit rate, high-dispersion tercile 0.5 and 49%. Conditioning book size on the
  previous day's dispersion is still the open item.
- PnL is concentrated in a few alts: top 5 names 58% (STRK joined the top 5 on one week),
  top 10 88%, 8 of 30 names negative (ETH, SOL, BNB, AAVE, UNI...). Not bar-concentrated though:
  the best 1% of bars are only 10% of positive-bar PnL; bar hit rate 53.4%, ICIR 13.
- Largest drawdown 18.9% (2026-01-23 → 03-02, 94 days to recover) in a BTC −23% leg; second
  15.5% (2024-11-23 → 12-04) in the high-dispersion alt season. Yearly daily Sharpe 2.4 / 4.4 / 6.0
  (2 bps: −0.8 / 1.1 / 2.5).
- Raw residual beats z-score (3.3) and rank (4.1); z-score is negative at 2 bps, rank 0.3. The size
  of the deviation carries information.
- Universe 30 dynamic is best (20 dynamic 3.6, 10 dynamic 2.3, static worse at 2 bps); the edge
  comes from newly listed alts entering the top-volume set.
- One-bar (60 min) delay destroys it (4.4 → 1.3); on the 5m panel a 5-minute fill keeps 6.0
  (2 bps: 2.8) and 15 minutes 4.9 (1.6). The 5m panel's six months were a favourable period, so
  the 1h 26-month numbers are the conservative reference.

## Slope-conditioned variants (negative result, 2026-12-02; numbers refreshed 2026-12-08)

Question: does the sign of the 24h trend slope (`ts_slope(log(close), 24)`) relative to the
residual sign carry information, e.g. is a pullback inside an uptrend a stronger long than an
undershoot inside a downtrend? Baseline PnL split by quadrant (1h panel, delay 0):

| state | gross share | PnL share | PnL per $ held (bps/bar) |
|---|---|---|---|
| uptrend, below line (long) | 30% | 32% | 1.67 |
| downtrend, above line (short) | 28% | 39% | 2.18 |
| uptrend, above line (short) | 21% | 2% | 0.18 |
| downtrend, below line (long) | 20% | 26% | 2.07 |

The trend-consistent pullback is not the strong quadrant; the only weak one is shorting names
above a rising line, and that quadrant is unstable by year (-3.5 / +1.4 / +0.1 bps in
2024 / 2025 / 2026). Re-weighting on it does not help (bar Sharpe at 0 / 1 / 2 bps):

| variant | 0 bps | 1 bps | 2 bps | turnover/day |
|---|---|---|---|---|
| baseline | 4.43 | 2.88 | 1.32 | 1308% |
| trend-consistent quadrants x1.5 | 4.06 | 2.50 | 0.93 | 1301% |
| trend-consistent only (`keep_if`) | 1.65 | -0.18 | -2.02 | 1983% |
| uptrend-overshoot short x0.5 | 4.26 | 2.67 | 1.08 | 1308% |
| uptrend-overshoot short dropped | 3.68 | 1.90 | 0.12 | 1560% |
| downtrend names x1.5 | 4.50 | 2.88 | 1.25 | 1338% |

Keep the symmetric residual. Dropping or down-weighting a quadrant narrows the book and adds
turnover whenever a name changes state, which costs more than the weak quadrant loses.

## Turnover reduction (2026-12-02; numbers refreshed 2026-12-08)

Where the 1308%/day comes from (baseline): 34% of traded dollars are sign flips, 66% same-sign
resizing, and most of the resizing is large (44 points of the 66 are moves of more than half the
held size). The sign of a name's weight lasts 3 bars (median). The signal's autocorrelation is
0.83 / 0.68 / 0.53 at lags 1 / 2 / 3 but its IC is 0.028 / 0.011 / 0.006 at horizons 1 / 2 / 3:
the predictive content sits in the hourly innovation, not in the level, so anything that holds
positions longer loses alpha roughly one-for-one with turnover.

| variant | Sharpe 0 bps | 1 bps | 2 bps | turnover/day | margin |
|---|---|---|---|---|---|
| baseline | 4.43 | 2.88 | 1.32 | 1308% | 2.84 |
| δ1% change gate (`--min-signal-change 0.01`) | 3.18 | 2.40 | 1.61 | 652% | 4.04 |
| **per-name no-trade band 1.0** (`--gate signal --distance-scope instrument --trade-distance 1.0`) | 3.77 | 2.80 | **1.83** | 808% | 3.87 |
| per-name no-trade band 0.5 | 4.17 | 2.89 | 1.61 | 1077% | 3.25 |
| per-name signal-change gate 0.5 | 4.23 | 2.91 | 1.57 | 1121% | 3.17 |
| decay 3 / 6 | 2.72 / 1.82 | 1.68 / 1.01 | 0.64 / 0.20 | 865% / 673% | 2.6 / 2.2 |
| position SMA 3 / 6 (`--smooth`) | 2.38 / 1.81 | 1.38 / 1.03 | 0.38 / 0.25 | 743% / 513% | 2.4 / 2.3 |
| entry speed 0.5 | 3.14 | 2.10 | 1.07 | 745% | 3.02 |
| rebalance 2h / 4h | 2.90 / 1.98 | 1.80 / 1.20 | 0.69 / 0.42 | 916% / 639% | 2.6 / 2.5 |
| sign only / `signed_power(x, 0.5)` | 2.60 / 4.04 | 1.17 / 2.50 | -0.27 / 0.95 | 1432% / 1336% | 1.8 / 2.6 |
| residual of 3-bar smoothed price | 2.01 | 1.04 | 0.06 | 808% | 2.06 |

- The per-name no-trade band (trade a name only when |target − held| exceeds `trade_distance` ×
  the average per-name notional, book / N) is the best turnover control found: at 2 bps 1.83 vs
  1.61 for the δ1% gate, keeping more of the gross Sharpe (3.8 vs 3.2). Combining band and δ gate
  does not add.
- Signal smoothing, position smoothing, gradual entry, longer rebalance intervals and sign-only
  weights all discard alpha with the turnover.
- Beyond this the levers are cost per trade (maker fills at the hour), fill speed (5m panel:
  margin 3.7 bps at 5 minutes, 5.0 at 0) and dispersion-conditioned book size (the high-dispersion
  tercile trades at full size for Sharpe 0.5).
