#!/usr/bin/env python3
# Recomputes the ozone module's cross sections (crates/ozone-module,
# CROSS_SECTION): the flat mean over each band of the absorption cross
# sections of Serdyuchenko, Gorshelev, Weber, Chehade, and Burrows (2014),
# by the trapezoid rule on the file's 0.01 nm grid between the band's
# ends, for every temperature column of the file.
#
# Usage: python3 scripts/band-means.py SerdyuchenkoGorshelev5digits.dat
#
# The file is the University of Bremen's (IUP, molecular spectroscopy
# group) data file of that name; this repository holds no data. Each line
# printed is the temperature (K) and the means of the bands 600 to 700,
# 500 to 600, and 400 to 500 nm, in cm^2 per molecule. The module uses the
# 223 K line.
import sys

TEMPERATURES = [293, 283, 273, 263, 253, 243, 233, 223, 213, 203, 193]
BANDS = [(600.0, 700.0), (500.0, 600.0), (400.0, 500.0)]

rows = []
with open(sys.argv[1]) as f:
    for line in f:
        parts = line.split()
        if len(parts) != 12:
            continue
        try:
            rows.append([float(x) for x in parts])
        except ValueError:
            continue

for col, t in enumerate(TEMPERATURES):
    means = []
    for lo, hi in BANDS:
        pts = [(r[0], r[1 + col]) for r in rows if lo - 1e-6 <= r[0] <= hi + 1e-6]
        area = sum((b[0] - a[0]) * (a[1] + b[1]) / 2 for a, b in zip(pts, pts[1:]))
        means.append(area / (pts[-1][0] - pts[0][0]))
    print(t, " ".join("%.5e" % m for m in means))
