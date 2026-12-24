//! The civil clock of the lunisolar calendar: Korean (UTC+9) or Chinese (Beijing).
//!
//! Both calendars follow the same astronomical rules (GB/T 33661-2017 and Y. T. Liu's
//! description of the rules in force since 1645):
//!
//! 1. A month starts on the civil day that contains the new moon.
//! 2. The month containing the winter solstice is month 11.
//! 3. When 13 months lie between one month 11 and the next, the first of them without a major
//!    solar term (中氣, a solar longitude that is a multiple of 30 degrees) is a leap month
//!    and takes the number of the month before it.
//! 4. "Contains" compares civil dates, not instants.
//! 5. The lunar year number increases at month 1.
//!
//! Only the civil clock differs. "Chinese" means these modern astronomical rules on the
//! Beijing meridian; it is not a reconstruction of historical dynastic calendars (and before
//! 1645 the month and term rules differed).
//!
//! The Korean conversions are the ones of [`LunarCalendar::from_solar`] and
//! [`LunarCalendar::to_solar`], including their binary cache. The Chinese conversions are
//! computed: one table per sui (from month 11 to the next month 11), kept for the life of the
//! process. The cache holds Korean dates only and never answers a Chinese query.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};

use crate::error::DataError;
use crate::manseryuk::LunarCalendar;

/// Civil clock that decides lunar month boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LunarStandard {
    /// Korea standard meridian, UTC+9 (Eon's default).
    #[default]
    Korean,
    /// Beijing: UTC+8, and Beijing mean time (UTC+7:45:40) from 1914 to 1928.
    Chinese,
}

/// UTC+9.
const KOREA_OFFSET_SECS: i64 = 32_400;
/// UTC+8: China standard time from 1929, and the value that reproduces the published tables
/// before 1914.
const CHINA_OFFSET_SECS: i64 = 28_800;
/// Beijing mean time at 116°25′ E, 7h45m40s, used by the calendar from 1914 through 1928.
const BEIJING_MEAN_OFFSET_SECS: i64 = 27_940;

/// 16:00 UTC on 31 December is midnight in China on 1 January of the next year.
fn new_year_in_china(year: i32) -> Option<NaiveDateTime> {
    NaiveDate::from_ymd_opt(year - 1, 12, 31)?.and_hms_opt(16, 0, 0)
}

impl LunarStandard {
    /// Seconds east of UT of the civil clock applied to an event at `instant`.
    fn offset_secs(self, instant: DateTime<Utc>) -> i64 {
        match self {
            Self::Korean => KOREA_OFFSET_SECS,
            Self::Chinese => {
                let utc = Some(instant.naive_utc());
                if utc >= new_year_in_china(1914) && utc < new_year_in_china(1929) {
                    BEIJING_MEAN_OFFSET_SECS
                } else {
                    CHINA_OFFSET_SECS
                }
            }
        }
    }

    /// The civil date on which `instant` falls.
    fn civil_date(self, instant: DateTime<Utc>) -> NaiveDate {
        (instant + Duration::seconds(self.offset_secs(instant))).date_naive()
    }
}

/// Term index of the winter solstice (0 is Lichun; odd indices are the major terms).
const WINTER_SOLSTICE_TERM: u8 = 21;

/// One month of a sui.
#[derive(Debug, Clone, Copy)]
struct LunarMonth {
    /// Civil date of day 1.
    start: NaiveDate,
    days: u32,
    year: i32,
    month: u32,
    leap: bool,
}

/// The months from month 11 of a year up to the next month 11.
type Sui = Arc<[LunarMonth]>;

/// The sui that starts with month 11 of `year`, computed once per process.
fn sui(year: i32, standard: LunarStandard) -> Result<Sui, DataError> {
    type Table = Mutex<HashMap<(i32, LunarStandard), Sui>>;
    static TABLE: OnceLock<Table> = OnceLock::new();
    let table = TABLE.get_or_init(Table::default);

    let key = (year, standard);
    if let Some(months) = table
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key)
    {
        return Ok(months.clone());
    }
    // Computed outside the lock; two threads may compute the same, identical, table.
    let months: Sui = compute_sui(year, standard)?.into();
    table
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(key, months.clone());
    Ok(months)
}

fn compute_sui(year: i32, standard: LunarStandard) -> Result<Vec<LunarMonth>, DataError> {
    let engine = AstroEngine::new();
    let next_year = year.checked_add(1).ok_or(DataError::InvalidDate)?;

    let solstice = |year: i32| -> Result<DateTime<Utc>, DataError> {
        let november = NaiveDate::from_ymd_opt(year, 11, 1).ok_or(DataError::InvalidDate)?;
        let from = november.and_time(NaiveTime::MIN).and_utc();
        Ok(engine.find_solar_term_time(from, WINTER_SOLSTICE_TERM)?)
    };
    let first_solstice = solstice(year)?;
    let next_solstice = solstice(next_year)?;

    // Latest new moon whose civil date is on or before the civil date of `instant`.
    let month_start = |instant: DateTime<Utc>| -> Result<DateTime<Utc>, DataError> {
        let day = standard.civil_date(instant);
        // The civil clock is ahead of UT, so the civil day ends before this.
        let end = day
            .succ_opt()
            .ok_or(DataError::DateCalculationOverflow)?
            .and_time(NaiveTime::MIN)
            .and_utc();
        let mut new_moon = engine.find_new_moon_before(end)?;
        while standard.civil_date(new_moon) > day {
            new_moon = engine.find_new_moon_before(new_moon - Duration::days(1))?;
        }
        Ok(new_moon)
    };

    // The new moons from the start of one month 11 to the start of the next.
    let first = month_start(first_solstice)?;
    let last = month_start(next_solstice)?;
    let mut starts = vec![standard.civil_date(first)];
    let mut new_moon = first;
    loop {
        // A lunation is 29.3 to 29.8 days: 45 days on, the latest new moon is the next one.
        new_moon = engine.find_new_moon_before(new_moon + Duration::days(45))?;
        if (last - new_moon).num_days() < 15 {
            break;
        }
        // At most 13 months: stop instead of walking on if the ephemeris misbehaves.
        if starts.len() > 12 {
            return Err(DataError::DateCalculationOverflow);
        }
        starts.push(standard.civil_date(new_moon));
    }
    starts.push(standard.civil_date(last));

    let count = starts.len() - 1;
    let leap = match count {
        12 => None,
        13 => {
            // Civil dates of the major terms from one solstice to the next.
            let mut major_terms = vec![standard.civil_date(first_solstice)];
            let (mut instant, mut term) = (first_solstice, WINTER_SOLSTICE_TERM);
            // Twelve major terms lead back to the winter solstice.
            for _ in 0..12 {
                term = (term + 2) % 24;
                // Major terms are about 30 days apart.
                instant = engine.find_solar_term_time(instant + Duration::days(20), term)?;
                major_terms.push(standard.civil_date(instant));
            }
            // Month 0 holds the solstice, so the search starts at month 1.
            (1..count).find(|&i| {
                !major_terms
                    .iter()
                    .any(|term| starts[i] <= *term && *term < starts[i + 1])
            })
        }
        _ => return Err(DataError::DateCalculationOverflow),
    };

    let (mut number, mut lunar_year) = (11, year);
    let mut months = Vec::with_capacity(count);
    for (i, pair) in starts.windows(2).enumerate() {
        if i > 0 && Some(i) != leap {
            number = number % 12 + 1;
            if number == 1 {
                lunar_year = next_year;
            }
        }
        months.push(LunarMonth {
            start: pair[0],
            days: (pair[1] - pair[0]).num_days() as u32,
            year: lunar_year,
            month: number,
            leap: Some(i) == leap,
        });
    }
    Ok(months)
}

/// `(year, month, day, leap month)` of `date`, from the computed tables.
fn from_solar_computed(
    date: NaiveDate,
    standard: LunarStandard,
) -> Result<(i32, u32, u32, bool), DataError> {
    // `date` lies before month 11 of its own year (the earlier sui) or in the sui that starts
    // with it.
    let previous = date.year().checked_sub(1).ok_or(DataError::InvalidDate)?;
    for year in [previous, date.year()] {
        for month in sui(year, standard)?.iter() {
            let offset = (date - month.start).num_days();
            if (0..i64::from(month.days)).contains(&offset) {
                return Ok((month.year, month.month, offset as u32 + 1, month.leap));
            }
        }
    }
    Err(DataError::InvalidDate)
}

/// The Gregorian date of a lunar date, from the computed tables.
fn to_solar_computed(
    year: i32,
    month: u32,
    day: u32,
    is_leap: bool,
    standard: LunarStandard,
) -> Result<NaiveDate, DataError> {
    // Months 11 and 12 belong to the sui that starts in their own year.
    let sui_year = if month <= 10 {
        year.checked_sub(1).ok_or(DataError::InvalidDate)?
    } else {
        year
    };
    let entry = sui(sui_year, standard)?
        .iter()
        .find(|m| m.year == year && m.month == month && m.leap == is_leap)
        .copied()
        .ok_or(DataError::InvalidDate)?;
    if day == 0 || day > entry.days {
        return Err(DataError::InvalidDate);
    }
    Ok(entry.start + Duration::days(i64::from(day) - 1))
}

impl LunarCalendar {
    /// `(year, month, day, leap month)` of a Gregorian date in the calendar of `standard`.
    ///
    /// The Korean result is [`LunarCalendar::from_solar`]'s.
    pub fn from_solar_with(
        date: NaiveDate,
        standard: LunarStandard,
    ) -> Result<(i32, u32, u32, bool), DataError> {
        match standard {
            LunarStandard::Korean => Self::from_solar(date),
            LunarStandard::Chinese => from_solar_computed(date, standard),
        }
    }

    /// The Gregorian date of a lunar date in the calendar of `standard`.
    ///
    /// The Korean result is [`LunarCalendar::to_solar`]'s.
    pub fn to_solar_with(
        year: i32,
        month: u32,
        day: u32,
        is_leap: bool,
        standard: LunarStandard,
    ) -> Result<NaiveDate, DataError> {
        match standard {
            LunarStandard::Korean => Self::to_solar(year, month, day, is_leap),
            LunarStandard::Chinese => to_solar_computed(year, month, day, is_leap, standard),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(h, min, 0)
            .unwrap()
            .and_utc()
    }

    #[test]
    fn chinese_clock_changes_in_1914_and_1929() {
        let offset = |t| LunarStandard::Chinese.offset_secs(t);
        assert_eq!(offset(utc(1913, 12, 31, 15, 59)), 28_800);
        assert_eq!(offset(utc(1913, 12, 31, 16, 0)), 27_940);
        assert_eq!(offset(utc(1928, 12, 31, 15, 59)), 27_940);
        assert_eq!(offset(utc(1928, 12, 31, 16, 0)), 28_800);
        assert_eq!(offset(utc(2026, 1, 1, 0, 0)), 28_800);
        assert_eq!(
            LunarStandard::Korean.offset_secs(utc(1920, 1, 1, 0, 0)),
            32_400
        );
    }

    /// The table algorithm with the Korean clock gives the existing Korean conversion.
    #[test]
    fn tables_with_the_korean_clock_match_the_korean_conversion() {
        for year in [2011, 2016, 2032, 2033] {
            for month in sui(year, LunarStandard::Korean).unwrap().iter() {
                for date in [
                    month.start,
                    month.start + Duration::days(i64::from(month.days) - 1),
                ] {
                    let day = (date - month.start).num_days() as u32 + 1;
                    assert_eq!(
                        LunarCalendar::from_solar(date).unwrap(),
                        (month.year, month.month, day, month.leap),
                        "{date}"
                    );
                }
            }
        }
    }
}
