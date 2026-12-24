use chrono::{Datelike, Duration, NaiveDate};
use eon_data::{DataError, LunarCalendar, LunarStandard};

use super::tables::{CHINESE_LEAP_MONTHS, DIFFERENCE_RUNS};
use super::{date, Lunar, Ymd};

const BOTH: [LunarStandard; 2] = [LunarStandard::Korean, LunarStandard::Chinese];

fn chinese(d: NaiveDate) -> Lunar {
    LunarCalendar::from_solar_with(d, LunarStandard::Chinese).unwrap()
}

fn korean(d: NaiveDate) -> Lunar {
    LunarCalendar::from_solar_with(d, LunarStandard::Korean).unwrap()
}

/// `(solar date, Chinese date, Korean date)`: Hong Kong Observatory and `lunar_python` 1.5.0
/// for the Chinese column, `korean_lunar_calendar` 0.4.0 for the Korean one.
#[rustfmt::skip]
const VECTORS: &[(Ymd, Lunar, Lunar)] = &[
    ((2012, 5, 1), (2012, 4, 11, false), (2012, 3, 11, true)),
    ((2012, 5, 21), (2012, 4, 1, true), (2012, 4, 1, false)),
    ((2012, 6, 19), (2012, 5, 1, false), (2012, 4, 30, false)),
    ((2012, 6, 21), (2012, 5, 3, false), (2012, 5, 2, false)),
    ((2020, 3, 8), (2020, 2, 15, false), (2020, 2, 14, false)),
    ((2017, 6, 24), (2017, 6, 1, false), (2017, 5, 1, true)),
    ((2017, 7, 23), (2017, 6, 1, true), (2017, 6, 1, false)),
    ((2017, 8, 21), (2017, 6, 30, true), (2017, 6, 30, false)),
    ((2027, 2, 6), (2027, 1, 1, false), (2026, 12, 30, false)),
    ((2027, 2, 7), (2027, 1, 2, false), (2027, 1, 1, false)),
    ((1997, 2, 7), (1997, 1, 1, false), (1996, 12, 30, false)),
    ((2028, 1, 26), (2028, 1, 1, false), (2027, 12, 30, false)),
    ((1988, 2, 17), (1988, 1, 1, false), (1987, 12, 30, false)),
    ((1950, 3, 18), (1950, 2, 1, false), (1950, 1, 30, false)),
    ((1929, 1, 1), (1928, 11, 21, false), (1928, 11, 21, false)),
    ((1928, 12, 31), (1928, 11, 20, false), (1928, 11, 20, false)),
    ((1914, 6, 25), (1914, 5, 3, true), (1914, 5, 2, true)),
    ((1914, 11, 17), (1914, 10, 1, false), (1914, 9, 30, false)),
    ((1916, 2, 3), (1916, 1, 1, false), (1915, 12, 30, false)),
    ((1920, 11, 10), (1920, 10, 1, false), (1920, 9, 30, false)),
    ((2033, 12, 22), (2033, 11, 1, true), (2033, 11, 1, true)),
    // Controls that agree in both calendars.
    ((2000, 2, 5), (2000, 1, 1, false), (2000, 1, 1, false)),
    ((2004, 11, 27), (2004, 10, 16, false), (2004, 10, 16, false)),
    ((2020, 5, 23), (2020, 4, 1, true), (2020, 4, 1, true)),
    ((2023, 3, 22), (2023, 2, 1, true), (2023, 2, 1, true)),
    ((1990, 5, 15), (1990, 4, 21, false), (1990, 4, 21, false)),
    ((2025, 7, 25), (2025, 6, 1, true), (2025, 6, 1, true)),
    ((2026, 12, 23), (2026, 11, 15, false), (2026, 11, 15, false)),
];

#[test]
fn vectors_of_both_calendars() {
    for &(solar, cn, kr) in VECTORS {
        assert_eq!(chinese(date(solar)), cn, "Chinese {solar:?}");
        assert_eq!(korean(date(solar)), kr, "Korean {solar:?}");
    }
    // Before 1912 only the Chinese date is asserted: Eon's Korean computation at UTC+9 is
    // not the historical Korean calendar there.
    assert_eq!(chinese(date((1906, 4, 23))), (1906, 3, 30, false));
    assert_eq!(chinese(date((1906, 4, 24))), (1906, 4, 1, false));
}

#[test]
fn lunar_to_solar_vectors() {
    use LunarStandard::{Chinese, Korean};
    let solar =
        |(y, m, d, leap): Lunar, standard| LunarCalendar::to_solar_with(y, m, d, leap, standard);
    for (lunar, standard, expected) in [
        ((2012, 4, 1, true), Chinese, Some((2012, 5, 21))),
        ((2012, 4, 1, true), Korean, None),
        ((2012, 3, 11, true), Korean, Some((2012, 5, 1))),
        ((2012, 3, 11, true), Chinese, None),
        ((2017, 6, 1, true), Chinese, Some((2017, 7, 23))),
        ((2017, 6, 1, true), Korean, None),
        ((2017, 5, 1, true), Korean, Some((2017, 6, 24))),
        ((2017, 5, 1, true), Chinese, None),
        ((2027, 1, 1, false), Chinese, Some((2027, 2, 6))),
        ((2027, 1, 1, false), Korean, Some((2027, 2, 7))),
        ((2012, 5, 3, false), Chinese, Some((2012, 6, 21))),
        ((2012, 5, 3, false), Korean, Some((2012, 6, 22))),
    ] {
        match expected {
            Some(ymd) => assert_eq!(
                solar(lunar, standard),
                Ok(date(ymd)),
                "{lunar:?} {standard:?}"
            ),
            None => assert_eq!(
                solar(lunar, standard),
                Err(DataError::InvalidDate),
                "{lunar:?} {standard:?}"
            ),
        }
    }
}

#[test]
fn dates_that_do_not_exist_are_errors_in_both_calendars() {
    for standard in BOTH {
        for (y, m, d, leap) in [
            (2024, 13, 1, false),
            (2024, 0, 1, false),
            (2024, 1, 0, false),
            (2024, 1, 31, false),
            // 2024 has no leap month.
            (2024, 2, 1, true),
        ] {
            assert!(
                LunarCalendar::to_solar_with(y, m, d, leap, standard).is_err(),
                "{standard:?} {y}-{m}-{d} {leap}"
            );
        }
    }
}

/// The Korean side of the generic functions is the existing conversion, unchanged.
#[test]
fn korean_standard_is_the_existing_conversion() {
    let mut day = date((2049, 11, 1));
    while day <= date((2051, 3, 1)) {
        assert_eq!(
            korean(day),
            LunarCalendar::from_solar(day).unwrap(),
            "{day}"
        );
        day += Duration::days(11);
    }
    assert_eq!(
        LunarCalendar::to_solar_with(2023, 2, 1, true, LunarStandard::Korean),
        LunarCalendar::to_solar(2023, 2, 1, true)
    );
    assert_eq!(LunarStandard::default(), LunarStandard::Korean);
}

/// First day, length in days and lunar `(year, month, leap)` of one month.
struct Month {
    start: NaiveDate,
    days: i64,
    name: (i32, u32, bool),
}

/// The months of a calendar from the one containing `from` up to `to`.
fn months(from: NaiveDate, to: NaiveDate, convert: fn(NaiveDate) -> Lunar) -> Vec<Month> {
    let start_of = |d: NaiveDate| {
        let (year, month, day, leap) = convert(d);
        (d - Duration::days(i64::from(day) - 1), (year, month, leap))
    };
    let (mut start, mut name) = start_of(from);
    let mut out = Vec::new();
    while start <= to {
        let (next, next_name) = start_of(start + Duration::days(31));
        out.push(Month {
            start,
            days: (next - start).num_days(),
            name,
        });
        (start, name) = (next, next_name);
    }
    out
}

/// Every Chinese month from 1901 to 2100 is 29 or 30 days long, the months follow each other
/// without a hole, and the leap months are exactly the published ones.
#[test]
fn chinese_months_and_leap_months_1901_to_2100() {
    let months = months(date((1901, 3, 1)), date((2100, 1, 31)), chinese);
    for pair in months.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(a.days == 29 || a.days == 30, "{}: {} days", a.start, a.days);
        let (year, month, _) = a.name;
        let (next_year, next_month, next_leap) = b.name;
        if next_leap {
            assert_eq!((next_year, next_month), (year, month), "{}", b.start);
        } else {
            let expected = if month == 12 {
                (year + 1, 1)
            } else {
                (year, month + 1)
            };
            assert_eq!((next_year, next_month), expected, "{}", b.start);
        }
    }

    let leaps: Vec<(i32, u32)> = months
        .iter()
        .filter(|m| m.name.2 && (1901..=2099).contains(&m.name.0))
        .map(|m| (m.name.0, m.name.1))
        .collect();
    assert_eq!(leaps, CHINESE_LEAP_MONTHS);
}

/// Day by day, the two calendars differ exactly on the published runs. The Korean rules
/// reproduce the KASI tables from 1912-01-19 to 2050-12-31.
#[test]
fn the_calendars_differ_exactly_on_the_published_runs() {
    let (first, last) = (date((1912, 1, 19)), date((2050, 12, 31)));
    let mut runs = DIFFERENCE_RUNS.iter().peekable();
    let mut differing = 0;
    for month in months(first, last, korean) {
        let (year, number, leap) = month.name;
        for offset in 0..month.days {
            let day = month.start + Duration::days(offset);
            if day < first || day > last {
                continue;
            }
            let kr = (year, number, offset as u32 + 1, leap);
            let cn = chinese(day);
            while runs.peek().is_some_and(|run| date(run.1) < day) {
                runs.next();
            }
            match runs.peek() {
                Some(&&(start, _, expected_cn, expected_kr)) if date(start) <= day => {
                    if day == date(start) {
                        assert_eq!((cn, kr), (expected_cn, expected_kr), "{day}");
                    }
                    assert_ne!(cn, kr, "{day}: expected a difference");
                    differing += 1;
                }
                _ => assert_eq!(cn, kr, "{day}"),
            }
        }
    }
    assert_eq!(DIFFERENCE_RUNS.len(), 63);
    assert_eq!(differing, 1978);
}

#[test]
fn chinese_dates_round_trip() {
    let mut day = date((1899, 12, 1));
    while day.year() < 2102 {
        let (y, m, d, leap) = chinese(day);
        assert_eq!(
            LunarCalendar::to_solar_with(y, m, d, leap, LunarStandard::Chinese),
            Ok(day),
            "{y}-{m}-{d} {leap}"
        );
        day += Duration::days(17);
    }
}
