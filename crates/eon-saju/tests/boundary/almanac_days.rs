//! Term days, half-year turns of the day star and other almanac edges.
//!
//! Dates are those of the UTC+8 calendar.

use chrono::{FixedOffset, NaiveDate};
use eon_saju::almanac::{AlmanacDay, TermCalendar};

fn date(text: &str) -> NaiveDate {
    text.parse().expect("date")
}

fn day(text: &str) -> AlmanacDay {
    let zone = FixedOffset::east_opt(8 * 3600).unwrap();
    TermCalendar::covering(date(text), date(text), &zone)
        .expect("terms")
        .day(date(text))
        .expect("day")
}

#[test]
fn the_lichun_date_starts_the_year_and_the_month() {
    let (before, on) = (day("2026-02-03"), day("2026-02-04"));
    assert_eq!((before.stars.year.number(), on.stars.year.number()), (2, 1));
    assert_eq!(
        (before.stars.month.number(), on.stars.month.number()),
        (9, 8)
    );
    assert_eq!(before.month_pillar.hanja(), "己丑");
    assert_eq!(on.month_pillar.hanja(), "庚寅");
    // The officer repeats when the month changes.
    assert_eq!((before.officer.hanja(), on.officer.hanja()), ("危", "危"));
    assert!(on.solar_term.starts_today && !before.solar_term.starts_today);
    assert_eq!(on.solar_term.name, "立春");
}

/// 大雪 1917 is at 00:00:59 on 8 December, UTC+8.
#[test]
fn a_term_just_after_midnight_belongs_to_the_new_date() {
    assert_eq!(day("1917-12-07").month_pillar.hanja(), "辛亥");
    assert_eq!(day("1917-12-08").month_pillar.hanja(), "壬子");
}

#[test]
fn day_star_across_a_240_day_half() {
    for (text, star) in [
        ("2008-05-24", 9),
        ("2008-12-31", 4),
        ("2009-01-01", 3),
        ("2009-01-19", 1),
        ("2019-11-23", 1),
    ] {
        assert_eq!(day(text).stars.day.number(), star, "{text}");
    }
}

#[test]
fn years_before_the_common_era_are_defined() {
    let d = day("-0500-06-15");
    assert!((1..=9).contains(&d.stars.year.number()));
    assert_eq!(d.date, date("-0500-06-15"));
}

#[test]
fn a_date_beyond_the_ephemeris_is_an_error() {
    let zone = FixedOffset::east_opt(0).unwrap();
    let far = NaiveDate::from_ymd_opt(200_000, 1, 1).unwrap();
    assert!(TermCalendar::covering(far, far, &zone).is_err());
    assert!(TermCalendar::covering(NaiveDate::MIN, NaiveDate::MIN, &zone).is_err());
    assert!(TermCalendar::covering(NaiveDate::MAX, NaiveDate::MAX, &zone).is_err());
}
