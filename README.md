# vortex-blood

A reader for the [Vortex](https://vortex.dev) columnar file format, written in
[Blood](https://blood-lang.org). It follows [vortex-go](https://github.com/fclairamb/vortex-go)
and is compared with it and with the [Rust reference](https://github.com/vortex-data/vortex).

It reads the files of release 0.99.0. It does not write files yet.

## Performance

Medians of 15 runs (Blood, Rust) or 3 runs of `go test -bench` (Go), on an Apple M4 (4 fast
cores, 6 slow ones), 2026-12-30. Blood 0.0.26, Go 1.27.4, the `vortex` crate 0.97.0. A ratio
above 1 means that Blood is faster.

1 thread, times in ms:

| Case | Blood | Go | Rust | Go / Blood | Rust / Blood |
|---|---:|---:|---:|---:|---:|
| gen16/open | 0.312 | 0.158 | 0.105 | 0.50 | 0.34 |
| gen16/scan_full | 105.4 | 172.0 | 122.4 | 1.63 | 1.16 |
| gen16/scan_3col | 8.45 | 18.1 | 9.80 | 2.14 | 1.16 |
| gen16/scan_filter | 5.01 | 8.01 | 6.83 | 1.60 | 1.36 |
| gen16/scan_range | 10.9 | 17.3 | 12.9 | 1.59 | 1.19 |
| tpch_lineitem/open | 0.024 | 0.033 | 0.051 | 1.42 | 2.18 |
| tpch_lineitem/scan_full | 0.522 | 0.794 | 0.664 | 1.52 | 1.27 |
| tpch_lineitem/scan_3col | 0.171 | 0.197 | 0.124 | 1.15 | 0.73 |
| tpch_lineitem/scan_filter | 0.012 | 0.046 | 0.117 | 3.87 | 9.79 |
| tpch_lineitem/scan_range | 0.086 | 0.146 | 0.226 | 1.70 | 2.62 |
| clickbench_hits/open | 0.026 | 0.083 | 0.120 | 3.26 | 4.69 |
| clickbench_hits/scan_full | 0.956 | 0.903 | 0.900 | 0.94 | 0.94 |
| clickbench_hits/scan_3col | 0.093 | 0.102 | 0.128 | 1.10 | 1.38 |
| clickbench_hits/scan_filter | 0.101 | 0.098 | 0.159 | 0.97 | 1.57 |
| clickbench_hits/scan_range | 0.418 | 0.642 | 0.883 | 1.53 | 2.11 |

10 threads, times in ms:

| Case | Blood | Go | Rust | Go / Blood | Rust / Blood |
|---|---:|---:|---:|---:|---:|
| gen16/open | 0.343 | 0.147 | 0.107 | 0.43 | 0.31 |
| gen16/scan_full | 40.3 | 41.9 | 51.1 | 1.04 | 1.27 |
| gen16/scan_3col | 4.71 | 9.58 | 4.13 | 2.03 | 0.88 |
| gen16/scan_filter | 1.96 | 6.24 | 3.70 | 3.19 | 1.89 |
| gen16/scan_range | 4.89 | 4.76 | 5.93 | 0.97 | 1.21 |
| tpch_lineitem/open | 0.025 | 0.031 | 0.056 | 1.23 | 2.21 |
| tpch_lineitem/scan_full | 0.255 | 0.536 | 0.440 | 2.10 | 1.73 |
| tpch_lineitem/scan_3col | 0.157 | 0.207 | 0.134 | 1.32 | 0.85 |
| tpch_lineitem/scan_filter | 0.012 | 0.050 | 0.134 | 4.04 | 10.76 |
| tpch_lineitem/scan_range | 0.093 | 0.119 | 0.237 | 1.27 | 2.54 |
| clickbench_hits/open | 0.026 | 0.079 | 0.128 | 3.01 | 4.90 |
| clickbench_hits/scan_full | 0.445 | 0.637 | 0.937 | 1.43 | 2.11 |
| clickbench_hits/scan_3col | 0.115 | 0.107 | 0.139 | 0.94 | 1.21 |
| clickbench_hits/scan_filter | 0.102 | 0.105 | 0.180 | 1.03 | 1.76 |
| clickbench_hits/scan_range | 0.338 | 0.478 | 0.915 | 1.41 | 2.71 |

What to know before reading them:

- `gen16` has 10 million rows and 16 columns. The two other files are small (60,175 and 5,000
  rows), so their times are mostly fixed costs.
- Blood is behind Rust on `tpch_lineitem/scan_3col`, on `clickbench_hits/scan_full` with 1
  thread and on `gen16/scan_3col` with 10 threads. It is behind both on `gen16/open`: it maps
  the file in memory, and most of the time goes to `mmap`.
- Blood maps the file and Rust reads it. For Go, the table has the faster of its two ways.
- The three harnesses open the file once per case, decode every batch, and return the same
  number of rows. The page cache is warm.

To run them again, with a checkout of vortex-go that has its data files:

```bash
bench/run.sh ../vortex-go
```

## Use

```bash
blood build --release -o build/vortex
build/vortex schema FILE
build/vortex hash FILE
```

As a library: `with_file` maps a file, `File.scan` gives its batches to a `Sink`. A `Query` has
the columns, the range of rows, the filters and the number of threads.

## What works

- 33 array encodings, 6 layouts, nested types, zstd and pco.
- Scans on several threads, with filters that skip zones with the statistics of the file.

What does not:

- Writing.
- Variant and union types. They give an `Unsupported` error.
- Filters on something else than a comparison of a column with a value.

## Tests

```bash
blood test
```

- The 49 reference files in `testdata/` (from vortex-go) have the hashes that the Rust reference
  computed, for each column.
- Scans are compared with a plain read, for several ranges, all operators, 1 and 4 threads.
- Damaged copies of the 49 files give an error or wrong values, never a crash.

## License

MIT
