//! Service rules of the day panchanga.

use crate::dto::{AnalysisInput, PanchangaInput};
use crate::error::ServiceError;
use crate::facade::{analyze_panchanga, natal_moon};
use chrono::{DateTime, NaiveDate, Utc};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn delhi(day: NaiveDate) -> PanchangaInput {
    PanchangaInput::new(day, "Asia/Kolkata", 28.63576, 77.22445)
}

fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

#[test]
fn an_instant_before_sunrise_belongs_to_the_previous_day() {
    // Sunrise of 2024-05-15 in New Delhi is 00:00:11Z.
    for (at, day) in [
        ("2024-05-14T23:59:00Z", date(2024, 5, 14)),
        ("2024-05-15T00:01:00Z", date(2024, 5, 15)),
    ] {
        let out = analyze_panchanga(delhi(date(2000, 1, 1)).with_at(utc(at))).unwrap();
        assert_eq!((out.date, out.day.date), (day, day), "{at}");
        assert!(out.day.sunrise <= utc(at) && utc(at) < out.day.next_sunrise);
    }
}

#[test]
fn defaults_are_echoed_and_results_are_deterministic() {
    let input = delhi(date(2024, 5, 15));
    let out = analyze_panchanga(input.clone()).unwrap();
    assert_eq!(
        (out.ayanamsa.as_str(), out.rise_convention.as_str()),
        ("Lahiri", "panchanga")
    );
    assert!(out.muhurta.tarabala.is_empty());
    let json = serde_json::to_value(&out).unwrap();
    assert_eq!(
        json,
        serde_json::to_value(analyze_panchanga(input).unwrap()).unwrap()
    );
    assert!(json["day"]["nextSunrise"].is_string());
    assert!(json["muhurta"]["rahuKalam"]["start"].is_string());
}

#[test]
fn a_skipped_midnight_starts_the_day_at_the_first_valid_instant() {
    // America/Santiago jumps from 00:00 to 01:00 on 2024-09-08.
    let input = PanchangaInput::new(date(2024, 9, 8), "America/Santiago", -33.45, -70.67);
    let out = analyze_panchanga(input).unwrap();
    assert!(out.day.sunrise > utc("2024-09-08T04:00:00Z"));
}

#[test]
fn invalid_requests_are_rejected() {
    let input = delhi(date(2024, 5, 15));
    for bad in [
        input.clone().with_ayanamsa("tropical"),
        input.clone().with_rise_convention("noon"),
        input.clone().with_janma(Some(28), None),
        input.clone().with_janma(None, Some(0)),
        // Ashwini lies in Mesha only.
        input.clone().with_janma(Some(1), Some(2)),
    ] {
        assert!(matches!(
            analyze_panchanga(bad),
            Err(ServiceError::InvalidInput(_))
        ));
    }
    // Krittika straddles Mesha and Vrishabha.
    for rasi in [1, 2] {
        assert!(analyze_panchanga(input.clone().with_janma(Some(3), Some(rasi))).is_ok());
    }
    let midnight_sun = PanchangaInput::new(date(2024, 6, 21), "Europe/Oslo", 69.6492, 18.9553);
    assert!(matches!(
        analyze_panchanga(midnight_sun),
        Err(ServiceError::Vedic(_))
    ));
}

#[test]
fn natal_moon_needs_a_known_birth_time() {
    let mut birth = AnalysisInput::new(2024, 7, 23, 12, 0, "Asia/Kolkata", 28.63576, 77.22445);
    // Moon nakshatra 23 (Dhanishta) in rasi 11 at 06:30Z on 2024-07-23.
    assert_eq!(natal_moon(&birth, None).unwrap(), (23, 11));
    birth.unknown_time = true;
    assert!(matches!(
        natal_moon(&birth, None),
        Err(ServiceError::BirthTimeRequired(_))
    ));
}
