//! IANA tzdata 2026f in rearguard form. The totals are those of CPython `zoneinfo` with
//! `tzdata` 2026.6; the split between standard and summer time is that of the rearguard
//! build.

use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use eon_core::tz::{OffsetComponents, Tz, IANA_TZDB_VERSION, TZ_VARIANTS};
use eon_core::{standard_meridian_from_tz_for, BirthInfo};

/// `(year, month, day, hour, minute)`
type Local = (i32, u32, u32, u32, u32);

/// Zone, local time, UTC, standard and summer-time offsets in seconds.
const CONVERSIONS: [(&str, Local, &str, i64, i64); 24] = [
    (
        "America/Vancouver",
        (2026, 12, 15, 12, 0),
        "2026-12-15T19:00:00Z",
        -25200,
        0,
    ),
    (
        "America/Edmonton",
        (2026, 12, 15, 12, 0),
        "2026-12-15T18:00:00Z",
        -21600,
        0,
    ),
    (
        "America/Winnipeg",
        (2027, 1, 15, 12, 0),
        "2027-01-15T17:00:00Z",
        -18000,
        0,
    ),
    (
        "America/Inuvik",
        (2027, 1, 15, 12, 0),
        "2027-01-15T18:00:00Z",
        -21600,
        0,
    ),
    (
        "Africa/Casablanca",
        (2026, 10, 15, 12, 0),
        "2026-10-15T12:00:00Z",
        0,
        0,
    ),
    (
        "America/Havana",
        (2026, 12, 15, 12, 0),
        "2026-12-15T16:00:00Z",
        -18000,
        3600,
    ),
    (
        "Europe/Dublin",
        (1925, 9, 27, 12, 0),
        "1925-09-27T12:00:00Z",
        0,
        0,
    ),
    (
        "Asia/Tehran",
        (1979, 5, 26, 12, 0),
        "1979-05-26T07:30:00Z",
        12600,
        3600,
    ),
    (
        "America/Tijuana",
        (1953, 7, 1, 12, 0),
        "1953-07-01T19:00:00Z",
        -28800,
        3600,
    ),
    (
        "America/Bogota",
        (1992, 5, 2, 12, 0),
        "1992-05-02T16:00:00Z",
        -18000,
        3600,
    ),
    (
        "America/Vancouver",
        (2026, 7, 1, 12, 0),
        "2026-07-01T19:00:00Z",
        -28800,
        3600,
    ),
    (
        "America/New_York",
        (2024, 7, 4, 12, 0),
        "2024-07-04T16:00:00Z",
        -18000,
        3600,
    ),
    (
        "Europe/Dublin",
        (2000, 1, 15, 10, 30),
        "2000-01-15T10:30:00Z",
        0,
        0,
    ),
    (
        "Europe/Dublin",
        (2019, 7, 15, 11, 30),
        "2019-07-15T10:30:00Z",
        0,
        3600,
    ),
    (
        "Africa/Casablanca",
        (2019, 7, 15, 11, 30),
        "2019-07-15T10:30:00Z",
        0,
        3600,
    ),
    (
        "Africa/Windhoek",
        (2000, 7, 15, 12, 0),
        "2000-07-15T11:00:00Z",
        3600,
        0,
    ),
    (
        "Africa/Windhoek",
        (2000, 1, 15, 12, 0),
        "2000-01-15T10:00:00Z",
        3600,
        3600,
    ),
    (
        "Europe/Prague",
        (1946, 12, 15, 12, 0),
        "1946-12-15T12:00:00Z",
        0,
        0,
    ),
    (
        "Asia/Seoul",
        (1988, 5, 15, 10, 0),
        "1988-05-15T00:00:00Z",
        32400,
        3600,
    ),
    (
        "Asia/Seoul",
        (1955, 6, 15, 12, 0),
        "1955-06-15T02:30:00Z",
        30600,
        3600,
    ),
    (
        "Asia/Seoul",
        (1900, 1, 1, 12, 0),
        "1900-01-01T03:32:08Z",
        30472,
        0,
    ),
    (
        "Asia/Seoul",
        (2026, 12, 15, 12, 0),
        "2026-12-15T03:00:00Z",
        32400,
        0,
    ),
    (
        "Asia/Shanghai",
        (1900, 1, 1, 12, 0),
        "1900-01-01T03:54:17Z",
        29143,
        0,
    ),
    (
        "Europe/London",
        (1941, 7, 1, 12, 0),
        "1941-07-01T10:00:00Z",
        0,
        7200,
    ),
];

fn naive((year, month, day, hour, minute): Local) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, month, day)
        .and_then(|d| d.and_hms_opt(hour, minute, 0))
        .expect("valid local time")
}

fn birth(zone: &str, (year, month, day, hour, minute): Local) -> BirthInfo {
    BirthInfo::solar(year, month, day, hour, minute).with_timezone(zone)
}

fn utc(text: &str) -> DateTime<Utc> {
    text.parse().expect("RFC 3339")
}

#[test]
fn the_data_is_tzdata_2026f_with_every_zone_name() {
    assert_eq!(IANA_TZDB_VERSION, "2026f");
    assert_eq!(TZ_VARIANTS.len(), 597);
}

#[test]
fn local_times_convert_to_the_reference_instants() {
    for (zone, local, expected, standard, summer) in CONVERSIONS {
        let info = birth(zone, local);
        assert_eq!(info.to_utc().unwrap(), utc(expected), "{zone} {local:?}");

        let tz: Tz = info.time_zone().unwrap();
        let time = tz.from_local_datetime(&naive(local)).earliest().unwrap();
        let offset = time.offset();
        assert_eq!(
            (
                offset.base_utc_offset().num_seconds(),
                offset.dst_offset().num_seconds()
            ),
            (standard, summer),
            "{zone} {local:?}"
        );
        assert_eq!(info.is_dst(), summer > 0, "{zone} {local:?}");

        let (year, month, day, hour, minute) = local;
        // 240 seconds of offset are one degree.
        let meridian = standard_meridian_from_tz_for(zone, year, month, day, hour, minute);
        assert!(
            (meridian - standard as f64 / 240.0).abs() < 1e-9,
            "{zone} {local:?}: {meridian}"
        );
    }
}

#[test]
fn skipped_and_repeated_local_times_keep_their_rules() {
    let zone = "America/New_York";
    // Skipped: advanced by one hour. Repeated: the earlier (summer time) instant.
    for (local, expected) in [
        ((2024, 3, 10, 2, 30), "2024-03-10T07:30:00Z"),
        ((2024, 11, 3, 1, 30), "2024-11-03T05:30:00Z"),
    ] {
        assert_eq!(birth(zone, local).to_utc().unwrap(), utc(expected));
    }
}

#[cfg(feature = "chrono-tz-compat")]
#[test]
fn every_chrono_tz_name_parses_and_the_deprecated_accessor_still_works() {
    for zone in chrono_tz::TZ_VARIANTS {
        assert!(zone.name().parse::<Tz>().is_ok(), "{}", zone.name());
    }
    #[allow(deprecated)]
    let zone = birth("Europe/Dublin", (2000, 1, 15, 10, 30))
        .parse_timezone()
        .unwrap();
    assert_eq!(zone, chrono_tz::Europe::Dublin);
}
