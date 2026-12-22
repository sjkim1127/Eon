//! Sunrise/sunset oracle from Swiss Ephemeris (`swe.rise_trans`, Moshier mode).
//!
//! Compares `PanchangaEngine::calculate`'s sunrise and sunset instants (currently
//! the simplified NOAA solar algorithm) against Swiss Ephemeris across latitudes
//! from the equator to 54°S, seasons, and years 1925–2050.

use chrono::{DateTime, Utc};
use eon_vedic::calc::panchanga::PanchangaEngine;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct SunriseOracleCase {
    case_id: String,
    lat: f64,
    lon: f64,
    query_utc: String,
    sunrise_upper_utc: String,
    sunset_upper_utc: String,
    sunrise_center_utc: String,
    sunset_center_utc: String,
}

fn parse_utc(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .expect("valid RFC 3339 timestamp")
        .with_timezone(&Utc)
}

#[test]
fn panchanga_sunrise_sunset_track_swiss_ephemeris() {
    let data =
        fs::read_to_string("tests/fixtures/sunrise_oracle.json").expect("read sunrise_oracle.json");
    let cases: Vec<SunriseOracleCase> =
        serde_json::from_str(&data).expect("sunrise_oracle.json is valid JSON");
    assert!(cases.len() >= 15);

    let mut max_rise_upper_err_s = 0i64;
    let mut max_set_upper_err_s = 0i64;
    let mut max_rise_center_err_s = 0i64;
    let mut max_set_center_err_s = 0i64;

    for case in &cases {
        let query = parse_utc(&case.query_utc);
        let p = PanchangaEngine::calculate(0.0, 0.0, query, case.lat, case.lon);

        let rise_u = (p.sunrise - parse_utc(&case.sunrise_upper_utc))
            .num_seconds()
            .abs();
        let set_u = (p.sunset - parse_utc(&case.sunset_upper_utc))
            .num_seconds()
            .abs();
        let rise_c = (p.sunrise - parse_utc(&case.sunrise_center_utc))
            .num_seconds()
            .abs();
        let set_c = (p.sunset - parse_utc(&case.sunset_center_utc))
            .num_seconds()
            .abs();

        max_rise_upper_err_s = max_rise_upper_err_s.max(rise_u);
        max_set_upper_err_s = max_set_upper_err_s.max(set_u);
        max_rise_center_err_s = max_rise_center_err_s.max(rise_c);
        max_set_center_err_s = max_set_center_err_s.max(set_c);

        // Simplified NOAA algorithm agrees with Swiss Ephemeris upper limb
        // within ~1 minute across equator to 54°S (allow 2 minutes margin).
        assert!(
            rise_u <= 120 && set_u <= 120,
            "[{}] sunrise/sunset too far from Swiss Ephemeris upper limb: rise_err={rise_u}s, set_err={set_u}s (actual rise={}, ref rise={})",
            case.case_id,
            p.sunrise,
            case.sunrise_upper_utc
        );
    }

    eprintln!(
        "Sunrise oracle ({} cases): max |err| vs upper limb rise={max_rise_upper_err_s}s set={max_set_upper_err_s}s | vs disk center rise={max_rise_center_err_s}s set={max_set_center_err_s}s",
        cases.len()
    );
}
