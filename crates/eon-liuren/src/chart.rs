//! The cast: input, chart and [`cast`].

use eon_saju::{EarthlyBranch, ElementRelation, GanZi, HeavenlyStem};
use serde::{Deserialize, Serialize};

use crate::core::{named_enum, shift, xun_head, General, LiurenOptions, SeasonalState};
use crate::lessons::{four_lessons, Lesson};
use crate::plate::{Nobleman, Plate, PlatePosition};
use crate::stars::{stars, Star};
use crate::tags::{tags, Board, Tag};
use crate::transmissions::{select, Method, Pattern};

/// What fixes a board. The day is always a pair of the sixty cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "UncheckedInput")]
pub struct CastInput {
    day: GanZi,
    hour: EarthlyBranch,
    month_general: EarthlyBranch,
    month: EarthlyBranch,
    options: LiurenOptions,
}

/// The fields of a [`CastInput`] before the day is checked.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UncheckedInput {
    day: GanZi,
    hour: EarthlyBranch,
    month_general: EarthlyBranch,
    month: EarthlyBranch,
    #[serde(default)]
    options: LiurenOptions,
}

impl TryFrom<UncheckedInput> for CastInput {
    type Error = &'static str;

    fn try_from(raw: UncheckedInput) -> Result<Self, Self::Error> {
        Self::new(raw.day, raw.hour, raw.month_general, raw.month)
            .map(|input| input.with_options(raw.options))
            .ok_or("the day stem and branch are not a pair of the sixty cycle")
    }
}

impl CastInput {
    /// `None` for a stem and branch pair outside the sixty cycle.
    pub fn new(
        day: GanZi,
        hour: EarthlyBranch,
        month_general: EarthlyBranch,
        month: EarthlyBranch,
    ) -> Option<Self> {
        (day.stem.index() % 2 == day.branch.index() % 2).then_some(Self {
            day,
            hour,
            month_general,
            month,
            options: LiurenOptions::default(),
        })
    }

    pub fn with_options(self, options: LiurenOptions) -> Self {
        Self { options, ..self }
    }
}

named_enum! {
    /// The relation of a transmission to the day stem (六親).
    SixKin {
        #[default]
        Parent => "父母",
        Child => "子孫",
        Official => "官鬼",
        Wealth => "妻財",
        Sibling => "兄弟",
    }
}

/// One of the three transmissions (初傳, 中傳, 末傳).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transmission {
    pub branch: EarthlyBranch,
    pub general: General,
    /// `None` when the branch is void.
    pub hidden_stem: Option<HeavenlyStem>,
    pub kin: SixKin,
    pub state: SeasonalState,
    pub void: bool,
}

/// A cast board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiurenChart {
    pub day: GanZi,
    pub hour: EarthlyBranch,
    pub month: EarthlyBranch,
    pub month_general: EarthlyBranch,
    /// Seasonal strength of the day stem.
    pub day_stem_state: SeasonalState,
    /// Seasonal strength of the day branch.
    pub day_branch_state: SeasonalState,
    pub nobleman: Nobleman,
    /// One entry per ground branch, 子 to 亥.
    pub plate: [PlatePosition; 12],
    /// The four lessons, first to fourth.
    pub lessons: [Lesson; 4],
    pub method: Method,
    pub pattern: Pattern,
    /// 杜傳.
    pub blocked_transmission: bool,
    /// 初, 中 and 末.
    pub transmissions: [Transmission; 3],
    pub tags: Vec<Tag>,
    pub stars: Vec<Star>,
    pub void_branches: [EarthlyBranch; 2],
}

/// Casts the board. Pure and total: every [`CastInput`] has one.
pub fn cast(input: &CastInput) -> LiurenChart {
    let CastInput {
        day,
        hour,
        month_general,
        month,
        options,
    } = *input;
    let plate = Plate::new(day, hour, month_general, options);
    let lessons = four_lessons(&plate, day);
    let selection = select(&plate, day, &lessons, options.she_hai);
    let tags = tags(&Board {
        day,
        hour,
        month,
        plate: &plate,
        lessons: &lessons,
        selection: &selection,
    });
    let transmissions = selection.branches.map(|branch| {
        let kin = match day.stem.element().relation_to(branch.element()) {
            ElementRelation::Same => SixKin::Sibling,
            ElementRelation::Generates => SixKin::Child,
            ElementRelation::GeneratedBy => SixKin::Parent,
            ElementRelation::Controls => SixKin::Wealth,
            ElementRelation::ControlledBy => SixKin::Official,
        };
        let hidden_stem = plate.hidden_stem(branch);
        Transmission {
            branch,
            general: plate.general(branch),
            hidden_stem,
            kin,
            state: SeasonalState::of(branch.element(), month),
            void: hidden_stem.is_none(),
        }
    });
    let head = xun_head(day);

    LiurenChart {
        day,
        hour,
        month,
        month_general,
        day_stem_state: SeasonalState::of(day.stem.element(), month),
        day_branch_state: SeasonalState::of(day.branch.element(), month),
        nobleman: plate.nobleman,
        plate: plate.positions(),
        lessons,
        method: selection.method,
        pattern: selection.pattern,
        blocked_transmission: selection.blocked,
        transmissions,
        tags,
        stars: stars(day, month),
        void_branches: [shift(head, 10), shift(head, 11)],
    }
}
