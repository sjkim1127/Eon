//! Time zones and calendars at the service boundary: Julian input, the Chinese calendar and
//! the standard clock that Zi Wei Dou Shu reads.

use crate::birth::{civil_date, prepare_birth_context};
use crate::dto::*;
use crate::error::ServiceError;
use crate::facade;
use chrono::{Datelike, NaiveDate};

/// Noon at 120° E on the UTC+8 meridian, so no longitude or equation-of-time correction.
fn at_noon(year: i32, month: u32, day: u32) -> AnalysisInput {
    AnalysisInput::new(year, month, day, 12, 0, "Etc/GMT-8", 30.0, 120.0)
}

fn julian(year: i32, month: u32, day: u32) -> AnalysisInput {
    at_noon(year, month, day).with_julian_calendar(true)
}

fn lunar(year: i32, month: u32, day: u32, is_leap_month: bool) -> AnalysisInput {
    let mut input = at_noon(year, month, day);
    input.is_lunar = true;
    input.is_leap_month = is_leap_month;
    input
}

fn saju(input: AnalysisInput) -> SajuAnalysisOutput {
    facade::analyze_saju(SajuAnalysisInput::new(input, true, false, None)).expect("saju")
}

fn pillars(output: &SajuAnalysisOutput) -> [String; 4] {
    let p = &output.report.pillars;
    [
        p.year.to_string(),
        p.month.to_string(),
        p.day.to_string(),
        p.hour.expect("known birth time").to_string(),
    ]
}

fn zwds(input: AnalysisInput) -> ZwdsAnalysisOutput {
    let target_year = Some(2026);
    facade::analyze_zwds(ZwdsAnalysisInput::new(input, false, target_year)).expect("zwds")
}

#[test]
fn julian_input_gives_the_published_pillars() {
    let cases = [
        ((1564, 4, 23), ["甲子", "戊辰", "乙卯", "壬午"]),
        ((1066, 10, 14), ["丙午", "戊戌", "甲戌", "庚午"]),
        ((1642, 12, 25), ["壬午", "壬子", "庚戌", "壬午"]),
        ((1917, 10, 25), ["丁巳", "庚戌", "癸丑", "戊午"]),
    ];
    for ((year, month, day), expected) in cases {
        let output = saju(julian(year, month, day));
        assert_eq!(pillars(&output), expected, "julian {year}-{month}-{day}");
    }
}

#[test]
fn julian_input_is_converted_once_and_shown_in_meta() {
    let input = julian(1642, 12, 25);
    assert_eq!(
        civil_date(&input).unwrap(),
        NaiveDate::from_ymd_opt(1643, 1, 4).unwrap()
    );

    let converted = saju(at_noon(1643, 1, 4));
    let output = saju(input);
    assert_eq!(pillars(&output), pillars(&converted));
    assert_eq!(output.meta.input_time, "1642-12-25 12:00");
    assert_eq!(output.meta.corrected_time, "1643-01-04 12:00");
    assert_eq!(output.meta.input_calendar, InputCalendar::Julian);
}

#[test]
fn dates_that_do_not_exist_in_the_julian_calendar_are_errors() {
    let invalid = |input: &AnalysisInput| match civil_date(input) {
        Err(ServiceError::InvalidInput(message)) => message,
        other => panic!("{input:?}: {other:?}"),
    };
    for (year, month, day) in [(1901, 2, 29), (-1, 2, 29), (1582, 2, 30), (1582, 13, 1)] {
        let message = invalid(&julian(year, month, day));
        assert!(
            message.starts_with("Invalid Julian calendar date: "),
            "{message}"
        );
        assert!(prepare_birth_context(&julian(year, month, day), None, false).is_err());
    }
    // 1900 is a leap year in the Julian calendar only.
    assert!(civil_date(&julian(1900, 2, 29)).is_ok());
    assert!(civil_date(&at_noon(1900, 2, 29)).is_err());

    let mut both = julian(1600, 1, 1);
    both.is_lunar = true;
    assert_eq!(invalid(&both), "julian and lunar cannot be combined");
}

#[test]
fn meta_names_the_calendar_only_when_it_is_not_gregorian() {
    let calendar = |input: AnalysisInput| {
        let meta = serde_json::to_value(saju(input).meta).unwrap();
        meta.get("inputCalendar").cloned()
    };
    assert_eq!(calendar(at_noon(2012, 5, 21)), None);
    assert_eq!(calendar(julian(2012, 5, 8)), Some("julian".into()));
    assert_eq!(
        calendar(lunar(2012, 4, 1, false)),
        Some("koreanLunar".into())
    );
    assert_eq!(
        calendar(lunar(2012, 4, 1, true).with_lunar_calendar(LunarStandard::Chinese)),
        Some("chineseLunar".into())
    );
}

#[test]
fn new_input_fields_are_optional_and_omitted_by_default() {
    let json = serde_json::to_value(at_noon(2012, 5, 21)).unwrap();
    assert!(json.get("isJulian").is_none() && json.get("lunarCalendar").is_none());

    let parsed: AnalysisInput = serde_json::from_value(json).unwrap();
    assert!(!parsed.is_julian);
    assert_eq!(parsed.lunar_calendar, LunarStandard::Korean);

    let chinese = julian(2012, 5, 8).with_lunar_calendar(LunarStandard::Chinese);
    let json = serde_json::to_value(chinese).unwrap();
    assert_eq!(json["isJulian"], true);
    assert_eq!(json["lunarCalendar"], "chinese");
}

#[test]
fn requests_carry_the_calendar_fields() {
    let request = |extra: &str| -> SajuAnalysisRequest {
        let text = format!(
            r#"{{"year":1642,"month":12,"day":25,"hour":12,"minute":0,"isLunar":false,
                "isLeapMonth":false,"lat":30.0,"lon":120.0,"timezone":"Etc/GMT-8",
                "isMale":true{extra}}}"#
        );
        serde_json::from_str(&text).unwrap()
    };

    let plain = SajuAnalysisInput::try_from(request("")).unwrap();
    assert!(!plain.base.is_julian);
    assert_eq!(plain.base.lunar_calendar, LunarStandard::Korean);

    let old = SajuAnalysisInput::try_from(request(r#","isJulian":true,"lunarCalendar":"chinese""#))
        .unwrap();
    assert!(old.base.is_julian);
    assert_eq!(old.base.lunar_calendar, LunarStandard::Chinese);
}

#[test]
fn numerology_counts_the_gregorian_date_of_a_julian_birth() {
    let analyze =
        |base| facade::analyze_numerology(NumerologyAnalysisInput::new(base, None, Some(2026)));
    let julian_output = analyze(julian(1564, 4, 23)).unwrap();
    let gregorian_output = analyze(at_noon(1564, 5, 3)).unwrap();
    assert_eq!(
        serde_json::to_value(&julian_output.result).unwrap(),
        serde_json::to_value(&gregorian_output.result).unwrap()
    );
    assert_eq!(julian_output.meta.input_time, "1564-04-23T00:00:00Z");
    assert_eq!(julian_output.meta.corrected_time, "1564-05-03T00:00:00Z");
    assert_eq!(julian_output.meta.input_calendar, InputCalendar::Julian);

    // 1 January of the Julian year 1 is 30 December of the Gregorian year 0.
    assert!(matches!(
        analyze(julian(1, 1, 1)),
        Err(ServiceError::InvalidInput(_))
    ));
}

#[test]
fn heluo_era_of_a_julian_birth_follows_the_year_pillar() {
    let iching = |input| {
        let output = facade::analyze_iching(SajuAnalysisInput::new(input, true, false, None))
            .expect("iching");
        serde_json::to_value(output.result).unwrap()
    };
    // Julian 19 to 31 December 1923 are 1 to 13 January 1924: the calendar year is already
    // in the middle era, but before 立春 the year is still 癸亥, the last of the upper one.
    for day in 19..=31 {
        let input = julian(1923, 12, day);
        let date = civil_date(&input).unwrap();
        assert_eq!(date.year(), 1924);
        let gregorian = at_noon(date.year(), date.month(), date.day());
        let expected = iching(gregorian.clone());
        assert_eq!(iching(input), expected, "julian 1923-12-{day}");

        let chart = saju(gregorian).report.pillars;
        let of_the_pillar_year = eon_saju::analysis::heluo::calculate_heluo(
            1923,
            true,
            &chart.year,
            &chart.month,
            &chart.day,
            &chart.hour.expect("known birth time"),
        );
        assert_eq!(
            serde_json::to_value(of_the_pillar_year).unwrap(),
            expected,
            "julian 1923-12-{day}"
        );
    }
}

/// Zi Wei Dou Shu reads the standard clock of the zone; 5 is the hour of 巳 (09:00-11:00).
#[test]
fn zwds_reads_the_standard_clock_of_the_zone() {
    let cases = [
        // (zone, date, time, latitude, longitude, clock is in summer time)
        (
            "Europe/Dublin",
            (2000, 1, 15),
            (10, 30),
            53.35,
            -6.26,
            false,
        ),
        ("Europe/Dublin", (2019, 7, 15), (11, 30), 53.35, -6.26, true),
        (
            "Africa/Casablanca",
            (2019, 7, 15),
            (11, 30),
            33.57,
            -7.59,
            true,
        ),
    ];
    for (zone, (year, month, day), (hour, minute), lat, lon, is_dst) in cases {
        let input = AnalysisInput::new(year, month, day, hour, minute, zone, lat, lon);
        let output = zwds(input);
        assert_eq!(output.chart.birth_lunar.time_branch_idx, 5, "{zone} {year}");
        assert_eq!(output.meta.is_dst, is_dst, "{zone} {year}");
    }
}

#[test]
fn zwds_follows_the_selected_lunar_calendar() {
    let input = AnalysisInput::new(2012, 6, 21, 10, 0, "Asia/Shanghai", 31.23, 121.47);
    // The new moon of 19 June 2012 15:02 UT falls on 19 June in China and 20 June in Korea.
    let korean = zwds(input.clone()).chart.birth_lunar;
    assert_eq!((korean.month, korean.day), (5, 2));
    let chinese = zwds(input.with_lunar_calendar(LunarStandard::Chinese))
        .chart
        .birth_lunar;
    assert_eq!((chinese.month, chinese.day), (5, 3));
}

#[test]
fn chinese_lunar_input_is_read_with_the_beijing_clock() {
    let input = lunar(2012, 4, 1, true).with_lunar_calendar(LunarStandard::Chinese);
    let date = NaiveDate::from_ymd_opt(2012, 5, 21).unwrap();
    assert_eq!(civil_date(&input).unwrap(), date);
    // The Korean calendar of 2012 has its leap month after month 3, not after month 4.
    assert!(civil_date(&lunar(2012, 4, 1, true)).is_err());
    assert_eq!(pillars(&saju(input)), pillars(&saju(at_noon(2012, 5, 21))));
}

/// Korea moved from UTC+8:30 to UTC+9 on 10 August 1961; lunar 1961-07-01 is 11 August.
#[test]
fn lunar_input_takes_the_meridian_of_its_gregorian_date() {
    let seoul = |year, month, day, is_lunar| {
        let mut input = AnalysisInput::new(year, month, day, 12, 0, "Asia/Seoul", 37.5665, 126.978);
        input.is_lunar = is_lunar;
        saju(input).meta.corrected_time
    };
    assert_eq!(seoul(1961, 7, 1, true), seoul(1961, 8, 11, false));
}

/// 02:30 did not exist on 10 March 2024 in New York: the skipped time is read on the clock
/// in force before the change, UT 07:30, and 74.006° W is 296 minutes behind it.
#[test]
fn skipped_birth_time_keeps_the_zone_meridian() {
    let input = AnalysisInput::new(2024, 3, 10, 2, 30, "America/New_York", 40.7128, -74.0060);
    assert_eq!(saju(input).meta.corrected_time, "2024-03-10 02:34");
}
