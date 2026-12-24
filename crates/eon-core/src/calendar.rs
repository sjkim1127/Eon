//! Proleptic Julian calendar.
//!
//! Dates use astronomical year numbering (0 is 1 BCE, -500 is 501 BCE), the year starts on
//! 1 January and there is no cutover to the Gregorian calendar: whether a date is Julian is the
//! caller's choice. A historical "Old Style" date whose year starts on 25 March must be
//! converted first (Washington's "11 February 1731/2" is 1732-02-11).
//!
//! The formulas are the Julian Day Number conversions of Meeus, *Astronomical Algorithms*,
//! ch. 7, and Doggett, "Calendars" (*Explanatory Supplement to the Astronomical Almanac*,
//! ch. 12), in integer arithmetic with floor division.

use chrono::{Datelike, NaiveDate};

/// Julian Day Number of the day before 0001-01-01 (Gregorian), which chrono counts as day 0.
const JDN_OF_CE_DAY_ZERO: i64 = 1_721_425;

/// Days of a month of the Julian calendar; `None` when `month` is not 1..=12.
pub fn julian_month_length(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if year.rem_euclid(4) == 0 => Some(29),
        2 => Some(28),
        _ => None,
    }
}

/// Julian Day Number of a Julian date whose month is 1..=12.
fn julian_to_jdn(year: i64, month: i64, day: i64) -> i64 {
    let a = (14 - month).div_euclid(12);
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;
    day + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - 32083
}

/// Julian `(year, month, day)` of a Julian Day Number.
fn jdn_to_julian(jdn: i64) -> (i64, i64, i64) {
    let c = jdn + 32082;
    let d = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * d).div_euclid(4);
    let m = (5 * e + 2).div_euclid(153);
    let day = e - (153 * m + 2).div_euclid(5) + 1;
    let month = m + 3 - 12 * m.div_euclid(10);
    let year = d - 4800 + m.div_euclid(10);
    (year, month, day)
}

/// Proleptic Julian date (astronomical year) to the Gregorian date of the same day.
///
/// `None` when the date does not exist in the Julian calendar or is outside chrono's range.
pub fn julian_to_gregorian(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    if day == 0 || day > julian_month_length(year, month)? {
        return None;
    }
    let jdn = julian_to_jdn(i64::from(year), i64::from(month), i64::from(day));
    let days_from_ce = i32::try_from(jdn - JDN_OF_CE_DAY_ZERO).ok()?;
    NaiveDate::from_num_days_from_ce_opt(days_from_ce)
}

/// Julian `(year, month, day)` of the day with this Gregorian date.
pub fn gregorian_to_julian(date: NaiveDate) -> (i32, u32, u32) {
    let jdn = i64::from(date.num_days_from_ce()) + JDN_OF_CE_DAY_ZERO;
    let (year, month, day) = jdn_to_julian(jdn);
    // Within chrono's range of years, so each part fits.
    (year as i32, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Ymd = (i32, u32, u32);

    fn gregorian((year, month, day): Ymd) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn jdn(date: NaiveDate) -> i64 {
        i64::from(date.num_days_from_ce()) + JDN_OF_CE_DAY_ZERO
    }

    /// `(Julian, Gregorian)` pairs computed with `convertdate` 2.5.1.
    #[rustfmt::skip]
    const PAIRS: &[(Ymd, Ymd)] = &[
        ((1582, 10, 4), (1582, 10, 14)),
        ((1582, 10, 5), (1582, 10, 15)),
        ((1642, 12, 25), (1643, 1, 4)),
        ((1643, 1, 1), (1643, 1, 11)),
        ((1732, 2, 11), (1732, 2, 22)),
        ((1917, 10, 25), (1917, 11, 7)),
        ((1700, 2, 28), (1700, 3, 10)),
        ((1700, 2, 29), (1700, 3, 11)),
        ((1800, 2, 29), (1800, 3, 12)),
        ((1900, 2, 28), (1900, 3, 12)),
        ((1900, 2, 29), (1900, 3, 13)),
        ((2000, 1, 1), (2000, 1, 14)),
        ((1752, 9, 2), (1752, 9, 13)),
        ((1918, 1, 31), (1918, 2, 13)),
        ((2100, 2, 29), (2100, 3, 14)),
        ((1066, 10, 14), (1066, 10, 20)),
        ((1492, 10, 12), (1492, 10, 21)),
        ((1564, 4, 23), (1564, 5, 3)),
        ((200, 3, 1), (200, 3, 1)),
        ((300, 3, 1), (300, 3, 2)),
        ((100, 2, 29), (100, 2, 27)),
        ((1, 1, 1), (0, 12, 30)),
        ((4, 2, 29), (4, 2, 27)),
        ((0, 1, 1), (-1, 12, 30)),
        ((-100, 3, 1), (-100, 2, 27)),
        ((-500, 3, 1), (-500, 2, 24)),
        ((-584, 5, 28), (-584, 5, 22)),
        ((-1000, 7, 12), (-1000, 7, 3)),
        ((-2999, 1, 1), (-3000, 12, 8)),
        ((-4712, 1, 1), (-4713, 11, 24)),
    ];

    #[test]
    fn julian_dates_convert_to_gregorian_and_back() {
        for &(julian, expected) in PAIRS {
            let (y, m, d) = julian;
            assert_eq!(
                julian_to_gregorian(y, m, d),
                Some(gregorian(expected)),
                "{julian:?}"
            );
            assert_eq!(
                gregorian_to_julian(gregorian(expected)),
                julian,
                "{expected:?}"
            );
        }
    }

    /// Julian Day values published by Meeus, ch. 7, as the Julian Day Number of the noon of
    /// that date.
    #[test]
    fn julian_day_numbers_match_meeus() {
        for (julian, expected) in [
            ((333, 1, 27), 1_842_713),
            ((837, 4, 10), 2_026_872),
            ((-123, 12, 31), 1_676_497),
            ((-122, 1, 1), 1_676_498),
            ((-584, 5, 28), 1_507_900),
            ((-1000, 7, 12), 1_356_001),
            ((-1000, 2, 29), 1_355_867),
            ((-1001, 8, 17), 1_355_671),
            ((1582, 10, 4), 2_299_160),
            ((1564, 4, 23), 2_292_422),
            ((-4712, 1, 1), 0),
        ] {
            let (y, m, d) = julian;
            assert_eq!(
                julian_to_gregorian(y, m, d).map(jdn),
                Some(expected),
                "{julian:?}"
            );
        }
    }

    /// Counting days one by one with the month lengths gives the same dates as the formulas.
    #[test]
    fn every_day_of_six_millennia_follows_the_month_lengths() {
        let mut julian = (-3200, 1, 1);
        let mut date = julian_to_gregorian(julian.0, julian.1, julian.2).unwrap();
        let mut days = 0_u32;
        while julian.0 <= 3000 {
            assert_eq!(
                julian_to_gregorian(julian.0, julian.1, julian.2),
                Some(date),
                "{julian:?}"
            );
            assert_eq!(gregorian_to_julian(date), julian, "{date}");
            let (mut y, mut m, mut d) = julian;
            d += 1;
            if d > julian_month_length(y, m).unwrap() {
                d = 1;
                m += 1;
                if m > 12 {
                    m = 1;
                    y += 1;
                }
            }
            julian = (y, m, d);
            date = date.succ_opt().unwrap();
            days += 1;
        }
        assert_eq!(days, 2_264_916);
    }

    #[test]
    fn dates_missing_from_the_julian_calendar_are_rejected() {
        for (y, m, d) in [
            (1901, 2, 29),
            // (-1).rem_euclid(4) == 3, so 2 BCE is not a leap year.
            (-1, 2, 29),
            (1582, 2, 30),
            (2000, 13, 1),
            (2000, 0, 1),
            (2000, 1, 0),
            (2000, 4, 31),
            (i32::MAX, 1, 1),
            (i32::MIN, 1, 1),
        ] {
            assert_eq!(julian_to_gregorian(y, m, d), None, "{y}-{m}-{d}");
        }
        assert_eq!(julian_month_length(1900, 2), Some(29));
        assert_eq!(julian_month_length(1901, 2), Some(28));
        assert_eq!(julian_month_length(0, 2), Some(29));
        assert_eq!(julian_month_length(2000, 13), None);
    }
}
