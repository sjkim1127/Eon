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
    python3 scripts/gen_vedic_oracle.py --sunrise-only
"""
from __future__ import annotations

import json
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

import swisseph as swe

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "eon-vedic" / "tests" / "fixtures" / "position_grid_oracle.json"
SUNRISE_OUT = ROOT / "crates" / "eon-vedic" / "tests" / "fixtures" / "sunrise_oracle.json"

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


SUNRISE_CASES = [
    ("seoul_equinox_2024", 2024, 3, 20, 37.5665, 126.9780),
    ("seoul_summer_2024", 2024, 6, 21, 37.5665, 126.9780),
    ("seoul_winter_2024", 2024, 12, 21, 37.5665, 126.9780),
    ("delhi_spring_2024", 2024, 4, 15, 28.6139, 77.2090),
    ("mumbai_monsoon_1975", 1975, 9, 30, 19.0760, 72.8777),
    ("chennai_equinox_2026", 2026, 9, 22, 13.0827, 80.2707),
    ("tokyo_summer_2010", 2010, 8, 8, 35.6762, 139.6503),
    ("london_summer_2000", 2000, 6, 21, 51.5074, -0.1278),
    ("london_winter_2000", 2000, 12, 21, 51.5074, -0.1278),
    ("new_york_spring_1950", 1950, 4, 15, 40.7128, -74.0060),
    ("sydney_summer_2050", 2050, 1, 15, -33.8688, 151.2093),
    ("sydney_winter_2050", 2050, 6, 21, -33.8688, 151.2093),
    ("quito_equinox_2024", 2024, 3, 20, -0.1807, -78.4678),
    ("singapore_2026", 2026, 5, 5, 1.3521, 103.8198),
    ("cairo_1925", 1925, 7, 4, 30.0444, 31.2357),
    ("ushuaia_equinox_2035", 2035, 3, 20, -54.8019, -68.3030),
]


def jd_to_iso(jd: float) -> str:
    y, m, d, ut = swe.revjul(jd, swe.GREG_CAL)
    dt = datetime(y, m, d, tzinfo=timezone.utc) + timedelta(hours=ut)
    dt = (dt + timedelta(microseconds=500_000)).replace(microsecond=0)
    return dt.strftime("%Y-%m-%dT%H:%M:%SZ")


def gen_sunrise_oracle():
    cases = []
    for case_id, year, month, day, lat, lon in SUNRISE_CASES:
        # Start search at local midnight UTC approximation so rise/set belong to the local date.
        jd_start = swe.julday(year, month, day, 0.0, swe.GREG_CAL) - lon / 360.0
        geopos = (lon, lat, 0.0)
        flags = swe.FLG_MOSEPH
        _, rise_upper = swe.rise_trans(jd_start, swe.SUN, swe.CALC_RISE | flags, geopos)
        _, rise_center = swe.rise_trans(
            jd_start, swe.SUN, swe.CALC_RISE | swe.BIT_DISC_CENTER | flags, geopos
        )
        _, set_upper = swe.rise_trans(rise_upper[0], swe.SUN, swe.CALC_SET | flags, geopos)
        _, set_center = swe.rise_trans(
            rise_center[0], swe.SUN, swe.CALC_SET | swe.BIT_DISC_CENTER | flags, geopos
        )
        cases.append({
            "case_id": case_id,
            "date_local": f"{year:04d}-{month:02d}-{day:02d}",
            "lat": lat,
            "lon": lon,
            "sunrise_upper_utc": jd_to_iso(rise_upper[0]),
            "sunset_upper_utc": jd_to_iso(set_upper[0]),
            "sunrise_center_utc": jd_to_iso(rise_center[0]),
            "sunset_center_utc": jd_to_iso(set_center[0]),
            "query_utc": jd_to_iso(jd_start + 0.5),
        })
    SUNRISE_OUT.write_text(json.dumps(cases, indent=2) + "\n")
    print(f"wrote {len(cases)} sunrise/sunset cases to {SUNRISE_OUT}")


def main():
    if "--sunrise-only" in sys.argv[1:]:
        gen_sunrise_oracle()
        return
    cases = [build_case(*case) for case in CASES]
    OUT.write_text(json.dumps(cases, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {len(cases)} cases to {OUT}")
    gen_sunrise_oracle()


if __name__ == "__main__":
    main()
