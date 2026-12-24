use eon_iching::{CastingCalendar, Hexagram};
use eon_saju::{EarthlyBranch, GanZi, HeavenlyStem};

pub fn hex(king_wen: u8) -> Hexagram {
    Hexagram::from_king_wen(king_wen).expect("King Wen number")
}

pub fn branch(c: char) -> EarthlyBranch {
    EarthlyBranch::ALL
        .into_iter()
        .find(|b| b.hanja() == c.to_string())
        .expect("earthly branch")
}

pub fn ganzi(text: &str) -> GanZi {
    let mut chars = text.chars();
    let stem = chars.next().expect("stem").to_string();
    let stem = (0..10)
        .map(HeavenlyStem::from_index)
        .find(|s| s.hanja() == stem)
        .expect("heavenly stem");
    GanZi::new(stem, branch(chars.next().expect("branch")))
}

pub fn calendar(month: &str, day: &str) -> CastingCalendar {
    CastingCalendar {
        month_branch: branch(month.chars().next().expect("month")),
        day: ganzi(day),
    }
}
