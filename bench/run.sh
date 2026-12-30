#!/bin/sh
# Benchmarks vortex-blood, vortex-go and the Rust reference on the same files, one after the
# other, and prints the medians.
#
#     bench/run.sh ../vortex-go [ROUNDS] [CORES]
#
# The data is in .cache/ of the vortex-go checkout: `make fixtures` there gets the files of the
# reference, and this script has its benchmarks write the 10M-row file the first time.
set -eu
go_repo=$(cd "$1" && pwd)
rounds=${2:-3}
cores=${3:-$(getconf _NPROCESSORS_ONLN)}
cd "$(dirname "$0")/.."
out=build/bench
mkdir -p $out
rm -f $out/*.txt
blood build --release -o build/vortex
cargo build --release --quiet --manifest-path bench/rust/Cargo.toml --target-dir build/rust
(cd "$go_repo" && go test -c -o "$OLDPWD/build/go.test" .)
bin=$PWD/build/go.test
export VORTEX_BENCH_ROWS=10000000
[ -f "$go_repo/.cache/bench/gen16-$VORTEX_BENCH_ROWS.vortex" ] ||
    (cd "$go_repo" && "$bin" -test.run '^$' -test.bench 'BenchmarkCases/gen16/open' -test.benchtime 1x >&2)
log=$PWD/$out/go.txt
for round in $(seq "$rounds"); do
    echo "round $round of $rounds" >&2
    for threads in 1 "$cores"; do
        BLOOD_THREADS=$threads build/vortex bench --cases bench/cases.json --root "$go_repo" --runs 5 --threads "$threads" >> $out/blood.txt
        build/rust/release/bench-rust --cases bench/cases.json --root "$go_repo" --runs 5 --threads "$threads" >> $out/rust.txt
        # One -cpu for each command: with a list, go test runs some of them on every core.
        (cd "$go_repo" && "$bin" -test.run '^$' -test.bench 'BenchmarkCases/(gen16|tpch_lineitem|clickbench_hits)/(open|scan|write)' -test.benchtime 0.2s -test.cpu "$threads" >> "$log")
        echo "threads $threads" >> "$log"
    done
done
python3 bench/table.py $out
