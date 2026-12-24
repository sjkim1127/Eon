//! Reverse lookup of Zi Wei Dou Shu charts: does a lunar birth slot have the wanted features?
//!
//! Only features that depend on the lunar month, day, year and hour are searchable: the 命宮
//! and 身宮 branches, the 五行局 and the fourteen major stars in the 命宮. None of them
//! depends on gender or on the school option.

use crate::chart::{LeapMonthRule, ZwdsSchool};
use crate::palace::{get_five_elements, get_palace_stem, get_soul_and_body_index};
use crate::stars::place_all_stars_with;
use crate::types::{FiveElementsClass, LunarBirthInfo, ZwdsStar};
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::stem::HeavenlyStem;

/// Wanted chart features; every one that is set must hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChartCriteria {
    /// Branch of the 命宮.
    pub soul_branch: Option<EarthlyBranch>,
    /// Branch of the 身宮.
    pub body_branch: Option<EarthlyBranch>,
    pub bureau: Option<FiveElementsClass>,
    /// Major stars that must all be in the 命宮.
    pub soul_stars: Vec<ZwdsStar>,
}

/// The features of one slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotFeatures {
    pub soul_branch: EarthlyBranch,
    pub body_branch: EarthlyBranch,
    pub bureau: FiveElementsClass,
}

/// Applies the leap-month rule that [`crate::chart::build_chart_with_options`] applies after
/// the lunar conversion.
pub fn apply_leap_month_rule(lunar: &mut LunarBirthInfo, rule: LeapMonthRule) {
    if rule == LeapMonthRule::SplitAtDay15 && lunar.is_leap_month && lunar.day >= 16 {
        lunar.month = (lunar.month % 12) + 1;
    }
}

fn branch_of(palace: usize) -> EarthlyBranch {
    EarthlyBranch::from_index(crate::palace::zwds_idx_to_std_idx(palace) as i32)
}

impl ChartCriteria {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The features of `lunar` when it has all of the wanted ones.
    pub fn matches(&self, lunar: &LunarBirthInfo) -> Option<SlotFeatures> {
        let (soul, body) = get_soul_and_body_index(lunar.month, lunar.time_branch_idx);
        let year_stem = HeavenlyStem::from_index(lunar.year_stem_idx as i32);
        let features = SlotFeatures {
            soul_branch: branch_of(soul),
            body_branch: branch_of(body),
            bureau: get_five_elements(get_palace_stem(year_stem, soul), soul),
        };
        if self.soul_branch.is_some_and(|b| b != features.soul_branch)
            || self.body_branch.is_some_and(|b| b != features.body_branch)
            || self.bureau.is_some_and(|b| b != features.bureau)
        {
            return None;
        }
        if !self.soul_stars.is_empty() {
            let stars = place_all_stars_with(
                lunar,
                features.bureau.value(),
                soul,
                body,
                ZwdsSchool::Standard,
                true,
            );
            if !self.soul_stars.iter().all(|s| stars.get(s) == Some(&soul)) {
                return None;
            }
        }
        Some(features)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::build_chart;
    use eon_core::birth::BirthInfo;

    #[test]
    fn a_built_chart_satisfies_its_own_features() {
        let birth = BirthInfo::solar(2004, 11, 27, 22, 0).with_korea_timezone();
        let chart = build_chart(&birth).unwrap();
        let soul = &chart.palaces[chart.soul_idx];
        let criteria = ChartCriteria {
            soul_branch: Some(branch_of(chart.soul_idx)),
            body_branch: Some(branch_of(chart.body_idx)),
            bureau: Some(chart.five_elements),
            soul_stars: soul
                .stars
                .iter()
                .filter(|s| s.star.is_main_star())
                .map(|s| s.star)
                .collect(),
        };
        let features = criteria.matches(&chart.birth_lunar).expect("matches");
        assert_eq!(features.soul_branch, EarthlyBranch::Zi);

        let other = ChartCriteria {
            soul_branch: Some(EarthlyBranch::Chou),
            ..Default::default()
        };
        assert!(other.matches(&chart.birth_lunar).is_none());
    }
}
