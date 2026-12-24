//! 天地盤, the placement of the generals and the hidden stems (遁干).

use eon_saju::{EarthlyBranch, GanZi, HeavenlyStem};
use serde::{Deserialize, Serialize};

use crate::core::{noblemen, shift, xun_head, General, LiurenOptions, NoblemanTime};

/// One ground branch with what rides on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatePosition {
    pub ground: EarthlyBranch,
    pub heaven: EarthlyBranch,
    /// The general riding the heaven branch.
    pub general: General,
    /// The 遁干 of the heaven branch; `None` for the two void branches.
    pub hidden_stem: Option<HeavenlyStem>,
}

/// Where the 貴人 stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Nobleman {
    /// The heaven branch 貴人 rides.
    pub branch: EarthlyBranch,
    /// The ground below it.
    pub ground: EarthlyBranch,
    /// Whether the night 貴人 is used.
    pub night: bool,
    /// Whether the generals run forward (順) along the heaven branches.
    pub forward: bool,
}

/// The board in the form the other modules read it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plate {
    /// `(month general - hour branch) mod 12`.
    pub offset: i32,
    pub nobleman: Nobleman,
    head: EarthlyBranch,
}

impl Plate {
    pub fn new(
        day: GanZi,
        hour: EarthlyBranch,
        month_general: EarthlyBranch,
        options: LiurenOptions,
    ) -> Self {
        let offset = (i32::from(month_general.index()) - i32::from(hour.index())).rem_euclid(12);
        let night = match options.nobleman_time {
            NoblemanTime::ByHourBranch => !(3..=8).contains(&hour.index()),
            NoblemanTime::Day => false,
            NoblemanTime::Night => true,
        };
        let (by_day, by_night) = noblemen(day.stem, options.nobleman_table);
        let branch = if night { by_night } else { by_day };
        let ground = shift(branch, -offset);
        // 順 over 亥子丑寅卯辰, 逆 over 巳午未申酉戌.
        let forward = matches!(ground.index(), 11 | 0..=4);
        Self {
            offset,
            nobleman: Nobleman {
                branch,
                ground,
                night,
                forward,
            },
            head: xun_head(day),
        }
    }

    /// The heaven branch riding on `ground`.
    pub fn heaven(&self, ground: EarthlyBranch) -> EarthlyBranch {
        shift(ground, self.offset)
    }

    /// The ground below the heaven branch `heaven`.
    pub fn under(&self, heaven: EarthlyBranch) -> EarthlyBranch {
        shift(heaven, -self.offset)
    }

    /// The general riding the heaven branch `heaven`.
    pub fn general(&self, heaven: EarthlyBranch) -> General {
        let from = i32::from(self.nobleman.branch.index());
        let to = i32::from(heaven.index());
        let steps = if self.nobleman.forward {
            to - from
        } else {
            from - to
        };
        General::ALL[steps.rem_euclid(12) as usize]
    }

    pub fn hidden_stem(&self, branch: EarthlyBranch) -> Option<HeavenlyStem> {
        let i = (i32::from(branch.index()) - i32::from(self.head.index())).rem_euclid(12);
        (i < 10).then(|| HeavenlyStem::from_index(i))
    }

    pub fn positions(&self) -> [PlatePosition; 12] {
        EarthlyBranch::ALL.map(|ground| {
            let heaven = self.heaven(ground);
            PlatePosition {
                ground,
                heaven,
                general: self.general(heaven),
                hidden_stem: self.hidden_stem(heaven),
            }
        })
    }
}
