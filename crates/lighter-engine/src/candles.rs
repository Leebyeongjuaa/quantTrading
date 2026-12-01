//! Candle utilities: resampling Lighter's native resolutions into arbitrary bar sizes
//! (e.g. 5m -> 10m, which Lighter does not serve) and CSV export.

use std::io::Write;

use crate::error::{Error, Result};
use crate::types::Candle;

/// Aggregates `candles` (sorted or not) into `target_ms` buckets aligned to the Unix epoch.
/// Buckets with no source candle are omitted, matching Lighter's own behaviour.
pub fn resample(candles: &[Candle], target_ms: i64) -> Vec<Candle> {
    if target_ms <= 0 || candles.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<Candle> = candles.to_vec();
    sorted.sort_by_key(|c| c.open_time_ms);
    let mut out: Vec<Candle> = Vec::new();
    for c in sorted {
        let bucket = c.open_time_ms.div_euclid(target_ms) * target_ms;
        match out.last_mut() {
            Some(last) if last.open_time_ms == bucket => {
                last.high = last.high.max(c.high);
                last.low = last.low.min(c.low);
                last.close = c.close;
                last.volume += c.volume;
                last.quote_volume += c.quote_volume;
            }
            _ => out.push(Candle {
                open_time_ms: bucket,
                ..c
            }),
        }
    }
    out
}

pub const CSV_HEADER: &str = "ts,open,high,low,close,volume,quote_volume";

/// Writes `ts,open,high,low,close,volume,quote_volume` with `ts` in Unix milliseconds. This is
/// the input format of the `statarb-backtest` crate.
pub fn write_csv<W: Write>(mut w: W, candles: &[Candle]) -> Result<()> {
    writeln!(w, "{CSV_HEADER}").map_err(io_err)?;
    for c in candles {
        writeln!(
            w,
            "{},{},{},{},{},{},{}",
            c.open_time_ms, c.open, c.high, c.low, c.close, c.volume, c.quote_volume
        )
        .map_err(io_err)?;
    }
    Ok(())
}

/// Reads a CSV written by [`write_csv`] (header required), sorted by `ts`.
pub fn read_csv<R: std::io::BufRead>(r: R) -> Result<Vec<Candle>> {
    let mut out = Vec::new();
    for (i, line) in r.lines().enumerate() {
        let line = line.map_err(io_err)?;
        if i == 0 || line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < 7 {
            return Err(Error::Config(format!(
                "csv line {}: expected 7 fields",
                i + 1
            )));
        }
        let num = |j: usize| -> Result<f64> {
            f[j].parse::<f64>()
                .map_err(|e| Error::Config(format!("csv line {}: field {j}: {e}", i + 1)))
        };
        out.push(Candle {
            open_time_ms: f[0]
                .parse::<i64>()
                .map_err(|e| Error::Config(format!("csv line {}: ts: {e}", i + 1)))?,
            open: num(1)?,
            high: num(2)?,
            low: num(3)?,
            close: num(4)?,
            volume: num(5)?,
            quote_volume: num(6)?,
        });
    }
    out.sort_by_key(|c| c.open_time_ms);
    Ok(out)
}

/// Appends `fresh` bars to `existing`: bars at or after the last existing timestamp are
/// replaced (the last stored bar may have been downloaded before it closed), older fresh bars
/// are ignored. Returns the merged series and how many bars were added or replaced.
pub fn merge_update(existing: &[Candle], fresh: &[Candle]) -> (Vec<Candle>, usize) {
    let Some(last) = existing.last().map(|c| c.open_time_ms) else {
        let mut v = fresh.to_vec();
        v.sort_by_key(|c| c.open_time_ms);
        let n = v.len();
        return (v, n);
    };
    let mut out: Vec<Candle> = existing
        .iter()
        .filter(|c| c.open_time_ms < last)
        .cloned()
        .collect();
    let mut add: Vec<Candle> = fresh
        .iter()
        .filter(|c| c.open_time_ms >= last)
        .cloned()
        .collect();
    add.sort_by_key(|c| c.open_time_ms);
    add.dedup_by_key(|c| c.open_time_ms);
    if add.is_empty() {
        // Nothing newer: keep the stored last bar as it was.
        return (existing.to_vec(), 0);
    }
    let n = add.len();
    out.extend(add);
    (out, n)
}

fn io_err(e: std::io::Error) -> Error {
    Error::Config(format!("io error: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_round_trip_and_merge() {
        let bars = vec![
            c(0, 1.0, 2.0, 0.5, 1.5, 10.0),
            c(60, 1.5, 2.5, 1.0, 2.0, 20.0),
        ];
        let mut buf = Vec::new();
        write_csv(&mut buf, &bars).unwrap();
        let back = read_csv(std::io::Cursor::new(buf)).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back[1].open_time_ms, 60 * 60_000);
        assert_eq!(back[1].quote_volume, 20.0 * 2.0);
        // Fresh data replaces the last stored bar and appends newer ones; older bars are ignored.
        let fresh = vec![
            c(0, 9.0, 9.0, 9.0, 9.0, 9.0),
            c(60, 1.5, 3.0, 1.0, 2.5, 25.0),
            c(120, 2.5, 3.0, 2.0, 2.8, 5.0),
        ];
        let (merged, n) = merge_update(&back, &fresh);
        assert_eq!(n, 2);
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0].open, 1.0);
        assert_eq!(merged[1].high, 3.0);
        assert_eq!(merged[2].open_time_ms, 120 * 60_000);
        let (same, n0) = merge_update(&merged, &[]);
        assert_eq!(n0, 0);
        assert_eq!(same.len(), 3);
    }

    fn c(t_min: i64, o: f64, h: f64, l: f64, cl: f64, v: f64) -> Candle {
        Candle {
            open_time_ms: t_min * 60_000,
            open: o,
            high: h,
            low: l,
            close: cl,
            volume: v,
            quote_volume: v * cl,
        }
    }

    #[test]
    fn five_minute_to_ten_minute() {
        let src = vec![
            c(0, 1.0, 2.0, 0.5, 1.5, 1.0),
            c(5, 1.5, 3.0, 1.0, 2.5, 2.0),
            c(10, 2.5, 2.6, 2.4, 2.5, 1.0),
        ];
        let out = resample(&src, 600_000);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].open_time_ms, 0);
        assert_eq!(out[0].open, 1.0);
        assert_eq!(out[0].high, 3.0);
        assert_eq!(out[0].low, 0.5);
        assert_eq!(out[0].close, 2.5);
        assert_eq!(out[0].volume, 3.0);
        assert_eq!(out[1].open_time_ms, 600_000);
    }

    #[test]
    fn unsorted_input_and_gaps() {
        let src = vec![
            c(25, 1.0, 1.0, 1.0, 1.0, 1.0),
            c(5, 2.0, 2.0, 2.0, 2.0, 1.0),
            c(0, 3.0, 3.0, 3.0, 3.0, 1.0),
        ];
        let out = resample(&src, 600_000);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].open, 3.0);
        assert_eq!(out[0].close, 2.0);
        assert_eq!(out[1].open_time_ms, 20 * 60_000);
    }
}
