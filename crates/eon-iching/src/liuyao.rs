//! 六爻 chart: 納甲, 八宮 and 世應, 六親, 六神, 伏神 and the state of each line.
//!
//! Sources: 增删卜易 and 卜筮正宗. Nothing is scored; the interpretive exceptions (旺不為空,
//! 動不為空 and the like) are left to the reader.

use eon_saju::analysis::void::calculate_void_branches;
use eon_saju::{EarthlyBranch, Element, GanZi, HeavenlyStem};
use serde::{Deserialize, Serialize};

use crate::cast::{Cast, LineValue};
use crate::hexagram::{Hexagram, Trigram};

/// What a chart is judged against: the month branch and the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CastingCalendar {
    pub month_branch: EarthlyBranch,
    pub day: GanZi,
}

/// 六親, relative to the element of the palace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Relative {
    Parent,
    Sibling,
    Offspring,
    Wealth,
    Officer,
}

impl Relative {
    pub const ALL: [Relative; 5] = [
        Self::Parent,
        Self::Sibling,
        Self::Offspring,
        Self::Wealth,
        Self::Officer,
    ];

    /// The relative a line of element `line` is to a palace of element `palace`.
    pub fn of(palace: Element, line: Element) -> Self {
        if line == palace {
            Self::Sibling
        } else if line.generates() == palace {
            Self::Parent
        } else if palace.generates() == line {
            Self::Offspring
        } else if palace.controls() == line {
            Self::Wealth
        } else {
            Self::Officer
        }
    }

    pub const fn hanja(self) -> &'static str {
        match self {
            Self::Parent => "父母",
            Self::Sibling => "兄弟",
            Self::Offspring => "子孫",
            Self::Wealth => "妻財",
            Self::Officer => "官鬼",
        }
    }
}

/// 六神, assigned from line 1 upward by the day stem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Spirit {
    AzureDragon,
    VermilionBird,
    HookedArray,
    SoaringSerpent,
    WhiteTiger,
    BlackTortoise,
}

impl Spirit {
    const ALL: [Spirit; 6] = [
        Self::AzureDragon,
        Self::VermilionBird,
        Self::HookedArray,
        Self::SoaringSerpent,
        Self::WhiteTiger,
        Self::BlackTortoise,
    ];

    fn at(day_stem: HeavenlyStem, position: u8) -> Self {
        let first = match day_stem {
            HeavenlyStem::Jia | HeavenlyStem::Yi => 0,
            HeavenlyStem::Bing | HeavenlyStem::Ding => 1,
            HeavenlyStem::Wu => 2,
            HeavenlyStem::Ji => 3,
            HeavenlyStem::Geng | HeavenlyStem::Xin => 4,
            HeavenlyStem::Ren | HeavenlyStem::Gui => 5,
        };
        Self::ALL[(first + usize::from(position) - 1) % 6]
    }

    pub const fn hanja(self) -> &'static str {
        match self {
            Self::AzureDragon => "青龍",
            Self::VermilionBird => "朱雀",
            Self::HookedArray => "勾陳",
            Self::SoaringSerpent => "螣蛇",
            Self::WhiteTiger => "白虎",
            Self::BlackTortoise => "玄武",
        }
    }
}

/// Place of a hexagram within its palace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Generation {
    Pure,
    First,
    Second,
    Third,
    Fourth,
    Fifth,
    WanderingSoul,
    ReturningSoul,
}

impl Generation {
    const ALL: [Generation; 8] = [
        Self::Pure,
        Self::First,
        Self::Second,
        Self::Third,
        Self::Fourth,
        Self::Fifth,
        Self::WanderingSoul,
        Self::ReturningSoul,
    ];

    /// The lines of the pure hexagram that are flipped, as bits.
    const fn flipped(self) -> u8 {
        match self {
            Self::Pure => 0,
            Self::First => 0b00_0001,
            Self::Second => 0b00_0011,
            Self::Third => 0b00_0111,
            Self::Fourth => 0b00_1111,
            Self::Fifth => 0b01_1111,
            Self::WanderingSoul => 0b01_0111,
            Self::ReturningSoul => 0b01_0000,
        }
    }

    /// The 世 line.
    pub const fn shi(self) -> u8 {
        match self {
            Self::Pure => 6,
            Self::First => 1,
            Self::Second => 2,
            Self::Third | Self::ReturningSoul => 3,
            Self::Fourth | Self::WanderingSoul => 4,
            Self::Fifth => 5,
        }
    }

    /// The 應 line, three away from 世.
    pub const fn ying(self) -> u8 {
        (self.shi() + 2) % 6 + 1
    }

    pub const fn hanja(self) -> &'static str {
        match self {
            Self::Pure => "本宮",
            Self::First => "一世",
            Self::Second => "二世",
            Self::Third => "三世",
            Self::Fourth => "四世",
            Self::Fifth => "五世",
            Self::WanderingSoul => "遊魂",
            Self::ReturningSoul => "歸魂",
        }
    }
}

/// 旺相休囚死 of a line element in the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SeasonState {
    /// 旺
    Prosperous,
    /// 相
    Supported,
    /// 休
    Resting,
    /// 囚
    Trapped,
    /// 死
    Dead,
}

impl SeasonState {
    fn of(line: Element, month: Element) -> Self {
        if line == month {
            Self::Prosperous
        } else if month.generates() == line {
            Self::Supported
        } else if line.generates() == month {
            Self::Resting
        } else if line.controls() == month {
            Self::Trapped
        } else {
            Self::Dead
        }
    }

    pub const fn hanja(self) -> &'static str {
        match self {
            Self::Prosperous => "旺",
            Self::Supported => "相",
            Self::Resting => "休",
            Self::Trapped => "囚",
            Self::Dead => "死",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    /// 世
    Subject,
    /// 應
    Object,
}

/// Why a day-clashed static line counts as strong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ClashBasis {
    /// 旺 or 相 in the month.
    MonthState,
    /// 餘氣 in the month.
    ResidualQi,
    /// The day branch has the element of the line.
    DaySameElement,
    /// A moving line generates the line.
    MovingSupport { line: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ClashEffect {
    /// 暗動
    HiddenMovement { basis: Vec<ClashBasis> },
    /// 日破
    DayBreak,
}

/// What a moving line turns into, relative to itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeTag {
    /// 化進神
    Advance,
    /// 化退神
    Retreat,
    /// 回頭生
    ReturnGenerate,
    /// 回頭剋
    ReturnControl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedLine {
    pub najia: GanZi,
    pub element: Element,
    /// Taken against the palace of the primary hexagram.
    pub relative: Relative,
    pub tags: Vec<ChangeTag>,
    pub void: bool,
    pub month_break: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YaoLine {
    pub position: u8,
    pub value: LineValue,
    pub najia: GanZi,
    pub element: Element,
    pub relative: Relative,
    pub spirit: Spirit,
    pub role: Option<Role>,
    pub season: SeasonState,
    pub residual_qi: bool,
    pub void: bool,
    pub month_break: bool,
    pub on_month: bool,
    pub on_day: bool,
    pub day_clash: bool,
    /// Set only for a static line that the day clashes.
    pub clash_effect: Option<ClashEffect>,
    /// Set only for a moving line.
    pub changed: Option<ChangedLine>,
}

/// 伏神: a relative missing from the hexagram, taken from the pure hexagram of the palace.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HiddenSpirit {
    pub position: u8,
    pub relative: Relative,
    pub najia: GanZi,
    pub element: Element,
    /// 飛神: the visible line it hides under.
    pub flying: GanZi,
    pub season: SeasonState,
    pub void: bool,
    pub month_break: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiuYaoChart {
    pub calendar: CastingCalendar,
    pub primary: Hexagram,
    pub changed: Option<Hexagram>,
    pub palace: Trigram,
    pub generation: Generation,
    pub shi: u8,
    pub ying: u8,
    pub void_branches: [EarthlyBranch; 2],
    pub lines: [YaoLine; 6],
    pub hidden: Vec<HiddenSpirit>,
}

/// The palace (八宮) of a hexagram and its place within it.
pub fn palace_of(hexagram: Hexagram) -> (Trigram, Generation) {
    for palace in Trigram::ALL {
        let pure = Hexagram::new(palace, palace).bits();
        for generation in Generation::ALL {
            if pure ^ generation.flipped() == hexagram.bits() {
                return (palace, generation);
            }
        }
    }
    unreachable!("the eight palaces hold all 64 hexagrams")
}

/// 納甲 of one trigram: its stem and three branches, as the lower or the upper trigram.
fn najia_of(trigram: Trigram, upper: bool) -> (HeavenlyStem, [EarthlyBranch; 3]) {
    use EarthlyBranch::{Chen, Chou, Hai, Mao, Shen, Si, Wei, Wu, Xu, Yin, You, Zi};
    use HeavenlyStem as S;
    let (inner, outer, low, high) = match trigram {
        Trigram::Qian => (S::Jia, S::Ren, [Zi, Yin, Chen], [Wu, Shen, Xu]),
        Trigram::Kan => (S::Wu, S::Wu, [Yin, Chen, Wu], [Shen, Xu, Zi]),
        Trigram::Gen => (S::Bing, S::Bing, [Chen, Wu, Shen], [Xu, Zi, Yin]),
        Trigram::Zhen => (S::Geng, S::Geng, [Zi, Yin, Chen], [Wu, Shen, Xu]),
        Trigram::Xun => (S::Xin, S::Xin, [Chou, Hai, You], [Wei, Si, Mao]),
        Trigram::Li => (S::Ji, S::Ji, [Mao, Chou, Hai], [You, Wei, Si]),
        Trigram::Kun => (S::Yi, S::Gui, [Wei, Si, Mao], [Chou, Hai, You]),
        Trigram::Dui => (S::Ding, S::Ding, [Si, Mao, Chou], [Hai, You, Wei]),
    };
    if upper {
        (outer, high)
    } else {
        (inner, low)
    }
}

/// The stem and branch of each line, line 1 first.
pub fn najia(hexagram: Hexagram) -> [GanZi; 6] {
    let lower = najia_of(hexagram.lower(), false);
    let upper = najia_of(hexagram.upper(), true);
    std::array::from_fn(|i| {
        let (stem, branches) = if i < 3 { lower } else { upper };
        GanZi::new(stem, branches[i % 3])
    })
}

fn clashes(a: EarthlyBranch, b: EarthlyBranch) -> bool {
    a.index().abs_diff(b.index()) == 6
}

fn has_residual_qi(month: EarthlyBranch, element: Element) -> bool {
    matches!(
        (month, element),
        (EarthlyBranch::Chen, Element::Wood)
            | (EarthlyBranch::Wei, Element::Fire)
            | (EarthlyBranch::Chou, Element::Water)
    )
}

/// 進神 or 退神 between two branches of one element.
fn advance_or_retreat(from: EarthlyBranch, to: EarthlyBranch) -> Option<ChangeTag> {
    use EarthlyBranch::{Chen, Chou, Hai, Mao, Shen, Si, Wei, Wu, Xu, Yin, You, Zi};
    const ADVANCE: [(EarthlyBranch, EarthlyBranch); 7] = [
        (Hai, Zi),
        (Yin, Mao),
        (Si, Wu),
        (Shen, You),
        (Chou, Chen),
        (Chen, Wei),
        (Wei, Xu),
    ];
    if ADVANCE.contains(&(from, to)) {
        Some(ChangeTag::Advance)
    } else if ADVANCE.contains(&(to, from)) {
        Some(ChangeTag::Retreat)
    } else {
        None
    }
}

fn change_tags(from: EarthlyBranch, to: EarthlyBranch) -> Vec<ChangeTag> {
    let (original, changed) = (from.element(), to.element());
    let tag = if original == changed {
        advance_or_retreat(from, to)
    } else if changed.generates() == original {
        Some(ChangeTag::ReturnGenerate)
    } else if changed.controls() == original {
        Some(ChangeTag::ReturnControl)
    } else {
        None
    };
    tag.into_iter().collect()
}

pub fn build_chart(cast: &Cast, calendar: CastingCalendar) -> LiuYaoChart {
    let primary = cast.primary();
    let changed = cast.changed();
    let (palace, generation) = palace_of(primary);
    let (shi, ying) = (generation.shi(), generation.ying());
    let month = calendar.month_branch;
    let day = calendar.day.branch;
    let (void_branches, _) = calculate_void_branches(calendar.day);
    let values = cast.lines();
    let stems = najia(primary);
    let changed_stems = changed.map(najia);
    let relative = |element: Element| Relative::of(palace.element(), element);
    let is_void = |branch: EarthlyBranch| void_branches.contains(&branch);

    let lines = std::array::from_fn(|i| {
        let position = i as u8 + 1;
        let najia = stems[i];
        let element = najia.branch.element();
        let season = SeasonState::of(element, month.element());
        let residual_qi = has_residual_qi(month, element);
        let month_break = clashes(najia.branch, month);
        let day_clash = clashes(najia.branch, day);
        let moving = values[i].is_moving();

        // 靜爻旺相日辰沖之為暗動，靜爻休囚日辰沖之為破.
        let clash_effect = (day_clash && !moving).then(|| {
            let mut basis = Vec::new();
            if matches!(season, SeasonState::Prosperous | SeasonState::Supported) {
                basis.push(ClashBasis::MonthState);
            }
            if residual_qi {
                basis.push(ClashBasis::ResidualQi);
            }
            if day.element() == element {
                basis.push(ClashBasis::DaySameElement);
            }
            for (j, value) in values.iter().enumerate() {
                if value.is_moving() && stems[j].branch.element().generates() == element {
                    basis.push(ClashBasis::MovingSupport { line: j as u8 + 1 });
                }
            }
            if basis.is_empty() || month_break {
                ClashEffect::DayBreak
            } else {
                ClashEffect::HiddenMovement { basis }
            }
        });

        let changed = changed_stems.filter(|_| moving).map(|stems| {
            let to = stems[i];
            ChangedLine {
                najia: to,
                element: to.branch.element(),
                relative: relative(to.branch.element()),
                tags: change_tags(najia.branch, to.branch),
                void: is_void(to.branch),
                month_break: clashes(to.branch, month),
            }
        });

        YaoLine {
            position,
            value: values[i],
            najia,
            element,
            relative: relative(element),
            spirit: Spirit::at(calendar.day.stem, position),
            role: if position == shi {
                Some(Role::Subject)
            } else if position == ying {
                Some(Role::Object)
            } else {
                None
            },
            season,
            residual_qi,
            void: is_void(najia.branch),
            month_break,
            on_month: najia.branch == month,
            on_day: najia.branch == day,
            day_clash,
            clash_effect,
            changed,
        }
    });

    let pure = najia(Hexagram::new(palace, palace));
    // Listed by relative along 父母, 兄弟, 子孫, 妻財, 官鬼, then by position.
    let hidden = Relative::ALL
        .into_iter()
        .filter(|&r| !stems.iter().any(|s| relative(s.branch.element()) == r))
        .flat_map(|missing| {
            pure.iter()
                .enumerate()
                .filter(move |(_, s)| relative(s.branch.element()) == missing)
                .map(move |(i, &najia)| HiddenSpirit {
                    position: i as u8 + 1,
                    relative: missing,
                    najia,
                    element: najia.branch.element(),
                    flying: stems[i],
                    season: SeasonState::of(najia.branch.element(), month.element()),
                    void: is_void(najia.branch),
                    month_break: clashes(najia.branch, month),
                })
        })
        .collect();

    LiuYaoChart {
        calendar,
        primary,
        changed,
        palace,
        generation,
        shi,
        ying,
        void_branches,
        lines,
        hidden,
    }
}
