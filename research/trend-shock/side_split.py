import csv, math, sys, os, datetime
from collections import defaultdict
R, P = sys.argv[1], sys.argv[2]; book = 1_000_000
close = {}
for fn in os.listdir(P):
    if fn.endswith(".csv"):
        with open(f"{P}/{fn}") as f: close[fn[:-4]] = {int(r["ts"]): float(r["close"]) for r in csv.DictReader(f)}
W = []
with open(f"{R}/weights.csv") as f:
    rd = csv.reader(f); syms = next(rd)[1:]
    for row in rd: W.append((int(row[0]), [float(x) for x in row[1:]]))
fmt = lambda ts: datetime.datetime.fromtimestamp(ts/1000, datetime.timezone.utc).strftime("%Y-%m-%d")
ts_list = [t for t, _ in W]
def sharpe(xs):
    n = len(xs); m = sum(xs)/n; v = sum((x-m)**2 for x in xs)/(n-1); return m/math.sqrt(v)*math.sqrt(365) if v > 0 else float("nan")
daily = defaultdict(lambda: [0.0, 0.0, 0.0, 0.0])   # long pnl, short pnl, long turnover-ish gross, short gross
bucket = defaultdict(lambda: [[], []])              # BTC trailing-24h return bucket -> per-bar long/short pnl
worst_short_bars = []
for i in range(len(W) - 1):
    t, w = W[i]; t1 = W[i+1][0]; d = fmt(t1)
    b24 = None
    if i >= 24 and t in close["BTC"] and ts_list[i-24] in close["BTC"]: b24 = close["BTC"][t] / close["BTC"][ts_list[i-24]] - 1
    lp = sp = 0.0
    for j, s in enumerate(syms):
        if w[j] == 0 or t not in close[s] or t1 not in close[s]: continue
        p = w[j] * (close[s][t1] / close[s][t] - 1)
        if w[j] > 0: lp += p; daily[d][2] += w[j]
        else: sp += p; daily[d][3] -= w[j]
        if w[j] < 0: worst_short_bars.append((p, fmt(t1), s, w[j], close[s][t1]/close[s][t]-1))
    daily[d][0] += lp; daily[d][1] += sp
    if b24 is not None:
        k = "BTC 24h < -3%" if b24 < -0.03 else "BTC 24h -3..0%" if b24 < 0 else "BTC 24h 0..+3%" if b24 < 0.03 else "BTC 24h > +3%"
        bucket[k][0].append(lp); bucket[k][1].append(sp)
days = sorted(daily)
print("| period | long side PnL % book | Sharpe | short side PnL % book | Sharpe | both |"); print("|---|---|---|---|---|---|")
for name, ds in [("all", days)] + [(y, [d for d in days if d.startswith(y)]) for y in ("2024", "2025", "2026")] + [("2026-10-07 .. 2026-12-23", [d for d in days if d >= "2026-10-07"])]:
    L = [daily[d][0] for d in ds]; Sx = [daily[d][1] for d in ds]
    print(f"| {name} | {sum(L)/book*100:+.0f}% | {sharpe(L):.2f} | {sum(Sx)/book*100:+.0f}% | {sharpe(Sx):.2f} | {sharpe([a+b for a,b in zip(L,Sx)]):.2f} |")
print("\n| BTC trailing 24h return at signal time | bars | long side PnL/bar (bps of book) | short side PnL/bar | short hit |"); print("|---|---|---|---|---|")
for k in ["BTC 24h < -3%", "BTC 24h -3..0%", "BTC 24h 0..+3%", "BTC 24h > +3%"]:
    L, Sx = bucket[k]; nz = [x for x in Sx if x != 0]
    print(f"| {k} | {len(L)} | {sum(L)/len(L)/book*1e4:+.2f} | {sum(Sx)/len(Sx)/book*1e4:+.2f} | {sum(1 for x in nz if x > 0)/max(1,len(nz))*100:.0f}% |")
print("\nworst short-side bars (% book): " + "; ".join(f"{d} {s} {p/book*100:+.1f}% (r {r*100:+.0f}%)" for p, d, s, w, r in sorted(worst_short_bars)[:8]))
print("best short-side bars: " + "; ".join(f"{d} {s} {p/book*100:+.1f}%" for p, d, s, w, r in sorted(worst_short_bars)[-5:]))
