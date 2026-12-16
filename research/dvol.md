# Alpha note: implied volatility (Deribit DVOL) as a regime / signal input

Status: research, data stage. Last updated 2026-12-16. Owned by the DVOL analysis session
(branch `claude/analysis-dvol`).

## Idea

Trade on option-implied volatility: the Deribit DVOL index (30-day constant-maturity implied
volatility for BTC and ETH, in annualised %). First task is not a strategy but the relationship
between DVOL and (a) forward universe / BTC returns, realised volatility and cross-sectional
dispersion, and (b) the daily PnL of the existing strategies (resid24, shock2, trend48,
rev1h 2h). If DVOL explains the regimes in `combination.md`, it becomes a gating input.

## Data

- `data/aux/dvol_btc.csv`, `data/aux/dvol_eth.csv`: hourly DVOL candles `ts,open,high,low,close`
  (`ts` Unix ms, bar open time), 2024-09-01 .. latest, from the public Deribit endpoint
  `public/get_volatility_index_data` (resolution 3600). 20,072 rows each on 2026-12-16; one
  2-hour gap. No key needed. Derive (ex-Lyra) IV was unreachable (api.lyra.finance 521,
  api.derive.xyz 404) on 2026-12-16; retry later.
- Reproduce (writes/overwrites the CSVs, ~45 requests each):

  ```bash
  python3 -I research/dvol/fetch_dvol.py BTC 2024-09-01 data/aux/dvol_btc.csv
  python3 -I research/dvol/fetch_dvol.py ETH 2024-09-01 data/aux/dvol_eth.csv
  ```

- Price panel: `data/crypto30_long` (1h, 30 crypto names, 2024-09-22 .. 2026-12-16) restored
  with `tools/fetch-data.sh --update`.
- Alignment rule: `ts` is the bar open time in both files, so the DVOL bar with `ts = t` closes
  at the same instant as panel bar `t`. The signal for bar `t` (earning `r_{t+1}`) may use DVOL
  closes with `ts <= t`; forward-fill over gaps, never backward. This is what `wq-bt --aux`
  does (`--aux dvol=data/aux/dvol_btc.csv`, field `dvol` in expressions), and the Python study
  follows the same rule.

## Plan (correlation study, before any strategy)

1. DVOL level / change (1h, 24h, 7d; 30d z-score) vs forward universe mean return, BTC return,
   realised vol and cross-sectional dispersion at 1h / 24h / 7d horizons: quintile tables and
   rank correlations.
2. IV − RV spread (DVOL minus trailing realised vol of BTC) regimes vs the same forward
   quantities.
3. Daily PnL of resid24 / shock2 / trend48 / rev1h-2h and the 3-way mix by DVOL level and
   change quintile: mean daily PnL, Sharpe, hit rate.
4. Note + wq-report style artifact.

## Results

(pending)
