#!/usr/bin/env python3
"""Generate crates/eon-astro/data/pluto_de441.bin: Chebyshev coefficients of the
heliocentric Pluto-barycenter position (AU, VSOP87 dynamical ecliptic J2000)
fitted to JPL DE441.

  python3 scripts/gen_pluto_chebyshev.py --fetch KERNEL_DIR          # download excerpts
  python3 scripts/gen_pluto_chebyshev.py --kernels KERNEL_DIR        # write the file
  python3 scripts/gen_pluto_chebyshev.py --kernels KERNEL_DIR --check

Requires numpy and jplephem (MIT) 2.24.
"""
import argparse, hashlib, math, os, struct, sys

import numpy as np
from jplephem.daf import DAF
from jplephem.spk import SPK

J2000_JD = 2451545.0
AU_KM = 149597870.700
DT_START = -1862800.0   # days from J2000 (TDB); JD 588745.0, 3101 BCE
SPAN = 4094.0           # days per granule
N_GRAN = 812            # end: JD 3913073.0 (early 6001 CE)
N_COEFF = 10
N_F64 = 4
F64_QUANTUM = 2.0 ** -28  # AU (about 560 m); makes the bytes reproducible
MAGIC = b"PLUTDE41"
SPLIT_JD = 2440432.5    # de441_part-1 ends / part-2 starts
PARTS = ("de441_part-1.bsp", "de441_part-2.bsp")
BASE_URL = "https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/"
# VSOP87 dynamical ecliptic J2000 -> FK5 equatorial J2000 (VSOP87 notes).
M = ((1.000000000000, 0.000000440360, -0.000000190919),
     (-0.000000479966, 0.917482137087, -0.397776982902),
     (0.000000000000, 0.397776982902, 0.917482137087))

def fetch(directory):
    from jplephem.excerpter import RemoteFile, write_excerpt
    for part in PARTS:
        spk = SPK(DAF(RemoteFile(BASE_URL + part)))
        summaries = [s for s, seg in zip(spk.daf.summaries(), spk.segments)
                     if seg.target in (9, 10)]
        with open(os.path.join(directory, "excerpt_" + part), "w+b") as out:
            write_excerpt(spk, out, 588000.0, 3913100.0, summaries)

class De441:
    def __init__(self, directory):
        self.parts = [SPK.open(os.path.join(directory, "excerpt_" + p)) for p in PARTS]

    def bary(self, target, jd):
        out = np.empty((3, jd.size))
        for index, part in enumerate(self.parts):
            mask = jd < SPLIT_JD if index == 0 else jd >= SPLIT_JD
            if mask.any():
                segment = next(s for s in part.segments if s.target == target)
                out[:, mask] = segment.compute(jd[mask]) / AU_KM
        return out

    def helio_ecliptic(self, jd):
        v = self.bary(9, jd) - self.bary(10, jd)
        return np.array([M[0][c] * v[0] + M[1][c] * v[1] + M[2][c] * v[2]
                         for c in range(3)])

def coefficients(kernels):
    nodes = [math.cos(math.pi * (k + 0.5) / N_COEFF) for k in range(N_COEFF)]
    days = np.array([DT_START + SPAN * (g + (u + 1.0) / 2.0)
                     for g in range(N_GRAN) for u in nodes])
    values = kernels.helio_ecliptic(J2000_JD + days).reshape(3, N_GRAN, N_COEFF)
    out = np.zeros((N_GRAN, 3, N_COEFF))
    for m in range(N_COEFF):
        total = np.zeros((3, N_GRAN))
        for k in range(N_COEFF):
            total += values[:, :, k] * math.cos(math.pi * m * (k + 0.5) / N_COEFF)
        total *= (1.0 if m == 0 else 2.0) / N_COEFF
        out[:, :, m] = total.T
    return out

def encode(coeffs):
    buf = bytearray(MAGIC)
    buf += struct.pack("<ddIHH", DT_START, SPAN, N_GRAN, N_COEFF, N_F64)
    for g in range(N_GRAN):
        for axis in range(3):
            c = coeffs[g, axis]
            head = [round(float(x) / F64_QUANTUM) * F64_QUANTUM for x in c[:N_F64]]
            buf += struct.pack(f"<{N_F64}d", *head)
            buf += struct.pack(f"<{N_COEFF - N_F64}f", *[float(x) for x in c[N_F64:]])
    return bytes(buf)

def decode(data):
    assert data[:8] == MAGIC
    start, span, ngran, ncoeff, nf64 = struct.unpack_from("<ddIHH", data, 8)
    stride = 3 * (nf64 * 8 + (ncoeff - nf64) * 4)
    out = np.zeros((ngran, 3, ncoeff))
    for g in range(ngran):
        for axis in range(3):
            off = 32 + g * stride + axis * (stride // 3)
            out[g, axis, :nf64] = struct.unpack_from(f"<{nf64}d", data, off)
            out[g, axis, nf64:] = struct.unpack_from(f"<{ncoeff - nf64}f", data, off + 8 * nf64)
    return start, span, out

def evaluate(data, days):
    start, span, c = decode(data)
    g = np.clip(np.floor((days - start) / span).astype(int), 0, c.shape[0] - 1)
    u = 2.0 * ((days - (start + g * span)) / span) - 1.0
    out = np.empty((3, days.size))
    for axis in range(3):
        cc = c[g, axis]
        b1 = np.zeros(days.size)
        b2 = np.zeros(days.size)
        for j in range(cc.shape[1] - 1, 0, -1):
            b1, b2 = 2.0 * u * b1 - b2 + cc[:, j], b1
        out[axis] = u * b1 - b2 + cc[:, 0]
    return out

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fetch")
    ap.add_argument("--kernels")
    ap.add_argument("--out", default="pluto_de441.bin")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if args.fetch:
        fetch(args.fetch)
        return
    kernels = De441(args.kernels)
    data = encode(coefficients(kernels))
    # Accuracy gate: heliocentric error at 100000 seeded epochs, as an angle at
    # 28 au (the closest geocentric distance Pluto can have).
    days = np.random.default_rng(441).uniform(DT_START, DT_START + SPAN * N_GRAN, 100000)
    err = np.linalg.norm(evaluate(data, days) - kernels.helio_ecliptic(J2000_JD + days), axis=0)
    worst = math.degrees(err.max() / 28.0) * 3600.0
    print(f"{len(data)} bytes, sha256 {hashlib.sha256(data).hexdigest()}, worst {worst:.4f} arcsec")
    if worst > 0.15:
        sys.exit("fit error above 0.15 arcsec")
    if args.check:
        with open(args.out, "rb") as f:
            if f.read() != data:
                sys.exit(f"{args.out} does not reproduce")
        print("check ok")
    else:
        with open(args.out, "wb") as f:
            f.write(data)

if __name__ == "__main__":
    main()
