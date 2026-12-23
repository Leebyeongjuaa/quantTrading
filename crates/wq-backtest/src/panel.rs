//! Data panel: aligned `T × N` matrices of the standard fields for a universe of instruments.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{bail, Context, Result};
use statarb_backtest::data::{load_csv, parse_ts, resample, Bar};

use crate::mat::Mat;

#[derive(Debug, Clone)]
pub struct Panel {
    pub symbols: Vec<String>,
    /// Bar open times, Unix ms, ascending.
    pub ts: Vec<i64>,
    pub open: Mat,
    pub high: Mat,
    pub low: Mat,
    pub close: Mat,
    pub volume: Mat,
    /// Dollar volume (`volume * close`, or quote volume when present in the CSV).
    pub dollar_volume: Mat,
    /// `close_t / close_{t-1} - 1`; NaN on the first bar of each instrument.
    pub returns: Mat,
    /// `(high + low + close) / 3` proxy for VWAP.
    pub vwap: Mat,
    pub interval_ms: i64,
    /// External series attached with `add_aux*`, usable in expressions by name.
    pub aux: BTreeMap<String, Mat>,
}

impl Panel {
    pub fn t(&self) -> usize {
        self.ts.len()
    }
    pub fn n(&self) -> usize {
        self.symbols.len()
    }

    pub fn bars_per_year(&self) -> f64 {
        365.25 * 86_400_000.0 / self.interval_ms as f64
    }

    pub fn bars_per_day(&self) -> f64 {
        86_400_000.0 / self.interval_ms as f64
    }

    /// Builds a panel from per-instrument bar series. Timestamps are the union of all series;
    /// instruments missing a bar get NaN there.
    pub fn from_series(series: Vec<(String, Vec<Bar>)>) -> Result<Panel> {
        if series.is_empty() {
            bail!("no instruments");
        }
        let mut all_ts: BTreeSet<i64> = BTreeSet::new();
        for (_, bars) in &series {
            all_ts.extend(bars.iter().map(|b| b.ts));
        }
        let ts: Vec<i64> = all_ts.into_iter().collect();
        if ts.len() < 2 {
            bail!("need at least two bars");
        }
        let n = series.len();
        let t = ts.len();
        let mut p = Panel {
            symbols: series.iter().map(|(s, _)| s.clone()).collect(),
            ts: ts.clone(),
            open: Mat::nan(t, n),
            high: Mat::nan(t, n),
            low: Mat::nan(t, n),
            close: Mat::nan(t, n),
            volume: Mat::nan(t, n),
            dollar_volume: Mat::nan(t, n),
            returns: Mat::nan(t, n),
            vwap: Mat::nan(t, n),
            interval_ms: 0,
            aux: BTreeMap::new(),
        };
        let mut gaps: Vec<i64> = ts.windows(2).map(|w| w[1] - w[0]).collect();
        gaps.sort_unstable();
        p.interval_ms = gaps[gaps.len() / 2].max(1);

        for (i, (_, bars)) in series.iter().enumerate() {
            let mut idx = 0usize;
            let mut prev_close = f64::NAN;
            for b in bars {
                while idx < t && ts[idx] < b.ts {
                    idx += 1;
                }
                if idx >= t || ts[idx] != b.ts {
                    continue;
                }
                p.open.set(idx, i, b.open);
                p.high.set(idx, i, b.high);
                p.low.set(idx, i, b.low);
                p.close.set(idx, i, b.close);
                p.volume.set(idx, i, b.volume);
                p.dollar_volume.set(idx, i, b.volume * b.close);
                p.vwap.set(idx, i, (b.high + b.low + b.close) / 3.0);
                if prev_close.is_finite() && prev_close > 0.0 {
                    p.returns.set(idx, i, b.close / prev_close - 1.0);
                }
                prev_close = b.close;
            }
        }
        Ok(p)
    }

    /// Loads every `*.csv` in `dir` as one instrument named after the file stem. With `bar`,
    /// each series is resampled to that interval first.
    pub fn load_dir(dir: impl AsRef<Path>, bar_ms: Option<i64>) -> Result<Panel> {
        let dir = dir.as_ref();
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .with_context(|| format!("read {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.extension()
                    .map(|e| e.eq_ignore_ascii_case("csv"))
                    .unwrap_or(false)
            })
            .collect();
        files.sort();
        if files.is_empty() {
            bail!("no CSV files in {}", dir.display());
        }
        let mut series = Vec::new();
        for f in files {
            let name = f
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("?")
                .to_string();
            let mut bars = load_csv(&f)?;
            if let Some(ms) = bar_ms {
                bars = resample(&bars, ms);
            }
            if bars.len() >= 2 {
                series.push((name, bars));
            }
        }
        Self::from_series(series)
    }

    /// Standard or aux field by name, as used in expressions.
    pub fn field(&self, name: &str) -> Option<&Mat> {
        Some(match name {
            "open" => &self.open,
            "high" => &self.high,
            "low" => &self.low,
            "close" => &self.close,
            "volume" => &self.volume,
            "dollar_volume" => &self.dollar_volume,
            "returns" => &self.returns,
            "vwap" => &self.vwap,
            _ => return self.aux.get(name),
        })
    }

    /// Names of the attached aux fields.
    pub fn aux_names(&self) -> Vec<&str> {
        self.aux.keys().map(String::as_str).collect()
    }

    /// Aligns a `(ts, value)` series to the panel clock without look-ahead: bar `t` gets the
    /// last value stamped at or before `ts[t]`, NaN before the first point. Stamp each value
    /// with the bar-open time of the bar in which it became known (same convention as the
    /// candles); a coarser series must be shifted by the caller.
    fn align(&self, series: &[(i64, f64)]) -> Vec<f64> {
        let mut out = vec![f64::NAN; self.t()];
        let mut j = 0usize;
        let mut cur = f64::NAN;
        for (t, &ts) in self.ts.iter().enumerate() {
            while j < series.len() && series[j].0 <= ts {
                cur = series[j].1;
                j += 1;
            }
            out[t] = cur;
        }
        out
    }

    /// Attaches one series as field `name`, broadcast to every instrument.
    pub fn add_aux(&mut self, name: &str, series: &[(i64, f64)]) {
        let col = self.align(series);
        let mut m = Mat::nan(self.t(), self.n());
        for i in 0..self.n() {
            m.set_column(i, &col);
        }
        self.aux.insert(name.to_string(), m);
    }

    /// Attaches per-instrument series as field `name`; instruments without one stay NaN.
    pub fn add_aux_per_symbol(
        &mut self,
        name: &str,
        by_symbol: &BTreeMap<String, Vec<(i64, f64)>>,
    ) {
        let mut m = Mat::nan(self.t(), self.n());
        for (i, sym) in self.symbols.iter().enumerate() {
            if let Some(series) = by_symbol.get(sym) {
                m.set_column(i, &self.align(series));
            }
        }
        self.aux.insert(name.to_string(), m);
    }

    /// Loads an aux source: a CSV file (`ts,value`, or OHLC-style where `close` is used) that is
    /// broadcast to all instruments, or a directory of `<SYMBOL>.csv` per-instrument files.
    pub fn add_aux_path(&mut self, name: &str, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if path.is_dir() {
            let mut by_symbol = BTreeMap::new();
            for e in std::fs::read_dir(path).with_context(|| format!("read {}", path.display()))? {
                let f = e?.path();
                if f.extension().map(|x| x.eq_ignore_ascii_case("csv")) != Some(true) {
                    continue;
                }
                let sym = f
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("?")
                    .to_string();
                by_symbol.insert(sym, load_aux_csv(&f)?);
            }
            if by_symbol.is_empty() {
                bail!("no CSV files in {}", path.display());
            }
            self.add_aux_per_symbol(name, &by_symbol);
        } else {
            let series = load_aux_csv(path)?;
            self.add_aux(name, &series);
        }
        Ok(())
    }

    pub const FIELDS: &'static [&'static str] = &[
        "open",
        "high",
        "low",
        "close",
        "volume",
        "dollar_volume",
        "returns",
        "vwap",
    ];
}

/// Reads a `(ts, value)` series: the timestamp column plus `close`/`value` or, failing that,
/// the second column. Sorted and de-duplicated by timestamp.
pub fn load_aux_csv(path: impl AsRef<Path>) -> Result<Vec<(i64, f64)>> {
    let path = path.as_ref();
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .trim(csv::Trim::All)
        .flexible(true)
        .from_path(path)
        .with_context(|| format!("open {}", path.display()))?;
    let headers: Vec<String> = rdr
        .headers()?
        .iter()
        .map(|h| h.to_ascii_lowercase())
        .collect();
    let find = |names: &[&str]| headers.iter().position(|h| names.contains(&h.as_str()));
    let ts_i = find(&[
        "ts",
        "timestamp",
        "time",
        "date",
        "datetime",
        "open_time",
        "t",
    ])
    .context("no timestamp column")?;
    let v_i = find(&["close", "c", "value", "v"])
        .or_else(|| (headers.len() > 1).then_some(if ts_i == 0 { 1 } else { 0 }))
        .context("no value column")?;
    let mut out = Vec::new();
    for (line, rec) in rdr.records().enumerate() {
        let rec = rec?;
        let cell = |i: usize| rec.get(i).unwrap_or("");
        let v: f64 = match cell(v_i) {
            "" | "nan" | "NaN" => f64::NAN,
            c => c
                .parse()
                .with_context(|| format!("{}:{}: bad number {c:?}", path.display(), line + 2))?,
        };
        out.push((parse_ts(cell(ts_i))?, v));
    }
    out.sort_by_key(|x| x.0);
    out.dedup_by_key(|x| x.0);
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn bars(ts0: i64, closes: &[f64]) -> Vec<Bar> {
        closes
            .iter()
            .enumerate()
            .map(|(i, c)| Bar {
                ts: ts0 + i as i64 * 3_600_000,
                open: *c,
                high: *c + 1.0,
                low: *c - 1.0,
                close: *c,
                volume: 10.0,
            })
            .collect()
    }

    #[test]
    fn union_timestamps_and_returns() {
        let p = Panel::from_series(vec![
            ("A".into(), bars(0, &[10.0, 11.0, 12.1])),
            ("B".into(), bars(3_600_000, &[100.0, 90.0])),
        ])
        .unwrap();
        assert_eq!(p.t(), 3);
        assert_eq!(p.n(), 2);
        assert_eq!(p.interval_ms, 3_600_000);
        assert!(p.close.get(0, 1).is_nan());
        assert!((p.returns.get(1, 0) - 0.1).abs() < 1e-12);
        assert!((p.returns.get(2, 1) + 0.1).abs() < 1e-12);
        assert!(p.returns.get(1, 1).is_nan());
        assert_eq!(p.dollar_volume.get(2, 0), 121.0);
    }

    #[test]
    fn aux_forward_fills_without_look_ahead() {
        let mut p = Panel::from_series(vec![
            ("A".into(), bars(1000, &[1.0, 2.0, 3.0, 4.0])),
            ("B".into(), bars(1000, &[1.0, 2.0, 3.0, 4.0])),
        ])
        .unwrap();
        let step = p.interval_ms;
        // value stamped between bar 1 and bar 2 is first visible at bar 2; nothing before bar 1
        p.add_aux(
            "x",
            &[
                (1000 + step, 10.0),
                (1000 + step + step / 2, 20.0),
                (1000 + 3 * step, 30.0),
            ],
        );
        let m = p.field("x").unwrap();
        assert!(m.get(0, 0).is_nan());
        assert_eq!(m.get(1, 0), 10.0);
        assert_eq!(m.get(2, 1), 20.0);
        assert_eq!(m.get(3, 1), 30.0);
        let mut by = BTreeMap::new();
        by.insert("B".to_string(), vec![(1000, 5.0)]);
        p.add_aux_per_symbol("y", &by);
        let y = p.field("y").unwrap();
        assert!(y.get(3, 0).is_nan());
        assert_eq!(y.get(3, 1), 5.0);
        assert_eq!(p.aux_names(), vec!["x", "y"]);
    }
}
