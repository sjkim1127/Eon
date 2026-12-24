//! 用神: the relative a kind of question looks at, and every line that can stand for it.
//!
//! Source: 增删卜易 用神章 and the chapter of each topic. When several lines match they are
//! all listed; choosing one (兩現) is interpretation and is left to the reader.

use eon_core::Gender;
use serde::{Deserialize, Serialize};

use crate::error::IChingError;
use crate::liuyao::{LiuYaoChart, Relative};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Topic {
    Oneself,
    Parents,
    Siblings,
    Children,
    Spouse,
    Wealth,
    LostProperty,
    Career,
    Exam,
    Documents,
    Residence,
    Travel,
    Illness,
    Medicine,
    Pregnancy,
    Litigation,
}

/// What is looked for: a relative, the 世 line or the 應 line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UseTarget {
    Relative(Relative),
    Subject,
    Object,
}

/// Where the 用神 is taken from, in this order of preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UseSource {
    /// A line of the primary hexagram.
    Visible,
    /// The changed line of a moving line.
    Changed,
    /// The month or day branch (日月).
    Calendar,
    /// 伏神.
    Hidden,
}

/// A relative and the lines of the primary hexagram that carry it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GodLines {
    pub relative: Relative,
    pub positions: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UseSelection {
    pub target: UseTarget,
    pub relative: Relative,
    pub source: UseSource,
    pub visible: Vec<u8>,
    /// Moving lines whose changed line carries the relative.
    pub changed: Vec<u8>,
    pub month: bool,
    pub day: bool,
    pub hidden: Vec<u8>,
    /// Other targets of the topic, with their positions in the primary hexagram.
    pub secondary: Vec<(UseTarget, Vec<u8>)>,
    /// 元神 generates the 用神.
    pub yuan: GodLines,
    /// 忌神 controls the 用神.
    pub ji: GodLines,
    /// 仇神 controls the 元神 and generates the 忌神.
    pub chou: GodLines,
}

/// The primary and secondary targets of a topic. Only [`Topic::Spouse`] uses the gender.
pub fn topic_targets(
    topic: Topic,
    gender: Option<Gender>,
) -> Result<(UseTarget, Vec<UseTarget>), IChingError> {
    use Relative::{Officer, Offspring, Parent, Sibling, Wealth};
    use UseTarget::{Object, Relative as R, Subject};
    Ok(match topic {
        Topic::Oneself => (Subject, vec![]),
        Topic::Parents | Topic::Documents | Topic::Residence => (R(Parent), vec![]),
        Topic::Siblings => (R(Sibling), vec![]),
        Topic::Children | Topic::Medicine | Topic::Pregnancy => (R(Offspring), vec![]),
        Topic::Spouse => match gender.ok_or(IChingError::MissingGender)? {
            Gender::Male => (R(Wealth), vec![Object]),
            Gender::Female => (R(Officer), vec![Object]),
        },
        Topic::Wealth | Topic::LostProperty => (R(Wealth), vec![]),
        Topic::Career | Topic::Exam => (R(Officer), vec![R(Parent)]),
        Topic::Travel => (Subject, vec![Object]),
        Topic::Illness => (Subject, vec![R(Officer)]),
        Topic::Litigation => (Subject, vec![Object, R(Officer)]),
    })
}

fn positions_of(chart: &LiuYaoChart, relative: Relative) -> Vec<u8> {
    chart
        .lines
        .iter()
        .filter(|l| l.relative == relative)
        .map(|l| l.position)
        .collect()
}

fn target_positions(chart: &LiuYaoChart, target: UseTarget) -> Vec<u8> {
    match target {
        UseTarget::Relative(relative) => positions_of(chart, relative),
        UseTarget::Subject => vec![chart.shi],
        UseTarget::Object => vec![chart.ying],
    }
}

/// The relative `step` places along the generating cycle 父母 → 兄弟 → 子孫 → 妻財 → 官鬼.
fn along_cycle(relative: Relative, step: usize) -> Relative {
    let index = Relative::ALL
        .iter()
        .position(|&r| r == relative)
        .unwrap_or_default();
    Relative::ALL[(index + step) % 5]
}

pub fn select_use(chart: &LiuYaoChart, target: UseTarget, secondary: &[UseTarget]) -> UseSelection {
    let visible = target_positions(chart, target);
    let (relative, changed, month, day, hidden) = match target {
        UseTarget::Relative(relative) => {
            let changed = chart
                .lines
                .iter()
                .filter(|l| l.changed.as_ref().is_some_and(|c| c.relative == relative))
                .map(|l| l.position)
                .collect();
            let is_relative = |branch: eon_saju::EarthlyBranch| {
                Relative::of(chart.palace.element(), branch.element()) == relative
            };
            let hidden = chart
                .hidden
                .iter()
                .filter(|h| h.relative == relative)
                .map(|h| h.position)
                .collect();
            (
                relative,
                changed,
                is_relative(chart.calendar.month_branch),
                is_relative(chart.calendar.day.branch),
                hidden,
            )
        }
        // The line itself is the candidate.
        UseTarget::Subject | UseTarget::Object => {
            let line = if target == UseTarget::Subject {
                chart.shi
            } else {
                chart.ying
            };
            let relative = chart.lines[usize::from(line) - 1].relative;
            (relative, Vec::new(), false, false, Vec::new())
        }
    };
    let source = if !visible.is_empty() {
        UseSource::Visible
    } else if !changed.is_empty() {
        UseSource::Changed
    } else if month || day {
        UseSource::Calendar
    } else {
        UseSource::Hidden
    };
    let god = |step: usize| {
        let relative = along_cycle(relative, step);
        GodLines {
            relative,
            positions: positions_of(chart, relative),
        }
    };

    UseSelection {
        target,
        relative,
        source,
        visible,
        changed,
        month,
        day,
        hidden,
        secondary: secondary
            .iter()
            .map(|&t| (t, target_positions(chart, t)))
            .collect(),
        // One step back generates; two steps back controls; two steps on is controlled.
        yuan: god(4),
        ji: god(3),
        chou: god(2),
    }
}
