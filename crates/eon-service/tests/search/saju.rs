use chrono::{Duration, NaiveDateTime};
use eon_service::dto::{AnalysisInput, SajuAnalysisInput, SajuSearchInput, SajuSearchWindow};
use eon_service::facade;
use eon_service::ServiceError;

struct Place {
    tz: &'static str,
    lat: f64,
    lon: f64,
}

const SEOUL: Place = Place {
    tz: "Asia/Seoul",
    lat: 37.5665,
    lon: 126.978,
};

fn time(text: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap()
}

/// `[year, month, day, hour]` of the forward calculation at a civil minute.
fn forward(at: NaiveDateTime, place: &Place, night_rat: bool, eot: bool) -> [String; 4] {
    use chrono::{Datelike, Timelike};
    let base = AnalysisInput::new(
        at.year(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute(),
        place.tz,
        place.lat,
        place.lon,
    );
    let input = SajuAnalysisInput::new(base, true, night_rat, None).with_equation_of_time(eot);
    let p = facade::analyze_saju(input).unwrap().report.pillars;
    [
        p.year.hanja(),
        p.month.hanja(),
        p.day.hanja(),
        p.hour.unwrap().hanja(),
    ]
}

/// Searches the pillars of `birth`, checks both edges of every window and the minutes outside
/// them, and returns the windows.
fn round_trip(birth: &str, place: &Place, night_rat: bool, eot: bool) -> Vec<SajuSearchWindow> {
    let birth = time(birth);
    let wanted = forward(birth, place, night_rat, eot);
    let mut input = SajuSearchInput::new(
        &wanted[0], &wanted[1], &wanted[2], 1900, 2100, place.tz, place.lat, place.lon,
    )
    .with_hour(&wanted[3]);
    input.use_night_rat_hour = night_rat;
    input.use_equation_of_time = eot;
    let out = facade::search_saju(input).unwrap();
    assert!(!out.truncated);
    assert!(
        out.windows
            .iter()
            .any(|w| time(&w.start) <= birth && birth <= time(&w.end)),
        "{birth} not in {:?}",
        out.windows
    );
    for window in &out.windows {
        let (start, end) = (time(&window.start), time(&window.end));
        for inside in [start, start + (end - start) / 2, end] {
            assert_eq!(forward(inside, place, night_rat, eot), wanted, "{inside}");
        }
        for outside in [start - Duration::minutes(1), end + Duration::minutes(1)] {
            assert_ne!(forward(outside, place, night_rat, eot), wanted, "{outside}");
        }
    }
    out.windows
}

#[test]
fn round_trip_in_seoul() {
    round_trip("1990-05-15 10:30", &SEOUL, false, false);
}

#[test]
fn round_trip_with_both_rat_hour_rules_and_equation_of_time() {
    for night_rat in [false, true] {
        round_trip("2001-03-08 23:20", &SEOUL, night_rat, false);
        round_trip("2001-03-08 00:10", &SEOUL, night_rat, true);
    }
}

#[test]
fn a_month_boundary_cuts_a_double_hour_short() {
    // 立春 2024 fell at 17:27 KST, inside the 申 double hour of Seoul (15:32-17:31 civil).
    let before = round_trip("2024-02-04 16:00", &SEOUL, false, false);
    let window = before
        .iter()
        .find(|w| w.start == "2024-02-04 15:32")
        .expect("window of 2024");
    assert!(
        ["2024-02-04 17:26", "2024-02-04 17:27"].contains(&window.end.as_str()),
        "{window:?}"
    );
}

#[test]
fn round_trip_under_daylight_saving_and_in_the_southern_hemisphere() {
    round_trip("1988-07-01 14:00", &SEOUL, false, false);
    let sydney = Place {
        tz: "Australia/Sydney",
        lat: -33.87,
        lon: 151.21,
    };
    round_trip("1995-01-20 08:15", &sydney, false, false);
}

#[test]
fn without_an_hour_the_window_is_the_day() {
    let input = SajuSearchInput::new(
        "庚午",
        "辛巳",
        "庚辰",
        1990,
        1990,
        "Asia/Seoul",
        37.5665,
        126.978,
    );
    let out = facade::search_saju(input).unwrap();
    let [window] = &out.windows[..] else {
        panic!("{:?}", out.windows)
    };
    assert_eq!(window.minutes, 1440);
}

#[test]
fn results_are_truncated_at_the_limit() {
    let mut input = SajuSearchInput::new(
        "庚午",
        "辛巳",
        "庚辰",
        1600,
        2199,
        "Asia/Seoul",
        37.5665,
        126.978,
    );
    input.limit = 2;
    let out = facade::search_saju(input).unwrap();
    assert_eq!(out.windows.len(), 2);
    assert!(out.truncated);
}

#[test]
fn bad_requests_are_errors() {
    let search = |from, to, lat, limit| {
        let mut input =
            SajuSearchInput::new("庚午", "辛巳", "庚辰", from, to, "Asia/Seoul", lat, 126.978);
        input.limit = limit;
        facade::search_saju(input)
    };
    for bad in [
        search(2000, 1999, 37.0, 10),
        search(1, 1000, 37.0, 10),
        search(i32::MIN, i32::MAX, 37.0, 10),
        search(7000, 7001, 37.0, 10),
        search(1990, 1990, 91.0, 10),
        search(1990, 1990, 37.0, 0),
        search(1990, 1990, 37.0, 1001),
    ] {
        assert!(matches!(bad, Err(ServiceError::InvalidInput(_))), "{bad:?}");
    }
    let wrong_stem = SajuSearchInput::new(
        "庚午",
        "甲巳",
        "庚辰",
        1990,
        1990,
        "Asia/Seoul",
        37.0,
        127.0,
    );
    assert!(facade::search_saju(wrong_stem).is_err());
}
