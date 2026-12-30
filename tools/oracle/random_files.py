#!/usr/bin/env python3
"""Writes files of random columns with the reference writer, one per seed.

    python tools/oracle/random_files.py DIR FROM TO
"""
import decimal
import random
import sys

import pyarrow as pa
import vortex.io

INTS = [pa.int8(), pa.uint8(), pa.int16(), pa.uint16(), pa.int32(), pa.uint32(), pa.int64(), pa.uint64()]
ROWS = [1, 2, 63, 1000, 1024, 1025, 5000, 8192, 8193, 20000]


def integers(r, n):
    t = r.choice(INTS)
    lo = 0 if pa.types.is_unsigned_integer(t) else -(1 << (t.bit_width - 1))
    hi = lo + (1 << t.bit_width) - 1
    kind = r.randrange(6)
    if kind == 0:  # noise
        return t, [r.randint(lo, hi) for _ in range(n)]
    if kind == 1:  # a narrow range
        a, w = r.randint(lo, hi), r.randrange(1, 60)
        return t, [max(lo, min(hi, a + r.randrange(w))) for _ in range(n)]
    if kind == 2:  # the bounds
        return t, [r.choice([lo, hi, 0, 1]) for _ in range(n)]
    if kind == 3:  # runs
        v = []
        while len(v) < n:
            v += [r.randint(lo, hi)] * r.randrange(1, 40)
        return t, v[:n]
    if kind == 4:  # mostly one value
        return t, [7 if r.random() < 0.97 else r.randint(lo, hi) for _ in range(n)]
    step = hi // n // 2 if hi > n * 2 else 0  # a sequence
    return t, [step * i for i in range(n)]


def floats(r, n):
    t = r.choice([pa.float32(), pa.float64()])
    if r.random() < 0.5:
        return t, [r.gauss(0, 1) * (1 if r.random() < 0.99 else 1e30) for _ in range(n)]
    digits = r.randrange(9)
    odd = [float("nan"), float("inf"), -0.0, 1e-300 if t == pa.float64() else 1e-40]
    return t, [round(r.uniform(-1e4, 1e4), digits) if r.random() < 0.98 else r.choice(odd) for _ in range(n)]


def strings(r, n):
    letters = r.choice(["ab\0", "abcdefghij /", "\0", "é\0ü𝄞z", "0123456789"])
    longest = r.choice([3, 12, 40, 700 if n < 3000 else 60])
    pool = ["".join(r.choice(letters) for _ in range(r.randrange(longest + 1))) for _ in range(r.choice([3, 50, n + 1]))]
    suffix = r.random() < 0.5
    return pa.string(), [r.choice(pool) + (str(r.randrange(99)) if suffix else "") for _ in range(n)]


def others(r, n):
    t = r.choice([pa.binary(), pa.timestamp("ns"), pa.timestamp("s"), pa.timestamp("ms"), pa.decimal128(12, 3), pa.bool_()])
    if t == pa.binary():
        return t, [r.randbytes(r.randrange(20)) for _ in range(n)]
    if t == pa.bool_():
        return t, [r.random() < 0.3 for _ in range(n)]
    if pa.types.is_decimal(t):
        return t, [decimal.Decimal(r.randint(-(10**8), 10**8)).scaleb(-3) for _ in range(n)]
    return t, [r.randint(-(10**9), 2 * 10**9) * (1 if t.unit == "s" else 1000) for _ in range(n)]


def column(r, n):
    nulls = r.choice([0, 0, 0.02, 0.5, 0.95])
    t, values = r.choice([integers, integers, integers, floats, strings, others])(r, n)
    return pa.array([None if r.random() < nulls else v for v in values], t)


out, first, last = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
for seed in range(first, last):
    r = random.Random(seed)
    n = r.choice(ROWS)
    vortex.io.write(pa.table({f"c{i}": column(r, n) for i in range(12)}), f"{out}/{seed}.vortex")
