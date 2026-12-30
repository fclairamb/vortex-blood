#!/usr/bin/env python3
"""Compares build/vortex with the reference reader (vortex-data), column by column.

    python tools/oracle/compare.py read DIR...    our reader gets the values of the reference
    python tools/oracle/compare.py write DIR...   the reference gets the values of the files we write

Both take the files that have a <file>.expected.json, made by oracle.py. `write` needs vortex-data:
each file is written again at the three levels, into .cache/interop, and read by the reference.
"""
import json
import pathlib
import subprocess
import sys

OUT = pathlib.Path(".cache/interop")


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


def rewritten(path, level, number):
    import oracle

    to = OUT / f"{number}-{level}-{path.name}"
    vortex("write", path, to, "--level", level)
    return columns(oracle.expected(str(to)))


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
