//! 四課 and the relation of each upper to its lower.

use eon_saju::{EarthlyBranch, Element, ElementRelation, GanZi, HeavenlyStem};
use serde::{Deserialize, Serialize};

use crate::core::{lodge, named_enum, General};
use crate::plate::Plate;

/// What a lesson's upper rides on: the day stem in lesson 1, a branch otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LowerPosition {
    Stem(HeavenlyStem),
    Branch(EarthlyBranch),
}

impl LowerPosition {
    pub const fn hanja(self) -> &'static str {
        match self {
            Self::Stem(s) => s.hanja(),
            Self::Branch(b) => b.hanja(),
        }
    }

    pub const fn element(self) -> Element {
        match self {
            Self::Stem(s) => s.element(),
            Self::Branch(b) => b.element(),
        }
    }
}

named_enum! {
    /// The relation between the upper and the lower of a lesson.
    LessonRelation {
        /// 剋: the upper controls the lower.
        #[default]
        UpperControls => "上剋下",
        /// 賊: the lower controls the upper.
        LowerControls => "下賊上",
        UpperGenerates => "上生下",
        LowerGenerates => "下生上",
        Same => "比和",
    }
}

/// One of the four lessons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub upper: EarthlyBranch,
    pub lower: LowerPosition,
    /// The ground position of the lower (the lodging branch in lesson 1).
    pub ground: EarthlyBranch,
    /// The general riding the upper.
    pub general: General,
    pub relation: LessonRelation,
}

fn lesson(plate: &Plate, lower: LowerPosition, ground: EarthlyBranch) -> Lesson {
    let upper = plate.heaven(ground);
    let relation = match upper.element().relation_to(lower.element()) {
        ElementRelation::Same => LessonRelation::Same,
        ElementRelation::Controls => LessonRelation::UpperControls,
        ElementRelation::ControlledBy => LessonRelation::LowerControls,
        ElementRelation::Generates => LessonRelation::UpperGenerates,
        ElementRelation::GeneratedBy => LessonRelation::LowerGenerates,
    };
    Lesson {
        upper,
        lower,
        ground,
        general: plate.general(upper),
        relation,
    }
}

pub(crate) fn four_lessons(plate: &Plate, day: GanZi) -> [Lesson; 4] {
    let branch = |b: EarthlyBranch| lesson(plate, LowerPosition::Branch(b), b);
    let first = lesson(plate, LowerPosition::Stem(day.stem), lodge(day.stem));
    let third = branch(day.branch);
    [first, branch(first.upper), third, branch(third.upper)]
}
