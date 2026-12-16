//! Dynamic GanZi Calculation Utilities
//!
//! Keeps only the validated day and hour GanZi helpers used by daily/hourly luck.
//! Month and year pillars require exact solar-term boundaries and are computed by
//! [`crate::core::pillars::FourPillars`] (or `MonthlyLuck::try_month_ganzi_at`).

use crate::core::branch::EarthlyBranch;
use crate::core::ganzi::GanZi;
use crate::core::stem::HeavenlyStem;
use chrono::NaiveDate;

/// Calculates the hour GanZi corresponding to a specific hour.
///
/// Uses the Five Rats Seeking Hour (五子遁時法) rule from the day GanZi.
pub fn calculate_hour_ganzi(daily_ganzi: GanZi, hour: u32) -> GanZi {
    let branch = EarthlyBranch::from_hour(hour as u8);
    let zi_stem_idx = (daily_ganzi.stem.index() % 5) * 2;
    let stem = HeavenlyStem::from_index((zi_stem_idx + branch.index()) as i32);
    GanZi::new(stem, branch)
}

/// Day GanZi for a valid Gregorian date; `None` for an invalid calendar date.
pub fn try_day_ganzi(year: i32, month: u32, day: u32) -> Option<GanZi> {
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    let idx = eon_data::manseryuk::get_day_ganzi_index(date);
    Some(GanZi::from_index(idx as i32))
}

/// Legacy infallible day GanZi helper. Prefer [`try_day_ganzi`] for user input;
/// this returns `None`-equivalent Jia-Zi for an invalid date and is kept only for
/// callers that already validate their dates.
pub fn calculate_day_ganzi(year: i32, month: u32, day: u32) -> GanZi {
    try_day_ganzi(year, month, day).unwrap_or_else(|| GanZi::from_index(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_ganzi_valid_and_invalid() {
        assert!(try_day_ganzi(2024, 1, 1).is_some());
        assert!(try_day_ganzi(2024, 2, 30).is_none());
        assert_eq!(
            try_day_ganzi(2024, 1, 1),
            Some(calculate_day_ganzi(2024, 1, 1))
        );
    }

    #[test]
    fn test_hour_ganzi() {
        let day = GanZi::new(HeavenlyStem::Jia, EarthlyBranch::Zi);
        let hour = calculate_hour_ganzi(day, 0);
        assert_eq!(hour.stem, HeavenlyStem::Jia);
        assert_eq!(hour.branch, EarthlyBranch::Zi);

        let hour_noon = calculate_hour_ganzi(day, 12);
        assert_eq!(hour_noon.stem, HeavenlyStem::Geng);
        assert_eq!(hour_noon.branch, EarthlyBranch::Wu);
    }
}
