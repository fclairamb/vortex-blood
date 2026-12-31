#!/usr/bin/env python3
"""Compares build/vortex with the reference reader (vortex-data), column by column.

    python tools/oracle/compare.py read DIR...    our reader gets the values of the reference
    python tools/oracle/compare.py write DIR...   the reference gets the values of the files we write

Files with variant or union columns are read by tools/reference, in Rust: the Python package cannot.
`write` also compares the statistics of the files, as we read them and as Rust reads them, and with
the ones that the original file has.

Both take the files that have a <file>.expected.json, made by oracle.py. `write` needs vortex-data:
each file is written again at the three levels, into .cache/interop, and read by the reference.
"""
import json
import pathlib
import re
import subprocess
import sys

OUT = pathlib.Path(".cache/interop")
REFERENCE = "tools/reference/target/release/reference"


def vortex(*args):
    p = subprocess.run(["build/vortex", *map(str, args)], capture_output=True, text=True, errors="replace")
    if p.returncode != 0:
        raise RuntimeError(p.stderr.strip() or f"exit code {p.returncode}")
    return p.stdout


def ours(path):
    """The null count and the hash of each column. A name may have spaces and new lines."""
    out, name = {}, ""
    for line in vortex("hash", path).split("\n"):
        name += line
        part = name.rsplit(" ", 2)
        if len(part) == 3 and part[1].isdigit() and len(part[2]) == 64:
            out[part[0]], name = (int(part[1]), part[2]), ""
        else:
            name += "\n"
    return out


def columns(expected):
    return {name: (c["nulls"], c["sha256"]) for name, c in expected["columns"].items()}


def reference(*args):
    p = subprocess.run([REFERENCE, *map(str, args)], capture_output=True, text=True, errors="replace")
    if p.returncode != 0:
        raise RuntimeError(p.stderr.strip() or f"exit code {p.returncode}")
    return json.loads(p.stdout)


def rewritten(path, level, number):
    import oracle

    to = OUT / f"{number}-{level}-{path.name}"
    vortex("write", path, to, "--level", level)
    if path.name.startswith(("union", "variant")):
        got = columns({"columns": reference("hashes", to)})
    else:
        got = columns(oracle.expected(str(to)))
    return got | statistics_differ(path, to)


def rust_statistics(path):
    """Nulls, NaNs, min and max of each column. The bounds are in hexadecimal."""
    out = {}
    for name, s in reference("stats", path).items():
        s = {k.removeprefix("vortex.").removeprefix("bounded_"): v for k, v in s.items()}
        counts = [str(int.from_bytes(bytes.fromhex(s[k])[1:], "little")) if k in s else "-" for k in ("null_count", "nan_count")]
        out[name] = (*counts, s.get("min", "-"), s.get("max", "-"))
    return out


def our_statistics(path):
    out, name = {}, ""
    for line in vortex("stats", path, "--hex").split("\n"):
        name += line
        part = name.rsplit(" ", 4)
        if len(part) == 5 and all(re.fullmatch("-|[0-9]+", p) for p in part[1:3]) and all(re.fullmatch("-|[0-9a-f]+", p) for p in part[3:]):
            out[part[0]], name = tuple(part[1:]), ""
        else:
            name += "\n"
    return out


def statistics_differ(original, written):
    """Empty when the statistics are right."""
    rust, mine = rust_statistics(written), our_statistics(written)
    if rust != mine:
        return {"statistics": {n: (mine.get(n), rust.get(n)) for n in rust.keys() | mine.keys() if rust.get(n) != mine.get(n)}}
    # We say nothing of the fields of a struct that can be null, and an old file says little.
    wrong = {}
    for name, want in rust_statistics(original).items():
        got = rust.get(name)
        if got and set(got) != {"-"} and any(w not in ("-", g) for w, g in zip(want, got)):
            wrong[name] = (got, want)
    return {"statistics": wrong} if wrong else {}


def main(mode, dirs):
    files = [p for d in dirs for p in sorted(pathlib.Path(d).rglob("*.vortex")) if pathlib.Path(f"{p}.expected.json").exists()]
    if not files:
        sys.exit("no file to compare")
    checked = bad = unsupported = 0
    OUT.mkdir(parents=True, exist_ok=True)
    for number, p in enumerate(files):
        want = columns(json.loads(pathlib.Path(f"{p}.expected.json").read_text(encoding="utf-8")))
        for level in ["none", "default", "compact"] if mode == "write" else [""]:
            checked += 1
            try:
                got = rewritten(p, level, number) if mode == "write" else ours(p)
            except KeyboardInterrupt:
                raise
            except BaseException as e:  # a panic of the reference is not an Exception
                # The README says which types are not supported.
                if "unsupported" in str(e).lower() or "not supported" in str(e).lower():
                    unsupported += 1
                    print(f"skip {p} {level}: {e}")
                    continue
                got = {"": str(e)}
            if got != want:
                bad += 1
                print(f"FAIL {p} {level}:", {c: got.get(c) for c in got.keys() | want.keys() if got.get(c) != want.get(c)})
    print(f"{mode}: {checked} checked, {bad} failed, {unsupported} not supported")
    return 1 if bad or unsupported == checked else 0


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("read", "write"):
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1], sys.argv[2:]))
