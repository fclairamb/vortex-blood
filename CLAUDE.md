# vortex-blood

Reader and writer for the Vortex columnar file format, in Blood. It follows
[vortex-go](https://github.com/fclairamb/vortex-go), and is compared with it and with Rust.

## Hard rules

- **The Rust implementation is the judge.** Expected values come from the reference reader
  (`tools/oracle/oracle.py`, and `tools/reference` for what the Python package cannot read: unions,
  variants, statistics of the file), never from our own code. Never edit an expected value by hand.
- **`blood test` is offline.** No network, no Python, no Rust.
- **No dependency.** Only the standard library of Blood.
- **Damaged files give an error, never a crash.**
- `tools/oracle/oracle.py` and `scripts/` are copies of the ones of vortex-go. Fix them there too.

## Before any work

```bash
git checkout main && git pull --ff-only origin main
```

## Before every push

```bash
make check
```

A change of the reader or the writer also needs these two. They need `uv`, `cargo` and network:

```bash
make interop
```

```bash
make random
```

`make random SEED=1000 COUNT=100` tries other files. When one fails, add the case to
`tools/oracle/genfixtures.py`, so that `blood test` has it.

## Blood

`package.blood` pins the version, and CI installs that one. On a machine without Blood:

```bash
curl -fsSL https://blood-lang.org/install.sh | sh
```

`make` finds it in `~/.blood/bin` and downloads the pinned version when it is missing. For `blood`
alone, use `export PATH=$HOME/.blood/bin:$PATH BLOOD_TOOLCHAIN_AUTO=1`.

Blood changes a lot before 1.0. Read `blood guide` and `blood guide std` before writing code, and
`blood guide upgrading` when Renovate moves the version.

## Benchmarks

`bench/run.sh ../vortex-go` compares the three implementations. Run nothing else at the same time.
The tables of the README come from one machine (Apple M4), all three measured in the same run.
CI adds the numbers of every merge to `history.jsonl` on the `bench-data` branch.

## Releases

release-please keeps a release pull request open. Its changelog is the titles of the merged pull
requests, so a title is a conventional commit: `feat:`, `fix:` and `perf:` are in the changelog,
the others are not. Before v1 a breaking change is a minor version. Never tag by hand, and never
edit `.release-please-manifest.json` or the version of `package.blood`: merging the release pull
request does it.

A new Vortex release: [docs/upstream-update.md](docs/upstream-update.md).
