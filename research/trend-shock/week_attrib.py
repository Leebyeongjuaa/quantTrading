import csv, math, sys, os, datetime
from collections import defaultdict
R, P, T0, T1 = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]   # window in 'YYYY-MM-DD HH:MM' UTC
book = 1_000_000
close = {}
for fn in os.listdir(P):
    if fn.endswith(".csv"):
        with open(f"{P}/{fn}") as f: close[fn[:-4]] = {int(r["ts"]): float(r["close"]) for r in csv.DictReader(f)}
W = []; 
with open(f"{R}/weights.csv") as f:
    rd = csv.reader(f); syms = next(rd)[1:]
    for row in rd: W.append((int(row[0]), [float(x) for x in row[1:]]))
pnl = {}
with open(f"{R}/pnl.csv") as f:
    for r in csv.DictReader(f): pnl[int(r["ts"])] = r
fmt = lambda ts: datetime.datetime.fromtimestamp(ts/1000, datetime.timezone.utc).strftime("%Y-%m-%d %H:%M")
# attribution: weight at t earns close[t+1]/close[t]-1, booked at t+1
day = defaultdict(lambda: defaultdict(float)); side = defaultdict(lambda: [0.0, 0.0]); bars = []
check = defaultdict(float)
for i in range(len(W) - 1):
    t, w = W[i]; t1 = W[i + 1][0]; d = fmt(t1)
    if not (T0 <= d < T1): continue
    row = []
    for j, s in enumerate(syms):
        if w[j] == 0 or t not in close[s] or t1 not in close[s]: continue
        r = close[s][t1] / close[s][t] - 1; p = w[j] * r
        day[d[:10]][s] += p; side[d[:10]][0 if w[j] > 0 else 1] += p; check[d[:10]] += p
        row.append((s, w[j], r, p))
    if row: bars.append((d, float(pnl[t1]["pnl"]), row))
print("| day | PnL % book | long side | short side | BTC day | attribution check |"); print("|---|---|---|---|---|---|")
for d in sorted(day):
    ts = [t for t, _ in W if fmt(t)[:10] == d]
    b = close["BTC"]; btc = (b[ts[-1]] / b[ts[0] - 3600000] - 1) * 100 if ts and (ts[0] - 3600000) in b else float("nan")
    tot = sum(float(pnl[t]["pnl"]) for t in pnl if fmt(t)[:10] == d)
    print(f"| {d} | {tot/book*100:+.2f}% | {side[d][0]/book*100:+.2f}% | {side[d][1]/book*100:+.2f}% | {btc:+.1f}% | {check[d]/book*100:+.2f}% |")
for d in sys.argv[5:]:
    print(f"\n### {d} by symbol (% book)")
    for s, p in sorted(day[d].items(), key=lambda kv: kv[1])[:6] + sorted(day[d].items(), key=lambda kv: kv[1])[-2:]:
        print(f"- {s}: {p/book*100:+.2f}%")
    print(f"\n### {d} worst bars (booked at bar close; weight % book, next-bar return)")
    for bd, bp, row in sorted([b for b in bars if b[0].startswith(d)], key=lambda b: b[1])[:5]:
        print(f"- {bd}  {bp/book*100:+.2f}%: " + ", ".join(f"{s} w{w/book*100:+.0f}% r{r*100:+.1f}%" for s, w, r, p in sorted(row, key=lambda x: x[3])[:4]))
