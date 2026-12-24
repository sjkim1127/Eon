//! DTOs of the reverse searches, the city search and the calendar conversion.

use chrono::{DateTime, NaiveDate, Utc};
use eon_data::LunarStandard;
use eon_saju::core::branch::EarthlyBranch;
use eon_zwds::FiveElementsClass;
use serde::{Deserialize, Serialize};

/// Most results a search returns unless asked otherwise.
pub const DEFAULT_SEARCH_LIMIT: usize = 100;
/// Largest `limit` of the reverse searches.
pub const MAX_SEARCH_LIMIT: usize = 1000;
/// Largest number of pillar years of a Saju search.
pub const MAX_SAJU_SEARCH_YEARS: i64 = 600;
/// Largest number of calendar years of a Zi Wei Dou Shu search.
pub const MAX_ZWDS_SEARCH_YEARS: i64 = 60;
/// First and last year the searches and the calendar conversion accept.
pub const MIN_SEARCH_YEAR: i32 = -2999;
pub const MAX_SEARCH_YEAR: i32 = 5999;

/// Which birth instants produce these pillars at a place?
///
/// Pillars are sexagenary pairs: `甲子`, `갑자` or `JiaZi`. The years are pillar years, which
/// run from one 立春 to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuSearchInput {
    pub year: String,
    pub month: String,
    pub day: String,
    #[serde(default)]
    pub hour: Option<String>,
    pub from_year: i32,
    pub to_year: i32,
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub use_night_rat_hour: bool,
    #[serde(default)]
    pub use_equation_of_time: bool,
    pub limit: usize,
}

impl SajuSearchInput {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        year: impl Into<String>,
        month: impl Into<String>,
        day: impl Into<String>,
        from_year: i32,
        to_year: i32,
        timezone: impl Into<String>,
        lat: f64,
        lon: f64,
    ) -> Self {
        Self {
            year: year.into(),
            month: month.into(),
            day: day.into(),
            hour: None,
            from_year,
            to_year,
            timezone: timezone.into(),
            lat,
            lon,
            use_night_rat_hour: false,
            use_equation_of_time: false,
            limit: DEFAULT_SEARCH_LIMIT,
        }
    }

    pub fn with_hour(mut self, hour: impl Into<String>) -> Self {
        self.hour = Some(hour.into());
        self
    }
}

/// A run of civil birth minutes that all give the wanted pillars.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuSearchWindow {
    /// First local civil minute, `YYYY-MM-DD HH:MM`.
    pub start: String,
    /// Last local civil minute (inclusive).
    pub end: String,
    pub start_utc: DateTime<Utc>,
    pub end_utc: DateTime<Utc>,
    /// Real minutes in the window.
    pub minutes: i64,
    /// Year of the 立春 that starts the pillar year.
    pub pillar_year: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuSearchOutput {
    /// Year, month, day and, if asked for, hour pillar in Chinese characters.
    pub pillars: Vec<String>,
    pub from_year: i32,
    pub to_year: i32,
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    pub use_night_rat_hour: bool,
    pub use_equation_of_time: bool,
    pub windows: Vec<SajuSearchWindow>,
    /// More windows exist than `limit`.
    pub truncated: bool,
}

/// Which birth dates and double hours give a chart with these features?
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZwdsSearchInput {
    /// First and last Gregorian year of birth dates.
    pub from_year: i32,
    pub to_year: i32,
    /// IANA timezone, used to turn the standard clock of a chart into civil time.
    pub timezone: String,
    /// 命宮 branch: `子`, `zi` or `자`.
    #[serde(default)]
    pub soul_branch: Option<String>,
    /// 身宮 branch.
    #[serde(default)]
    pub body_branch: Option<String>,
    /// 五行局: `water2`, `wood3`, `metal4`, `earth5`, `fire6` or `水二局` and so on.
    #[serde(default)]
    pub bureau: Option<String>,
    /// Major stars that must all be in the 命宮 (`紫微` or `ZiWei`).
    #[serde(default)]
    pub stars: Vec<String>,
    #[serde(default)]
    pub lunar_calendar: LunarStandard,
    #[serde(default)]
    pub leap_month_split: bool,
    #[serde(default)]
    pub late_zi_day_shift: bool,
    pub limit: usize,
}

impl ZwdsSearchInput {
    pub fn new(from_year: i32, to_year: i32, timezone: impl Into<String>) -> Self {
        Self {
            from_year,
            to_year,
            timezone: timezone.into(),
            soul_branch: None,
            body_branch: None,
            bureau: None,
            stars: Vec::new(),
            lunar_calendar: LunarStandard::default(),
            leap_month_split: false,
            late_zi_day_shift: false,
            limit: DEFAULT_SEARCH_LIMIT,
        }
    }
}

/// The lunar date a slot is cast with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LunarDateOutput {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub leap_month: bool,
}

/// One birth date and hour range whose chart has the wanted features.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZwdsSearchSlot {
    /// Date on the standard (non daylight saving) clock.
    pub date: NaiveDate,
    pub hour_branch: EarthlyBranch,
    /// First and last minute on the standard clock.
    pub start: String,
    pub end: String,
    /// The same on the civil clock of the timezone.
    pub civil_start: String,
    pub civil_end: String,
    pub lunar: LunarDateOutput,
    pub soul_branch: EarthlyBranch,
    pub body_branch: EarthlyBranch,
    pub bureau: FiveElementsClass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZwdsSearchOutput {
    pub from_year: i32,
    pub to_year: i32,
    pub timezone: String,
    pub slots: Vec<ZwdsSearchSlot>,
    /// More slots exist than `limit`.
    pub truncated: bool,
}

/// City search by name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitySearchInput {
    /// English or Korean name or its beginning, optionally `name, country-or-region`.
    pub query: String,
    /// 1 to 100.
    pub limit: usize,
}

impl CitySearchInput {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            limit: 10,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CityMatch {
    pub name: &'static str,
    pub region: &'static str,
    pub country: &'static str,
    pub country_code: &'static str,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: &'static str,
    pub population: u32,
    pub geoname_id: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CitySearchOutput {
    pub query: String,
    pub cities: Vec<CityMatch>,
    pub truncated: bool,
}

/// The date to convert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalendarDate {
    Solar(NaiveDate),
    Lunar(LunarDateOutput),
}

/// Solar to lunar or lunar to solar conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarInput {
    pub date: CalendarDate,
    pub calendar: LunarStandard,
}

impl CalendarInput {
    pub fn solar(date: NaiveDate, calendar: LunarStandard) -> Self {
        Self {
            date: CalendarDate::Solar(date),
            calendar,
        }
    }

    pub fn lunar(
        year: i32,
        month: u32,
        day: u32,
        leap_month: bool,
        calendar: LunarStandard,
    ) -> Self {
        Self {
            date: CalendarDate::Lunar(LunarDateOutput {
                year,
                month,
                day,
                leap_month,
            }),
            calendar,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarOutput {
    pub calendar: LunarStandard,
    /// Gregorian date.
    pub solar: NaiveDate,
    pub lunar: LunarDateOutput,
    /// Days in the lunar month (29 or 30).
    pub month_days: u32,
    /// Number of the month that the leap month of the lunar year repeats, if it has one.
    pub leap_month_of_year: Option<u32>,
    /// Day pillar of the solar date.
    pub day_pillar: String,
    pub weekday: String,
}
