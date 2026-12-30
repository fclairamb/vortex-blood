#!/usr/bin/env python3
"""Writes the fixtures that neither upstream nor vortex-go has, with the reference writer.

    python tools/oracle/genfixtures.py testdata/fixtures/<version>/extra
"""
import datetime
import decimal
import random
import sys

import pyarrow as pa
import vortex.io

# Columns that are mostly null: the reference stores the integers behind them as a sparse array
# that is null by default, below ALP, zigzag, a decimal or a date.
r = random.Random(1)
n = 5000


def mostly_null(value, t):
    return pa.array([value() if r.random() < 0.05 else None for _ in range(n)], t)


day = datetime.datetime(2026, 1, 1)
vortex.io.write(
    pa.table(
        {
            "price": mostly_null(lambda: round(r.uniform(-1e4, 1e4), 2), pa.float64()),
            "ratio": mostly_null(lambda: round(r.uniform(-10, 10), 1), pa.float32()),
            "real": mostly_null(lambda: r.gauss(0, 1), pa.float64()),
            "amount": mostly_null(lambda: decimal.Decimal(r.randint(-(10**8), 10**8)).scaleb(-3), pa.decimal128(12, 3)),
            "delta": mostly_null(lambda: r.randint(-100, 100), pa.int64()),
            "at": mostly_null(lambda: day + datetime.timedelta(seconds=r.randrange(10**7)), pa.timestamp("us")),
            "name": mostly_null(lambda: r.choice(["a", "bb", "ccc"]), pa.string()),
        }
    ),
    f"{sys.argv[1]}/mostly_null.vortex",
)
