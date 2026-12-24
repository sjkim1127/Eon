//! The Korean (UTC+9) and Chinese (Beijing) lunar calendars against published tables.

use chrono::NaiveDate;

mod chinese;
mod tables;

/// Gregorian `(year, month, day)`.
pub type Ymd = (i32, u32, u32);
/// Lunar `(year, month, day, leap month)`.
pub type Lunar = (i32, u32, u32, bool);

pub fn date((year, month, day): Ymd) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("valid Gregorian date")
}
