//! Solar-term instants against Swiss Ephemeris (Moshier) solar-longitude crossings.

use chrono::{DateTime, TimeZone, Utc};
use eon_astro::AstroEngine;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct SolarTermCase {
    year: i32,
    term_index: u8,
    target_longitude: f64,
    utc: String,
}

/// Maximum allowed difference between Eon and Swiss Ephemeris (Moshier).
/// Measured maximum across the fixture (1901–2099, 240 terms): 13 s.
const TERM_TOLERANCE_SECS: i64 = 20;

#[test]
fn solar_term_instants_match_swiss_ephemeris() {
    let data = fs::read_to_string("tests/fixtures/solar_terms_oracle.json")
        .expect("Unable to read solar_terms_oracle.json");
    let cases: Vec<SolarTermCase> =
        serde_json::from_str(&data).expect("solar_terms_oracle.json is not valid JSON");
    assert!(cases.len() >= 200, "expected a broad solar-term oracle set");

    let engine = AstroEngine::new();
    let mut max_diff_secs = 0_i64;

    for case in &cases {
        let expected = DateTime::parse_from_rfc3339(&case.utc)
            .unwrap_or_else(|e| panic!("bad timestamp {}: {e}", case.utc))
            .with_timezone(&Utc);
        let start = Utc
            .with_ymd_and_hms(case.year, 2, 1, 0, 0, 0)
            .single()
            .expect("valid start instant");
        let actual = engine
            .find_solar_term_time(start, case.term_index)
            .unwrap_or_else(|e| {
                panic!("term {} of {year}: {e}", case.term_index, year = case.year)
            });
        let diff = (actual - expected).num_seconds().abs();
        max_diff_secs = max_diff_secs.max(diff);
        assert!(
            diff <= TERM_TOLERANCE_SECS,
            "term {} of {} (target {}°): expected {}, got {} (diff {diff}s)",
            case.term_index,
            case.year,
            case.target_longitude,
            expected,
            actual
        );
    }

    println!(
        "{} solar-term cases: max diff {}s",
        cases.len(),
        max_diff_secs
    );
}
