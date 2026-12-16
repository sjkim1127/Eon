//! Two-person Saju compatibility based on classical stem and branch relations.
//!
//! Compares every Heavenly Stem and Earthly Branch of chart A against every stem
//! and branch of chart B using the classical combination, clash, punishment,
//! harm and destruction tables in [`crate::analysis::relationships`].

use crate::analysis::relationships::{
    BranchClash, BranchDestruction, BranchHarm, BranchPunishment, RelationshipAnalysis,
    SeasonalCombination, SixCombination, StemClash, StemCombination, TripleCombination,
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
    pub triple_combinations: Vec<String>,
    pub seasonal_combinations: Vec<String>,
    pub am_combinations: Vec<String>,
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
        let mut am_combinations = Vec::new();
        let mut triple_combinations = Vec::new();
        let mut seasonal_combinations = Vec::new();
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
                for combo in RelationshipAnalysis::check_am_combinations(*a_branch, *b_branch) {
                    am_combinations.push(format!("{a_label} + {b_label}: {}", combo.hangul()));
                }
            }
        }

        // Three-branch patterns are evaluated over the union of both charts' branches,
        // but only reported when both charts contribute at least one required branch.
        let combined_branches: Vec<EarthlyBranch> = a_branches
            .iter()
            .chain(b_branches.iter())
            .map(|(_, branch)| *branch)
            .collect();

        for combo in TripleCombination::check(&combined_branches) {
            let required = combo.branches();
            if let Some(sides) = spanning_sides(&required, &a_branches, &b_branches) {
                triple_combinations.push(format!("{} ({sides})", combo.hangul()));
            }
        }
        for combo in SeasonalCombination::check(&combined_branches) {
            let required = combo.branches();
            if let Some(sides) = spanning_sides(&required, &a_branches, &b_branches) {
                seasonal_combinations.push(format!("{} ({sides})", combo.hangul()));
            }
        }
        if BranchPunishment::check_triple(&combined_branches) {
            if let Some(sides) = spanning_sides(
                &[EarthlyBranch::Yin, EarthlyBranch::Si, EarthlyBranch::Shen],
                &a_branches,
                &b_branches,
            ) {
                branch_punishments.push(format!(
                    "{} ({sides})",
                    BranchPunishment::TriplePunishment.hangul()
                ));
            }
        }
        if BranchPunishment::check_mutual(&combined_branches) {
            if let Some(sides) = spanning_sides(
                &[EarthlyBranch::Chou, EarthlyBranch::Xu, EarthlyBranch::Wei],
                &a_branches,
                &b_branches,
            ) {
                branch_punishments.push(format!(
                    "{} ({sides})",
                    BranchPunishment::MutualPunishment.hangul()
                ));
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
            triple_combinations,
            seasonal_combinations,
            am_combinations,
        }
    }
}

/// Returns the A/B position labels when every required branch is present across the
/// combined charts and both charts contribute at least one required branch.
fn spanning_sides(
    required: &[EarthlyBranch],
    a: &[(String, EarthlyBranch)],
    b: &[(String, EarthlyBranch)],
) -> Option<String> {
    let has_all = |sides: &[(String, EarthlyBranch)]| {
        required
            .iter()
            .all(|branch| sides.iter().any(|(_, candidate)| candidate == branch))
    };
    if has_all(a) || has_all(b) {
        return None;
    }
    if !required.iter().all(|branch| {
        a.iter().any(|(_, candidate)| candidate == branch)
            || b.iter().any(|(_, candidate)| candidate == branch)
    }) {
        return None;
    }
    let a_positions: Vec<&str> = a
        .iter()
        .filter(|(_, branch)| required.contains(branch))
        .map(|(label, _)| label.as_str())
        .collect();
    let b_positions: Vec<&str> = b
        .iter()
        .filter(|(_, branch)| required.contains(branch))
        .map(|(label, _)| label.as_str())
        .collect();
    if a_positions.is_empty() || b_positions.is_empty() {
        return None;
    }
    Some(format!(
        "A: {}; B: {}",
        a_positions.join(", "),
        b_positions.join(", ")
    ))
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

    #[test]
    fn detects_cross_chart_triple_and_seasonal_combinations() {
        // A has Shen/Zi and Yin/Mao; B supplies Chen, completing both patterns across charts.
        let a = pillars(
            (S::Jia, B::Shen),
            (S::Bing, B::Zi),
            (S::Wu, B::Yin),
            Some((S::Geng, B::Mao)),
        );
        let b = pillars(
            (S::Ji, B::Chen),
            (S::Geng, B::Chou),
            (S::Ren, B::Xu),
            Some((S::Jia, B::Wu)),
        );
        let result = SajuCompatibilityAnalysis::analyze(&a, &b);
        assert!(result
            .triple_combinations
            .iter()
            .any(|s| s.contains("Shen-Zi-Chen") && s.contains("A:") && s.contains("B:")));
        assert!(result
            .seasonal_combinations
            .iter()
            .any(|s| s.contains("Yin-Mao-Chen") && s.contains("A:") && s.contains("B:")));
    }

    #[test]
    fn omits_single_chart_triple_combinations() {
        // B has all of Yin-Mao-Chen on its own; it is not a cross-chart seasonal alliance.
        let a = pillars(
            (S::Jia, B::Zi),
            (S::Bing, B::Wu),
            (S::Wu, B::Mao),
            Some((S::Geng, B::You)),
        );
        let b = pillars(
            (S::Ji, B::Yin),
            (S::Geng, B::Mao),
            (S::Ren, B::Chen),
            Some((S::Jia, B::Shen)),
        );
        let result = SajuCompatibilityAnalysis::analyze(&a, &b);
        assert!(!result
            .seasonal_combinations
            .iter()
            .any(|s| s.contains("Yin-Mao-Chen")));
    }

    #[test]
    fn detects_cross_chart_triple_and_mutual_punishments() {
        // A supplies Yin/Si/Chou/Xu; B supplies Shen/Wei, completing both three-branch punishments.
        let a = pillars(
            (S::Jia, B::Yin),
            (S::Bing, B::Si),
            (S::Ji, B::Chou),
            Some((S::Geng, B::Xu)),
        );
        let b = pillars(
            (S::Wu, B::Shen),
            (S::Ren, B::Wei),
            (S::Jia, B::Zi),
            Some((S::Bing, B::Mao)),
        );
        let result = SajuCompatibilityAnalysis::analyze(&a, &b);
        assert!(result
            .branch_punishments
            .iter()
            .any(|s| s.contains("Triple Punishment") && s.contains("A:") && s.contains("B:")));
        assert!(result
            .branch_punishments
            .iter()
            .any(|s| s.contains("Mutual Punishment") && s.contains("A:") && s.contains("B:")));
    }

    #[test]
    fn detects_cross_chart_hidden_stem_combinations() {
        // Wu hides Bing/Ji/Ding; Zi hides Ren/Gui. Ding-Ren (stem combination) is hidden.
        let a = pillars((S::Jia, B::Wu), (S::Bing, B::Wu), (S::Wu, B::Wu), None);
        let b = pillars((S::Ji, B::Zi), (S::Geng, B::Zi), (S::Ren, B::Zi), None);
        let result = SajuCompatibilityAnalysis::analyze(&a, &b);
        assert!(result
            .am_combinations
            .iter()
            .any(|s| { s.contains("Ding-Ren") && s.contains("A_") && s.contains("B_") }));
    }
}
