#!/usr/bin/env python3
"""CSV tables for the wq-report pages: shock_report_tables.py <summary.csv> <deepdive.md> <out-dir>"""
import csv, sys, os
SUM, DD, OUT = sys.argv[1:4]; os.makedirs(OUT, exist_ok=True)
R = {r["name"]: r for r in csv.DictReader(open(SUM))}
f = lambda r, k: float(r[k])
def row(label, n):
    r = R[n]; return [label, f"{f(r,'sh0'):.2f}", f"{f(r,'sh1'):.2f}", f"{f(r,'sh2'):.2f}", f"{f(r,'annual')*100:.0f}%", f"{f(r,'turn')*100:.0f}%", f"{f(r,'margin'):.2f}", f"{f(r,'mdd'):.0f}%", f"{f(r,'nl'):.1f} / {f(r,'ns'):.1f}", f"{f(r,'gross')*100:.0f}%"]
H = ["변형", "Sharpe 0bp", "1bp", "2bp", "연수익", "turn/일", "margin bps", "MDD", "종목 L/S", "gross"]
def write(name, header, rows):
    with open(f"{OUT}/{name}.csv", "w", newline="") as fh: w = csv.writer(fh); w.writerow(header); w.writerows(rows)
write("sensitivity", H, [row("기준: 중립 잔차가중 48h z≥2 R²≥0.3", "base"), row("창 24h", "win24"), row("창 96h", "win96"), row("가중: slope", "slope_z2"), row("가중: 부호만(±1)", "sign_z2"),
  row("방향성(중립화 없음) 48h", "dir48_resid_z2"), row("방향성 24h slope", "dir24_slope_z2"), row("대조: 추세 방향 충격", "ctrl_withtrend"), row("대조: 추세 필터 없는 2σ", "ctrl_any2s"), row("delay 1봉(1시간 늦게 체결)", "delay1"),
  row("5m봉 정시+5분 체결", "m5_z2"), row("5m봉 정시+15분 체결", "m5_z2_d3")])
zs = ["z0.5", "z1", "z1.25", "z1.5", "z1.75", "base", "z2.5", "z3", "z4"]
write("zladder", ["z ≥"] + H[1:], [row("2" if z == "base" else z[1:], z) for z in zs])
def r2row(r2):
    a = R["base" if r2 == "0.3" else f"r2_{r2}_z2"]; b = R[f"r2_{r2}_z1.5"]
    return [("0 (추세 필터 없음)" if r2 == "0" else r2), f"{f(a,'sh0'):.2f} / {f(a,'sh2'):.2f}", f"{f(a,'turn')*100:.0f}%", f"{f(a,'nl'):.1f} / {f(a,'ns'):.1f}", f"{f(b,'sh0'):.2f} / {f(b,'sh2'):.2f}", f"{f(b,'turn')*100:.0f}%", f"{f(b,'nl'):.1f} / {f(b,'ns'):.1f}"]
write("r2ladder", ["R² ≥", "z≥2 Sharpe 0/2bp", "turn/일", "종목 L/S", "z≥1.5 Sharpe 0/2bp", "turn/일", "종목 L/S"], [r2row(x) for x in ["0", "0.1", "0.2", "0.3", "0.4", "0.45", "0.5", "0.55", "0.6", "0.7"]])
write("universe", ["유니버스"] + H[1:], [row("30 (전체, 기준)", "base"), row("20 static", "uni20_static"), row("20 dynamic", "uni20_dynamic"), row("10 static", "uni10_static"), row("10 dynamic", "uni10_dynamic")])
if "long_only_neut" in R:
    write("sides", H, [row("기준 (중립, 양쪽)", "base"), row("상승추세 눌림만, 중립(눌림끼리 demean)", "long_only_neut"), row("상승추세 눌림만, 방향성", "long_only_dir"), row("하락추세 반등만, 방향성", "short_only_dir"),
      row("게이트: 시장 24h > +3%면 숏 제외", "gate_short_mkt3"), row("게이트: 시장 24h > +5%면 숏 제외", "gate_short_btcish_mkt5"), row("게이트: 시장 24h > 0이면 숏 제외", "gate_short_mkt0"), row("게이트: 시장 24h < -3%면 롱 제외", "gate_long_mkt3"), row("게이트: 양방향 ±3%", "gate_sym_mkt3")])
md = open(DD).read()
tr = {"all": "전체", "1 name entering": "동시 진입 1종목", "2–3 names": "동시 진입 2–3종목", "≥ 4 names": "동시 진입 ≥4종목(시장 전체 충격)", "long (uptrend dip)": "롱(상승추세 눌림)", "short (downtrend rip)": "숏(하락추세 반등)",
      "BTC up days": "BTC 상승일", "BTC down days": "BTC 하락일", "dispersion low": "분산 하위 1/3", "dispersion mid": "분산 중위 1/3", "dispersion high": "분산 상위 1/3", "days with ≥ 4 simultaneous entries": "동시 진입 ≥4종목 있는 날", "other days": "그 외 날"}
def mdtable(section, name, header):
    body = md.split(f"## {section}")[1].split("\n## ")[0].strip().splitlines()
    rows = [[c.strip() for c in l.strip("|").split("|")] for l in body if l.startswith("|") and not l.startswith("|---")][1:]
    for r in rows: r[0] = tr.get(r[0], r[0])
    write(name, header, rows)
mdtable("event study", "event", ["구간", "진입 수", "+1h", "+2h", "+4h", "+8h", "+24h"])
mdtable("regimes", "regimes", ["구간", "일수", "평균 일 PnL", "Sharpe 0bp", "Sharpe 2bp", "일 승률", "BTC 평균 일수익"])
mdtable("drawdowns", "drawdowns", ["고점", "저점", "회복", "깊이", "하락 기간(일)", "고점→저점 BTC"])
conc = md.split("## concentration")[1].split("\n## ")[0]
write("concentration", ["항목", "값"], [[l.lstrip("- ").split(":")[0], ":".join(l.lstrip("- ").split(":")[1:]).strip()] for l in conc.strip().splitlines()])
print("wrote", sorted(os.listdir(OUT)))
