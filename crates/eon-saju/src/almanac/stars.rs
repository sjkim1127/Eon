//! 紫白九星 of the year, month, day and hour.

use serde::{Deserialize, Serialize};

/// One of the nine stars, 一白 to 九紫.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NineStar {
    OneWhite,
    TwoBlack,
    ThreeJade,
    FourGreen,
    FiveYellow,
    SixWhite,
    SevenRed,
    EightWhite,
    NinePurple,
}

impl NineStar {
    const ALL: [NineStar; 9] = [
        Self::OneWhite,
        Self::TwoBlack,
        Self::ThreeJade,
        Self::FourGreen,
        Self::FiveYellow,
        Self::SixWhite,
        Self::SevenRed,
        Self::EightWhite,
        Self::NinePurple,
    ];

    /// The star of a number, taken modulo nine into `1..=9`.
    pub(super) fn from_number(number: i64) -> Self {
        Self::ALL[(number - 1).rem_euclid(9) as usize]
    }

    /// 1 to 9.
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// `一白水`.
    pub const fn hanja(self) -> &'static str {
        [
            "一白水",
            "二黑土",
            "三碧木",
            "四綠木",
            "五黃土",
            "六白金",
            "七赤金",
            "八白土",
            "九紫火",
        ][self as usize]
    }

    /// Number and colour, `一白`.
    pub fn short_hanja(self) -> &'static str {
        // Every name ends in one three-byte element character.
        let name = self.hanja();
        &name[..name.len() - 3]
    }
}

/// The year star of the almanac year `year` (which starts at 立春).
pub(super) fn year_star(year: i32) -> NineStar {
    NineStar::from_number(11 - i64::from(year.rem_euclid(9)))
}

/// The month star: the 寅 month star of the year branch, counted backwards by
/// the month ordinal from 寅.
pub(super) fn month_star(year_branch: u8, month_ordinal: u8) -> NineStar {
    // 子午卯酉 8, 辰戌丑未 5, 寅申巳亥 2.
    let base = [8, 5, 2][usize::from(year_branch % 3)];
    NineStar::from_number(base - i64::from(month_ordinal))
}

/// The day star `days` after the anchor of a winter or summer solstice.
pub(super) fn day_star(winter: bool, days: i64) -> NineStar {
    let n = days.rem_euclid(9);
    NineStar::from_number(if winter { 1 + n } else { 9 - n })
}

/// The hour star: `ascending` between the winter and the summer solstice.
pub(super) fn hour_star(ascending: bool, day_branch: u8, hour_branch: u8) -> NineStar {
    let group = usize::from(day_branch % 3);
    let h = i64::from(hour_branch);
    NineStar::from_number(if ascending {
        [1, 4, 7][group] + h
    } else {
        [9, 6, 3][group] - h
    })
}
