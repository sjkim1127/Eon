//! 旺相休囚 of the stars, doors and palaces of a plate, and the 十二長生 of its stems, all
//! against the month branch of the plate.
//!
//! - **Stars** use the rule of 《煙波釣叟歌》 (九星休旺): 與我同行即為相, 我生之月誠為旺,
//!   廢於父母休於財, 囚於鬼兮. A star is 相 in a month of its own element, 旺 in a month it
//!   generates, 廢 in a month that generates it, 休 in a month it controls and 囚 in a month
//!   that controls it.
//! - **Doors and palaces** use the seasonal rule of the five elements (《淮南子·墜形訓》;
//!   蕭吉《五行大義》 論四時休王): the element of the month is 旺, the one it generates 相, the
//!   one that generates it 休, the one that controls it 囚 and the one it controls 死. Some
//!   lineages rate the doors by the eight 節 instead; that variant is not computed.
//! - **Stems** take the twelve life stages (十二長生, yang stems forward and yin stems backward)
//!   on each branch of their palace. The centre has no branch.

use crate::core::elements::{Door, Palace, Star};
use crate::core::QimenPan;
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::element::{Element, ElementRelation};
use eon_saju::core::stem::HeavenlyStem;
use eon_saju::core::twelve_stages::calculate_twelve_stage;
use eon_saju::TwelveStage;
use serde::{Deserialize, Serialize};

/// Phase of a star (九星休旺 of the 煙波釣叟歌).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarPhase {
    /// 旺
    Wang,
    /// 相
    Xiang,
    /// 休
    Xiu,
    /// 囚
    Qiu,
    /// 廢
    Fei,
}

impl StarPhase {
    /// The phase of a star of `element` in the month of `month_branch`.
    pub fn of(element: Element, month_branch: EarthlyBranch) -> Self {
        use ElementRelation as R;
        match element.relation_to(month_branch.element()) {
            R::Same => Self::Xiang,
            R::Generates => Self::Wang,
            R::GeneratedBy => Self::Fei,
            R::Controls => Self::Xiu,
            R::ControlledBy => Self::Qiu,
        }
    }

    pub fn hanja(&self) -> &'static str {
        match self {
            Self::Wang => "旺",
            Self::Xiang => "相",
            Self::Xiu => "休",
            Self::Qiu => "囚",
            Self::Fei => "廢",
        }
    }
}

/// Seasonal phase of an element (旺相休囚死), used for doors and palaces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementPhase {
    /// 旺
    #[default]
    Wang,
    /// 相
    Xiang,
    /// 休
    Xiu,
    /// 囚
    Qiu,
    /// 死
    Si,
}

impl ElementPhase {
    /// The phase of `element` in the month of `month_branch`.
    pub fn of(element: Element, month_branch: EarthlyBranch) -> Self {
        use ElementRelation as R;
        match month_branch.element().relation_to(element) {
            R::Same => Self::Wang,
            R::Generates => Self::Xiang,
            R::GeneratedBy => Self::Xiu,
            R::ControlledBy => Self::Qiu,
            R::Controls => Self::Si,
        }
    }

    pub fn hanja(&self) -> &'static str {
        match self {
            Self::Wang => "旺",
            Self::Xiang => "相",
            Self::Xiu => "休",
            Self::Qiu => "囚",
            Self::Si => "死",
        }
    }
}

impl Palace {
    /// Element of the palace's trigram.
    pub fn element(&self) -> Element {
        match self {
            Palace::Kan1 => Element::Water,
            Palace::Kun2 | Palace::Center5 | Palace::Gen8 => Element::Earth,
            Palace::Zhen3 | Palace::Xun4 => Element::Wood,
            Palace::Qian6 | Palace::Dui7 => Element::Metal,
            Palace::Li9 => Element::Fire,
        }
    }

    /// The earthly branches of the palace; the centre has none.
    pub fn branches(&self) -> &'static [EarthlyBranch] {
        use EarthlyBranch as B;
        match self {
            Palace::Kan1 => &[B::Zi],
            Palace::Kun2 => &[B::Wei, B::Shen],
            Palace::Zhen3 => &[B::Mao],
            Palace::Xun4 => &[B::Chen, B::Si],
            Palace::Center5 => &[],
            Palace::Qian6 => &[B::Xu, B::Hai],
            Palace::Dui7 => &[B::You],
            Palace::Gen8 => &[B::Chou, B::Yin],
            Palace::Li9 => &[B::Wu],
        }
    }
}

impl Door {
    pub fn element(&self) -> Element {
        match self {
            Door::Xiu => Element::Water,
            Door::Sheng | Door::Si => Element::Earth,
            Door::Shang | Door::Du => Element::Wood,
            Door::Jing => Element::Fire,
            Door::Jing2 | Door::Kai => Element::Metal,
        }
    }
}

impl Star {
    pub fn element(&self) -> Element {
        match self {
            Star::Peng => Element::Water,
            Star::Rui | Star::Ren | Star::Qin => Element::Earth,
            Star::Chong | Star::Fu => Element::Wood,
            Star::Xin | Star::Zhu => Element::Metal,
            Star::Ying => Element::Fire,
        }
    }
}

/// The life stage of a stem on one branch of its palace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StemStage {
    pub stem: HeavenlyStem,
    pub branch: EarthlyBranch,
    pub stage: TwelveStage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PalaceStrength {
    pub palace: Palace,
    pub palace_phase: ElementPhase,
    pub door_phase: Option<ElementPhase>,
    pub star_phase: Option<StarPhase>,
    /// 天禽, where it rides with 天芮
    pub lodged_star_phase: Option<StarPhase>,
    /// Heaven plate stems, a lodged centre stem included
    pub heaven_stem_stages: Vec<StemStage>,
    /// Earth plate stems, a lodged centre stem included
    pub earth_stem_stages: Vec<StemStage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenStrength {
    /// The month branch everything is measured against
    pub month_branch: EarthlyBranch,
    pub palaces: Vec<PalaceStrength>,
}

impl Default for QimenStrength {
    fn default() -> Self {
        Self {
            month_branch: EarthlyBranch::Zi,
            palaces: Vec::new(),
        }
    }
}

impl QimenStrength {
    pub fn of(pan: &QimenPan) -> Self {
        let month = pan.month_pillar.branch;
        let palaces = pan
            .palaces
            .iter()
            .map(|state| {
                let stages = |stems: [Option<HeavenlyStem>; 2]| {
                    stems
                        .into_iter()
                        .flatten()
                        .flat_map(|stem| {
                            state
                                .palace
                                .branches()
                                .iter()
                                .map(move |&branch| StemStage {
                                    stem,
                                    branch,
                                    stage: calculate_twelve_stage(stem, branch),
                                })
                        })
                        .collect()
                };
                PalaceStrength {
                    palace: state.palace,
                    palace_phase: ElementPhase::of(state.palace.element(), month),
                    door_phase: state.door.map(|d| ElementPhase::of(d.element(), month)),
                    star_phase: state.star.map(|s| StarPhase::of(s.element(), month)),
                    lodged_star_phase: state.lodged_star.map(|s| StarPhase::of(s.element(), month)),
                    heaven_stem_stages: stages([state.heaven_stem, state.lodged_heaven_stem]),
                    earth_stem_stages: stages([state.earth_stem, state.lodged_earth_stem]),
                }
            })
            .collect();
        Self {
            month_branch: month,
            palaces,
        }
    }
}
