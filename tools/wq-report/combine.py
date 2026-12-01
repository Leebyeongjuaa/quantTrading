#!/usr/bin/env python3
"""Combine several `wq-bt run --out` directories into one synthetic run directory.

    combine.py --out <dir> <alloc>=<run-dir> [<alloc>=<run-dir> ...] [--book 1000000]

Each input run must come from the same panel (identical `ts` column in weights.csv). The
combined book holds `sum(alloc_i * weights_i)` per bar, so positions net across strategies.
PnL is linear in the weights, so the combined bar PnL is `sum(alloc_i * pnl_i)` exactly (at
zero cost); turnover is recomputed from the netted weights. Allocations are fractions of one
book (0.4 = 40% of the booksize follows that strategy's weights); they need not sum to one.

Writes pnl.csv, weights.csv, symbol_daily.csv and summary.json in the layout `wq-bt` uses, so
the result can be charted with build.py like any other run, and also `alloc.json`.
"""

import argparse
import csv
import datetime as dt
import json
import math
import os

DAY = 86_400_000


def read_weights(path):
    with open(path, newline="") as fh:
        rd = csv.reader(fh)
        header = next(rd)
        ts, rows = [], []
        for r in rd:
            ts.append(int(float(r[0])))
            rows.append([float(x) for x in r[1:]])
    return header[1:], ts, rows


def read_pnl(path):
    with open(path, newline="") as fh:
        return [(int(float(r["ts"])), float(r["pnl"])) for r in csv.DictReader(fh)]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("series", nargs="+", help="<alloc>=<run-dir>, e.g. 0.4=runs/resid24")
    ap.add_argument("--out", required=True)
    ap.add_argument("--book", type=float, default=1_000_000.0)
    a = ap.parse_args()

    parts = []
    for s in a.series:
        alloc, path = s.split("=", 1)
        parts.append((float(alloc), path))

    symbols, ts, base = None, None, None
    W = None
    P = None
    for alloc, path in parts:
        syms, t, rows = read_weights(os.path.join(path, "weights.csv"))
        pnl = read_pnl(os.path.join(path, "pnl.csv"))
        if symbols is None:
            symbols, ts = syms, t
            W = [[0.0] * len(syms) for _ in t]
            P = [0.0] * len(t)
        if syms != symbols or t != ts or [p[0] for p in pnl] != ts:
            raise SystemExit(f"{path}: panel/timestamps differ from {parts[0][1]}")
        for i, row in enumerate(rows):
            wi = W[i]
            for j, v in enumerate(row):
                wi[j] += alloc * v
            P[i] += alloc * pnl[i][1]

    os.makedirs(a.out, exist_ok=True)
    book = a.book
    n = len(ts)
    # Per-bar aggregates.
    turn, longs, shorts, ln, sn = [0.0] * n, [0] * n, [0] * n, [0.0] * n, [0.0] * n
    prev = [0.0] * len(symbols)
    traded = 0.0
    for i in range(n):
        wi = W[i]
        t = sum(abs(x - y) for x, y in zip(wi, prev)) / book
        turn[i] = t
        traded += t * book
        longs[i] = sum(1 for x in wi if x > 0)
        shorts[i] = sum(1 for x in wi if x < 0)
        ln[i] = sum(x for x in wi if x > 0)
        sn[i] = -sum(x for x in wi if x < 0)
        prev = wi

    cum = 0.0
    with open(os.path.join(a.out, "pnl.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["ts", "datetime", "pnl", "gross_pnl", "costs", "cum_pnl", "turnover", "long", "short",
                    "long_notional", "short_notional", "ic"])
        for i in range(n):
            cum += P[i]
            d = dt.datetime.fromtimestamp(ts[i] / 1000, dt.timezone.utc).strftime("%Y-%m-%d %H:%M")
            w.writerow([ts[i], d, f"{P[i]:.4f}", f"{P[i]:.4f}", "0.0000", f"{cum:.4f}", f"{turn[i]:.6f}",
                        longs[i], shorts[i], f"{ln[i]:.2f}", f"{sn[i]:.2f}", "NaN"])

    with open(os.path.join(a.out, "weights.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["ts"] + symbols)
        for i in range(n):
            w.writerow([ts[i]] + [f"{x:.2f}" for x in W[i]])

    # Per-symbol daily: pnl is linear in allocations; |w| and sign counts come from the netted book.
    sym_pnl = {}
    for alloc, path in parts:
        with open(os.path.join(path, "symbol_daily.csv"), newline="") as fh:
            for r in csv.DictReader(fh):
                k = (int(r["day_ts"]), r["symbol"])
                sym_pnl[k] = sym_pnl.get(k, 0.0) + alloc * float(r["pnl"])
    day_stats = {}
    for i in range(n):
        d = ts[i] - ts[i] % DAY
        for j, s in enumerate(symbols):
            e = day_stats.setdefault((d, s), [0.0, 0, 0, 0])
            x = W[i][j]
            e[0] += abs(x); e[1] += 1
            if x > 0:
                e[2] += 1
            elif x < 0:
                e[3] += 1
    with open(os.path.join(a.out, "symbol_daily.csv"), "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["day_ts", "symbol", "pnl", "avg_abs_weight", "long_bars", "short_bars"])
        for (d, s), e in sorted(day_stats.items()):
            w.writerow([d, s, f"{sym_pnl.get((d, s), 0.0):.4f}", f"{e[0] / e[1]:.2f}", e[2], e[3]])

    # Summary in wq-bt's layout (bar-level Sharpe like the engine; costs are zero here).
    first = next((i for i in range(n) if longs[i] + shorts[i] > 0), 0)
    xs = P[first:]
    bars = len(xs)
    span_years = (ts[-1] - ts[first]) / (365.25 * DAY) if bars > 1 else 1.0
    bars_per_year = bars / span_years if span_years > 0 else 8766.0
    mean = sum(xs) / bars
    var = sum((x - mean) ** 2 for x in xs) / max(bars - 1, 1)
    sd = math.sqrt(var)
    sharpe = mean / sd * math.sqrt(bars_per_year) if sd > 0 else 0.0
    total = sum(xs)
    annual = total / book / span_years if span_years > 0 else 0.0
    turnover_bar = sum(turn[first:]) / bars
    turnover_daily = turnover_bar * bars_per_year / 365.25
    fitness = sharpe * math.sqrt(abs(annual) / max(turnover_daily, 0.125)) if turnover_daily > 0 else 0.0
    margin = total / traded * 1e4 if traded > 0 else 0.0
    peak = c = 0.0
    mdd = 0.0
    for x in xs:
        c += x
        peak = max(peak, c)
        mdd = max(mdd, peak - c)
    by_period = {}
    for i in range(first, n):
        y = dt.datetime.fromtimestamp(ts[i] / 1000, dt.timezone.utc).year
        by_period.setdefault(y, []).append(P[i])
    periods = []
    for y, v in sorted(by_period.items()):
        m = sum(v) / len(v)
        s = math.sqrt(sum((x - m) ** 2 for x in v) / max(len(v) - 1, 1))
        periods.append({"period": str(y), "pnl": sum(v), "return_pct": sum(v) / book * 100,
                        "sharpe": m / s * math.sqrt(bars_per_year) if s > 0 else 0.0, "bars": len(v)})
    summary = {
        "bars": bars, "bars_per_year": bars_per_year, "start_ts": ts[first], "end_ts": ts[-1], "booksize": book,
        "total_pnl": total, "sharpe": sharpe, "annual_return": annual, "turnover_per_bar": turnover_bar,
        "turnover_daily": turnover_daily, "fitness": fitness, "margin_bps": margin, "max_drawdown": mdd,
        "max_drawdown_pct": mdd / book * 100, "mean_ic": None, "icir": None,
        "avg_long_count": sum(longs[first:]) / bars, "avg_short_count": sum(shorts[first:]) / bars,
        "avg_gross": sum(ln[i] + sn[i] for i in range(first, n)) / bars,
        "avg_net": sum(ln[i] - sn[i] for i in range(first, n)) / bars,
        "total_costs": 0.0, "by_period": periods,
    }
    with open(os.path.join(a.out, "summary.json"), "w") as fh:
        json.dump(summary, fh, indent=2)
    with open(os.path.join(a.out, "alloc.json"), "w") as fh:
        json.dump([{"alloc": al, "run": p} for al, p in parts], fh, indent=2)
    print(f"{a.out}: Sharpe {sharpe:.2f} ann {annual * 100:.0f}% turn/d {turnover_daily * 100:.0f}% "
          f"margin {margin:.2f} MDD {mdd / book * 100:.0f}% gross {summary['avg_gross'] / book * 100:.0f}%")


if __name__ == "__main__":
    main()
