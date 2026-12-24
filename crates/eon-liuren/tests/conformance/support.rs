//! Parsing of the hanja notation used by the data files, and board construction.

use eon_liuren::{cast, CastInput, LiurenChart, LiurenOptions};
use eon_saju::{EarthlyBranch, GanZi, HeavenlyStem};

pub fn stem(c: char) -> HeavenlyStem {
    HeavenlyStem::ALL
        .into_iter()
        .find(|s| s.hanja().starts_with(c))
        .unwrap_or_else(|| panic!("not a stem: {c}"))
}

pub fn branch(c: char) -> EarthlyBranch {
    EarthlyBranch::ALL
        .into_iter()
        .find(|b| b.hanja().starts_with(c))
        .unwrap_or_else(|| panic!("not a branch: {c}"))
}

pub fn branch_str(text: &str) -> EarthlyBranch {
    branch(text.chars().next().expect("empty branch"))
}

pub fn branches(text: &str) -> Vec<EarthlyBranch> {
    text.chars().map(branch).collect()
}

pub fn day(text: &str) -> GanZi {
    let mut chars = text.chars();
    let stem = stem(chars.next().expect("stem"));
    GanZi::new(stem, branch(chars.next().expect("branch")))
}

/// The sixty days in cycle order.
pub fn sixty_days() -> impl Iterator<Item = GanZi> {
    (0..60).map(GanZi::from_index)
}

pub fn board_at(
    day: GanZi,
    hour: EarthlyBranch,
    general: EarthlyBranch,
    month: EarthlyBranch,
    options: LiurenOptions,
) -> LiurenChart {
    let input = CastInput::new(day, hour, general, month).expect("valid day");
    cast(&input.with_options(options))
}

/// The board of `day` at `offset`, cast at the 午 hour (day nobleman) in the 寅 month.
pub fn board(day: GanZi, offset: i32) -> LiurenChart {
    board_with(day, offset, LiurenOptions::default())
}

pub fn board_with(day: GanZi, offset: i32, options: LiurenOptions) -> LiurenChart {
    let hour = EarthlyBranch::Wu;
    let general = EarthlyBranch::from_index(i32::from(hour.index()) + offset);
    board_at(day, hour, general, EarthlyBranch::Yin, options)
}

/// The offset of the board on which `top` rides the lodging of the day stem (干上).
pub fn offset_of(day: GanZi, top: EarthlyBranch) -> i32 {
    (0..12)
        .find(|&offset| board(day, offset).lessons[0].upper == top)
        .expect("every branch rides the lodging on one board")
}

pub fn transmissions(chart: &LiurenChart) -> String {
    chart
        .transmissions
        .iter()
        .map(|t| t.branch.hanja())
        .collect()
}
