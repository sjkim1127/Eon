//! Timezone utilities
//!
//! Calculates standard meridian longitude from IANA timezone strings.

use chrono::TimeZone;
use eon_tz::{OffsetComponents, Tz};

/// Calculates the standard meridian (longitude in degrees) from an IANA timezone string
/// at an optional historical reference datetime.
///
/// A local time skipped by a forward clock change takes the zone's offset at that time read
/// as UTC, so it keeps the meridian of the zone. 135.0 is returned only for a name that is
/// not a zone.
///
/// Example:
/// - "Asia/Seoul" at 2024 -> 135.0 (UTC+9)
/// - "Asia/Seoul" at 1955 -> 127.5 (UTC+8:30, used historically between 1954-03-21 and 1961-08-09)
pub fn standard_meridian_from_tz_at(timezone: &str, dt_opt: Option<chrono::NaiveDateTime>) -> f64 {
    let modern = || chrono::NaiveDate::from_ymd_opt(2024, 1, 15)?.and_hms_opt(12, 0, 0);
    let (Ok(tz), Some(dt)) = (timezone.parse::<Tz>(), dt_opt.or_else(modern)) else {
        return 135.0; // Fallback: Standard Meridian
    };
    let offset = match tz.from_local_datetime(&dt).earliest() {
        Some(local) => local.offset().base_utc_offset(),
        // Skipped local time: the offset at that time read as UTC is always defined.
        None => tz.offset_from_utc_datetime(&dt).base_utc_offset(),
    };
    (offset.num_seconds() as f64 / 3600.0) * 15.0
}

/// Same as [`standard_meridian_from_tz_at`], taking the local birth date/time as plain numbers.
/// Falls back to the modern reference when the date/time is invalid.
pub fn standard_meridian_from_tz_for(
    timezone: &str,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
) -> f64 {
    let dt = chrono::NaiveDate::from_ymd_opt(year, month, day)
        .and_then(|d| d.and_hms_opt(hour, minute, 0));
    standard_meridian_from_tz_at(timezone, dt)
}

/// Calculates the standard meridian (longitude in degrees) from an IANA timezone string (defaulting to modern 2024 reference).
pub fn standard_meridian_from_tz(timezone: &str) -> f64 {
    standard_meridian_from_tz_at(timezone, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asia_seoul() {
        let m = standard_meridian_from_tz("Asia/Seoul");
        assert!((m - 135.0).abs() < 0.01);
    }

    #[test]
    fn test_asia_seoul_historical_1955() {
        use chrono::NaiveDate;
        let dt = NaiveDate::from_ymd_opt(1955, 6, 15)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        let m = standard_meridian_from_tz_at("Asia/Seoul", Some(dt));
        assert!(
            (m - 127.5).abs() < 0.01,
            "1955 Korea must use UTC+8:30 (127.5 deg meridian), got {}",
            m
        );
    }

    #[test]
    fn test_america_new_york() {
        let m = standard_meridian_from_tz("America/New_York");
        assert!((m - (-75.0)).abs() < 0.01);
    }

    /// A skipped local time (spring-forward gap) keeps the zone's own meridian
    /// instead of falling back to 135 degrees E.
    #[test]
    fn dst_gap_keeps_the_zone_meridian() {
        let at =
            |timezone, y, m, d, h, min| standard_meridian_from_tz_for(timezone, y, m, d, h, min);
        // 02:30 does not exist on 2024-03-10 in New York.
        assert_eq!(at("America/New_York", 2024, 3, 10, 2, 30), -75.0);
        assert_eq!(at("America/New_York", 2024, 3, 10, 1, 30), -75.0);
        assert_eq!(at("America/New_York", 2024, 3, 10, 3, 30), -75.0);
        // 01:30 does not exist on 2024-03-31 in London.
        assert_eq!(at("Europe/London", 2024, 3, 31, 1, 30), 0.0);
    }

    #[test]
    fn test_invalid_fallback() {
        let m = standard_meridian_from_tz("invalid/tz");
        assert!((m - 135.0).abs() < 0.01);
    }
}
