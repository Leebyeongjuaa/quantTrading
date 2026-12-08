#!/bin/bash
# All wq-bt runs for research/trend-shock.md. Usage: research/trend-shock/shock_runs.sh <runs-dir>
# Then: shock_tables.py <runs-dir> > summary.csv ; shock_deepdive.py <runs-dir>/base data/crypto30_long 48
cd "$(git rev-parse --show-toplevel)"
R=$1; mkdir -p $R
BT=target/release/wq-bt
L=data/crypto30_long; F=data/crypto30_5m
# sig <weight> <win> <z> <r2> <cond>   cond: ct (counter-trend) | wt (with-trend) | any
sig() { local w=$1 win=$2 z=$3 r2=$4 cond=$5
  local W; case $w in resid) W="-ts_resid(log(close), $win)";; slope) W="ts_slope(log(close), $win)";; sign) W="sign(ts_slope(log(close), $win))";; rev) W="ts_resid(log(close), $win)";; esac
  local C="abs(ts_resid_z(log(close), $win)) >= $z"
  [ "$r2" != "0" ] && C="ts_r2(log(close), $win) >= $r2 && $C"
  case $cond in ct) C="$C && ts_resid_z(log(close), $win) * ts_slope(log(close), $win) < 0";; wt) C="$C && ts_resid_z(log(close), $win) * ts_slope(log(close), $win) > 0";; esac
  echo "keep_if($W, $C)"; }
band() { local lo=$1 hi=$2; echo "keep_if(-ts_resid(log(close), 48), ts_r2(log(close), 48) >= 0.3 && abs(ts_resid_z(log(close), 48)) >= $lo && abs(ts_resid_z(log(close), 48)) < $hi && ts_resid_z(log(close), 48) * ts_slope(log(close), 48) < 0)"; }
{
echo "base|$(sig resid 48 2 0.3 ct)|$L|--delay 0 --decay 0"
for z in 0.5 1 1.25 1.5 1.75 2.5 3 4; do echo "z$z|$(sig resid 48 $z 0.3 ct)|$L|--delay 0 --decay 0"; done
for r2 in 0 0.1 0.2 0.4 0.45 0.5 0.55 0.6 0.7; do echo "r2_${r2}_z2|$(sig resid 48 2 $r2 ct)|$L|--delay 0 --decay 0"; echo "r2_${r2}_z1.5|$(sig resid 48 1.5 $r2 ct)|$L|--delay 0 --decay 0"; done
echo "r2_0.3_z1.5|$(sig resid 48 1.5 0.3 ct)|$L|--delay 0 --decay 0"
for r2 in 0.3 0.4 0.5; do echo "r2_${r2}_z1.75|$(sig resid 48 1.75 $r2 ct)|$L|--delay 0 --decay 0"; done
echo "band_1_2|$(band 1 2)|$L|--delay 0 --decay 0"; echo "band_1.5_2.5|$(band 1.5 2.5)|$L|--delay 0 --decay 0"; echo "band_2_3|$(band 2 3)|$L|--delay 0 --decay 0"
echo "win24|$(sig resid 24 2 0.3 ct)|$L|--delay 0 --decay 0"; echo "win96|$(sig resid 96 2 0.3 ct)|$L|--delay 0 --decay 0"
echo "slope_z2|$(sig slope 48 2 0.3 ct)|$L|--delay 0 --decay 0"; echo "slope_z1.5|$(sig slope 48 1.5 0.3 ct)|$L|--delay 0 --decay 0"; echo "slope_z3|$(sig slope 48 3 0.3 ct)|$L|--delay 0 --decay 0"
echo "sign_z2|$(sig sign 48 2 0.3 ct)|$L|--delay 0 --decay 0"
echo "dir48_resid_z2|$(sig resid 48 2 0.3 ct)|$L|--delay 0 --decay 0 --neutralization none"
echo "dir48_slope_z2|$(sig slope 48 2 0.3 ct)|$L|--delay 0 --decay 0 --neutralization none"
echo "dir48_slope_z3|$(sig slope 48 3 0.3 ct)|$L|--delay 0 --decay 0 --neutralization none"
echo "dir24_slope_z2|$(sig slope 24 2 0.3 ct)|$L|--delay 0 --decay 0 --neutralization none"
echo "dir24_resid_z2|$(sig resid 24 2 0.3 ct)|$L|--delay 0 --decay 0 --neutralization none"
echo "ctrl_withtrend|$(sig resid 48 2 0.3 wt)|$L|--delay 0 --decay 0"
echo "ctrl_any2s|$(sig resid 48 2 0 any)|$L|--delay 0 --decay 0"
echo "reversal_slope|keep_if(-ts_slope(log(close), 48), ts_r2(log(close), 48) >= 0.3 && abs(ts_resid_z(log(close), 48)) >= 2 && ts_resid_z(log(close), 48) * ts_slope(log(close), 48) < 0)|$L|--delay 0 --decay 0"
echo "resid24_plain|-ts_resid(log(close), 24)|$L|--delay 0 --decay 0"
echo "delay1|$(sig resid 48 2 0.3 ct)|$L|--delay 1 --decay 0"
for u in 10 20; do for m in static dynamic; do echo "uni${u}_$m|$(sig resid 48 2 0.3 ct)|$L|--delay 0 --decay 0 --universe $u --universe-mode $m"; done; done
# 5m panel: 48h = 576 bars, hourly rebalance, delay 1 = 5-min fill, delay 3 = 15-min fill
echo "m5_z2|$(sig resid 576 2 0.3 ct)|$F|--delay 1 --decay 0 --rebalance 1h"
echo "m5_z2_d3|$(sig resid 576 2 0.3 ct)|$F|--delay 3 --decay 0 --rebalance 1h"
echo "m5_z2_r0.5|$(sig resid 576 2 0.5 ct)|$F|--delay 1 --decay 0 --rebalance 1h"
echo "m5_z1.5|$(sig resid 576 1.5 0.3 ct)|$F|--delay 1 --decay 0 --rebalance 1h"
echo "m5_z1.5_r0.5|$(sig resid 576 1.5 0.5 ct)|$F|--delay 1 --decay 0 --rebalance 1h"
echo "m5_z1.5_slope|$(sig slope 576 1.5 0.3 ct)|$F|--delay 1 --decay 0 --rebalance 1h"
} > $R/jobs.txt
run_one() { IFS='|' read -r name expr data flags <<< "$1"; mkdir -p "$R/$name"; target/release/wq-bt run "$expr" --data-dir $data $flags --out "$R/$name" > "$R/$name/log.txt" 2>&1 || echo "FAIL $name"; }
export -f run_one; export R
xargs -P 8 -I{} bash -c 'run_one "$@"' _ {} < $R/jobs.txt
echo done $(ls $R | wc -l)
