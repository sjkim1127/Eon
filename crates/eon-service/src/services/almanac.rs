//! Daily almanac (黃曆) and date selection (擇日). Neither reads the clock.

use crate::dto::{
    AlmanacDayOutput, AlmanacInput, AlmanacOutput, DateSelectionInput, DateSelectionOutput,
    LunarDateDto,
};
use crate::error::ServiceError;
use chrono::{NaiveDate, Weekday};
use eon_core::tz::Tz;
use eon_data::LunarCalendar;
use eon_saju::almanac::{
    Activity, AlmanacDay, DayOfficer, SelectionCriteria, TermCalendar, YI_JI_SOURCE,
};
use eon_saju::EarthlyBranch;
use std::str::FromStr;

/// Most days of one almanac request.
const ALMANAC_DAYS: i64 = 62;
/// Most days one date selection scans.
const SELECTION_DAYS: i64 = 1_100;

fn invalid(message: impl std::fmt::Display) -> ServiceError {
    ServiceError::InvalidInput(message.to_string())
}

fn failed(error: impl std::fmt::Display) -> ServiceError {
    ServiceError::Almanac(error.to_string())
}

fn parse_timezone(timezone: &str) -> Result<Tz, ServiceError> {
    Tz::from_str(timezone).map_err(|_| invalid(format!("Invalid IANA timezone: {timezone}")))
}

/// The dates `from..=to`, at most `max` of them.
fn range(from: NaiveDate, to: NaiveDate, max: i64) -> Result<Vec<NaiveDate>, ServiceError> {
    if to < from {
        return Err(invalid(format!(
            "the end date {to} is before the start date {from}"
        )));
    }
    let count = (to - from).num_days() + 1;
    if count > max {
        return Err(invalid(format!(
            "the range {from}..{to} has {count} days; at most {max} are allowed"
        )));
    }
    Ok(from.iter_days().take(count as usize).collect())
}

fn output_day(day: AlmanacDay, calendar: Option<&TermCalendar>) -> AlmanacDayOutput {
    let korean_lunar_date =
        LunarCalendar::from_solar(day.date)
            .ok()
            .map(|(year, month, day, leap)| LunarDateDto {
                year,
                month,
                day,
                leap,
            });
    let hours = calendar.map(|calendar| day.hours(calendar).to_vec());
    AlmanacDayOutput {
        day,
        korean_lunar_date,
        hours,
    }
}

pub fn analyze(input: AlmanacInput) -> Result<AlmanacOutput, ServiceError> {
    let zone = parse_timezone(&input.timezone)?;
    let dates = range(input.from, input.to, ALMANAC_DAYS)?;
    let calendar = TermCalendar::covering(input.from, input.to, &zone).map_err(failed)?;
    let days = dates
        .into_iter()
        .map(|date| {
            let day = calendar.day(date).map_err(failed)?;
            Ok(output_day(day, input.include_hours.then_some(&calendar)))
        })
        .collect::<Result<_, ServiceError>>()?;
    Ok(AlmanacOutput {
        timezone: input.timezone,
        yi_ji_source: YI_JI_SOURCE,
        days,
    })
}

/// Hanja, romanized or Korean name of a day officer.
fn officer(name: &str) -> Result<DayOfficer, ServiceError> {
    let name = name.trim();
    DayOfficer::ALL
        .iter()
        .copied()
        .find(|o| name == o.hanja() || name.eq_ignore_ascii_case(o.english()) || name == o.korean())
        .ok_or_else(|| {
            invalid(format!(
                "unknown day officer '{name}' (建除滿平定執破危成收開閉)"
            ))
        })
}

fn branch(name: &str) -> Result<EarthlyBranch, ServiceError> {
    let name = name.trim();
    EarthlyBranch::ALL
        .into_iter()
        .find(|b| name == b.hanja() || name.eq_ignore_ascii_case(b.english()))
        .ok_or_else(|| {
            invalid(format!(
                "unknown branch '{name}' (子丑寅卯辰巳午未申酉戌亥)"
            ))
        })
}

fn weekday(name: &str) -> Result<Weekday, ServiceError> {
    Weekday::from_str(name.trim())
        .map_err(|_| invalid(format!("unknown weekday '{name}' (mon to sun)")))
}

fn criteria(input: &DateSelectionInput) -> Result<SelectionCriteria, ServiceError> {
    fn each<T>(
        list: &[String],
        parse: impl Fn(&str) -> Result<T, ServiceError>,
    ) -> Result<Vec<T>, ServiceError> {
        list.iter().map(|name| parse(name)).collect()
    }
    Ok(SelectionCriteria {
        activities: each(&input.activities, |name| {
            Activity::from_str(name).map_err(|_| invalid(format!("unknown activity '{name}'")))
        })?,
        yellow_path_only: input.yellow_path_only,
        officers: each(&input.officers, officer)?,
        exclude_officers: each(&input.exclude_officers, officer)?,
        avoid_clash: each(&input.avoid_clash, branch)?,
        weekdays: each(&input.weekdays, weekday)?,
    })
}

pub fn select(input: DateSelectionInput) -> Result<DateSelectionOutput, ServiceError> {
    let zone = parse_timezone(&input.timezone)?;
    let dates = range(input.from, input.to, SELECTION_DAYS)?;
    if input.limit == 0 {
        return Err(invalid("limit must be at least 1"));
    }
    let criteria = criteria(&input)?;
    let calendar = TermCalendar::covering(input.from, input.to, &zone).map_err(failed)?;

    let total = dates.len();
    let mut days = Vec::new();
    let mut scanned = 0;
    for date in dates {
        if days.len() == input.limit {
            break;
        }
        scanned += 1;
        let day = calendar.day(date).map_err(failed)?;
        if criteria.matches(&day) {
            days.push(output_day(day, None));
        }
    }
    Ok(DateSelectionOutput {
        timezone: input.timezone,
        yi_ji_source: YI_JI_SOURCE,
        scanned,
        truncated: scanned < total,
        days,
    })
}
