//! Almanac and date selection through the façade.

use crate::dto::{AlmanacInput, DateSelectionInput, LunarDateDto};
use crate::facade;
use crate::ServiceError;
use chrono::NaiveDate;

const UTC8: &str = "Asia/Shanghai";

fn date(text: &str) -> NaiveDate {
    text.parse().expect("date")
}

fn december() -> DateSelectionInput {
    DateSelectionInput::new(date("2026-12-01"), date("2026-12-31"), UTC8)
}

#[test]
fn a_day_carries_its_timezone_source_lunar_date_and_hours() {
    let input = AlmanacInput::new(date("2026-12-23"), UTC8).with_hours();
    let out = facade::analyze_almanac(input).unwrap();
    assert_eq!(out.timezone, UTC8);
    assert_eq!(out.yi_ji_source, "6tail");
    let day = &out.days[0];
    assert_eq!(day.day.day_pillar.hanja(), "辛未");
    assert_eq!(day.hours.as_ref().map(Vec::len), Some(12));
    assert_eq!(
        day.korean_lunar_date,
        Some(LunarDateDto {
            year: 2026,
            month: 11,
            day: 15,
            leap: false
        })
    );
    let json = serde_json::to_value(&out).unwrap();
    // The day is flattened into the output entry.
    assert_eq!(json["days"][0]["date"], "2026-12-23");
    assert_eq!(json["yiJiSource"], "6tail");

    let plain = facade::analyze_almanac(AlmanacInput::new(date("2026-12-23"), UTC8)).unwrap();
    assert!(plain.days[0].hours.is_none());
}

/// 大雪 1917 is at 00:00:59 on 8 December in UTC+8: still the 7th west of
/// China, already the 8th in China and Japan.
#[test]
fn the_timezone_decides_the_date_of_a_term() {
    let month = |zone: &str| {
        let input = AlmanacInput::new(date("1917-12-07"), zone);
        let out = facade::analyze_almanac(input).unwrap();
        out.days[0].day.month_pillar.hanja()
    };
    assert_eq!(month("Asia/Shanghai"), "辛亥");
    assert_eq!(month("Asia/Tokyo"), "辛亥");
    assert_eq!(month("Asia/Kolkata"), "壬子");
}

#[test]
fn selection_reports_scanned_days_and_truncation() {
    let mut input = december();
    input.activities = vec!["marriage".to_string()];
    let all = facade::select_dates(input.clone()).unwrap();
    let found: Vec<String> = all.days.iter().map(|d| d.day.date.to_string()).collect();
    assert_eq!(
        found,
        ["2026-12-04", "2026-12-17", "2026-12-21", "2026-12-24"]
    );
    assert_eq!((all.scanned, all.truncated), (31, false));

    input.limit = 2;
    let two = facade::select_dates(input.clone()).unwrap();
    assert_eq!((two.days.len(), two.scanned, two.truncated), (2, 17, true));

    input.limit = 100;
    input.yellow_path_only = true;
    input.avoid_clash = vec!["Zi".to_string()];
    let yellow = facade::select_dates(input).unwrap();
    assert_eq!(yellow.days.len(), 2);

    let mut officers = december();
    officers.officers = vec!["成".to_string(), "kai".to_string()];
    officers.yellow_path_only = true;
    assert_eq!(facade::select_dates(officers).unwrap().days.len(), 2);
}

#[test]
fn bad_requests_are_refused() {
    let refused = |result: Result<usize, ServiceError>| {
        assert!(
            matches!(result, Err(ServiceError::InvalidInput(_))),
            "{result:?}"
        );
    };
    let almanac = |from: &str, to: &str, zone: &str| {
        facade::analyze_almanac(AlmanacInput::new(date(from), zone).with_end(date(to)))
            .map(|o| o.days.len())
    };
    assert_eq!(almanac("2026-01-01", "2026-03-03", UTC8).unwrap(), 62);
    refused(almanac("2026-01-01", "2026-03-04", UTC8));
    refused(almanac("2026-01-02", "2026-01-01", UTC8));
    refused(almanac("2026-01-01", "2026-01-01", "Mars/Base"));

    let select = |change: fn(&mut DateSelectionInput)| {
        let mut input = december();
        change(&mut input);
        facade::select_dates(input).map(|o| o.scanned)
    };
    // 1,100 days are allowed, 1,101 are not.
    let longest = select(|i| {
        i.to = date("2029-12-04");
        i.limit = 2_000;
    });
    assert_eq!(longest.unwrap(), 1_100);
    refused(select(|i| i.to = date("2029-12-05")));
    refused(select(|i| i.limit = 0));
    refused(select(|i| i.activities = vec!["flying".into()]));
    refused(select(|i| i.officers = vec!["x".into()]));
    refused(select(|i| i.avoid_clash = vec!["x".into()]));
    refused(select(|i| i.weekdays = vec!["funday".into()]));
}

#[test]
fn a_date_outside_the_ephemeris_is_an_almanac_error() {
    let far = NaiveDate::from_ymd_opt(9_000, 1, 1).unwrap();
    let result = facade::analyze_almanac(AlmanacInput::new(far, UTC8));
    assert!(
        matches!(result, Err(ServiceError::Almanac(_))),
        "{result:?}"
    );
}
