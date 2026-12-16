"""Download Deribit DVOL hourly candles into data/aux/dvol_<ccy>.csv (ts,open,high,low,close).

usage: python3 -I fetch_dvol.py <currency> <start ISO date> <out csv>
Walks forward in windows of 900 hours; dedups on ts; ts in ms.
"""
import csv, json, sys, time, urllib.request, urllib.parse, datetime as dt

ccy, start, out = sys.argv[1], sys.argv[2], sys.argv[3]
start_ms = int(dt.datetime.fromisoformat(start).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
end_ms = int(time.time() * 1000)
step = 900 * 3600 * 1000
rows = {}
t = start_ms
while t < end_ms:
    q = urllib.parse.urlencode({"currency": ccy, "resolution": 3600,
                                "start_timestamp": t, "end_timestamp": min(t + step, end_ms)})
    url = "https://www.deribit.com/api/v2/public/get_volatility_index_data?" + q
    for attempt in range(5):
        try:
            with urllib.request.urlopen(url, timeout=30) as r:
                res = json.load(r)
            break
        except Exception as e:  # noqa
            print("retry", attempt, e, file=sys.stderr); time.sleep(2 * (attempt + 1))
    else:
        sys.exit("failed at %d" % t)
    data = res.get("result", {}).get("data", [])
    for ts, o, h, l, c in data:
        rows[int(ts)] = (o, h, l, c)
    print(ccy, dt.datetime.utcfromtimestamp(t / 1000).date(), len(data), file=sys.stderr)
    t += step
    time.sleep(0.25)
with open(out, "w", newline="") as f:
    w = csv.writer(f); w.writerow(["ts", "open", "high", "low", "close"])
    for ts in sorted(rows):
        w.writerow([ts, *rows[ts]])
print("wrote", out, len(rows), "rows")
