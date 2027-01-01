#!/usr/bin/env bash
# Logged repro of the straightening collapse after steer release (OPTS-039).
#
# Start OPTS with `--cli-port <port>`, load a map and drive (the vehicle must be in gear). Then:
#   scripts/drive_repro/straightening_repro.sh [port] [out-dir]
# The run writes one JSON line per frame to <out-dir>/straightening-<time>.jsonl (see `drive.log`):
# steer, heading and speed around the release, with `jump` set on any frame that moves more than 2 m.
# It steers hard left, releases, and lets the vehicle run straight for 8 s of simulation time.
#
# Environment: OPTS_CLI (default `opts-cli`), STEER (default -0.6), HOLD_MS (default 2000),
# THROTTLE (default 0.3).
set -euo pipefail
port=${1:-44201}
out=${2:-${OPTS_SCRATCH:-$HOME/opts-scratch/work}/drive-repro}
cli=${OPTS_CLI:-opts-cli}
steer=${STEER:--0.6}
hold_ms=${HOLD_MS:-2000}
throttle=${THROTTLE:-0.3}
c() { "$cli" --port "$port" "$@"; }

mkdir -p "$out"
log="$out/straightening-$(date +%H%M%S).jsonl"
echo "logging to $log"
c drive.log "$log" > /dev/null
trap 'c drive.log > /dev/null 2>&1 || true' EXIT

c drive.set throttle "$throttle" > /dev/null
c drive.set steer "$steer" --hold_ms "$hold_ms" > /dev/null
c drive.release steer > /dev/null
sleep 8
c drive.state | tee "$out/straightening-final-state.json"
echo "done: frames in $log: $(wc -l < "$log")"
echo "jump frames: $(grep -c '"jump":true' "$log" || true)"
