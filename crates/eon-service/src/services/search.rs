//! Reverse searches, city search and calendar conversion.

use crate::dto::{
    AnalysisInput, CalendarDate, CalendarInput, CalendarOutput, CityMatch, CitySearchInput,
    CitySearchOutput, LunarDateOutput, SajuAnalysisInput, SajuSearchInput, SajuSearchOutput,
    SajuSearchWindow, ZwdsSearchInput, ZwdsSearchOutput, ZwdsSearchSlot, MAX_SAJU_SEARCH_YEARS,
    MAX_SEARCH_LIMIT, MAX_SEARCH_YEAR, MAX_ZWDS_SEARCH_YEARS, MIN_SEARCH_YEAR,
};
use crate::error::ServiceError;
use chrono::{DateTime, Datelike, Duration, LocalResult, NaiveDate, NaiveDateTime, TimeZone};
use chrono::{Timelike, Utc};
use eon_core::tz::Tz;
use eon_core::{BirthInfo, Location};
use eon_data::{LunarCalendar, LunarStandard};
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::{parse_ganzi, GanZi, PillarCandidate, PillarQuery};
use eon_zwds::chart::LeapMonthRule;
use eon_zwds::{apply_leap_month_rule, ChartCriteria, FiveElementsClass, ZwdsStar};

const MINUTE_FORMAT: &str = "%Y-%m-%d %H:%M";

fn invalid(message: impl Into<String>) -> ServiceError {
    ServiceError::InvalidInput(message.into())
}

fn zone(name: &str) -> Result<Tz, ServiceError> {
    name.parse()
        .map_err(|_| invalid(format!("Invalid IANA timezone: {name}")))
}

fn check_years(from: i32, to: i32, max_span: i64) -> Result<(), ServiceError> {
    let range = MIN_SEARCH_YEAR..=MAX_SEARCH_YEAR;
    if !range.contains(&from) || !range.contains(&to) || from > to {
        return Err(invalid(format!(
            "Invalid year range {from}..{to}: expected {MIN_SEARCH_YEAR} to {MAX_SEARCH_YEAR}, first year first"
        )));
    }
    if i64::from(to) - i64::from(from) >= max_span {
        return Err(invalid(format!(
            "Year range {from}..{to} is longer than {max_span} years"
        )));
    }
    Ok(())
}

fn check_limit(limit: usize, max: usize) -> Result<(), ServiceError> {
    if (1..=max).contains(&limit) {
        Ok(())
    } else {
        Err(invalid(format!("'limit' must be 1 to {max}, got {limit}")))
    }
}

// ---------------------------------------------------------------------------
// Saju
// ---------------------------------------------------------------------------

struct SajuSearch<'a> {
    input: &'a SajuSearchInput,
    zone: Tz,
    query: PillarQuery,
}

impl SajuSearch<'_> {
    /// The UTC instant of a civil minute that has the pillars, judged by the clock rules of the
    /// forward calculation. `None` for other minutes.
    fn utc_if_match(&self, civil: NaiveDateTime, c: &PillarCandidate) -> Option<DateTime<Utc>> {
        let input = self.input;
        let meridian = eon_core::standard_meridian_from_tz_at(&input.timezone, Some(civil));
        let birth = BirthInfo::solar(
            civil.year(),
            civil.month(),
            civil.day(),
            civil.hour(),
            civil.minute(),
        )
        .with_timezone(&input.timezone)
        .with_location(Location::new("", input.lat, input.lon, meridian))
        .with_true_solar_time(true)
        .with_equation_of_time(input.use_equation_of_time);
        let (y, m, d, h, min) = birth.corrected_datetime();
        let corrected = NaiveDate::from_ymd_opt(y, m, d)?.and_hms_opt(h, min, 0)?;
        if !self
            .query
            .matches_clock(corrected, c.day, input.use_night_rat_hour)
        {
            return None;
        }
        let utc = birth.to_utc().ok()?;
        // The instants of the solar terms are checked again by `has_pillars` at the edges.
        (utc >= c.month_start - Duration::minutes(2) && utc < c.month_end + Duration::minutes(2))
            .then_some(utc)
    }

    /// Whether the clock reading exists (it is not skipped by daylight saving).
    fn exists(&self, civil: NaiveDateTime) -> bool {
        !matches!(self.zone.from_local_datetime(&civil), LocalResult::None)
    }

    /// The forward calculation at a civil minute.
    fn has_pillars(&self, civil: NaiveDateTime) -> Result<bool, ServiceError> {
        let input = self.input;
        let base = AnalysisInput::new(
            civil.year(),
            civil.month(),
            civil.day(),
            civil.hour(),
            civil.minute(),
            input.timezone.clone(),
            input.lat,
            input.lon,
        );
        let forward = SajuAnalysisInput::new(base, true, input.use_night_rat_hour, Some(false))
            .with_equation_of_time(input.use_equation_of_time);
        let p = crate::services::saju::pillars(&forward)?;
        let q = &self.query;
        Ok(p.year == q.year
            && p.month == q.month
            && p.day == q.day
            && q.hour.is_none_or(|h| p.hour == Some(h)))
    }

    /// Windows of one candidate, in civil time order.
    fn windows(&self, c: &PillarCandidate) -> Result<Vec<SajuSearchWindow>, ServiceError> {
        // A corrected clock differs from the civil clock by less than three days.
        let first = c
            .day
            .and_hms_opt(0, 0, 0)
            .and_then(|t| t.checked_sub_signed(Duration::days(3)))
            .ok_or_else(|| invalid("date out of range"))?;
        let mut runs: Vec<(NaiveDateTime, NaiveDateTime)> = Vec::new();
        let mut open: Option<(NaiveDateTime, NaiveDateTime)> = None;
        for i in 0..7 * 1440 {
            let civil = first + Duration::minutes(i);
            if !self.exists(civil) {
                continue;
            }
            if self.utc_if_match(civil, c).is_some() {
                match &mut open {
                    Some(run) => run.1 = civil,
                    None => open = Some((civil, civil)),
                }
            } else {
                runs.extend(open.take());
            }
        }
        runs.extend(open);

        let mut windows = Vec::new();
        for (mut start, mut end) in runs {
            // Trim the edges that the forward calculation places in the neighbouring month.
            while start <= end && !(self.exists(start) && self.has_pillars(start)?) {
                start += Duration::minutes(1);
            }
            while start <= end && !(self.exists(end) && self.has_pillars(end)?) {
                end -= Duration::minutes(1);
            }
            if start > end {
                continue;
            }
            let utc = |civil: NaiveDateTime| {
                self.utc_if_match(civil, c)
                    .ok_or_else(|| invalid("inconsistent search window"))
            };
            let (start_utc, end_utc) = (utc(start)?, utc(end)?);
            windows.push(SajuSearchWindow {
                start: start.format(MINUTE_FORMAT).to_string(),
                end: end.format(MINUTE_FORMAT).to_string(),
                start_utc,
                end_utc,
                minutes: (end_utc - start_utc).num_minutes() + 1,
                pillar_year: c.pillar_year,
            });
        }
        Ok(windows)
    }
}

pub fn search_saju(input: SajuSearchInput) -> Result<SajuSearchOutput, ServiceError> {
    check_years(input.from_year, input.to_year, MAX_SAJU_SEARCH_YEARS)?;
    check_limit(input.limit, MAX_SEARCH_LIMIT)?;
    if !(-90.0..=90.0).contains(&input.lat) || !(-180.0..=180.0).contains(&input.lon) {
        return Err(invalid(format!(
            "Coordinates out of range: {} {}",
            input.lat, input.lon
        )));
    }
    let tz = zone(&input.timezone)?;
    let pillar = |text: &str| parse_ganzi(text).map_err(|e| invalid(e.to_string()));
    let hour: Option<GanZi> = input.hour.as_deref().map(pillar).transpose()?;
    let query = PillarQuery::new(
        pillar(&input.year)?,
        pillar(&input.month)?,
        pillar(&input.day)?,
        hour,
    )
    .map_err(|e| invalid(e.to_string()))?;

    let search = SajuSearch {
        input: &input,
        zone: tz,
        query,
    };
    let mut windows = Vec::new();
    let years = (input.from_year..=input.to_year).filter(|&y| query.matches_year(y));
    for year in years {
        let candidates = query
            .candidates(year)
            .map_err(|e| ServiceError::Saju(e.to_string()))?;
        for candidate in &candidates {
            windows.extend(search.windows(candidate)?);
        }
        if windows.len() > input.limit {
            break;
        }
    }
    let truncated = windows.len() > input.limit;
    windows.truncate(input.limit);

    let mut pillars = vec![query.year.hanja(), query.month.hanja(), query.day.hanja()];
    pillars.extend(query.hour.map(|h| h.hanja()));
    Ok(SajuSearchOutput {
        pillars,
        from_year: input.from_year,
        to_year: input.to_year,
        timezone: input.timezone,
        lat: input.lat,
        lon: input.lon,
        use_night_rat_hour: input.use_night_rat_hour,
        use_equation_of_time: input.use_equation_of_time,
        windows,
        truncated,
    })
}

// ---------------------------------------------------------------------------
// Zi Wei Dou Shu
// ---------------------------------------------------------------------------

const MAJOR_STARS: [ZwdsStar; 14] = [
    ZwdsStar::ZiWei,
    ZwdsStar::TianJi,
    ZwdsStar::TaiYang,
    ZwdsStar::WuQu,
    ZwdsStar::TianTong,
    ZwdsStar::LianZhen,
    ZwdsStar::TianFu,
    ZwdsStar::TaiYin,
    ZwdsStar::TanLang,
    ZwdsStar::JuMen,
    ZwdsStar::TianXiang,
    ZwdsStar::TianLiang,
    ZwdsStar::QiSha,
    ZwdsStar::PoJun,
];

fn parse_branch(text: &str) -> Result<EarthlyBranch, ServiceError> {
    const KOREAN: [&str; 12] = [
        "자", "축", "인", "묘", "진", "사", "오", "미", "신", "유", "술", "해",
    ];
    let text = text.trim();
    (0..12)
        .map(EarthlyBranch::from_index)
        .find(|b| {
            b.hanja() == text
                || b.hangul().eq_ignore_ascii_case(text)
                || KOREAN[usize::from(b.index())] == text
        })
        .ok_or_else(|| {
            invalid(format!(
                "Invalid branch '{text}': expected 子..亥 or zi..hai"
            ))
        })
}

fn parse_star(text: &str) -> Result<ZwdsStar, ServiceError> {
    let text = text.trim();
    MAJOR_STARS
        .into_iter()
        .find(|s| s.hanja() == text || format!("{s:?}").eq_ignore_ascii_case(text))
        .ok_or_else(|| {
            invalid(format!(
                "Invalid major star '{text}': expected one of the 14, such as 紫微 or ZiWei"
            ))
        })
}

fn parse_bureau(text: &str) -> Result<FiveElementsClass, ServiceError> {
    use FiveElementsClass as F;
    let text = text.trim();
    [
        (F::Water2, "water2", "水二局"),
        (F::Wood3, "wood3", "木三局"),
        (F::Metal4, "metal4", "金四局"),
        (F::Earth5, "earth5", "土五局"),
        (F::Fire6, "fire6", "火六局"),
    ]
    .into_iter()
    .find(|(_, english, hanja)| english.eq_ignore_ascii_case(text) || *hanja == text)
    .map(|(class, ..)| class)
    .ok_or_else(|| {
        invalid(format!(
            "Invalid bureau '{text}': expected water2, wood3, metal4, earth5 or fire6"
        ))
    })
}

/// The civil minute whose standard (non daylight saving) clock reads `standard`.
fn civil_of_standard(standard: NaiveDateTime, timezone: &str) -> NaiveDateTime {
    let standard_of = |civil: NaiveDateTime| {
        let (y, m, d, h, min) = BirthInfo::solar(
            civil.year(),
            civil.month(),
            civil.day(),
            civil.hour(),
            civil.minute(),
        )
        .with_timezone(timezone)
        .standard_clock_datetime();
        NaiveDate::from_ymd_opt(y, m, d).and_then(|d| d.and_hms_opt(h, min, 0))
    };
    [0, 60, 30, 20, 40, 120, -60]
        .into_iter()
        .map(|shift| standard + Duration::minutes(shift))
        .find(|&civil| standard_of(civil) == Some(standard))
        .unwrap_or(standard)
}

/// Converts consecutive dates, asking the calendar only near a month boundary.
struct LunarCursor {
    standard: LunarStandard,
    last: Option<(NaiveDate, LunarDateOutput)>,
}

impl LunarCursor {
    fn get(&mut self, date: NaiveDate) -> Result<LunarDateOutput, ServiceError> {
        if let Some((last, mut lunar)) = self.last {
            if last == date {
                return Ok(lunar);
            }
            // Every lunar month has at least 29 days.
            if last.succ_opt() == Some(date) && lunar.day < 29 {
                lunar.day += 1;
                self.last = Some((date, lunar));
                return Ok(lunar);
            }
        }
        let (year, month, day, leap_month) = LunarCalendar::from_solar_with(date, self.standard)
            .map_err(|e| invalid(format!("Cannot convert {date} to a lunar date: {e}")))?;
        let lunar = LunarDateOutput {
            year,
            month,
            day,
            leap_month,
        };
        self.last = Some((date, lunar));
        Ok(lunar)
    }
}

pub fn search_zwds(input: ZwdsSearchInput) -> Result<ZwdsSearchOutput, ServiceError> {
    check_years(input.from_year, input.to_year, MAX_ZWDS_SEARCH_YEARS)?;
    check_limit(input.limit, MAX_SEARCH_LIMIT)?;
    zone(&input.timezone)?;
    let criteria = ChartCriteria {
        soul_branch: input.soul_branch.as_deref().map(parse_branch).transpose()?,
        body_branch: input.body_branch.as_deref().map(parse_branch).transpose()?,
        bureau: input.bureau.as_deref().map(parse_bureau).transpose()?,
        soul_stars: input
            .stars
            .iter()
            .map(|s| parse_star(s))
            .collect::<Result<_, _>>()?,
    };
    if criteria.is_empty() {
        return Err(invalid(
            "Give at least one of soul branch, body branch, bureau or stars",
        ));
    }
    let rule = if input.leap_month_split {
        LeapMonthRule::SplitAtDay15
    } else {
        LeapMonthRule::KeepMonthNumber
    };
    let date = |year, month, day| {
        NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| invalid("date out of range"))
    };
    let first = date(input.from_year, 1, 1)?;
    let last = date(input.to_year, 12, 31)?;

    let cursor = || LunarCursor {
        standard: input.lunar_calendar,
        last: None,
    };
    // The late 子 hour of a shifted chart reads the next day, so it has its own cursor.
    let (mut today, mut tomorrow) = (cursor(), cursor());
    let mut slots = Vec::new();
    'days: for day in first.iter_days().take_while(|d| *d <= last) {
        // 子 covers 00:00-00:59 and 23:00-23:59 of a date.
        for start_hour in [0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23] {
            let lunar = if start_hour == 23 && input.late_zi_day_shift {
                let next = day.succ_opt().ok_or_else(|| invalid("date out of range"))?;
                tomorrow.get(next)?
            } else {
                today.get(day)?
            };
            let mut birth = eon_zwds::calendar::lunar_to_birth_info(
                lunar.year,
                lunar.month,
                lunar.day,
                lunar.leap_month,
                start_hour,
            );
            apply_leap_month_rule(&mut birth, rule);
            let Some(features) = criteria.matches(&birth) else {
                continue;
            };
            if slots.len() == input.limit {
                slots.push(None);
                break 'days;
            }
            let start = day
                .and_hms_opt(start_hour, 0, 0)
                .ok_or_else(|| invalid("date out of range"))?;
            let length = if start_hour == 0 || start_hour == 23 {
                59
            } else {
                119
            };
            let end = start + Duration::minutes(length);
            let civil = |t| civil_of_standard(t, &input.timezone);
            let format = |t: NaiveDateTime| t.format(MINUTE_FORMAT).to_string();
            slots.push(Some(ZwdsSearchSlot {
                date: day,
                hour_branch: EarthlyBranch::from_index(birth.time_branch_idx as i32),
                start: format(start),
                end: format(end),
                civil_start: format(civil(start)),
                civil_end: format(civil(end)),
                lunar,
                soul_branch: features.soul_branch,
                body_branch: features.body_branch,
                bureau: features.bureau,
            }));
        }
    }
    let truncated = slots.len() > input.limit;
    Ok(ZwdsSearchOutput {
        from_year: input.from_year,
        to_year: input.to_year,
        timezone: input.timezone,
        slots: slots.into_iter().flatten().collect(),
        truncated,
    })
}

// ---------------------------------------------------------------------------
// City search
// ---------------------------------------------------------------------------

pub fn search_cities(input: CitySearchInput) -> Result<CitySearchOutput, ServiceError> {
    check_limit(input.limit, 100)?;
    let query = input.query.trim();
    if query.is_empty() || query.chars().count() > 100 {
        return Err(invalid("'query' must be 1 to 100 characters"));
    }
    let (found, truncated) = eon_core::search_cities(query, input.limit);
    Ok(CitySearchOutput {
        query: query.to_string(),
        cities: found
            .into_iter()
            .map(|c| CityMatch {
                name: c.name,
                region: c.region,
                country: c.country,
                country_code: c.country_code,
                latitude: c.latitude,
                longitude: c.longitude,
                timezone: c.timezone,
                population: c.population,
                geoname_id: c.geoname_id,
            })
            .collect(),
        truncated,
    })
}

// ---------------------------------------------------------------------------
// Calendar conversion
// ---------------------------------------------------------------------------

fn check_year(year: i32) -> Result<(), ServiceError> {
    if (MIN_SEARCH_YEAR..=MAX_SEARCH_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(invalid(format!(
            "Year {year} is outside {MIN_SEARCH_YEAR} to {MAX_SEARCH_YEAR}"
        )))
    }
}

/// The leap month of a lunar year, walking its months from the first.
fn leap_month_of(
    first_day: NaiveDate,
    year: i32,
    standard: LunarStandard,
) -> Result<Option<u32>, ServiceError> {
    let mut start = first_day;
    for _ in 0..13 {
        // 45 days after the start of a month lies in the next one.
        let probe = start + Duration::days(45);
        let (_, _, day, _) =
            LunarCalendar::from_solar_with(probe, standard).map_err(|e| invalid(e.to_string()))?;
        start = probe - Duration::days(i64::from(day) - 1);
        let (y, month, _, leap) =
            LunarCalendar::from_solar_with(start, standard).map_err(|e| invalid(e.to_string()))?;
        if y != year {
            break;
        }
        if leap {
            return Ok(Some(month));
        }
    }
    Ok(None)
}

pub fn convert_calendar(input: CalendarInput) -> Result<CalendarOutput, ServiceError> {
    let standard = input.calendar;
    let failed = |e: eon_data::DataError| invalid(format!("Cannot convert the date: {e}"));
    let solar = match input.date {
        CalendarDate::Solar(date) => {
            check_year(date.year())?;
            date
        }
        CalendarDate::Lunar(l) => {
            check_year(l.year)?;
            LunarCalendar::to_solar_with(l.year, l.month, l.day, l.leap_month, standard)
                .map_err(failed)?
        }
    };
    let (year, month, day, leap_month) =
        LunarCalendar::from_solar_with(solar, standard).map_err(failed)?;
    let month_start = solar - Duration::days(i64::from(day) - 1);
    let (_, _, thirtieth, _) =
        LunarCalendar::from_solar_with(month_start + Duration::days(29), standard)
            .map_err(failed)?;
    let new_year = LunarCalendar::to_solar_with(year, 1, 1, false, standard).map_err(failed)?;
    Ok(CalendarOutput {
        calendar: standard,
        solar,
        lunar: LunarDateOutput {
            year,
            month,
            day,
            leap_month,
        },
        month_days: if thirtieth == 30 { 30 } else { 29 },
        leap_month_of_year: leap_month_of(new_year, year, standard)?,
        day_pillar: GanZi::from_index(i32::from(eon_data::get_day_ganzi_index(solar))).hanja(),
        weekday: solar.format("%A").to_string(),
    })
}
