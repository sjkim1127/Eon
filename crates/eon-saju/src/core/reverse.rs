//! Reverse lookup of the Four Pillars: the astronomical and calendar conditions under which a
//! set of pillars occurs.
//!
//! The pillars fix, in turn:
//! - the pillar year (立春 to 立春), one in sixty;
//! - the solar-term month (節 to the next 節), from the month branch;
//! - the calendar date on the corrected clock whose day pillar matches, at most one per month;
//! - with an hour pillar, the two hours of that date.
//!
//! Mapping the corrected clock back to the civil clock of a birthplace is the caller's job,
//! because it depends on the time zone and the true solar time correction.

use crate::core::calendar::{get_solar_term_time, CalendarError, SolarTerm};
use crate::core::ganzi::GanZi;
use crate::core::stem::HeavenlyStem;
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use thiserror::Error;

/// Why a set of pillars cannot be searched.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum PillarQueryError {
    #[error("unknown pillar '{0}': expected a sexagenary pair such as 甲子, 갑자 or JiaZi")]
    Unknown(String),
    #[error("the month pillar {month} cannot occur in a {year} year (五虎遁)")]
    MonthStem { year: String, month: String },
    #[error("the hour pillar {hour} cannot occur on a {day} day (五鼠遁)")]
    HourStem { day: String, hour: String },
    #[error(transparent)]
    Calendar(#[from] CalendarError),
}

/// Parses a sexagenary pair written in Chinese characters, pinyin or Korean.
pub fn parse_ganzi(text: &str) -> Result<GanZi, PillarQueryError> {
    const STEMS_KO: [char; 10] = ['갑', '을', '병', '정', '무', '기', '경', '신', '임', '계'];
    const BRANCHES_KO: [char; 12] = [
        '자', '축', '인', '묘', '진', '사', '오', '미', '신', '유', '술', '해',
    ];
    let text = text.trim();
    (0..60)
        .map(GanZi::from_index)
        .find(|g| {
            let korean: String = [
                STEMS_KO[usize::from(g.stem.index())],
                BRANCHES_KO[usize::from(g.branch.index())],
            ]
            .iter()
            .collect();
            g.hanja() == text || korean == text || g.hangul().eq_ignore_ascii_case(text)
        })
        .ok_or_else(|| PillarQueryError::Unknown(text.chars().take(20).collect()))
}

/// Four pillars to search for; the hour pillar is optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PillarQuery {
    pub year: GanZi,
    pub month: GanZi,
    pub day: GanZi,
    pub hour: Option<GanZi>,
}

/// One solar-term month of one pillar year that contains the wanted day pillar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PillarCandidate {
    /// The Gregorian year of the 立春 that starts the pillar year.
    pub pillar_year: i32,
    /// Start of the month (節).
    pub month_start: DateTime<Utc>,
    /// Start of the next month.
    pub month_end: DateTime<Utc>,
    /// Date of the wanted day pillar on the corrected clock.
    pub day: NaiveDate,
}

impl PillarQuery {
    /// Checks that the month and hour stems are possible under the year and day stems.
    pub fn new(
        year: GanZi,
        month: GanZi,
        day: GanZi,
        hour: Option<GanZi>,
    ) -> Result<Self, PillarQueryError> {
        let first_month = i32::from(year.stem.index() % 5) * 2 + 2;
        let months_after_yin = (i32::from(month.branch.index()) - 2).rem_euclid(12);
        if month.stem != HeavenlyStem::from_index(first_month + months_after_yin) {
            return Err(PillarQueryError::MonthStem {
                year: year.hanja(),
                month: month.hanja(),
            });
        }
        if let Some(hour) = hour {
            let zi_stem = i32::from(day.stem.index() % 5) * 2;
            if hour.stem != HeavenlyStem::from_index(zi_stem + i32::from(hour.branch.index())) {
                return Err(PillarQueryError::HourStem {
                    day: day.hanja(),
                    hour: hour.hanja(),
                });
            }
        }
        Ok(Self {
            year,
            month,
            day,
            hour,
        })
    }

    /// True when `pillar_year` (the year of its 立春) has the wanted year pillar.
    pub fn matches_year(&self, pillar_year: i32) -> bool {
        GanZi::from_year(pillar_year) == self.year
    }

    /// The month of `pillar_year` in which the wanted day pillar can fall, with the dates (on
    /// the corrected clock) that carry it. Dates two days either side of the month are included,
    /// because a corrected clock differs from UTC by up to a day; the caller checks the instant.
    pub fn candidates(&self, pillar_year: i32) -> Result<Vec<PillarCandidate>, PillarQueryError> {
        if !self.matches_year(pillar_year) {
            return Ok(Vec::new());
        }
        let invalid = || CalendarError::InvalidDateTime {
            year: pillar_year,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
        };
        let new_year = Utc
            .with_ymd_and_hms(pillar_year, 1, 1, 0, 0, 0)
            .single()
            .ok_or_else(invalid)?;
        let lichun = get_solar_term_time(new_year, SolarTerm::Lichun)?;
        let term = SolarTerm::from_month_branch_index(self.month.branch.index());
        let month_start = if term == SolarTerm::Lichun {
            lichun
        } else {
            get_solar_term_time(lichun, term)?
        };
        let next = SolarTerm::from_index(i32::from(term.index()) + 1);
        let month_end = get_solar_term_time(month_start + Duration::days(20), next)?;

        let first = month_start.date_naive() - Duration::days(2);
        let last = month_end.date_naive() + Duration::days(2);
        Ok(first
            .iter_days()
            .take_while(|date| *date <= last)
            .filter(|date| {
                i32::from(eon_data::get_day_ganzi_index(*date)) == i32::from(self.day.index())
            })
            .map(|day| PillarCandidate {
                pillar_year,
                month_start,
                month_end,
                day,
            })
            .collect())
    }

    /// True when a birth at `corrected` (the clock of the day and hour pillars) has the day
    /// pillar of `day` and, if asked for, the hour pillar.
    pub fn matches_clock(
        &self,
        corrected: NaiveDateTime,
        day: NaiveDate,
        night_rat_hour: bool,
    ) -> bool {
        let hour = corrected.hour();
        let date = corrected.date();
        // Without the night rat hour the day pillar turns at 23:00.
        let pillar_date = if !night_rat_hour && hour >= 23 {
            date.succ_opt()
        } else {
            Some(date)
        };
        pillar_date.is_some_and(|d| d.year() == day.year() && d == day)
            && self
                .hour
                .is_none_or(|h| hour.div_ceil(2) % 12 == u32::from(h.branch.index()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pillars::{FourPillars, SajuInput};

    fn ganzi(text: &str) -> GanZi {
        parse_ganzi(text).unwrap()
    }

    #[test]
    fn pairs_parse_in_three_scripts() {
        assert_eq!(ganzi("甲子"), GanZi::from_index(0));
        assert_eq!(ganzi("갑자"), GanZi::from_index(0));
        assert_eq!(ganzi("jiazi"), GanZi::from_index(0));
        assert_eq!(ganzi("계해"), GanZi::from_index(59));
        assert!(parse_ganzi("甲丑").is_err());
        assert!(parse_ganzi("").is_err());
    }

    #[test]
    fn impossible_stems_are_rejected() {
        let q =
            |m, h: &str| PillarQuery::new(ganzi("甲辰"), ganzi(m), ganzi("戊戌"), Some(ganzi(h)));
        assert!(q("丙寅", "辛酉").is_ok());
        assert!(matches!(
            q("甲寅", "辛酉"),
            Err(PillarQueryError::MonthStem { .. })
        ));
        assert!(matches!(
            q("丙寅", "癸酉"),
            Err(PillarQueryError::HourStem { .. })
        ));
    }

    #[test]
    fn the_candidate_day_of_a_forward_chart_is_found() {
        let pillars = FourPillars::calculate(&SajuInput::new_solar(1990, 5, 15, 10, 30)).unwrap();
        let query =
            PillarQuery::new(pillars.year, pillars.month, pillars.day, pillars.hour).unwrap();
        let found = query.candidates(1990).unwrap();
        let day = NaiveDate::from_ymd_opt(1990, 5, 15).unwrap();
        assert!(found.iter().any(|c| c.day == day), "{found:?}");
        assert!(query.candidates(1991).unwrap().is_empty());
        assert!(query.matches_clock(day.and_hms_opt(10, 30, 0).unwrap(), day, false));
        assert!(!query.matches_clock(day.and_hms_opt(13, 30, 0).unwrap(), day, false));
    }
}
