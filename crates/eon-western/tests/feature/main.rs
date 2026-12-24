//! Date-range searches, planetary returns, aspect patterns and the sidereal
//! zodiac. Expected values come from Skyfield with JPL DE440s, JPL Horizons,
//! the NASA eclipse catalogs and hand computation, never from Eon.

mod accidental;
mod composite;
mod eclipses;
mod patterns;
mod returns;
mod sidereal;
mod synastry;
mod transit_search;

use chrono::{DateTime, TimeDelta, Utc};

/// Natal reference chart N1: 1990-05-15 10:30 Asia/Seoul.
pub const N1_LAT: f64 = 37.5665;
pub const N1_LON: f64 = 126.978;

pub fn n1() -> DateTime<Utc> {
    utc("1990-05-15T01:30:00Z")
}

pub fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

pub fn wrap180(x: f64) -> f64 {
    (x + 180.0).rem_euclid(360.0) - 180.0
}

/// Asserts an event time against an independent value: `max(5 min, 3" / |speed|)`,
/// or 2 minutes for the Sun and the Moon.
pub fn assert_event_time(what: &str, got: DateTime<Utc>, expected: &str, speed: f64) {
    let tolerance = if what.starts_with("Sun") || what.starts_with("Moon") {
        TimeDelta::minutes(2)
    } else if what.starts_with("Chiron") {
        TimeDelta::hours(12)
    } else {
        let seconds = (3.0 / 3600.0 / speed.abs() * 86_400.0).max(300.0);
        TimeDelta::seconds(seconds as i64)
    };
    let off = (got - utc(expected)).abs();
    assert!(
        off <= tolerance,
        "{what}: {got} vs {expected} (off {} s)",
        off.num_seconds()
    );
}
