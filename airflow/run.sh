#!/usr/bin/env bash
# Runs every layout into results/. Each case is 20 s of air: 5 to 10 minutes on 4 threads.
# Usage: bash run.sh [case ...]    e.g. THREADS=8 bash run.sh g6_mactop
set -euo pipefail
cd "$(dirname "$0")"
RUSTFLAGS="-C target-cpu=native" cargo build --release --locked
cd results
# Heights in mm from the rack floor. angle: the Mac's exhaust, in degrees from straight down
while read -r name mount dell rack angle dell_w dell_ls; do
  [ $# -eq 0 ] || [[ " $* " == *" $name "* ]] || continue
  ../target/release/air x1=140 front=100 rear=350 top=$((rack + 65)) wall=100 secs=20 threads="${THREADS:-4}" \
    mount=../mount-in-rack.stl zm="$mount" zd="$dell" rh="$rack" tilt="$angle" pd="$dell_w" qd="$dell_ls" ulat=0.16 \
    gear=0:110:40,44.45:80:105 out="$name" </dev/null
  # shortcut: a fixed time step. ulat=0.2 is faster but sometimes blows up, so lower it further if this ever triggers
  if grep -q NaN "$name.json"; then echo "$name went unstable: lower ulat in run.sh" >&2; exit 1; fi
done <<'E'
g6_mactop            177.8  88.9   267 60 35 4
g6_mactop_steep      177.8  88.9   267 32 35 4
g6_mactop_idle       177.8  88.9   267 60 12 1.5
g6_delltop           133.35 222.25 267 60 35 4
g6_delltop_steep     133.35 222.25 267 32 35 4
g6_delltop_idle      133.35 222.25 267 60 12 1.5
g9_mactop            311.15 88.9   400 60 35 4
g9_mactop_steep      311.15 88.9   400 32 35 4
g9_mactop_idle       311.15 88.9   400 60 12 1.5
g9_mactop_nodellheat 311.15 88.9   400 60 0  4
g9_delltop           266.7  355.6  400 60 35 4
g9_delltop_steep     266.7  355.6  400 32 35 4
g9_delltop_idle      266.7  355.6  400 60 12 1.5
E
