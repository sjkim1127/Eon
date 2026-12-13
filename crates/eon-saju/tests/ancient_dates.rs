//! Births back to 3000 BCE (astronomical year -2999).
//!
//! The ephemeris reaches 3100 BCE, so solar terms, the year/month pillars
//! and the major-luck cycles must all compute there. The sexagenary year
//! cycle gives the expected year pillar: index (year - 4) mod 60, counted
//! from 甲子, switching at Lichun.

use eon_core::Gender;
use eon_saju::{EarthlyBranch, FourPillars, HeavenlyStem, SajuInput};

#[test]
fn year_pillar_in_3000_bce_follows_the_sexagenary_cycle() {
    // -2999 → (-3003).rem_euclid(60) = 57 → 辛酉, after Lichun.
    let summer = FourPillars::calculate(&SajuInput::new_solar(-2999, 6, 15, 12, 0)).unwrap();
    assert_eq!(
        (summer.year.stem, summer.year.branch),
        (HeavenlyStem::Xin, EarthlyBranch::You)
    );

    // Mid-January is before Lichun, so the previous year 庚申 applies.
    let winter = FourPillars::calculate(&SajuInput::new_solar(-2999, 1, 15, 12, 0)).unwrap();
    assert_eq!(
        (winter.year.stem, winter.year.branch),
        (HeavenlyStem::Geng, EarthlyBranch::Shen)
    );
}

#[test]
fn major_luck_computes_in_3000_bce() {
    let pillars = FourPillars::calculate(&SajuInput::new_solar(-2999, 6, 15, 12, 0)).unwrap();
    let luck = pillars
        .major_luck(Gender::Female, -2999, 6, 15, 12, 0)
        .unwrap();
    assert!(!luck.cycles.is_empty());
    assert!(luck.start_age <= 10, "start age {}", luck.start_age);
}
