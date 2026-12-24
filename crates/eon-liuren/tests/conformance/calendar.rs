//! 月將 from the Sun's longitude; it changes at each 中氣.

use chrono::{DateTime, Duration, Utc};
use eon_liuren::{month_general_at, month_general_from_longitude};

use crate::support::branch;

#[test]
fn month_general_follows_the_sign_of_the_sun() {
    for (degrees, general) in [
        (0.0, '戌'),
        (29.999, '戌'),
        (30.0, '酉'),
        (270.0, '丑'),
        (329.999, '子'),
        (330.0, '亥'),
        (359.999, '亥'),
        (360.0, '戌'),
        (-0.001, '亥'),
    ] {
        assert_eq!(
            month_general_from_longitude(degrees),
            branch(general),
            "{degrees}"
        );
    }
}

/// Instants at a fixed UTC+08:00 offset (not `Asia/Shanghai` civil time).
#[test]
fn month_general_changes_at_the_mid_month_terms() {
    for (instant, before, after) in [
        ("2024-02-19T12:13:03+08:00", '子', '亥'),
        ("2024-03-20T11:06:24+08:00", '亥', '戌'),
        ("2024-07-22T15:44:29+08:00", '未', '午'),
        ("2024-12-21T17:20:18+08:00", '寅', '丑'),
        ("2025-01-20T04:00:02+08:00", '丑', '子'),
        ("1990-05-21T15:37:27+08:00", '酉', '申'),
    ] {
        let at = DateTime::parse_from_rfc3339(instant)
            .expect("instant")
            .with_timezone(&Utc);
        let five = Duration::minutes(5);
        assert_eq!(
            month_general_at(at - five).unwrap(),
            branch(before),
            "{instant}"
        );
        assert_eq!(
            month_general_at(at + five).unwrap(),
            branch(after),
            "{instant}"
        );
    }
}
