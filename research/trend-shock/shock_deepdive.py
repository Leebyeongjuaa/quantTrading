#!/usr/bin/env python3
"""Event study, regimes, concentration and drawdowns for one trend-shock run.
usage: shock_deepdive.py <run-dir> <panel-dir> [window=48]"""
import csv, json, math, sys, os
from collections import defaultdict
R, P = sys.argv[1], sys.argv[2]; WIN = int(sys.argv[3]) if len(sys.argv) > 3 else 48
sm = json.load(open(f"{R}/summary.json")); book = sm["booksize"]
# --- prices
close = {}
for fn in sorted(os.listdir(P)):
    if not fn.endswith(".csv"): continue
    sym = fn[:-4]; d = {}
    with open(f"{P}/{fn}") as f:
        for r in csv.DictReader(f): d[int(r["ts"])] = float(r["close"])
    close[sym] = d
# --- weights and pnl
W = []; syms = None
with open(f"{R}/weights.csv") as f:
    rd = csv.reader(f); syms = next(rd)[1:]
    for row in rd: W.append((int(row[0]), [float(x) for x in row[1:]]))
ts_list = [t for t, _ in W]; idx = {t: i for i, t in enumerate(ts_list)}
P_ = []
with open(f"{R}/pnl.csv") as f:
    for r in csv.DictReader(f): P_.append(r)
ZMIN = float(os.environ.get("ZMIN", "2")); R2MIN = float(os.environ.get("R2MIN", "0.3"))
def fit(sym, i):
    """(z, slope, r2) of the OLS line through the last WIN log closes ending at bar i, or None."""
    ts = ts_list[i - WIN + 1:i + 1]
    ys = [math.log(close[sym][t]) for t in ts if t in close[sym]]
    if len(ys) < WIN: return None
    n = WIN; xs = list(range(n)); mx = (n - 1) / 2; my = sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs); sxy = sum((x - mx) * (y - my) for x, y in zip(xs, ys))
    b = sxy / sxx; a = my - b * mx
    res = [y - (a + b * x) for x, y in zip(xs, ys)]
    sse = sum(r * r for r in res); sst = sum((y - my) ** 2 for y in ys)
    sd = math.sqrt(sse / (n - 2))
    if sd <= 0 or sst <= 0: return None
    return res[-1] / sd, b, 1 - sse / sst
def cond(f):
    return f is not None and f[2] >= R2MIN and abs(f[0]) >= ZMIN and f[0] * f[1] < 0
# --- event study
H = [1, 2, 4, 8, 24]
events = []  # (i, sym, z, dir, fwd[])
state = {s: False for s in syms}; simul = [0] * len(W)
fits = [None] * len(W)
for i in range(WIN, len(W)):
    fits[i] = {s: fit(s, i) for s in syms}
    new = [s for s in syms if cond(fits[i][s]) and not state[s]]
    for s in syms: state[s] = cond(fits[i][s])
    simul[i] = len(new)
    for sym in new:
        z, b, _ = fits[i][sym]
        d = 1 if b > 0 else -1
        c0 = close[sym].get(ts_list[i]); fwd = []
        for h in H:
            if i + h < len(ts_list) and ts_list[i + h] in close[sym] and c0: fwd.append(d * math.log(close[sym][ts_list[i + h]] / c0))
            else: fwd.append(None)
        events.append((i, sym, z, d, fwd, len(new)))
def bucket_row(name, evs):
    out = [name, str(len(evs))]
    for k in range(len(H)):
        xs = [e[4][k] for e in evs if e[4][k] is not None]
        if not xs: out.append("-"); continue
        out.append(f"{sum(xs)/len(xs)*100:+.2f}% ({sum(1 for x in xs if x > 0)/len(xs)*100:.0f}%)")
    return out
print("## event study (n=%d)" % len(events))
print("| bucket | n | " + " | ".join(f"+{h}h" for h in H) + " |"); print("|---" * (len(H) + 2) + "|")
for name, cond in [("|z| 2–2.5", lambda e: 2 <= abs(e[2]) < 2.5), ("|z| 2.5–3", lambda e: 2.5 <= abs(e[2]) < 3), ("|z| ≥ 3", lambda e: abs(e[2]) >= 3), ("all", lambda e: True),
                   ("1 name entering", lambda e: e[5] == 1), ("2–3 names", lambda e: 2 <= e[5] <= 3), ("≥ 4 names", lambda e: e[5] >= 4),
                   ("long (uptrend dip)", lambda e: e[3] > 0), ("short (downtrend rip)", lambda e: e[3] < 0)]:
    print("| " + " | ".join(bucket_row(name, [e for e in events if cond(e)])) + " |")
n4bars = sum(1 for n in simul if n >= 4)
# --- daily series
days = defaultdict(lambda: dict(pnl=0.0, to=0.0, entries=0, max_simul=0))
for i, r in enumerate(P_):
    d = r["datetime"][:10]; days[d]["pnl"] += float(r["pnl"]); days[d]["to"] += float(r["turnover"])
    days[d]["max_simul"] = max(days[d]["max_simul"], simul[i])
dk = sorted(days)
# BTC daily return and dispersion from last close of each UTC day
daylast = {}
for t in ts_list:
    import datetime; d = datetime.datetime.fromtimestamp(t / 1000, datetime.timezone.utc).strftime("%Y-%m-%d"); daylast[d] = t
btc = {}; disp = {}
prev_t = None
for d in dk:
    t = daylast.get(d)
    if prev_t is not None and t is not None:
        rets = [math.log(close[s][t] / close[s][prev_t]) for s in syms if t in close[s] and prev_t in close[s]]
        btc[d] = math.log(close["BTC"][t] / close["BTC"][prev_t]) if t in close["BTC"] and prev_t in close["BTC"] else None
        m = sum(rets) / len(rets); disp[d] = math.sqrt(sum((x - m) ** 2 for x in rets) / (len(rets) - 1))
    if t is not None: prev_t = t
def sharpe(xs):
    n = len(xs); m = sum(xs) / n; v = sum((x - m) ** 2 for x in xs) / (n - 1); return m / math.sqrt(v) * math.sqrt(365) if v > 0 else float("nan")
def regime(name, ds):
    if len(ds) < 10: return
    p0 = [days[d]["pnl"] for d in ds]; p2 = [days[d]["pnl"] - days[d]["to"] * book * 2 / 1e4 for d in ds]
    b = [btc[d] for d in ds if btc.get(d) is not None]
    print(f"| {name} | {len(ds)} | {sum(p0)/len(p0)/book*100:+.3f}% | {sharpe(p0):.2f} | {sharpe(p2):.2f} | {sum(1 for x in p0 if x > 0)/len(p0)*100:.0f}% | {sum(b)/len(b)*100:+.2f}% |")
print("\n## regimes"); print("| regime | days | mean daily PnL | Sharpe 0 | Sharpe 2bp | day hit | BTC mean |"); print("|---|---|---|---|---|---|---|")
dv = [d for d in dk if btc.get(d) is not None]
regime("BTC up days", [d for d in dv if btc[d] > 0]); regime("BTC down days", [d for d in dv if btc[d] <= 0])
regime("|BTC daily| ≥ 3%", [d for d in dv if abs(btc[d]) >= 0.03]); regime("|BTC daily| < 3%", [d for d in dv if abs(btc[d]) < 0.03])
sd = sorted(dv, key=lambda d: disp[d]); k = len(sd) // 3
regime("dispersion low", sd[:k]); regime("dispersion mid", sd[k:2 * k]); regime("dispersion high", sd[2 * k:])
regime("days with ≥ 4 simultaneous entries", [d for d in dv if days[d]["max_simul"] >= 4]); regime("other days", [d for d in dv if days[d]["max_simul"] < 4])
regime("all", dv)
# --- concentration
tot = sm["total_pnl"]
symtot = defaultdict(float)
with open(f"{R}/symbol_daily.csv") as f:
    for r in csv.DictReader(f): symtot[r["symbol"]] += float(r["pnl"])
ranked = sorted(symtot.items(), key=lambda kv: -kv[1])
top5 = ranked[:5]
bars = sorted((float(r["pnl"]) for r in P_), reverse=True); n1 = max(1, len(bars) // 100)
nz = [float(r["pnl"]) for r in P_ if float(r["pnl"]) != 0]
print("\n## concentration")
print(f"- top-5 names: {sum(v for _, v in top5)/tot*100:.0f}% (" + ", ".join(f"{s} {v/tot*100:.0f}%" for s, v in top5) + ")")
print(f"- best 1% of bars ({n1}) = {sum(bars[:n1])/tot*100:.0f}% of PnL; losing names {sum(1 for _, v in ranked if v < 0)} / {len(ranked)}; worst: " + ", ".join(f"{s} {v/tot*100:.0f}%" for s, v in ranked[-3:]))
print(f"- book empty {sum(1 for r in P_ if int(r['long'])+int(r['short'])==0)/len(P_)*100:.0f}% of bars; bar hit rate {sum(1 for x in nz if x > 0)/len(nz)*100:.1f}%; entries {len(events)}; bars with ≥4 entries {n4bars}")
# --- drawdowns (daily)
cum = 0.0; peak = 0.0; peak_d = dk[0]; dds = []; cur = None
for d in dk:
    cum += days[d]["pnl"]
    if cum >= peak:
        if cur: cur["recover"] = d; dds.append(cur); cur = None
        peak = cum; peak_d = d
    else:
        dd = (peak - cum) / book
        if cur is None: cur = dict(peak=peak_d, trough=d, depth=dd, recover=None)
        elif dd > cur["depth"]: cur["trough"] = d; cur["depth"] = dd
if cur: dds.append(cur)
import datetime
def btcchg(a, b):
    ta, tb = daylast.get(a), daylast.get(b); return (close["BTC"][tb] / close["BTC"][ta] - 1) * 100 if ta and tb else float("nan")
print("\n## drawdowns"); print("| peak | trough | recover | depth | days down | BTC peak→trough |"); print("|---|---|---|---|---|---|")
for x in sorted(dds, key=lambda x: -x["depth"])[:3]:
    dn = (datetime.date.fromisoformat(x["trough"]) - datetime.date.fromisoformat(x["peak"])).days
    print(f"| {x['peak']} | {x['trough']} | {x['recover'] or 'open'} | {x['depth']*100:.1f}% | {dn} | {btcchg(x['peak'], x['trough']):+.1f}% |")
