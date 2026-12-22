//! Solar Equation of Time oracle from Swiss Ephemeris (`swe.time_equ`).
//!
//! Compares `eon_core::equation_of_time_minutes` (Meeus Ch. 28 analytical formula)
//! against Swiss Ephemeris across 1901–2099, covering extrema, zero-crossings, and
//! leap days.

use chrono::{DateTime, Utc};
use eon_core::equation_of_time_minutes;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct EotOracleCase {
    utc: String,
    eot_minutes: f64,
}

#[test]
fn equation_of_time_matches_swiss_ephemeris_oracle() {
    let data = fs::read_to_string("tests/fixtures/eot_oracle.json").expect("read eot_oracle.json");
    let cases: Vec<EotOracleCase> =
        serde_json::from_str(&data).expect("eot_oracle.json is valid JSON");
    assert!(cases.len() >= 100, "expected broad EoT oracle coverage");

    let mut max_err = 0.0f64;
    for case in &cases {
        let dt = DateTime::parse_from_rfc3339(&case.utc)
            .expect("valid RFC 3339 timestamp")
            .with_timezone(&Utc)
            .naive_utc();
        let actual = equation_of_time_minutes(dt);
        let err = (actual - case.eot_minutes).abs();
        if err > max_err {
            max_err = err;
        }
        assert!(
            err < 0.2,
            "EoT mismatch at {}: actual={actual:.4} min, expected={:.4} min (err={err:.4} min)",
            case.utc,
            case.eot_minutes
        );
    }
    eprintln!(
        "EoT oracle: {} cases verified, max |err| = {max_err:.4} min",
        cases.len()
    );
}
