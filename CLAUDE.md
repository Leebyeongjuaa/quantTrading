# CLAUDE.md — quantTrading

## Overview

Rust workspace for quantitative crypto trading on the Lighter perp DEX plus two research
backtesters: a pairs/stat-arb engine and a WorldQuant-BRAIN-style cross-sectional alpha engine.
See `README.md` for usage.

## Repository Structure

```
quantTrading/
├── Cargo.toml                       # workspace (resolver 2, shared deps)
├── crates/
│   ├── lighter-engine/              # live trading engine (lib + `lighter-cli` bin)
│   │   ├── src/config.rs            # env-based config (LIGHTER_* vars, mainnet/testnet presets)
│   │   ├── src/types.rs             # MarketInfo, OrderBook, Order, Candle, decimal<->units scaling
│   │   ├── src/signer.rs            # Signer trait + LightersSigner (pure-Rust lighter-go port)
│   │   ├── src/rest.rs              # async REST client (/api/v1/*)
│   │   ├── src/ws.rs                # reconnecting WebSocket, shared book store, typed events
│   │   ├── src/nonce.rs             # per-key nonce manager
│   │   ├── src/gateway.rs           # OrderGateway: round, validate, sign, send (single/batch)
│   │   ├── src/candles.rs           # resample (5m -> 10m) + CSV export
│   │   ├── src/binance.rs           # Binance futures archive backfill + splice (history before Lighter)
│   │   ├── src/exec/iceberg.rs      # IcebergPlanner (pure state machine) + IcebergExecutor
│   │   ├── src/exec/pair.rs         # PairExecutor (batched IOC legs) + PairSizer
│   │   ├── src/exec/portfolio.rs    # PortfolioExecutor: N-name rebalance to target notionals (`lighter-cli rebalance`)
│   │   ├── src/bin/lighter-cli.rs   # CLI
│   │   └── examples/sign_vector.rs  # deterministic signed tx for the Go cross-check
│   └── statarb-backtest/            # pairs backtester (lib + `statarb-bt` bin)
│       ├── src/data.rs              # CSV load, resample, align
│       ├── src/stats.rs             # OLS, rolling moments, ADF, half-life
│       ├── src/strategy.rs          # Params, hedge fitting, spread, diagnostics
│       ├── src/engine.rs            # bar loop: next-open fills, fees, slippage, stops
│       ├── src/metrics.rs / report.rs / synthetic.rs
│       └── src/bin/statarb-bt.rs    # run / analyze / sweep / resample / synthetic
│   └── wq-backtest/                 # BRAIN-style alpha backtester (lib + `wq-bt` bin)
│       ├── src/mat.rs               # T×N f64 matrix (NaN = missing)
│       ├── src/panel.rs             # per-instrument CSVs -> aligned field matrices
│       ├── src/expr.rs              # alpha expression parser (calls, kwargs, ternary)
│       ├── src/ops.rs               # operator library: element-wise, cross-sectional, ts_*
│       ├── src/sim.rs               # decay -> universe -> neutralize -> scale -> truncate -> max-weight cap -> PnL
│       ├── src/metrics.rs           # Sharpe, returns, turnover, fitness, margin, IC, drawdown
│       ├── src/bin/wq-bt.rs         # run / batch / corr / check / ops / info
│       └── alphas.example.txt       # sample alphas for `wq-bt batch`
├── research/                        # alpha notes (signal, settings, results, how to reproduce)
│   └── trend-shock/                 # run / table / deep-dive scripts that regenerate trend-shock.md
├── tools/wq-report/build.py         # standard comparison page from `wq-bt run --out` dirs (see .claude/skills/wq-report)
├── tools/wq-report/combine.py       # net several run dirs into one combined-book run dir (allocation-weighted)
├── tools/fetch-data.sh              # restore candle panels from the orphan `data` branch (+ --update to extend from Lighter)
├── tools/go-signer-check/           # Go program verifying Rust signatures with lighter-go
├── .claude/skills/wq-report/        # skill: build + publish the standard backtest chart page
├── .claude/strategy-session.md      # how to spin up a per-strategy analysis session (prompt template)
├── .env.example                     # LIGHTER_ACCOUNT_INDEX / LIGHTER_API_KEY_INDEX / LIGHTER_API_KEY_PRIVATE
└── CLAUDE.md
```

## Development Workflow

- **Branch naming:** Feature branches use the `claude/` prefix when created by AI assistants.
- **Commits:** Use clear, descriptive commit messages.
- **Push:** Always use `git push -u origin <branch-name>`.
- **Checks before committing:** `cargo fmt --all`, `cargo clippy --workspace`, `cargo test --workspace`.

## Session roles

- **Integration session** (branch `claude/tender-cerf-4fnbk0`): strategy combination, the live
  trading engine (`lighter-engine`), the backtest engines (`wq-backtest`, `statarb-backtest`),
  shared tooling (`tools/wq-report`, skills). Merges the per-strategy branches.
- **Per-strategy analysis sessions**, one per strategy, each on its own branch
  (`claude/analysis-rev1h`, `claude/analysis-resid24`, `claude/analysis-trend48`,
  `claude/analysis-shock`, `claude/analysis-trend-accel`, `claude/analysis-ma-cross`): own the
  matching `research/*.md` note and its artifacts. They do not
  change engine code or shared tooling; engine requests go to the integration session.
- **New strategy:** when the user wants to build one, the integration session first listens to
  the idea, then creates a dedicated session named after it (title, branch, note) using the
  template in `.claude/strategy-session.md`. The analysis happens in that session.

## Data snapshots

- Candle panels used by the research notes live gzipped on the orphan branch `data`
  (`data/crypto30_long` 1h with Binance backfill, `data/crypto30_5m` 5m 180 d). The panel is
  crypto-only: PAXG (tokenized gold, which Lighter files under crypto) was swapped for STRK on
  2026-12-08; use `candles-universe --exclude PAXG` when rebuilding. `data/` is
  git-ignored on code branches; `tools/fetch-data.sh [--update]` restores it and, with
  `--update`, appends the latest bars via `lighter-cli candles-universe --update`.
- Only the integration session refreshes the snapshot: run `tools/fetch-data.sh --update`,
  gzip the CSVs into the same layout, commit a single new snapshot on `data` and
  force-push (`--force-with-lease`) so the branch keeps one snapshot. Analysis sessions never
  push to `data`; they update locally.

## Conventions

- Keep code simple and avoid over-engineering.
- Do not introduce security vulnerabilities (injection, XSS, etc.).
- Prefer editing existing files over creating new ones.
- Secrets only via environment / `.env` (git-ignored); never as CLI flags or in logs.
- Execution algos are split into a pure planner (unit-tested, no I/O) and an async runner.
- Money values at API boundaries are `rust_decimal::Decimal`; protocol integers only inside
  `gateway`/`signer`.
- Protocol facts (tx type codes, order type / TIF enums, decimals) mirror `lighter-go`; do not
  change constants without checking the reference.
- `wq-backtest` operator names and semantics follow WorldQuant BRAIN; window ops return NaN
  until at least `ceil(d/2)` valid points exist, cross-sectional ops ignore NaN.
- Backtests never look ahead: signals from bar `t` are filled at `t+1` (statarb) or earn
  `r_{t+1}` (wq); keep that invariant when adding features.
- Update this CLAUDE.md whenever significant structure or tooling changes are made.
