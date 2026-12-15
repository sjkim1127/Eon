//! Solar <-> lunar conversion against the KASI-based Korean calendar table.

use chrono::NaiveDate;
use eon_data::LunarCalendar;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct SolarDate {
    year: i32,
    month: u32,
    day: u32,
}

#[derive(Debug, Deserialize)]
struct LunarDate {
    year: i32,
    month: u32,
    day: u32,
    is_leap_month: bool,
}

#[derive(Debug, Deserialize)]
struct LunarOracleCase {
    solar: SolarDate,
    lunar: LunarDate,
}

#[test]
fn lunar_conversion_matches_kasi_tables() {
    let data = fs::read_to_string("tests/fixtures/lunar_oracle.json")
        .expect("Unable to read lunar_oracle.json");
    let cases: Vec<LunarOracleCase> =
        serde_json::from_str(&data).expect("lunar_oracle.json is not valid JSON");
    assert!(cases.len() >= 150, "expected a broad oracle set");

    for case in &cases {
        let solar = NaiveDate::from_ymd_opt(case.solar.year, case.solar.month, case.solar.day)
            .expect("fixture contains an invalid solar date");
        let actual =
            LunarCalendar::from_solar(solar).unwrap_or_else(|e| panic!("solar {solar}: {e}"));
        assert_eq!(
            actual,
            (
                case.lunar.year,
                case.lunar.month,
                case.lunar.day,
                case.lunar.is_leap_month
            ),
            "solar {solar} lunar mismatch"
        );

        let roundtrip = LunarCalendar::to_solar(
            case.lunar.year,
            case.lunar.month,
            case.lunar.day,
            case.lunar.is_leap_month,
        )
        .unwrap_or_else(|e| panic!("lunar {:?}: {e}", case.lunar));
        assert_eq!(roundtrip, solar, "lunar {:?} -> solar mismatch", case.lunar);
    }
}
