#!/usr/bin/env python3
"""Extract VSOP87A coefficients from the vendored/cached `vsop87` 3.0.0 crate
into `crates/eon-astro/data/vsop87a.bin` (little-endian SoA binary table).

Usage:
  python3 scripts/extract_vsop87a.py           # write crates/eon-astro/data/vsop87a.bin
  python3 scripts/extract_vsop87a.py --check   # verify existing binary matches exactly
"""

import argparse
import glob
import math
import os
import re
import struct
import sys

PLANETS = [
    "earth",
    "mercury",
    "venus",
    "mars",
    "jupiter",
    "saturn",
    "uranus",
    "neptune",
]
AXES = ("X", "Y", "Z")
MAGIC = b"VSOP87A\0"
SERIES_RE = re.compile(
    r"pub\(crate\)\s+const\s+([XYZ])(\d):\s*\[\[f64;\s*(\d+)\];\s*3\]\s*=\s*\[\s*"
    r"\[([^\]]+)\],\s*\[([^\]]+)\],\s*\[([^\]]+)\]\s*,?\s*\]"
)


def find_vsop87_dir(explicit: str | None) -> str:
    if explicit:
        return explicit
    cargo_home = os.environ.get("CARGO_HOME", os.path.expanduser("~/.cargo"))
    matches = sorted(
        glob.glob(os.path.join(cargo_home, "registry", "src", "*", "vsop87-3.0.0"))
    )
    if not matches:
        raise FileNotFoundError(
            "vsop87-3.0.0 not found in CARGO_HOME; run `cargo fetch --locked` or pass --vsop87-dir"
        )
    return matches[0]


def parse_f64_list(raw: str, expected_len: int, label: str) -> list[float]:
    out = []
    for tok in raw.split(","):
        s = tok.strip()
        if not s:
            continue
        out.append(math.pi if s == "PI" else float(s))
    if len(out) != expected_len:
        raise ValueError(f"{label}: expected {expected_len} floats, got {len(out)}")
    return out


def parse_planet_file(path: str, planet: str) -> dict[tuple[str, int], tuple[list[float], list[float], list[float]]]:
    text = open(path, encoding="utf-8").read()
    found: dict[tuple[str, int], tuple[list[float], list[float], list[float]]] = {}
    for m in SERIES_RE.finditer(text):
        axis = m.group(1)
        deg = int(m.group(2))
        n = int(m.group(3))
        if not (0 <= deg <= 5):
            raise ValueError(f"{planet} {axis}{deg}: unexpected degree")
        a = parse_f64_list(m.group(4), n, f"{planet}.{axis}{deg}.A")
        b = parse_f64_list(m.group(5), n, f"{planet}.{axis}{deg}.B")
        c = parse_f64_list(m.group(6), n, f"{planet}.{axis}{deg}.C")
        key = (axis, deg)
        if key in found:
            raise ValueError(f"{planet} {axis}{deg}: duplicate series")
        found[key] = (a, b, c)

    declared = re.findall(r"pub\(crate\)\s+const\s+([XYZ]\d):", text)
    if len(declared) != len(found):
        raise ValueError(
            f"{planet}: declared {len(declared)} series, parsed {len(found)}"
        )
    return found


def build_binary(vsop87_dir: str) -> tuple[bytes, int]:
    src_dir = os.path.join(vsop87_dir, "src", "vsop87a")
    header_size = len(MAGIC) + 4 * len(PLANETS)
    cursor = header_size
    offsets: list[int] = []
    blocks: list[bytes] = []
    total_terms = 0

    for planet in PLANETS:
        series = parse_planet_file(os.path.join(src_dir, f"{planet}.rs"), planet)
        offsets.append(cursor)
        buf = bytearray()
        for axis in AXES:
            for deg in range(6):
                a, b, c = series.get((axis, deg), ([], [], []))
                count = len(a)
                total_terms += count
                buf.extend(struct.pack("<I", count))
                if count:
                    buf.extend(struct.pack(f"<{count}d", *a))
                    buf.extend(struct.pack(f"<{count}d", *b))
                    buf.extend(struct.pack(f"<{count}d", *c))
        block = bytes(buf)
        cursor += len(block)
        blocks.append(block)

    header = bytearray(MAGIC)
    header.extend(struct.pack(f"<{len(PLANETS)}I", *offsets))
    return bytes(header) + b"".join(blocks), total_terms


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vsop87-dir", help="Path to vsop87-3.0.0 crate root")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify crates/eon-astro/data/vsop87a.bin matches the extracted bytes",
    )
    args = parser.parse_args()

    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    out_path = os.path.join(repo_root, "crates", "eon-astro", "data", "vsop87a.bin")

    vsop87_dir = find_vsop87_dir(args.vsop87_dir)
    data, total_terms = build_binary(vsop87_dir)

    if args.check:
        existing = open(out_path, "rb").read()
        if existing != data:
            print(
                f"mismatch: {out_path} ({len(existing)} bytes) != extracted ({len(data)} bytes)",
                file=sys.stderr,
            )
            return 1
        print(f"ok: {out_path} matches ({len(data)} bytes, {total_terms} terms)")
        return 0

    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, "wb") as f:
        f.write(data)
    print(f"wrote {out_path} ({len(data)} bytes, {total_terms} terms)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
