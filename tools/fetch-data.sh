#!/usr/bin/env bash
# Restore the candle panels from the `data` branch (gzipped CSV snapshots) and optionally
# extend them to the latest bar from Lighter.
#
#   tools/fetch-data.sh            # restore data/crypto30_long and data/crypto30_5m
#   tools/fetch-data.sh --update   # ...then append the bars since the snapshot (needs network)
#
# Run from the repository root on a code branch. `data/` is git-ignored there; the snapshot
# lives only on the orphan `data` branch, which the integration session refreshes.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if [ ! -d data/crypto30_long ]; then
  git fetch -q origin data
  git checkout origin/data -- data
  gunzip -rf data
  git reset -q -- data
  echo "restored $(ls data | tr '\n' ' ')"
else
  echo "data/ already present; skipping restore"
fi

if [ "${1:-}" = "--update" ]; then
  if [ ! -x target/release/lighter-cli ]; then
    cargo build -q --release -p lighter-engine
  fi
  SYMS=$(ls data/crypto30_long/*.csv | xargs -n1 basename | sed 's/.csv$//' | paste -sd,)
  target/release/lighter-cli candles-universe --symbols "$SYMS" --resolution 1h --days 800 --update --out-dir data/crypto30_long
  if [ -d data/crypto30_5m ]; then
    target/release/lighter-cli candles-universe --symbols "$SYMS" --resolution 5m --days 180 --update --out-dir data/crypto30_5m
  fi
fi
