#!/usr/bin/env python3
"""Summary table for every run dir: daily-aggregated Sharpe at 0/1/2 bps and the summary.json fields."""
import csv, json, math, sys, os
from collections import defaultdict
R = sys.argv[1]
def sharpe(xs):
    n = len(xs); m = sum(xs)/n; v = sum((x-m)**2 for x in xs)/(n-1)
    return m/math.sqrt(v)*math.sqrt(365) if v > 0 else float('nan')
def stats(d):
    sm = json.load(open(f"{d}/summary.json")); book = sm["booksize"]
    days = defaultdict(lambda: [0.0, 0.0]); nonempty = 0; nbars = 0
    with open(f"{d}/pnl.csv") as f:
        for r in csv.DictReader(f):
            nbars += 1
            day = r["datetime"][:10]; days[day][0] += float(r["pnl"]); days[day][1] += float(r["turnover"])
            if int(r["long"]) + int(r["short"]) > 0: nonempty += 1
    ks = sorted(days)
    sh = [sharpe([days[k][0] - days[k][1]*book*b/1e4 for k in ks]) for b in (0, 1, 2)]
    yearly = {}
    for y in sorted({k[:4] for k in ks}):
        xs = [days[k][0] for k in ks if k.startswith(y)]
        if len(xs) > 30: yearly[y] = round(sharpe(xs), 2)
    return dict(name=os.path.basename(d), sh0=sh[0], sh1=sh[1], sh2=sh[2], sharpe_bar=sm["sharpe"], annual=sm["annual_return"],
                turn=sm["turnover_daily"], margin=sm["margin_bps"], mdd=sm["max_drawdown_pct"], nl=sm["avg_long_count"], ns=sm["avg_short_count"],
                gross=sm["avg_gross"]/book, empty=1-nonempty/nbars, yearly=" / ".join(f"{v}" for v in yearly.values()), total=sm["total_pnl"]/book)
rows = [stats(f"{R}/{n}") for n in sorted(os.listdir(R)) if os.path.exists(f"{R}/{n}/summary.json")]
w = csv.DictWriter(sys.stdout, fieldnames=list(rows[0].keys())); w.writeheader()
for r in rows:
    w.writerow({k: (f"{v:.4f}" if isinstance(v, float) else v) for k, v in r.items()})
