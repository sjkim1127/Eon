//! Local-day rules and output shape of `analyze_sun_moon`.

use crate::dto::{DiscReferenceDto, HorizonStatus, LocalInstant, SunMoonInput, SunMoonOutput};
use crate::error::ServiceError;
use crate::facade;
use chrono::{DateTime, NaiveDate, Utc};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn analyze(day: NaiveDate, timezone: &str, lat: f64, lon: f64) -> SunMoonOutput {
    facade::analyze_sun_moon(SunMoonInput::new(day, timezone.to_string(), lat, lon)).unwrap()
}

fn utc(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap()
        .with_timezone(&Utc)
}

/// Same local offset, and the instant within 10 s.
fn assert_local(found: &LocalInstant, want: &str) {
    let got = DateTime::parse_from_rfc3339(&found.local).unwrap();
    let want = DateTime::parse_from_rfc3339(want).unwrap();
    assert_eq!(got.offset(), want.offset(), "{} vs {want}", found.local);
    assert_eq!(found.utc, got.with_timezone(&Utc), "{}", found.local);
    let diff = (got - want).num_seconds();
    assert!(diff.abs() <= 10, "{got} vs {want} ({diff} s)");
}

#[test]
fn seoul_equinox_day() {
    let out = analyze(date(2024, 3, 20), "Asia/Seoul", 37.5665, 126.978);
    assert_local(&out.sun.rises[0], "2024-03-20T06:35:39+09:00");
    assert_local(&out.moon.sets[0], "2024-03-20T04:17:54+09:00");
    assert_eq!(out.sun.status, HorizonStatus::Crosses);
    assert_eq!(out.moon.status, HorizonStatus::Crosses);
    assert_eq!(out.sun.sets.len(), 1);
    assert_eq!(out.sun.transits.len(), 1);
    assert!((out.sun.transits[0].altitude_deg - 52.441).abs() < 0.01);
    assert_eq!(out.civil_twilight.status, HorizonStatus::Crosses);
    assert_eq!(out.civil_twilight.dawns.len(), 1);
    assert_eq!(out.astronomical_twilight.dusks.len(), 1);
    assert_eq!(out.window_start.local, "2024-03-20T00:00:00+09:00");
    assert_eq!(out.window_end.local, "2024-03-21T00:00:00+09:00");
    assert_eq!(out.date, date(2024, 3, 20));
    assert_eq!(out.disc, DiscReferenceDto::UpperLimb);
    assert_eq!(out.horizon_height_m, 0.0);
}

#[test]
fn local_days_follow_the_zone() {
    // Spring forward after midnight: 23 hours.
    let ny = analyze(date(2024, 3, 10), "America/New_York", 40.7128, -74.006);
    assert_eq!(ny.window_start.local, "2024-03-10T00:00:00-05:00");
    assert_eq!(ny.window_end.local, "2024-03-11T00:00:00-04:00");
    assert_eq!((ny.window_end.utc - ny.window_start.utc).num_hours(), 23);

    // Cuba skips local midnight: the day starts an hour later.
    let gap = analyze(date(2024, 3, 10), "America/Havana", 23.1136, -82.3666);
    assert_eq!(gap.window_start.local, "2024-03-10T01:00:00-04:00");
    assert_eq!(gap.window_end.utc, utc("2024-03-11T04:00:00Z"));

    // Midnight occurs twice: the first one starts the day, which lasts 25 hours.
    let overlap = analyze(date(2024, 11, 3), "America/Havana", 23.1136, -82.3666);
    assert_eq!(overlap.window_start.utc, utc("2024-11-03T04:00:00Z"));
    assert_eq!(overlap.window_end.utc, utc("2024-11-04T05:00:00Z"));
}

#[test]
fn a_date_the_zone_skipped_is_rejected_but_its_neighbours_work() {
    // Samoa jumped from 2011-12-29 to 2011-12-31.
    let before = analyze(date(2011, 12, 29), "Pacific/Apia", -13.83, -171.76);
    assert_eq!(before.window_start.local, "2011-12-29T00:00:00-10:00");
    assert_eq!(before.window_end.local, "2011-12-31T00:00:00+14:00");
    assert_eq!(
        (before.window_end.utc - before.window_start.utc).num_hours(),
        24
    );
    let skipped = facade::analyze_sun_moon(SunMoonInput::new(
        date(2011, 12, 30),
        "Pacific/Apia".to_string(),
        -13.83,
        -171.76,
    ));
    assert!(
        matches!(skipped, Err(ServiceError::InvalidInput(_))),
        "{skipped:?}"
    );
}

#[test]
fn polar_day_is_a_result_not_an_error() {
    let out = analyze(date(2024, 6, 21), "Europe/Oslo", 69.6492, 18.9553);
    assert_eq!(out.sun.status, HorizonStatus::AlwaysAbove);
    assert!(out.sun.rises.is_empty() && out.sun.sets.is_empty());
    assert_eq!(out.sun.transits.len(), 1);
    assert_eq!(out.moon.status, HorizonStatus::AlwaysBelow);
    assert!(out.moon.rises.is_empty() && out.moon.sets.is_empty());
    assert!(out.moon.transits.is_empty());
    for twilight in [
        &out.civil_twilight,
        &out.nautical_twilight,
        &out.astronomical_twilight,
    ] {
        assert_eq!(twilight.status, HorizonStatus::AlwaysAbove);
        assert!(twilight.dawns.is_empty() && twilight.dusks.is_empty());
    }
}

#[test]
fn disc_and_horizon_height_reach_the_search() {
    let mut input = SunMoonInput::new(
        date(2024, 3, 20),
        "Asia/Seoul".to_string(),
        37.5665,
        126.978,
    );
    input.disc = DiscReferenceDto::Centre;
    let centre = facade::analyze_sun_moon(input.clone()).unwrap();
    assert_local(&centre.sun.rises[0], "2024-03-20T06:39:52+09:00");
    assert_local(&centre.moon.sets[0], "2024-03-20T04:12:56+09:00");

    input.disc = DiscReferenceDto::UpperLimb;
    input.horizon_height_m = 1000.0;
    let high = facade::analyze_sun_moon(input).unwrap();
    assert_local(&high.sun.rises[0], "2024-03-20T06:30:02+09:00");
    assert_local(&high.sun.sets[0], "2024-03-20T18:49:35+09:00");
}

#[test]
fn unusable_input_is_invalid_input() {
    let good = SunMoonInput::new(
        date(2024, 3, 20),
        "Asia/Seoul".to_string(),
        37.5665,
        126.978,
    );
    let mut bad = vec![good.clone(); 5];
    bad[0].timezone = "Mars/Olympus".to_string();
    bad[1].lat = 90.1;
    bad[2].lon = f64::NAN;
    bad[3].horizon_height_m = -1.0;
    bad[4].date = date(-3101, 6, 1);
    for input in bad {
        let result = facade::analyze_sun_moon(input.clone());
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "{input:?}: {result:?}"
        );
    }
    // The first date of chrono and the last have no window.
    for day in [NaiveDate::MIN, NaiveDate::MAX] {
        let mut input = good.clone();
        input.date = day;
        let result = facade::analyze_sun_moon(input);
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "{day}: {result:?}"
        );
    }
}

#[test]
fn today_is_read_in_the_zone_of_the_place() {
    let at = utc("2024-03-20T16:00:00Z");
    assert_eq!(
        facade::local_date_at(at, "Asia/Seoul").unwrap(),
        date(2024, 3, 21)
    );
    assert_eq!(
        facade::local_date_at(at, "America/New_York").unwrap(),
        date(2024, 3, 20)
    );
    assert!(facade::local_date_at(at, "Nowhere").is_err());
}

#[test]
fn serialized_names_are_camel_case() {
    let out = analyze(date(2024, 6, 21), "Europe/Oslo", 69.6492, 18.9553);
    let json = serde_json::to_value(&out).unwrap();
    assert_eq!(json["sun"]["status"], "alwaysAbove");
    assert_eq!(json["moon"]["status"], "alwaysBelow");
    assert_eq!(json["disc"], "upperLimb");
    assert_eq!(json["date"], "2024-06-21");
    assert!(json["windowStart"]["local"].is_string());
    assert!(json["horizonHeightM"].is_number());
    assert!(json["civilTwilight"]["dawns"].is_array());
    assert!(json["sun"]["transits"][0]["altitudeDeg"].is_number());
    assert!(json["sun"]["transits"][0]["time"]["utc"].is_string());

    // Height and disc may be left out of a request.
    let input: SunMoonInput = serde_json::from_value(serde_json::json!({
        "date": "2024-03-20", "timezone": "Asia/Seoul", "lat": 37.5665, "lon": 126.978
    }))
    .unwrap();
    assert_eq!(input.disc, DiscReferenceDto::UpperLimb);
    assert_eq!(input.horizon_height_m, 0.0);
    assert_eq!(
        serde_json::to_value(DiscReferenceDto::Centre).unwrap(),
        "centre"
    );
}
