#!/usr/bin/env bash
# tools/score.sh OUTDIR [scorecard args...]: run the scorecard, rerunning with
# --resume while the memory watchdog stops it (exit status 3).
set -u
out=$1; shift
bin=${SCORECARD:-target/release/examples/scorecard}
mkdir -p "$out"
"$bin" --out "$out" "$@"; st=$?
while [ $st -eq 3 ]; do "$bin" --out "$out" --resume "$@"; st=$?; done
exit $st
