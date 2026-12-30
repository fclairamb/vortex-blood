"""Prints a Markdown table of the medians that bench/run.sh measured."""

import collections
import datetime
import json
import os
import re
import statistics
import sys

out = sys.argv[1]
times = collections.defaultdict(list)
rows = collections.defaultdict(set)
sizes = {}


def add(who, case, threads, ms, n):
    times[who, case, threads].append(ms)
    rows[case].add(round(n))


for who in ("blood", "rust"):
    for line in open(f"{out}/{who}.txt"):
        x = json.loads(line)
        add(who, x["case"], x["threads"], x["ns_per_op"] / 1e6, x["rows_per_s"] * x["ns_per_op"] / 1e9)
        if "/write_" in x["case"]:
            sizes[who, x["case"]] = x["bytes"]

# A line of Go has its thread count after it, on a line of its own.
pending = []
for line in open(f"{out}/go.txt"):
    if m := re.match(r"threads (\d+)", line):
        for case, ms, n in pending:
            add("go", case, int(m[1]), ms, n)
        pending = []
    elif m := re.match(r"BenchmarkCases/(\w+/\w+)(/mapped)?(?:-\d+)?\s+\d+\s+([\d.]+) ns/op(.*)", line):
        r = re.search(r"([\d.e+]+) rows/s", m[4])
        ns = float(m[3])
        if b := re.search(r"([\d.e+]+) file-bytes", m[4]):
            sizes["go", m[1]] = float(b[1])
        pending.append((m[1] + (m[2] or ""), ns / 1e6, float(r[1]) * ns / 1e9 if r else 0))


def median(who, case, threads):
    return statistics.median(times[who, case, threads])


def num(ms):
    return f"{ms:.1f}" if ms >= 10 else f"{ms:.2f}" if ms >= 1 else f"{ms:.3f}"


for threads in sorted({k[2] for k in times}):
    print(f"\n{threads} thread{'s' if threads > 1 else ''}, times in ms:\n")
    print("| Case | Blood | Go | Rust | Go / Blood | Rust / Blood |")
    print("|---|---:|---:|---:|---:|---:|")
    for case in dict.fromkeys(k[1] for k in times if k[0] == "blood"):
        b, r = median("blood", case, threads), median("rust", case, threads)
        # The faster of the ways vortex-go has to read a file.
        g = min(median("go", c, threads) for c in (case, case + "/mapped") if ("go", c, threads) in times)
        print(f"| {case} | {num(b)} | {num(g)} | {num(r)} | {g / b:.2f} | {r / b:.2f} |")

print("\nSize of the files written, in KB:\n")
print("| Case | Blood | Go | Rust | Blood / Rust |")
print("|---|---:|---:|---:|---:|")
for case in dict.fromkeys(k[1] for k in sizes if k[0] == "blood"):
    b, g, r = (sizes[who, case] / 1000 for who in ("blood", "go", "rust"))
    print(f"| {case} | {b:,.0f} | {g:,.0f} | {r:,.0f} | {b / r:.3f} |")

print("\nRows, by case:", {c: sorted(r) for c, r in rows.items() if "scan" in c}, file=sys.stderr)

# The same medians on one line, for the history that CI keeps.
cases = collections.defaultdict(dict)
for who, case, threads in times:
    cases[case].setdefault(str(threads), {})[who] = round(median(who, case, threads), 4)
report = {
    "commit": os.environ.get("GITHUB_SHA", ""),
    "date": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
    "ms": cases,
    "bytes": {f"{who} {case}": size for (who, case), size in sizes.items()},
}
with open(f"{out}/bench.json", "w") as f:
    f.write(json.dumps(report) + "\n")
