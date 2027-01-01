# vortex-blood

A reader and a writer for the [Vortex](https://vortex.dev) columnar file format, written in
[Blood](https://blood-lang.org). It follows [vortex-go](https://github.com/fclairamb/vortex-go)
and is compared with it and with the [Rust reference](https://github.com/vortex-data/vortex).

It reads and writes the files of release [0.99.0](https://github.com/vortex-data/vortex/releases/tag/0.99.0).
Rust and Go read the files it writes.

## Performance

Medians of 15 runs (Blood, Rust) or 3 runs of `go test -bench` (Go), on an Apple M4 (4 fast
cores, 6 slow ones), 2026-12-30. Blood 0.0.26, Go 1.27.4, the `vortex` crate 0.97.0. A ratio
above 1 means that Blood is faster.

1 thread, times in ms:

| Case | Blood | Go | Rust | Go / Blood | Rust / Blood |
|---|---:|---:|---:|---:|---:|
| gen16/open | 0.364 | 0.162 | 0.111 | 0.45 | 0.30 |
| gen16/scan_full | 109.0 | 178.5 | 123.8 | 1.64 | 1.14 |
| gen16/scan_3col | 8.66 | 18.4 | 9.95 | 2.12 | 1.15 |
| gen16/scan_filter | 5.54 | 8.67 | 7.04 | 1.57 | 1.27 |
| gen16/scan_range | 11.3 | 17.4 | 13.0 | 1.53 | 1.15 |
| tpch_lineitem/open | 0.024 | 0.032 | 0.051 | 1.33 | 2.11 |
| tpch_lineitem/scan_full | 0.536 | 0.813 | 0.669 | 1.52 | 1.25 |
| tpch_lineitem/scan_3col | 0.171 | 0.198 | 0.128 | 1.16 | 0.75 |
| tpch_lineitem/scan_filter | 0.012 | 0.048 | 0.117 | 3.90 | 9.56 |
| tpch_lineitem/scan_range | 0.088 | 0.155 | 0.234 | 1.77 | 2.66 |
| clickbench_hits/open | 0.025 | 0.083 | 0.127 | 3.38 | 5.18 |
| clickbench_hits/scan_full | 0.970 | 0.984 | 0.923 | 1.01 | 0.95 |
| clickbench_hits/scan_3col | 0.095 | 0.103 | 0.136 | 1.08 | 1.44 |
| clickbench_hits/scan_filter | 0.102 | 0.105 | 0.165 | 1.03 | 1.61 |
| clickbench_hits/scan_range | 0.427 | 0.678 | 0.901 | 1.59 | 2.11 |
| gen16/write_default | 426.9 | 473.9 | 444.8 | 1.11 | 1.04 |
| gen16/write_none | 153.5 | 105.7 | 80.6 | 0.69 | 0.52 |
| gen16/write_compact | 587.5 | 541.7 | 618.4 | 0.92 | 1.05 |
| tpch_lineitem/write_default | 22.8 | 22.3 | 23.9 | 0.98 | 1.05 |
| tpch_lineitem/write_none | 12.3 | 8.99 | 5.62 | 0.73 | 0.46 |
| tpch_lineitem/write_compact | 45.6 | 31.3 | 38.8 | 0.69 | 0.85 |
| clickbench_hits/write_default | 58.8 | 55.0 | 62.3 | 0.94 | 1.06 |
| clickbench_hits/write_none | 7.00 | 8.41 | 8.43 | 1.20 | 1.20 |
| clickbench_hits/write_compact | 148.3 | 94.4 | 83.6 | 0.64 | 0.56 |

10 threads, times in ms:

| Case | Blood | Go | Rust | Go / Blood | Rust / Blood |
|---|---:|---:|---:|---:|---:|
| gen16/open | 0.410 | 0.152 | 0.106 | 0.37 | 0.26 |
| gen16/scan_full | 44.4 | 45.6 | 56.3 | 1.03 | 1.27 |
| gen16/scan_3col | 5.05 | 9.46 | 4.65 | 1.87 | 0.92 |
| gen16/scan_filter | 2.01 | 6.33 | 4.54 | 3.15 | 2.26 |
| gen16/scan_range | 5.30 | 5.15 | 6.35 | 0.97 | 1.20 |
| tpch_lineitem/open | 0.025 | 0.030 | 0.057 | 1.21 | 2.27 |
| tpch_lineitem/scan_full | 0.244 | 0.557 | 0.468 | 2.29 | 1.92 |
| tpch_lineitem/scan_3col | 0.159 | 0.198 | 0.136 | 1.25 | 0.86 |
| tpch_lineitem/scan_filter | 0.012 | 0.050 | 0.143 | 4.10 | 11.80 |
| tpch_lineitem/scan_range | 0.081 | 0.127 | 0.242 | 1.57 | 2.98 |
| clickbench_hits/open | 0.026 | 0.076 | 0.125 | 2.92 | 4.76 |
| clickbench_hits/scan_full | 0.434 | 0.548 | 1.01 | 1.26 | 2.32 |
| clickbench_hits/scan_3col | 0.116 | 0.101 | 0.143 | 0.87 | 1.23 |
| clickbench_hits/scan_filter | 0.102 | 0.104 | 0.190 | 1.02 | 1.86 |
| clickbench_hits/scan_range | 0.336 | 0.501 | 0.919 | 1.49 | 2.74 |
| gen16/write_default | 102.2 | 107.8 | 92.7 | 1.05 | 0.91 |
| gen16/write_none | 56.6 | 56.8 | 32.8 | 1.00 | 0.58 |
| gen16/write_compact | 132.5 | 128.3 | 129.8 | 0.97 | 0.98 |
| tpch_lineitem/write_default | 9.54 | 8.38 | 9.41 | 0.88 | 0.99 |
| tpch_lineitem/write_none | 4.10 | 3.69 | 3.19 | 0.90 | 0.78 |
| tpch_lineitem/write_compact | 16.9 | 11.7 | 14.8 | 0.69 | 0.88 |
| clickbench_hits/write_default | 24.0 | 13.4 | 25.0 | 0.56 | 1.04 |
| clickbench_hits/write_none | 2.13 | 2.31 | 8.64 | 1.08 | 4.06 |
| clickbench_hits/write_compact | 46.3 | 22.7 | 29.1 | 0.49 | 0.63 |

Size of the files that the `write` cases make, in KB:

| Case | Blood | Go | Rust | Blood / Rust |
|---|---:|---:|---:|---:|
| gen16/write_default | 55,528 | 55,585 | 55,592 | 0.999 |
| gen16/write_none | 141,074 | 141,088 | 314,974 | 0.448 |
| gen16/write_compact | 46,294 | 47,003 | 46,244 | 1.001 |
| tpch_lineitem/write_default | 1,488 | 1,493 | 1,502 | 0.991 |
| tpch_lineitem/write_none | 6,265 | 6,268 | 14,901 | 0.420 |
| tpch_lineitem/write_compact | 1,169 | 1,151 | 1,148 | 1.018 |
| clickbench_hits/write_default | 654 | 660 | 661 | 0.988 |
| clickbench_hits/write_none | 2,109 | 2,115 | 3,491 | 0.604 |
| clickbench_hits/write_compact | 423 | 401 | 446 | 0.947 |

What to know before reading them:

- `gen16` has 10 million rows and 16 columns. The two other files are small (60,175 and 5,000
  rows), so their times are mostly fixed costs.
- To read, Blood is behind Rust on `tpch_lineitem/scan_3col`, on `clickbench_hits/scan_full` with
  1 thread and on `gen16/scan_3col` with 10 threads. It is behind Go on `gen16/scan_range` and
  `clickbench_hits/scan_3col` with 10 threads. It is behind both on `gen16/open`: it maps the
  file in memory, and most of the time goes to `mmap`.
- To write, Blood is within 10% of Rust at the default level. Go is faster on the small files,
  up to 1.8 times on `clickbench_hits` with 10 threads.
- Blood is slower at the `compact` level on the small files, about 2 times on `clickbench_hits`.
  Trying pco on many short columns takes a large part of that time.
- At the `none` level Rust is up to 2.2 times faster than Blood on the two larger files. Its files
  are 1.7 to 2.4 times as large: Blood and Go still write repeated values once.
- The `write` cases write the first 1,048,576 rows to memory. The rows are decoded before the
  clock starts.
- Blood maps the file and Rust reads it. For Go, the table has the faster of its two ways.
- To read, the three harnesses open the file once per case, decode every batch, and return the
  same number of rows. The page cache is warm.

To run them again, with a checkout of vortex-go that has its data files:

```bash
bench/run.sh ../vortex-go
```

## Use

```bash
blood build --release -o build/vortex
build/vortex schema FILE
build/vortex hash FILE
build/vortex stats FILE
build/vortex write FROM TO --level default
```

As a library, a file is read and written by columns. The two examples below are in
[`src/example_test.blood`](src/example_test.blood), which the tests run. They need
`provide { std.sys.Host, std.tasks.PoolTasks }` around the call, like in
[`src/main.blood`](src/main.blood).

### Write a file

`Writer.new` starts a file, `Writer.write` adds rows, one `Arr` per column, `Writer.finish` ends it,
and `Writer.take` gives the bytes that are ready. Call `take` after each `write` to never hold the
whole file in memory.

```
/// Writes four cities and their temperature, which is not known for Oslo.
priv fn write_cities(path: str) needs { std.sys.Fs, std.tasks.Tasks } fails { Error } {
    let names = ["Paris", "Oslo", "Cairo", "Lima"]
    let temps: [f64; 4] = [21.5, 0.0, 34.25, 19.0]

    // Texts are bytes put end to end, and a span for each one: where it starts, and its length.
    let text: Vec<u8> = []
    let spans: Vec<u64> = []
    for s in names {
        let b = std.bytes.of_str(s)
        spans.push(text.len() | (b.len() << 32))
        text.push_bytes(b)
    }
    let size = text.len()
    let city = Arr { kind: Kind.Utf8, len: 4, data: Data.owned(move text, size), spans: move spans }

    // Numbers are little-endian. `valid` has a bit per row, from the lowest: 0 is a null.
    let bytes = Vec.zeroed_u8(4 * 8)
    for i in 0..4 { std.bytes.store_u64_le_slice(mut bytes, i * 8, temps[i].to_bits()) }
    let valid: Vec<u8> = [0x0d]
    let temp = Arr { kind: Kind.Prim, len: 4, width: 8, data: Data.owned(move bytes, 32), nulls: true, valid: Data.owned(move valid, 1) }

    let schema = DType { kind: Kind.Struct, names: ["city", "temp"], kids: [
        DType { kind: Kind.Utf8 },
        DType { kind: Kind.Prim, ptype: PType.F64, nullable: true },
    ] }
    let w = Writer.new(schema, Options { level: Level.Default })?
    // Call `write` again for more rows.
    w.write([move city, move temp], Env { file: b"", dicts: [] })?
    w.finish()?
    let out = w.take()
    let _ = try { std.sys.Fs.write(path, out)? } catch { e => { fail Error.Io { msg: "$path: $e" } } }
}
```

There are three levels: `none`, `default`, and `compact`, which also uses zstd and pco. How the values
of each type are laid out in an `Arr` is above its definition, in [`src/array.blood`](src/array.blood).

### Read a file

`with_file` maps a file, and `File.scan` gives its batches to a `Sink`. A `Query` has the columns, the
range of rows, the filters, a condition and the number of threads. All of them are optional:
`Query {}` reads everything, with a thread per core.

```
/// Receives the rows of a scan. The arrays are only valid during the call, so it copies what it keeps.
struct Warm { lines: Vec<str> = [] }

impl Sink for Warm {
    fn batch(mut s: Warm, b: Batch) {
        // The columns of the query, in its order.
        let temps = b.cols[1].data.of(b.env)
        for i in 0..b.rows {
            let name = try { std.text.from_utf8_slice(b.cols[0].text(b.env, i))? } catch { std.Malformed { .. } => "not UTF-8" }
            let temp = std.f64.from_bits(std.bytes.load_u64_le(temps, i * 8))
            s.lines.push("$name: $temp")
        }
    }
}

/// The cities above 20 degrees.
priv fn warm_cities(path: str) -> Warm needs { std.sys.Fs, std.tasks.Tasks } fails { Error } {
    let out = Warm {}
    with_file(path) { f =>
        try {
            let q = Query { columns: ["city", "temp"], filters: [Filter { column: "temp", op: Op.Gt, value: Value.Float { v: 20.0 } }] }
            f.scan(q, mut out)?
        }
    }?
    out
}
```

With the file of the first example, `lines` is `Paris: 21.5` and `Cairo: 34.25`. Oslo is not there,
because a null never passes a filter. Without the filter, `b.cols[1].is_null(b.env, i)` says whether
a temperature is null.

### Filters and conditions

A row has to pass every filter, which compares a column with a value. For anything else there is
`expr`, a condition made of `Compare`, `In`, `IsNull`, `Columns` (two columns), `And`, `Or` and `Not`.
A comparison with a null is unknown, like in SQL, and only the rows where the condition is true are
kept. A field inside a struct is `parent.field`:

```
Query { expr: .Some(.Or { any: [
    .Compare { filter: Filter { column: "price", op: Op.Gt, value: .Int { v: 100 } } },
    .Not { any: [.IsNull { column: "address.city" }] },
] }) }
```

### Statistics and variants

`File.stats` gives the nulls, the NaNs, the smallest and the largest value of each column, without
reading the columns. `Arr.variant` gives a row of a variant column, and `Variant.column` makes a
column to write.

## What works

- 36 array encodings, 6 layouts, nested types, unions, variants, zstd and pco.
- Scans on several threads. Filters and conditions skip the zones that their statistics rule out.
- Writing on several threads. The encodings are chosen on a sample, with the rules of the Rust
  reference. Each block of 8,192 rows has its statistics, and so has the whole file.

What to know:

- Rust 0.99.0 only opens a file with a union when its session allows `vortex.union`: this type is in
  no edition yet. For a variant, it needs the crate `vortex-parquet-variant`.
- Variants are written as whole values, never with some fields as columns ("shredded"). They are read
  both ways.
- A file has no statistics for its variants, like the ones of Rust, nor for the fields of a struct that
  can be null.
- A condition skips zones for `Compare`, `In`, `And` and `Or`, on columns that are not in a struct.

## Tests

```bash
blood test
```

- The 54 reference files in `testdata/` (49 are from vortex-go) have the hashes that the Rust
  reference computed, for each column.
- Scans are compared with a plain read, for several ranges, all operators, 1 and 4 threads. Conditions
  are compared with a slow evaluation, row by row.
- The statistics of the file are compared with the ones that Rust wrote.
- The 54 files are written again at the three levels, and read back with the same hashes.
- Damaged copies of the 54 files give an error or wrong values, never a crash.

CI also runs them with the address, thread and overflow checks. Then Rust reads the files that Blood
writes, from the 54 files and from files of random columns. Each night, Blood reads the files of
every Vortex release since 0.64.0, and new random files.

```bash
make check interop random
```

## License

MIT
