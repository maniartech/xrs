#!/usr/bin/env bash
# Times xlib (Go) and xrs on the same 49 calls and prints a Markdown table,
# as in docs/perf/vs-go.md.
#
#   scripts/bench-vs-go.sh            # about 5 minutes
#
# Needs Go, and xlib (maniartech/x PR #33) checked out at ../x-fixes.
# First both sides print their answers; the script stops if any differ, so
# the times are for the same work. Raw output: target/bench-vs-go/.
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/bench-vs-go
mkdir -p "$out"
[ -d ../x-fixes ] || { echo "../x-fixes not found: check out maniartech/x PR #33 there" >&2; exit 1; }

(cd tools/gobench && GOWORK=off go test -run TestAnswers -v .) | grep '^answer' > "$out/go-answers.txt"
XRS_BENCH_ANSWERS=1 cargo bench --quiet --bench vs_go | grep '^answer' > "$out/rs-answers.txt"
if ! diff "$out/go-answers.txt" "$out/rs-answers.txt"; then
    echo "Go and xrs give different answers (< Go, > xrs): not timing" >&2
    exit 1
fi

(cd tools/gobench && GOWORK=off go test -run '^$' -bench . -benchtime 500ms -count 3 .) > "$out/go.txt"
cargo bench --bench vs_go > "$out/rs.txt" 2>&1

echo "$(grep -m1 'model name' /proc/cpuinfo 2>/dev/null | cut -d: -f2 | sed 's/^ //'); $(go version | cut -d' ' -f3); $(rustc --version | cut -d' ' -f1-2)"
echo
python3 scripts/bench_table.py "$out/go.txt" "$out/rs.txt"
