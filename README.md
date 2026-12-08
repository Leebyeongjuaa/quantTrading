# data branch: candle panel snapshots

Orphan branch holding gzipped CSV panels so new sessions do not re-download from Lighter.
Not merged into code branches.

| panel | symbols | resolution | span | source |
|---|---|---|---|---|
| `data/crypto30_long` | 30 crypto (AAVE ... ZRO, STRK; no PAXG) | 1h | 2024-09-22 .. 2026-12-08 06:00 UTC | Lighter, Binance USDT-M backfill before listing |
| `data/crypto30_5m` | same | 5m | 2026-06-04 .. 2026-12-08 07:05 UTC | Lighter |

The panel is crypto-only: PAXG (tokenized gold, filed under crypto by Lighter) was replaced by
STRK on 2026-12-08. Rebuild with `lighter-cli candles-universe --asset-class crypto --exclude PAXG ...`.

Restore into a checkout of a code branch (or just run `tools/fetch-data.sh [--update]`):

```
git fetch origin data
git checkout origin/data -- data
gunzip -r data
git reset -q -- data   # keep data/ untracked (it is git-ignored on code branches)
```

Refresh (integration session only): `tools/fetch-data.sh --update`, gzip the CSVs into this
layout, commit on this branch and force-push with `--force-with-lease` so only one snapshot is kept.
