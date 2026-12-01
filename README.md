# data branch: candle panel snapshots

Orphan branch holding gzipped CSV panels so new sessions do not re-download from Lighter.
Not merged into code branches.

| panel | symbols | resolution | span | source |
|---|---|---|---|---|
| `data/crypto30_long` | 30 (AAVE ... ZRO) | 1h | 2024-09-22 .. 2026-12-01 (800 days) | Lighter, Binance USDT-M backfill before listing |
| `data/crypto30_5m` | same | 5m | 2026-06-04 .. 2026-12-01 (180 days) | Lighter |

Restore into a checkout of a code branch:

```
git fetch origin data
git checkout origin/data -- data
gunzip -r data
git reset -q -- data   # keep data/ untracked (it is git-ignored on code branches)
```

Refresh: re-run `lighter-cli candles-universe ...` (see `.claude/strategy-session.md`), gzip the
CSVs into this layout, commit on this branch and force-push so only one snapshot is kept.
