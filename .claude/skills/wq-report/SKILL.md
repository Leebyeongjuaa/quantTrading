---
name: wq-report
description: Build and publish the standard backtest comparison page (cumulative PnL, gross/net exposure, daily and hour-of-day turnover, rolling win ratio, metrics and monthly tables) from `wq-bt run --out` directories. Use whenever the user asks to chart, visualise or compare wq-backtest results as an artifact.
---

# wq-report: standard backtest chart page

One page design for every comparison, so results from different sessions look the same and a
new page takes minutes, not an hour.

## Steps

1. Run each configuration with an output directory (same alpha or different alphas, any panel):

   ```bash
   cargo run -q -p wq-backtest --bin wq-bt -- run "<alpha>" --data-dir <panel> <flags> --out <runs>/<name>
   ```

   `pnl.csv` must contain `long_notional`/`short_notional` and the run directory must have
   `symbol_daily.csv` (any build after 2026-11-26 writes both; older runs lose only the
   per-symbol charts).
   On a fine panel (5m) use `--rebalance 1h` (or the signal's own horizon) unless you really
   mean to re-trade every bar; `--delay N` then measures execution latency after the close.
   Up to 8 runs per page (palette slots). Put runs that share a time axis on one page; do not
   mix a 26-month 1h panel with a 180-day 5m panel on the same page.

2. Build the page:

   ```bash
   python3 tools/wq-report/build.py \
     --title "<short name, 2-4 words>" \
     --subtitle "<universe · bars · period · key settings · cost>" \
     --intro "의도: <what the strategy bets on and how the signal is built>" \
     --intro "잘 먹히는 상황: 
- <concrete market situation>
- <another>" \
     --intro "안 먹히는 상황: 
- <failure mode, with the number that shows it if there is one>" \
     --table "<title>|<sweep.csv>|<optional caption>" \
     --note "<one finding>" --note "<another finding>" \
     --out <report-dir> \
     "<legend label>|<short end-label>=<runs>/<name>" ...
   ```

   `--intro` is repeatable and renders as a card right under the title: text before the first
   colon is the block heading, the rest is paragraphs, and lines starting with `- ` become
   bullets. Always give the three blocks above (intent / where it works with example situations
   / where it fails) so a reader who has not followed the conversation understands the page.

   `--table` is repeatable and renders a CSV (first row = header) as a card after the monthly
   table. The argument is split on `|`, so titles and captions cannot contain a pipe (write
   abs(x) instead of |x|). Use it for parameter sweeps, regime splits and drawdown episodes instead of adding
   more chart series; keep the chart series to the baseline plus the 2-4 most informative variants.

   The first series gets palette slot 1 (blue), the second orange, then aqua, yellow; keep the
   baseline first so colours stay stable across pages. Labels are Korean when the conversation is.

3. Publish with the Artifact tool: `file_path=<report-dir>/index.html`,
   `files={"data.json": "<report-dir>/data.json"}`, `icon` "chart" on a first publish, a one
   sentence `description`. To update an existing page, publish the same `file_path` again (or pass
   its `url`). Take one screenshot before the first publish if the data shape is new; otherwise skip.

4. In the reply give the link plus the 3-5 numbers that changed the conclusion. The page carries
   the rest; do not repeat every table.

## What the page shows

Tiles (Sharpe, annual return, margin, turnover/day, bar win ratio, average gross) per run;
cumulative PnL as % of book, then the same after extra one-way costs (`--fees 1,2` by default,
charged per bar as traded dollars × bps on top of the run's own `--cost-bps`; run at cost 0 so
the fee charts mean what they say); per-symbol PnL contribution bars for every run and
per-symbol cumulative PnL lines for the first run (top/bottom 3 contributors in colour, from
`symbol_daily.csv`); gross exposure (Σ|w|/book) and net exposure (long − short) as daily
means; daily turnover; average per-bar turnover by UTC hour; 30-day rolling bar win ratio; a
metrics table (adds fitness, MDD, mean IC, average net); a monthly table (bar win % / day win % /
month return %); optional notes. Everything is aggregated per UTC day in `data.json`, so even a
5m panel over two years stays under a few hundred KB.

## Conventions baked in

- Validated categorical palette (dataviz skill reference palette), text never in series colour,
  light and dark themes, 2px lines with surface-ring end markers, legend plus end labels,
  crosshair tooltip listing every series, tables as the accessible fallback.
- Gated or smoothed runs have low average gross; say in a note that annual return is relative to
  the book and compare on Sharpe and margin.
- Reported `turnover (daily)` is per-bar turnover × bars per day, so 5m panels show large numbers;
  that is by design (BRAIN convention).

## Changing the design

Edit `tools/wq-report/build.py` only. If a new chart is needed, add it to the template and the
`load_run` aggregation together, keep the day-level aggregation, and re-run the dataviz palette
validator if colours change.

## Combined books

`python3 tools/wq-report/combine.py --out <dir> 0.4=<run A> 0.4=<run B> 0.2=<run C>` nets the
inputs' hourly weights into one book (allocations are fractions of one booksize) and writes a
run directory in the same layout, so it can be passed to `build.py` as a series. Inputs must come
from the same panel. See `research/combination.md`.

## Short windows

`--from 2026-12-01T06:00 --to 2026-12-08T07:00 --bar-level` restricts every series to that UTC
window, restarts cumulative PnL there, recomputes the tile metrics over the window, and plots
every bar instead of daily aggregates. Use it for "last week" views; the full-history page stays
the default.
