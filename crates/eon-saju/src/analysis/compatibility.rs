//! Two-person Saju compatibility based on classical stem and branch relations.
//!
//! Compares every Heavenly Stem and Earthly Branch of chart A against every stem
//! and branch of chart B using the classical combination, clash, punishment,
//! harm and destruction tables in [`crate::analysis::relationships`].

use crate::analysis::relationships::{
    BranchClash, BranchDestruction, BranchHarm, BranchPunishment, SixCombination, StemClash,
    StemCombination,
};
use crate::core::branch::EarthlyBranch;
use crate::core::pillars::FourPillars;
use crate::core::stem::HeavenlyStem;
use serde::{Deserialize, Serialize};

/// Cross-chart relationships between two people's Four Pillars.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SajuCompatibilityAnalysis {
    pub stem_combinations: Vec<String>,
    pub stem_clashes: Vec<String>,
    pub branch_combinations: Vec<String>,
    pub branch_clashes: Vec<String>,
    pub branch_punishments: Vec<String>,
    pub branch_harms: Vec<String>,
    pub branch_destructions: Vec<String>,
}

impl SajuCompatibilityAnalysis {
    pub fn analyze(a: &FourPillars, b: &FourPillars) -> Self {
        let a_stems = labeled_stems(a, "A");
        let b_stems = labeled_stems(b, "B");
        let a_branches = labeled_branches(a, "A");
        let b_branches = labeled_branches(b, "B");

        let mut stem_combinations = Vec::new();
        let mut stem_clashes = Vec::new();
        for (a_label, a_stem) in &a_stems {
            for (b_label, b_stem) in &b_stems {
                if let Some(combo) = StemCombination::check(*a_stem, *b_stem) {
                    stem_combinations.push(format!("{a_label} + {b_label}: {}", combo.hangul()));
                }
                if let Some(clash) = StemClash::check(*a_stem, *b_stem) {
                    stem_clashes.push(format!("{a_label} + {b_label}: {}", clash.hangul()));
                }
            }
        }

        let mut branch_combinations = Vec::new();
        let mut branch_clashes = Vec::new();
        let mut branch_punishments = Vec::new();
        let mut branch_harms = Vec::new();
        let mut branch_destructions = Vec::new();
        for (a_label, a_branch) in &a_branches {
            for (b_label, b_branch) in &b_branches {
                if let Some(combo) = SixCombination::check(*a_branch, *b_branch) {
                    branch_combinations.push(format!("{a_label} + {b_label}: {}", combo.hangul()));
                }
                if let Some(clash) = BranchClash::check(*a_branch, *b_branch) {
                    branch_clashes.push(format!("{a_label} + {b_label}: {}", clash.hangul()));
                }
                if let Some(punishment) = BranchPunishment::check_self(*a_branch, *b_branch) {
                    branch_punishments
                        .push(format!("{a_label} + {b_label}: {}", punishment.hangul()));
                }
                if let Some(harm) = BranchHarm::check(*a_branch, *b_branch) {
                    branch_harms.push(format!("{a_label} + {b_label}: {}", harm.hangul()));
                }
                if let Some(destruction) = BranchDestruction::check(*a_branch, *b_branch) {
                    branch_destructions
                        .push(format!("{a_label} + {b_label}: {}", destruction.hangul()));
                }
            }
        }

        Self {
            stem_combinations,
            stem_clashes,
            branch_combinations,
            branch_clashes,
            branch_punishments,
            branch_harms,
            branch_destructions,
        }
    }
}

fn labeled_stems(pillars: &FourPillars, chart: &str) -> Vec<(String, HeavenlyStem)> {
    let mut out = vec![
        (format!("{chart}_year_stem"), pillars.year.stem),
        (format!("{chart}_month_stem"), pillars.month.stem),
        (format!("{chart}_day_stem"), pillars.day.stem),
    ];
    if let Some(hour) = pillars.hour {
        out.push((format!("{chart}_hour_stem"), hour.stem));
    }
    out
}

fn labeled_branches(pillars: &FourPillars, chart: &str) -> Vec<(String, EarthlyBranch)> {
    let mut out = vec![
        (format!("{chart}_year_branch"), pillars.year.branch),
        (format!("{chart}_month_branch"), pillars.month.branch),
        (format!("{chart}_day_branch"), pillars.day.branch),
    ];
    if let Some(hour) = pillars.hour {
        out.push((format!("{chart}_hour_branch"), hour.branch));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::branch::EarthlyBranch as B;
    use crate::core::ganzi::GanZi;
    use crate::core::pillars::SajuInput;
    use crate::core::stem::HeavenlyStem as S;

    fn pillars(
        year: (HeavenlyStem, EarthlyBranch),
        month: (HeavenlyStem, EarthlyBranch),
        day: (HeavenlyStem, EarthlyBranch),
        hour: Option<(HeavenlyStem, EarthlyBranch)>,
    ) -> FourPillars {
        use chrono::{TimeZone, Utc};
        FourPillars {
            year: GanZi::new(year.0, year.1),
            month: GanZi::new(month.0, month.1),
            day: GanZi::new(day.0, day.1),
            hour: hour.map(|h| GanZi::new(h.0, h.1)),
            birth_time: Utc.with_ymd_and_hms(1990, 1, 1, 12, 0, 0).unwrap(),
            gender: eon_core::Gender::Male,
            raw_input: SajuInput::new_solar(1990, 1, 1, 12, 0),
            supplementary_pillars: Default::default(),
        }
    }

    #[test]
    fn detects_classical_cross_chart_relations_and_is_symmetric() {
        let a = pillars((S::Jia, B::Zi), (S::Bing, B::Yin), (S::Wu, B::Wu), None);
        let b = pillars((S::Ji, B::Chou), (S::Geng, B::Xu), (S::Ren, B::Zi), None);
        let ab = SajuCompatibilityAnalysis::analyze(&a, &b);
        let ba = SajuCompatibilityAnalysis::analyze(&b, &a);

        assert_eq!(ab.stem_combinations.len(), ba.stem_combinations.len());
        assert_eq!(ab.branch_clashes.len(), ba.branch_clashes.len());
        assert!(ab
            .stem_combinations
            .iter()
            .any(|s| s.contains("A_year_stem + B_year_stem") && s.contains("Jia")));
        assert!(ab
            .branch_clashes
            .iter()
            .any(|s| s.contains("Zi") && s.contains("Wu")));
        assert!(ab.branch_combinations.iter().any(|s| s.contains("Chou")));
    }
}
