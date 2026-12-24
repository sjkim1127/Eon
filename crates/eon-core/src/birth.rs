//! Birth Information (BirthInfo) - Historical Timezone & DST Support
//!
//! Provides common birth data structures used across all destiny systems.
//! Utilizes the IANA timezone database (via `eon-tz`) to automatically
//! handle historical daylight saving time (DST) and timezone transitions.

use crate::error::CoreError;
use crate::location::Location;
use chrono::{DateTime, Datelike, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};
use eon_tz::{OffsetComponents, Tz};
use serde::{Deserialize, Serialize};

/// Gender of the individual
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    /// Male
    Male,
    /// Female
    Female,
}

impl Gender {
    pub fn is_male(&self) -> bool {
        matches!(self, Gender::Male)
    }

    pub fn is_female(&self) -> bool {
        matches!(self, Gender::Female)
    }
}

impl std::fmt::Display for Gender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Gender::Male => write!(f, "Male"),
            Gender::Female => write!(f, "Female"),
        }
    }
}

/// Calendar system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CalendarType {
    /// Solar (Gregorian Calendar)
    #[default]
    Solar,
    /// Lunar calendar
    Lunar {
        /// Whether the lunar month is a leap month
        is_leap_month: bool,
    },
}

impl CalendarType {
    pub fn is_solar(&self) -> bool {
        matches!(self, CalendarType::Solar)
    }

    pub fn is_lunar(&self) -> bool {
        matches!(self, CalendarType::Lunar { .. })
    }

    pub fn is_leap_month(&self) -> bool {
        matches!(
            self,
            CalendarType::Lunar {
                is_leap_month: true
            }
        )
    }
}

/// Comprehensive Birth Information
///
/// Used across all metaphysical engines (BaZi, Vedic, ZWDS, Western, etc.).
///
/// ## Timezone Support
/// Automatically handles historical daylight saving time (DST) via the IANA database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BirthInfo {
    /// Year
    pub year: i32,
    /// Month (1-12)
    pub month: u32,
    /// Day (1-31)
    pub day: u32,
    /// Hour (0-23)
    pub hour: u32,
    /// Minute (0-59)
    pub minute: u32,
    /// Calendar type (Solar / Lunar)
    pub calendar: CalendarType,
    /// Geographical location (optional)
    pub location: Option<Location>,
    /// IANA timezone string (e.g. "Asia/Seoul", "America/New_York")
    pub timezone: Option<String>,
    /// Whether to apply longitude-based True Solar Time correction
    pub use_true_solar_time: bool,
    /// Whether to include the solar Equation of Time (apparent minus mean solar time)
    /// when computing True Solar Time
    #[serde(default)]
    pub use_equation_of_time: bool,
    /// Gender (optional)
    pub gender: Option<Gender>,
}

/// Computes the solar Equation of Time (apparent minus mean solar time) in minutes
/// for a UTC date/time using Meeus's analytical formula (*Astronomical Algorithms*, Ch. 28).
///
/// Positive values mean the apparent Sun runs ahead of the mean Sun (e.g. ~+16.4 min
/// in early November); negative values mean it runs behind (e.g. ~-14.2 min in mid-February).
pub fn equation_of_time_minutes(utc: NaiveDateTime) -> f64 {
    let jd = utc.and_utc().timestamp() as f64 / 86400.0 + 2440587.5;
    let t = (jd - 2451545.0) / 36525.0;

    let l0_deg = (280.46646 + t * (36000.76983 + t * 0.0003032)).rem_euclid(360.0);
    let m_deg = (357.52911 + t * (35999.05029 - t * 0.0001537)).rem_euclid(360.0);
    let e = 0.016708634 - t * (0.000042037 + t * 0.0000001267);
    let obliquity_deg = 23.439291 - 0.0130042 * t;

    let l0 = l0_deg.to_radians();
    let m = m_deg.to_radians();
    let half_eps = (obliquity_deg / 2.0).to_radians();
    let y = half_eps.tan().powi(2);

    let eot_rad = y * (2.0 * l0).sin() - 2.0 * e * m.sin()
        + 4.0 * e * y * m.sin() * (2.0 * l0).cos()
        - 0.5 * y * y * (4.0 * l0).sin()
        - 1.25 * e * e * (2.0 * m).sin();

    4.0 * eot_rad.to_degrees()
}

impl BirthInfo {
    /// Create new solar birth info
    pub fn solar(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            calendar: CalendarType::Solar,
            location: None,
            timezone: None,
            use_true_solar_time: false,
            use_equation_of_time: false,
            gender: None,
        }
    }

    /// Create new lunar birth info
    pub fn lunar(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        is_leap_month: bool,
    ) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            calendar: CalendarType::Lunar { is_leap_month },
            location: None,
            timezone: None,
            use_true_solar_time: false,
            use_equation_of_time: false,
            gender: None,
        }
    }

    /// Set geographical location
    pub fn with_location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    /// Set IANA timezone
    pub fn with_timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    /// Set Korea timezone (convenience function)
    pub fn with_korea_timezone(self) -> Self {
        self.with_timezone(timezones::KOREA)
    }

    /// Set True Solar Time toggle
    pub fn with_true_solar_time(mut self, use_it: bool) -> Self {
        self.use_true_solar_time = use_it;
        self
    }

    /// Set Equation of Time toggle (applied when True Solar Time is enabled)
    pub fn with_equation_of_time(mut self, use_it: bool) -> Self {
        self.use_equation_of_time = use_it;
        self
    }

    /// Set gender
    pub fn with_gender(mut self, gender: Gender) -> Self {
        self.gender = Some(gender);
        self
    }

    /// The IANA zone of the birth (`Asia/Seoul` when none is set), with tzdata 2026f.
    pub fn time_zone(&self) -> Result<Tz, CoreError> {
        let tz_str = self.zone_name();
        tz_str
            .parse::<Tz>()
            .map_err(|_| CoreError::InvalidTimezone(tz_str.to_string()))
    }

    /// Returns the chrono-tz zone (tzdata 2025b). Eon itself computes with `time_zone()`.
    #[cfg(feature = "chrono-tz-compat")]
    #[deprecated(
        since = "2.4.0",
        note = "use `time_zone()`; chrono-tz data stops at 2025b"
    )]
    pub fn parse_timezone(&self) -> Result<chrono_tz::Tz, CoreError> {
        let tz_str = self.zone_name();
        tz_str
            .parse::<chrono_tz::Tz>()
            .map_err(|_| CoreError::InvalidTimezone(tz_str.to_string()))
    }

    fn zone_name(&self) -> &str {
        self.timezone.as_deref().unwrap_or(timezones::KOREA)
    }

    /// Build local NaiveDateTime
    pub fn local_naive_datetime(&self) -> Result<NaiveDateTime, CoreError> {
        let date = NaiveDate::from_ymd_opt(self.year, self.month, self.day)
            .ok_or(CoreError::InvalidDateTime)?;
        let time =
            NaiveTime::from_hms_opt(self.hour, self.minute, 0).ok_or(CoreError::InvalidDateTime)?;
        Ok(NaiveDateTime::new(date, time))
    }

    /// Convert to UTC DateTime, accounting for historical DST
    pub fn to_utc(&self) -> Result<DateTime<Utc>, CoreError> {
        let naive = self.local_naive_datetime()?;
        let tz = self.time_zone()?;

        use chrono::TimeZone;
        match tz.from_local_datetime(&naive) {
            LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
            LocalResult::Ambiguous(dt1, _dt2) => {
                // When ambiguous due to DST fallback, default to earlier daylight time
                Ok(dt1.with_timezone(&Utc))
            }
            LocalResult::None => {
                // Gap hour due to spring forward: advance by 1 hour
                let adjusted = naive + chrono::Duration::hours(1);
                match tz.from_local_datetime(&adjusted) {
                    LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
                    LocalResult::Ambiguous(dt1, _) => Ok(dt1.with_timezone(&Utc)),
                    LocalResult::None => Err(CoreError::NonExistentLocalTime),
                }
            }
        }
    }

    /// Check whether DST was active at birth time
    pub fn is_dst(&self) -> bool {
        let naive = match self.local_naive_datetime() {
            Ok(n) => n,
            Err(_) => return false,
        };
        let tz = match self.time_zone() {
            Ok(t) => t,
            Err(_) => return false,
        };

        use chrono::TimeZone;

        match tz.from_local_datetime(&naive) {
            LocalResult::Single(dt) => dt.offset().dst_offset().num_seconds() > 0,
            LocalResult::Ambiguous(dt1, _) => dt1.offset().dst_offset().num_seconds() > 0,
            LocalResult::None => false,
        }
    }

    /// DST shift in minutes in effect at the local birth time (0 when none or timezone unknown).
    ///
    /// True solar time is derived from the *standard* (non-DST) clock, so this shift must be
    /// removed from the local clock time before applying the longitude correction.
    pub fn dst_offset_minutes(&self) -> i32 {
        let (Ok(naive), Ok(tz)) = (self.local_naive_datetime(), self.time_zone()) else {
            return 0;
        };

        use chrono::TimeZone;

        let secs = match tz.from_local_datetime(&naive) {
            LocalResult::Single(dt) => dt.offset().dst_offset().num_seconds(),
            LocalResult::Ambiguous(dt1, _) => dt1.offset().dst_offset().num_seconds(),
            LocalResult::None => 0,
        };
        (secs / 60) as i32
    }

    /// Birth clock time on the standard (non-DST) clock, without any longitude correction.
    ///
    /// Equals the local clock time outside DST; during DST it is one DST shift earlier.
    pub fn standard_clock_datetime(&self) -> (i32, u32, u32, u32, u32) {
        match self.local_naive_datetime() {
            Ok(naive) => {
                let t = naive - chrono::Duration::minutes(self.dst_offset_minutes() as i64);
                (t.year(), t.month(), t.day(), t.hour(), t.minute())
            }
            Err(_) => (self.year, self.month, self.day, self.hour, self.minute),
        }
    }

    /// Returns total UTC offset in hours (base + DST)
    pub fn dst_offset_hours(&self) -> Option<f64> {
        let naive = self.local_naive_datetime().ok()?;
        let tz = self.time_zone().ok()?;

        use chrono::TimeZone;

        match tz.from_local_datetime(&naive) {
            LocalResult::Single(dt) => {
                let total = dt.offset().base_utc_offset() + dt.offset().dst_offset();
                Some(total.num_seconds() as f64 / 3600.0)
            }
            LocalResult::Ambiguous(dt1, _) => {
                let total = dt1.offset().base_utc_offset() + dt1.offset().dst_offset();
                Some(total.num_seconds() as f64 / 3600.0)
            }
            LocalResult::None => None,
        }
    }

    /// Local solar time offset in minutes based on longitude
    pub fn longitude_offset_minutes(&self) -> i32 {
        if let Some(ref loc) = self.location {
            loc.time_offset_minutes()
        } else {
            0
        }
    }

    /// Solar Equation of Time (apparent minus mean solar time) in minutes at this birth instant.
    pub fn equation_of_time_minutes(&self) -> f64 {
        let naive = self
            .to_utc()
            .map(|dt| dt.naive_utc())
            .or_else(|_| self.local_naive_datetime());
        match naive {
            Ok(dt) => equation_of_time_minutes(dt),
            Err(_) => 0.0,
        }
    }

    /// Returns corrected time (hour, minute) if True Solar Time is active
    pub fn corrected_time(&self) -> (u32, u32) {
        if !self.use_true_solar_time {
            return (self.hour, self.minute);
        }

        let eot = if self.use_equation_of_time {
            self.equation_of_time_minutes().round() as i32
        } else {
            0
        };
        let offset = self.longitude_offset_minutes() - self.dst_offset_minutes() + eot;
        let total_minutes = self.hour as i32 * 60 + self.minute as i32 + offset;

        let normalized = ((total_minutes % 1440) + 1440) % 1440;
        let hour = (normalized / 60) as u32;
        let minute = (normalized % 60) as u32;

        (hour, minute)
    }

    /// Returns corrected date and time if True Solar Time is active
    pub fn corrected_datetime(&self) -> (i32, u32, u32, u32, u32) {
        if !self.use_true_solar_time {
            return (self.year, self.month, self.day, self.hour, self.minute);
        }

        let eot = if self.use_equation_of_time {
            self.equation_of_time_minutes().round() as i32
        } else {
            0
        };
        let offset = self.longitude_offset_minutes() - self.dst_offset_minutes() + eot;
        if let Ok(naive) = self.local_naive_datetime() {
            let corrected = naive + chrono::Duration::minutes(offset as i64);
            (
                corrected.year(),
                corrected.month(),
                corrected.day(),
                corrected.hour(),
                corrected.minute(),
            )
        } else {
            let (h, m) = self.corrected_time();
            (self.year, self.month, self.day, h, m)
        }
    }

    /// Returns (year, month, day, hour) for BaZi calculation
    pub fn for_saju(&self) -> (i32, u32, u32, u32) {
        let (year, month, day, hour, _) = self.corrected_datetime();
        (year, month, day, hour)
    }
}

impl std::fmt::Display for BirthInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cal = match self.calendar {
            CalendarType::Solar => "Solar",
            CalendarType::Lunar {
                is_leap_month: false,
            } => "Lunar",
            CalendarType::Lunar {
                is_leap_month: true,
            } => "Lunar (Leap)",
        };

        write!(
            f,
            "{} {:04}-{:02}-{:02} {:02}:{:02}",
            cal, self.year, self.month, self.day, self.hour, self.minute
        )?;

        if let Some(ref loc) = self.location {
            write!(f, " ({})", loc.name)?;
        }

        if let Some(ref tz) = self.timezone {
            write!(f, " [{}]", tz)?;
        }

        if let Some(gender) = self.gender {
            write!(f, " {}", gender)?;
        }

        if self.is_dst() {
            write!(f, " (DST)")?;
        }

        if self.use_true_solar_time {
            let offset = self.longitude_offset_minutes();
            if offset != 0 {
                write!(f, " [Solar Offset {:+}m]", offset)?;
            }
        }

        Ok(())
    }
}

/// Predefined IANA timezone constants
pub mod timezones {
    pub const KOREA: &str = "Asia/Seoul";
    pub const JAPAN: &str = "Asia/Tokyo";
    pub const CHINA: &str = "Asia/Shanghai";
    pub const TAIWAN: &str = "Asia/Taipei";
    pub const HONG_KONG: &str = "Asia/Hong_Kong";
    pub const INDIA: &str = "Asia/Kolkata";
    pub const US_EAST: &str = "America/New_York";
    pub const US_WEST: &str = "America/Los_Angeles";
    pub const UK: &str = "Europe/London";
    pub const GERMANY: &str = "Europe/Berlin";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_birth_info_creation() {
        let info = BirthInfo::solar(2004, 11, 27, 22, 0)
            .with_location(Location::ansan())
            .with_korea_timezone()
            .with_true_solar_time(true)
            .with_gender(Gender::Male);

        assert_eq!(info.year, 2004);
        assert_eq!(info.month, 11);
        assert_eq!(info.day, 27);
        assert_eq!(info.hour, 22);
        assert_eq!(info.gender, Some(Gender::Male));
        assert_eq!(info.timezone, Some("Asia/Seoul".to_string()));
    }

    #[test]
    fn test_to_utc_normal() {
        // 2004-11-27 22:00 KST (No DST)
        let info = BirthInfo::solar(2004, 11, 27, 22, 0).with_korea_timezone();

        let utc = info.to_utc().unwrap();
        // KST = UTC+9, 22:00 KST = 13:00 UTC
        assert_eq!(utc.hour(), 13);
    }

    #[test]
    fn test_to_utc_with_dst_1988() {
        // 1988-05-15 10:00 KDT (Korean Summer Time before 1988 Seoul Olympics)
        let info = BirthInfo::solar(1988, 5, 15, 10, 0).with_korea_timezone();

        let utc = info.to_utc().unwrap();
        // KDT = UTC+10, 10:00 KDT = 00:00 UTC
        assert_eq!(utc.hour(), 0);

        // Verify DST
        assert!(info.is_dst());
        assert_eq!(info.dst_offset_hours(), Some(10.0));
    }

    #[test]
    fn test_no_dst_winter() {
        // 2004-01-15 (Winter, no DST)
        let info = BirthInfo::solar(2004, 1, 15, 10, 0).with_korea_timezone();

        assert!(!info.is_dst());
        assert_eq!(info.dst_offset_hours(), Some(9.0));
    }

    #[test]
    fn test_corrected_time_with_location() {
        // Ansan, 22:00 -> 21:27 (-33m)
        let info = BirthInfo::solar(2004, 11, 27, 22, 0)
            .with_location(Location::ansan())
            .with_true_solar_time(true);

        let (hour, minute) = info.corrected_time();
        assert_eq!(hour, 21);
        assert_eq!(minute, 27);
    }

    #[test]
    fn test_display_with_dst() {
        let info = BirthInfo::solar(1988, 5, 15, 10, 0)
            .with_korea_timezone()
            .with_gender(Gender::Male);

        let display = format!("{}", info);
        assert!(display.contains("DST"));
    }

    #[test]
    fn test_corrected_time_removes_dst_hour() {
        // Seoul 1988-07-01 12:00 is DST (UTC+10): standard 11:00, minus 32m longitude => 10:28
        let info = BirthInfo::solar(1988, 7, 1, 12, 0)
            .with_korea_timezone()
            .with_location(Location::seoul())
            .with_true_solar_time(true);
        assert_eq!(info.dst_offset_minutes(), 60);
        assert_eq!(info.corrected_datetime(), (1988, 7, 1, 10, 28));

        // Outside DST nothing changes
        let info = BirthInfo::solar(1990, 5, 15, 10, 30)
            .with_korea_timezone()
            .with_location(Location::seoul())
            .with_true_solar_time(true);
        assert_eq!(info.dst_offset_minutes(), 0);
        assert_eq!(info.corrected_datetime(), (1990, 5, 15, 9, 58));
    }

    #[test]
    fn test_standard_clock_datetime_removes_only_dst() {
        // 1988-07-01 01:10 Seoul is DST => standard clock 00:10 (no longitude shift)
        let info = BirthInfo::solar(1988, 7, 1, 1, 10).with_korea_timezone();
        assert_eq!(info.standard_clock_datetime(), (1988, 7, 1, 0, 10));
        // DST crossing midnight: 00:30 DST => previous day 23:30
        let info = BirthInfo::solar(1988, 7, 1, 0, 30).with_korea_timezone();
        assert_eq!(info.standard_clock_datetime(), (1988, 6, 30, 23, 30));
        // No DST: unchanged
        let info = BirthInfo::solar(1990, 5, 15, 10, 30).with_korea_timezone();
        assert_eq!(info.standard_clock_datetime(), (1990, 5, 15, 10, 30));
    }

    #[test]
    fn test_equation_of_time_anchor_dates() {
        let eot = |y, m, d| {
            let dt = NaiveDate::from_ymd_opt(y, m, d)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap();
            equation_of_time_minutes(dt)
        };
        // Mid-February minimum (~-14.2 min)
        assert!((eot(2026, 2, 11) - (-14.2)).abs() < 0.5);
        // Early November maximum (~+16.4 min)
        assert!((eot(2026, 11, 3) - 16.4).abs() < 0.5);
        // Mid-April near zero
        assert!(eot(2026, 4, 15).abs() < 0.5);
        // Late December near zero
        assert!(eot(2026, 12, 25).abs() < 0.8);
    }

    #[test]
    fn test_corrected_time_with_equation_of_time() {
        // Default: EoT disabled (2026-11-03 12:00 Seoul -> -32m => 11:28)
        let base = BirthInfo::solar(2026, 11, 3, 12, 0)
            .with_korea_timezone()
            .with_location(Location::seoul())
            .with_true_solar_time(true);
        assert_eq!(base.corrected_datetime(), (2026, 11, 3, 11, 28));

        // With EoT (~+16m on Nov 3): -32 + 16 = -16m => 11:44
        let with_eot = base.with_equation_of_time(true);
        assert_eq!(with_eot.corrected_datetime(), (2026, 11, 3, 11, 44));
    }
}
