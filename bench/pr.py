"""Prints the Markdown comment of a pull request from what bench/pr.sh measured."""

import collections
import json
import statistics
import sys


def load(path):
    times, sizes = collections.defaultdict(list), {}
    for line in open(path):
        x = json.loads(line)
        times[x["case"]].append(x["ns_per_op"] / 1e6)
        if "/write_" in x["case"]:
            sizes[x["case"]] = x["bytes"]
    return {case: statistics.median(t) for case, t in times.items()}, sizes


(main, main_size), (pr, pr_size) = load(f"{sys.argv[1]}/main.txt"), load(f"{sys.argv[1]}/pr.txt")

print("<!-- vortex-blood:bench -->")
print("### Benchmarks against main\n")
print("Medians on a shared runner, 1 thread. A change under 10% is noise.\n")
print("| Case | main (ms) | PR (ms) | Time | Size |")
print("|---|---:|---:|---:|---:|")
for case, ms in pr.items():
    if case not in main:
        continue
    change = ms / main[case] - 1
    mark = "**" if abs(change) >= 0.1 else ""
    size = f"{pr_size[case] / main_size[case] - 1:+.2%}" if case in pr_size and case in main_size else ""
    print(f"| {case} | {main[case]:.3f} | {ms:.3f} | {mark}{change:+.1%}{mark} | {size} |")
