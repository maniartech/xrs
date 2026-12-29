"""Builds the Go-vs-xrs table from `go test -bench` and criterion output.

python3 scripts/bench_table.py go.txt rs.txt (see scripts/bench-vs-go.sh).
Go's time is the median of its runs; xrs's is criterion's estimate.
"""
import re
import statistics
import sys

go_path, rs_path = sys.argv[1:3]
go = {}
for line in open(go_path):
    m = re.match(r"Benchmark(\S+?)-\d+\s+\d+\s+([\d.]+) ns/op", line)
    if m:
        go.setdefault(m[1], []).append(float(m[2]))

unit = {"ps": 1e-3, "ns": 1, "µs": 1e3, "us": 1e3, "ms": 1e6, "s": 1e9}
rs, name = {}, None
for line in open(rs_path):
    # "Name  time: [lo est hi]", or the name alone on the line before.
    m = re.match(r"^(\S+)?\s+time:\s+\[\S+ \S+ ([\d.]+) (\S+)", line)
    if m:
        rs[m[1] or name] = float(m[2]) * unit[m[3]]
    elif re.match(r"^[A-Z]\w+\s*$", line):
        name = line.strip()


def fmt(ns):
    if ns < 10:
        return f"{ns:.3g} ns"
    if ns < 1000:
        return f"{ns:.0f} ns"
    if ns < 1e6:
        return f"{ns / 1e3:.3g} µs"
    return f"{ns / 1e6:.3g} ms"


missing = [k for k in go if k not in rs]
if missing:
    sys.exit(f"no xrs time for {missing}")
print("| Function | Go | xrs | xrs vs Go |\n|---|---:|---:|---:|")
ratios = []
for k, runs in go.items():
    g, r = statistics.median(runs), rs[k]
    ratio = g / r
    ratios.append(ratio)
    if ratio >= 1.15:
        verdict = f"**{ratio:.1f}× faster**"
    elif ratio <= 0.87:
        verdict = f"{1 / ratio:.1f}× slower"
    else:
        verdict = "same"
    pkg, fn = k.split("_", 1)
    print(f"| {pkg.lower()}.{fn} | {fmt(g)} | {fmt(r)} | {verdict} |")
faster = sum(r >= 1.15 for r in ratios)
slower = sum(r <= 0.87 for r in ratios)
print(
    f"\nGeometric mean of Go time / xrs time: {statistics.geometric_mean(ratios):.2f}. "
    f"Of {len(ratios)} calls, xrs is faster on {faster}, about the same on "
    f"{len(ratios) - faster - slower} and slower on {slower} "
    "(\"same\" is within 15%)."
)
