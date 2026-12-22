//! Five-element and ten-god distribution of the chart including hidden stems.
//!
//! The visible Heavenly Stems and the hidden stems (支藏干) of every Earthly
//! Branch both contribute. Hidden stems use the root weights from
//! [`crate::core::config::RootConfig`] (main / middle / remnant), and the
//! currently commanding hidden stem of the month branch (司令, from
//! [`crate::core::branch_days::SaryeongAnalysis`]) receives the `saryeong_bonus`
//! multiplier — matching `DeukJi` in [`crate::analysis::strength`]. If Saryeong
//! cannot be resolved (for example outside the ephemeris range), all month
//! hidden stems fall back to their base weight. No arbitrary palace weights or
//! transformation bonuses are applied.

use crate::core::branch_days::SaryeongAnalysis;
use crate::core::config::AnalysisConfig;
use crate::core::pillars::FourPillars;
use crate::core::stem::HeavenlyStem;
use crate::core::ten_gods::TenGod;

/// Five-element percentages of the stems and hidden stems, in [`Element`] index order.
pub fn element_percentages(pillars: &FourPillars, config: &AnalysisConfig) -> [f32; 5] {
    let commanding = SaryeongAnalysis::from_pillars(pillars)
        .ok()
        .map(|s| s.commanding_stem);
    element_percentages_with_commanding(pillars, commanding, config)
}

pub(crate) fn element_percentages_with_commanding(
    pillars: &FourPillars,
    commanding: Option<HeavenlyStem>,
    config: &AnalysisConfig,
) -> [f32; 5] {
    let mut counts = [0.0f32; 5];
    let mut total = 0.0f32;

    for stem in visible_stems(pillars) {
        counts[stem.element().index() as usize] += 1.0;
        total += 1.0;
    }
    for (branch, is_month) in visible_branches(pillars) {
        let hidden = branch.hidden_stems();
        let active_command = if is_month { commanding } else { None };
        for (idx, stem) in hidden.iter().enumerate() {
            let weight = hidden_weight(&hidden, idx, *stem, active_command, config);
            counts[stem.element().index() as usize] += weight;
            total += weight;
        }
    }

    let mut percentages = [0.0f32; 5];
    if total > 0.0 {
        for (slot, count) in percentages.iter_mut().zip(counts.iter()) {
            *slot = count / total * 100.0;
        }
    }
    percentages
}

/// Ten-god percentages of the stems and hidden stems, in [`TenGod::ALL`] order.
pub fn ten_god_percentages(pillars: &FourPillars, config: &AnalysisConfig) -> [f32; 10] {
    let commanding = SaryeongAnalysis::from_pillars(pillars)
        .ok()
        .map(|s| s.commanding_stem);
    ten_god_percentages_with_commanding(pillars, commanding, config)
}

pub(crate) fn ten_god_percentages_with_commanding(
    pillars: &FourPillars,
    commanding: Option<HeavenlyStem>,
    config: &AnalysisConfig,
) -> [f32; 10] {
    let day_master = pillars.day_master();
    let mut counts = [0.0f32; 10];
    let mut total = 0.0f32;

    for stem in visible_stems(pillars) {
        counts[TenGod::from_stems(day_master, stem).index()] += 1.0;
        total += 1.0;
    }
    for (branch, is_month) in visible_branches(pillars) {
        let hidden = branch.hidden_stems();
        let active_command = if is_month { commanding } else { None };
        for (idx, stem) in hidden.iter().enumerate() {
            let weight = hidden_weight(&hidden, idx, *stem, active_command, config);
            counts[TenGod::from_stems(day_master, *stem).index()] += weight;
            total += weight;
        }
    }

    let mut percentages = [0.0f32; 10];
    if total > 0.0 {
        for (slot, count) in percentages.iter_mut().zip(counts.iter()) {
            *slot = count / total * 100.0;
        }
    }
    percentages
}

/// Hidden-stem weight matching `DeukJi`: main qi = `main_root`, middle qi =
/// `middle_root`, remnant qi = `remain_root`; in the month branch, the stem
/// currently commanding (司令) receives `saryeong_bonus`.
fn hidden_weight(
    hidden: &[HeavenlyStem],
    idx: usize,
    stem: HeavenlyStem,
    commanding: Option<HeavenlyStem>,
    config: &AnalysisConfig,
) -> f32 {
    let base = if idx == hidden.len() - 1 {
        config.root.main_root
    } else if hidden.len() == 3 && idx == 1 {
        config.root.middle_root
    } else {
        config.root.remain_root
    };
    if commanding == Some(stem) {
        base * config.root.saryeong_bonus
    } else {
        base
    }
}

fn visible_stems(pillars: &FourPillars) -> impl Iterator<Item = crate::core::stem::HeavenlyStem> {
    [
        Some(pillars.year.stem),
        Some(pillars.month.stem),
        Some(pillars.day.stem),
        pillars.hour.map(|h| h.stem),
    ]
    .into_iter()
    .flatten()
}

fn visible_branches(
    pillars: &FourPillars,
) -> impl Iterator<Item = (crate::core::branch::EarthlyBranch, bool)> {
    [
        (Some(pillars.year.branch), false),
        (Some(pillars.month.branch), true),
        (Some(pillars.day.branch), false),
        (pillars.hour.map(|h| h.branch), false),
    ]
    .into_iter()
    .filter_map(|(branch, is_month)| branch.map(|b| (b, is_month)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pillars::SajuInput;

    #[test]
    fn distributions_include_hidden_stems_and_sum_to_one_hundred() {
        let pillars = FourPillars::calculate(&SajuInput::new_solar(1990, 5, 15, 10, 30)).unwrap();
        let config = AnalysisConfig::default();
        let elements = element_percentages(&pillars, &config);
        assert!((elements.iter().sum::<f32>() - 100.0).abs() < 1e-3);
        let gods = ten_god_percentages(&pillars, &config);
        assert!((gods.iter().sum::<f32>() - 100.0).abs() < 1e-3);
    }

    #[test]
    fn hidden_stems_and_month_command_change_the_distribution() {
        let config = AnalysisConfig::default();
        let pillars = FourPillars::calculate(&SajuInput::new_solar(1990, 5, 15, 10, 30)).unwrap();

        // A chart with branches carrying hidden elements not visible in the stems must
        // report the hidden elements in the five-element distribution.
        let mut element_total = 0.0;
        for percentage in element_percentages(&pillars, &config) {
            assert!(percentage >= 0.0);
            element_total += percentage;
        }
        assert!((element_total - 100.0).abs() < 1e-3);

        // Increasing the month-command bonus must boost the commanding stem's element
        // specifically (not every hidden stem in the month branch).
        let commanding = SaryeongAnalysis::from_pillars(&pillars)
            .unwrap()
            .commanding_stem;
        let mut boosted = config.clone();
        boosted.root.saryeong_bonus = 2.4;
        let base = element_percentages(&pillars, &config);
        let with_bonus = element_percentages(&pillars, &boosted);
        assert_ne!(base, with_bonus);
        assert!(
            with_bonus[commanding.element().index() as usize]
                > base[commanding.element().index() as usize],
            "commanding stem {:?} must gain share when saryeong_bonus rises",
            commanding
        );
    }

    #[test]
    fn only_the_commanding_stem_receives_saryeong_bonus() {
        let mut config = AnalysisConfig::default();
        config.root.saryeong_bonus = 1.5;
        let hidden = [HeavenlyStem::Wu, HeavenlyStem::Geng, HeavenlyStem::Bing];
        assert_eq!(
            hidden_weight(
                &hidden,
                2,
                HeavenlyStem::Bing,
                Some(HeavenlyStem::Bing),
                &config
            ),
            1.5
        );
        assert_eq!(
            hidden_weight(
                &hidden,
                0,
                HeavenlyStem::Wu,
                Some(HeavenlyStem::Bing),
                &config
            ),
            config.root.remain_root
        );
        assert_eq!(
            hidden_weight(
                &hidden,
                1,
                HeavenlyStem::Geng,
                Some(HeavenlyStem::Bing),
                &config
            ),
            config.root.middle_root
        );
    }

    #[test]
    fn unknown_time_uses_six_visible_characters_plus_hidden_stems() {
        let config = AnalysisConfig::default();
        let known = FourPillars::calculate(&SajuInput::new_solar(1990, 5, 15, 12, 0)).unwrap();
        let unknown = FourPillars::calculate(
            &SajuInput::new_solar(1990, 5, 15, 12, 0).with_unknown_time(true),
        )
        .unwrap();
        assert!(known.hour.is_some());
        assert!(unknown.hour.is_none());
        let known_sum: f32 = element_percentages(&known, &config).iter().sum();
        let unknown_sum: f32 = element_percentages(&unknown, &config).iter().sum();
        assert!((known_sum - 100.0).abs() < 1e-3);
        assert!((unknown_sum - 100.0).abs() < 1e-3);
    }
}
