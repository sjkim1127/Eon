//! Simple five-element and ten-god distribution of the visible eight characters.
//!
//! Each Heavenly Stem and Earthly Branch of the chart counts equally (one unit).
//! Branches are classified by their primary stem for the ten-god breakdown and by
//! their own element for the five-element breakdown. No positional weights,
//! seasonal corrections or transformation bonuses are applied.

use crate::core::pillars::FourPillars;
use crate::core::ten_gods::TenGod;

/// Five-element percentages of the visible chart characters, in [`Element`] index order.
pub fn element_percentages(pillars: &FourPillars) -> [f32; 5] {
    let mut counts = [0.0f32; 5];
    let mut total = 0.0f32;

    for stem in visible_stems(pillars) {
        counts[stem.element().index() as usize] += 1.0;
        total += 1.0;
    }
    for branch in visible_branches(pillars) {
        counts[branch.element().index() as usize] += 1.0;
        total += 1.0;
    }

    let mut percentages = [0.0f32; 5];
    if total > 0.0 {
        for (slot, count) in percentages.iter_mut().zip(counts.iter()) {
            *slot = count / total * 100.0;
        }
    }
    percentages
}

/// Ten-god percentages of the visible chart characters, in [`TenGod::ALL`] order.
pub fn ten_god_percentages(pillars: &FourPillars) -> [f32; 10] {
    let day_master = pillars.day_master();
    let mut counts = [0.0f32; 10];
    let mut total = 0.0f32;

    for stem in visible_stems(pillars) {
        counts[TenGod::from_stems(day_master, stem).index()] += 1.0;
        total += 1.0;
    }
    for branch in visible_branches(pillars) {
        counts[TenGod::from_stems(day_master, branch.primary_stem()).index()] += 1.0;
        total += 1.0;
    }

    let mut percentages = [0.0f32; 10];
    if total > 0.0 {
        for (slot, count) in percentages.iter_mut().zip(counts.iter()) {
            *slot = count / total * 100.0;
        }
    }
    percentages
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
) -> impl Iterator<Item = crate::core::branch::EarthlyBranch> {
    [
        Some(pillars.year.branch),
        Some(pillars.month.branch),
        Some(pillars.day.branch),
        pillars.hour.map(|h| h.branch),
    ]
    .into_iter()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pillars::SajuInput;

    #[test]
    fn visible_distribution_sums_to_one_hundred() {
        let pillars = FourPillars::calculate(&SajuInput::new_solar(1990, 5, 15, 10, 30)).unwrap();
        let elements = element_percentages(&pillars);
        assert!((elements.iter().sum::<f32>() - 100.0).abs() < 1e-3);
        let gods = ten_god_percentages(&pillars);
        assert!((gods.iter().sum::<f32>() - 100.0).abs() < 1e-3);
    }

    #[test]
    fn unknown_time_uses_six_characters() {
        let pillars = FourPillars::calculate(
            &SajuInput::new_solar(1990, 5, 15, 12, 0).with_unknown_time(true),
        )
        .unwrap();
        let percentages = element_percentages(&pillars);
        // Six characters give increments of 100/6 percent.
        assert!(percentages
            .iter()
            .all(|p| (p * 6.0 - (p * 6.0).round()).abs() < 1e-3));
    }
}
