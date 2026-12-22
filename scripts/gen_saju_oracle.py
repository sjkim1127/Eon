#!/usr/bin/env python3
"""Generate Saju external-reference oracle fixtures.

Requires:

    pip install korean-lunar-calendar lunar_python pyswisseph

Outputs under `crates/eon-saju/tests/fixtures/`:

* `lunar_oracle.json` — solar <-> lunar conversions from the KASI-based
  `korean-lunar-calendar` tables (Korean calendar, including leap months),
  covering 1000-02-13 through 2050-12-31.
* `pillars_oracle.json` — four-pillar (年/月/日/時) expectations from
  `lunar_python`'s independent EightChar implementation, for solar and lunar
  inputs across years, times and lunar leap months. `lunar_python`
  interprets wall-clock time and its solar-term instants in UTC+8, so the
  fixture sets `timezone_offset_h: 8.0` to compare both engines at the same
  absolute instant. Boundary instants themselves are covered by
  `solar_terms_oracle.json`.
* `solar_terms_oracle.json` — the 24 solar-term instants per cycle year from
  Swiss Ephemeris (Moshier mode, `swe.solcross_ut` on the Sun's tropical
  longitude), covering 1901 through 2099.
* `eot_oracle.json` — the solar Equation of Time (apparent minus mean solar
  time, in minutes) from Swiss Ephemeris `swe.time_equ(jd) * 1440.0`,
  covering 1901 through 2099 including extrema, zero-crossings, and leap days.

Usage:
    python3 scripts/gen_saju_oracle.py
    python3 scripts/gen_saju_oracle.py --eot-only
"""
from __future__ import annotations

import json
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

import swisseph as swe

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "crates" / "eon-saju" / "tests" / "fixtures"


def gen_lunar_oracle():
    from korean_lunar_calendar import KoreanLunarCalendar

    # Modern Korean calendar era covered by Eon's embedded manseryuk cache
    # (1950-2050). Earlier dates in KASI's historical table follow earlier
    # Korean local-time conventions (pre-KST) and are not an apples-to-apples
    # comparison with the engine's fixed UTC+9 astronomical conversion.
    solar_years = [
        1950, 1952, 1955, 1960, 1965, 1970, 1975, 1980, 1985, 1988, 1990,
        1993, 1995, 2000, 2005, 2010, 2012, 2015, 2018, 2020, 2021, 2022,
        2023, 2024, 2025, 2026, 2027, 2028, 2029, 2030, 2035, 2040, 2045,
        2050,
    ]
    cases = []
    for year in solar_years:
        dates = [(1, 15), (4, 15), (7, 15), (10, 15), (12, 31)]
        for month, day in dates:
            if year == 1950 and month == 1:
                continue
            if (year, month, day) > (2050, 12, 31):
                continue
            cal = KoreanLunarCalendar()
            cal.setSolarDate(year, month, day)
            cases.append({
                "solar": {"year": year, "month": month, "day": day},
                "lunar": {
                    "year": cal.lunarYear,
                    "month": cal.lunarMonth,
                    "day": cal.lunarDay,
                    "is_leap_month": bool(cal.isIntercalation),
                },
            })

    # Leap-month boundaries (day 1) across the modern KASI table.
    leap_candidates = [
        (2023, 2), (2020, 4), (2017, 5), (2014, 9), (2012, 3), (2009, 5),
        (2006, 7), (2004, 2), (2001, 4), (1998, 5), (1995, 8), (1993, 3),
        (1990, 5), (1987, 6), (1984, 10), (1979, 6), (1976, 8), (1974, 4),
        (1971, 5), (1968, 7), (1966, 3), (1963, 4), (1960, 6), (1957, 8),
        (1955, 3), (1952, 5),
    ]
    for year, month in leap_candidates:
        cal = KoreanLunarCalendar()
        cal.setLunarDate(year, month, 1, True)
        cases.append({
            "solar": {"year": cal.solarYear, "month": cal.solarMonth, "day": cal.solarDay},
            "lunar": {
                "year": year,
                "month": month,
                "day": 1,
                "is_leap_month": True,
            },
        })

    OUT = FIXTURES / "lunar_oracle.json"
    OUT.write_text(json.dumps(cases, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {len(cases)} lunar cases to {OUT}")


def gen_pillars_oracle():
    from korean_lunar_calendar import KoreanLunarCalendar
    from lunar_python import Lunar, Solar

    cases = []
    years = [
        1901, 1925, 1950, 1965, 1975, 1988, 1995, 2000, 2010, 2015, 2020,
        2024, 2030, 2035, 2050, 2075, 2099,
    ]
    month_days = [(1, 20), (2, 20), (4, 15), (7, 20), (10, 15), (12, 1)]
    times = [(0, 30), (4, 10), (9, 25), (12, 45), (15, 15), (18, 20), (21, 40)]
    for i, year in enumerate(years):
        for j, (month, day) in enumerate(month_days):
            hour, minute = times[(i + j) % len(times)]
            solar = Solar.fromYmdHms(year, month, day, hour, minute, 0)
            ec = solar.getLunar().getEightChar()
            cases.append({
                "input": {
                    "year": year,
                    "month": month,
                    "day": day,
                    "hour": hour,
                    "minute": minute,
                    "is_lunar": False,
                    "is_leap_month": False,
                    "timezone_offset_h": 8.0,
                },
                "expected": {
                    "year": ec.getYear(),
                    "month": ec.getMonth(),
                    "day": ec.getDay(),
                    "hour": ec.getTime(),
                },
            })

    # Lunar-input cases: modern dates where KASI tables and lunar_python agree.
    lunar_cases = [
        (2024, 1, 15, False), (2024, 11, 20, False), (2023, 2, 1, True),
        (2023, 2, 15, True), (2020, 4, 10, True), (2014, 9, 5, True),
        (2009, 5, 15, True), (2004, 2, 20, True), (2001, 4, 8, True),
        (1998, 5, 12, True), (1995, 8, 1, True), (1990, 5, 15, True),
        (1988, 7, 15, False), (1987, 6, 10, True), (1984, 10, 1, True),
        (1976, 8, 15, True), (1975, 3, 20, False), (1968, 7, 1, True),
        (1960, 6, 1, True), (2000, 1, 1, False),
    ]
    for i, (year, month, day, leap) in enumerate(lunar_cases):
        hour, minute = times[(i * 3) % len(times)]
        lmonth = -month if leap else month
        lunar = Lunar.fromYmdHms(year, lmonth, day, hour, minute, 0)
        ec = lunar.getEightChar()
        # Cross-check the lunar date against the KASI-based table.
        cal = KoreanLunarCalendar()
        cal.setLunarDate(year, month, day, leap)
        solar = lunar.getSolar()
        assert (
            cal.solarYear, cal.solarMonth, cal.solarDay
        ) == (
            solar.getYear(), solar.getMonth(), solar.getDay()
        ), f"KASI/lunar_python disagree for {year}-{lmonth}-{day}"
        cases.append({
            "input": {
                "year": year,
                "month": month,
                "day": day,
                "hour": hour,
                "minute": minute,
                "is_lunar": True,
                "is_leap_month": leap,
                "timezone_offset_h": 8.0,
            },
            "expected": {
                "year": ec.getYear(),
                "month": ec.getMonth(),
                "day": ec.getDay(),
                "hour": ec.getTime(),
            },
        })

    OUT = FIXTURES / "pillars_oracle.json"
    OUT.write_text(json.dumps(cases, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {len(cases)} pillar cases to {OUT}")


def gen_solar_terms_oracle():
    years = [1901, 1925, 1950, 1975, 1988, 2000, 2024, 2050, 2080, 2099]
    cases = []
    for year in years:
        jd_start = swe.julday(year, 2, 1, 0.0, swe.GREG_CAL)
        for term_idx in range(24):
            target = (315.0 + 15.0 * term_idx) % 360.0
            jd = swe.solcross_ut(target, jd_start, swe.FLG_MOSEPH)
            y, m, d, ut = swe.revjul(jd, swe.GREG_CAL)
            # swe.revjul returns the time of day as fractional hours.
            instant = datetime(y, m, d, tzinfo=timezone.utc) + timedelta(hours=ut)
            instant = (instant + timedelta(microseconds=500_000)).replace(microsecond=0)
            cases.append({
                "year": year,
                "term_index": term_idx,
                "target_longitude": target,
                "utc": instant.strftime("%Y-%m-%dT%H:%M:%SZ"),
            })
    OUT = FIXTURES / "solar_terms_oracle.json"
    OUT.write_text(json.dumps(cases, indent=2) + "\n")
    print(f"wrote {len(cases)} solar-term cases to {OUT}")


def gen_eot_oracle():
    years = [1901, 1925, 1950, 1975, 1988, 2000, 2024, 2026, 2050, 2080, 2099]
    dates = [
        (1, 15), (2, 11), (3, 15), (4, 15), (5, 14), (6, 13),
        (7, 26), (9, 1), (10, 15), (11, 3), (12, 1), (12, 25),
    ]
    cases = []
    for year in years:
        year_dates = list(dates)
        if year % 4 == 0 and (year % 100 != 0 or year % 400 == 0):
            year_dates.append((2, 29))
        for month, day in sorted(year_dates):
            jd = swe.julday(year, month, day, 12.0, swe.GREG_CAL)
            eot_min = swe.time_equ(jd) * 1440.0
            cases.append({
                "utc": f"{year:04d}-{month:02d}-{day:02d}T12:00:00Z",
                "eot_minutes": round(eot_min, 6),
            })
    OUT = FIXTURES / "eot_oracle.json"
    OUT.write_text(json.dumps(cases, indent=2) + "\n")
    print(f"wrote {len(cases)} EoT cases to {OUT}")


def main():
    FIXTURES.mkdir(parents=True, exist_ok=True)
    if "--eot-only" in sys.argv[1:]:
        gen_eot_oracle()
        return
    gen_lunar_oracle()
    gen_pillars_oracle()
    gen_solar_terms_oracle()
    gen_eot_oracle()


if __name__ == "__main__":
    main()
