#!/usr/bin/env python3
"""Generate the Vedic full-position oracle fixture against Swiss Ephemeris.

Requires pyswisseph (Swiss Ephemeris 2.10.x):

    pip install pyswisseph

The fixture `crates/eon-vedic/tests/fixtures/position_grid_oracle.json`
records tropical and sidereal longitudes for all nine Vedic planets (Sun,
Moon, Mars, Mercury, Jupiter, Venus, Saturn, Rahu, Ketu) plus the ascendant
from Swiss Ephemeris (Moshier mode) across several years, hemispheres and
latitudes, four ayanamsa systems, and both mean and true nodes. Sidereal
longitudes are `(tropical - ayanamsa) mod 360`, matching `eon-vedic`'s
definition (ayanamsa from `swe.get_ayanamsa_ut`).

Usage:
    python3 scripts/gen_vedic_oracle.py
"""
from __future__ import annotations

import json
from pathlib import Path

import swisseph as swe

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "eon-vedic" / "tests" / "fixtures" / "position_grid_oracle.json"

PLANETS = [
    ("Sun", swe.SUN),
    ("Moon", swe.MOON),
    ("Mars", swe.MARS),
    ("Mercury", swe.MERCURY),
    ("Jupiter", swe.JUPITER),
    ("Venus", swe.VENUS),
    ("Saturn", swe.SATURN),
]

AYANAMSAS = {
    "lahiri": swe.SIDM_LAHIRI,
    "fagan_bradley": swe.SIDM_FAGAN_BRADLEY,
    "raman": swe.SIDM_RAMAN,
    "krishnamurti": swe.SIDM_KRISHNAMURTI,
}

# (case_id, year, month, day, hour_utc, minute_utc, lat, lon, ayanamsa, node)
CASES = [
    ("reykjavik_1905", 1905, 1, 15, 6, 30, 64.1466, -21.9426, "lahiri", "mean"),
    ("cairo_1925", 1925, 7, 4, 18, 45, 30.0444, 31.2357, "lahiri", "mean"),
    ("new_york_1950", 1950, 11, 22, 3, 15, 40.7128, -74.0060, "lahiri", "mean"),
    ("sydney_1968", 1968, 6, 15, 22, 40, -33.8688, 151.2093, "lahiri", "mean"),
    ("mumbai_1975_true_node", 1975, 9, 30, 11, 5, 19.0760, 72.8777, "lahiri", "true"),
    ("seoul_1988", 1988, 3, 14, 15, 0, 37.5665, 126.9780, "lahiri", "mean"),
    ("london_2000", 2000, 1, 1, 0, 0, 51.5074, -0.1278, "lahiri", "mean"),
    ("tokyo_2010_raman", 2010, 8, 8, 8, 8, 35.6762, 139.6503, "raman", "mean"),
    ("seoul_2024", 2024, 4, 15, 12, 0, 37.5665, 126.9780, "lahiri", "mean"),
    ("ushuaia_2035_fagan_true", 2035, 12, 21, 23, 30, -54.8019, -68.3030, "fagan_bradley", "true"),
    ("sydney_2050", 2050, 6, 21, 0, 0, -33.8688, 151.2093, "lahiri", "mean"),
    ("singapore_2085_kp_true", 2085, 5, 5, 14, 20, 1.3521, 103.8198, "krishnamurti", "true"),
    ("quito_2098_true_node", 2098, 10, 10, 9, 10, -0.1807, -78.4678, "lahiri", "true"),
]


def build_case(case_id, year, month, day, hour, minute, lat, lon, ayanamsa_name, node_name):
    jd = swe.julday(year, month, day, hour + minute / 60.0, swe.GREG_CAL)
    swe.set_sid_mode(AYANAMSAS[ayanamsa_name])
    ayanamsa = swe.get_ayanamsa_ut(jd)

    planets = {}
    flags = swe.FLG_MOSEPH | swe.FLG_SPEED
    for name, body in PLANETS:
        data, _ = swe.calc_ut(jd, body, flags)
        tropical = data[0] % 360.0
        planets[name] = {
            "tropical": round(tropical, 8),
            "sidereal": round((tropical - ayanamsa) % 360.0, 8),
        }

    node_id = swe.MEAN_NODE if node_name == "mean" else swe.TRUE_NODE
    rahu, _ = swe.calc_ut(jd, node_id, flags)
    rahu_tropical = rahu[0] % 360.0
    ketu_tropical = (rahu_tropical + 180.0) % 360.0
    for name, tropical in (("Rahu", rahu_tropical), ("Ketu", ketu_tropical)):
        planets[name] = {
            "tropical": round(tropical, 8),
            "sidereal": round((tropical - ayanamsa) % 360.0, 8),
        }

    _, ascmc = swe.houses(jd, lat, lon, b"W")
    asc_tropical = ascmc[0] % 360.0

    return {
        "case_id": case_id,
        "description": (
            f"{year:04d}-{month:02d}-{day:02d} {hour:02d}:{minute:02d} UTC, "
            f"lat {lat}, lon {lon}; {ayanamsa_name} ayanamsa, {node_name} node"
        ),
        "ayanamsa": ayanamsa_name,
        "node_calculation": node_name,
        "input": {
            "year": year,
            "month": month,
            "day": day,
            "hour": hour,
            "minute": minute,
            "lat": lat,
            "lon": lon,
        },
        "expected": {
            "ayanamsa": round(ayanamsa, 8),
            "planets": planets,
            "ascendant": {
                "tropical": round(asc_tropical, 8),
                "sidereal": round((asc_tropical - ayanamsa) % 360.0, 8),
            },
        },
        "notes": (
            "Generated with Swiss Ephemeris (pyswisseph) "
            f"{swe.version}, SEFLG_MOSEPH; sidereal = tropical - ayanamsa."
        ),
    }


def main():
    cases = [build_case(*case) for case in CASES]
    OUT.write_text(json.dumps(cases, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {len(cases)} cases to {OUT}")


if __name__ == "__main__":
    main()
