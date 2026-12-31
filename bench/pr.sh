#!/bin/sh
# Benchmarks this checkout against another one, in turns so that a slow moment of the machine hits
# both, and prints a Markdown comment.
#
#     bench/pr.sh ../main [ROUNDS]
#
# The data is in .cache/ of this checkout: `make fixtures` gets it.
set -eu
main=$(cd "$1" && pwd)
rounds=${2:-5}
cd "$(dirname "$0")/.."
out=build/bench-pr
mkdir -p $out
# The two checkouts can pin two versions of Blood.
export BLOOD_TOOLCHAIN_AUTO=1
: > $out/main.txt
: > $out/pr.txt
blood build --release -o build/vortex >&2
(cd "$main" && blood build --release -o build/vortex >&2)
for _ in $(seq "$rounds"); do
    for data in tpch_lineitem clickbench_hits; do
        "$main/build/vortex" bench --cases "$main/bench/cases.json" --only $data --runs 5 >> $out/main.txt
        build/vortex bench --cases bench/cases.json --only $data --runs 5 >> $out/pr.txt
    done
done
python3 bench/pr.py $out
