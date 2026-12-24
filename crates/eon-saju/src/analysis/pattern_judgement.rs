//! 子平真詮 (沈孝瞻, ch. 1-47): the month pattern and its 成 / 敗 / 救應.
//!
//! This is a separate analysis from [`crate::analysis::structure::StructureAnalysis`],
//! which names a structure after another school.
//!
//! The book states its clauses in prose. The definitions that turn them into
//! predicates (what "has" a god means, when it is heavy, when the day master is
//! strong, when a 沖 or 刑 takes effect) are Eon's formalization, checked against
//! the worked charts of the book. Every rule that fired is listed in the result.

use crate::analysis::spirit_markers::PillarPosition;
use crate::analysis::{AnalysisConfig, Analyzable};
use crate::core::branch::EarthlyBranch;
use crate::core::pillars::FourPillars;
use crate::core::stem::HeavenlyStem;
use crate::core::ten_gods::TenGod;
use serde::{Deserialize, Serialize};

/// Declares an enum with a `hanja()` label per variant.
macro_rules! labelled {
    ($(#[$meta:meta])* $name:ident, $case:literal, { $($variant:ident => $label:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = $case)]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            /// The label in Chinese characters.
            pub const fn hanja(self) -> &'static str {
                match self {
                    $(Self::$variant => $label,)+
                }
            }
        }
    };
}

labelled!(
    /// The regular pattern taken from the month branch.
    ZiPingPattern, "camelCase", {
        DirectOfficer => "正官",
        SevenKillings => "偏官",
        DirectWealth => "正財",
        IndirectWealth => "偏財",
        DirectResource => "正印",
        IndirectResource => "偏印",
        EatingGod => "食神",
        HurtingOfficer => "傷官",
        YangBlade => "陽刃",
        Prosperity => "建祿",
        PeerMonth => "月劫",
    }
);

labelled!(
    /// Why the pattern was taken.
    PatternBasis, "snake_case", {
        Blade => "陽刃",
        Prosperity => "建祿",
        MainQiExposed => "本氣透干",
        Frame => "會局",
        StorageExposed => "雜氣透干",
        MonthPeer => "月劫",
        MainQi => "月令本氣",
    }
);

labelled!(
    /// 成 / 敗 / 救應 of the pattern.
    PatternVerdict, "snake_case", {
        Formed => "成",
        Rescued => "救應",
        Broken => "敗",
        Unformed => "不成不敗",
    }
);

labelled!(
    /// A clause that forms (成) the pattern.
    Formation, "snake_case", {
        OfficerWealthOrResource => "官逢財印",
        WealthGeneratesOfficer => "財生官",
        WealthFedByEating => "財逢食生",
        WealthWithResource => "財格透印",
        WealthWithEatingAndResource => "財用食印",
        WealthHiddenOfficer => "月令暗官",
        ResourceLightWithKilling => "印輕逢煞",
        ResourceWithOfficer => "官印雙全",
        ResourceStrongWithOutput => "身印兩旺食傷",
        ResourceHeavyWealthRootless => "印多財透根輕",
        ResourceUsesKilling => "身重印輕或身輕印重用煞",
        ResourceKillingWithOutput => "用煞兼傷食",
        ResourceKillingWithRobbery => "透煞劫財存印",
        EatingGeneratesWealth => "食神生財",
        EatingWithKillingNoWealth => "食帶煞而無財",
        EatingGivenUpForKillingResource => "棄食就煞透印",
        EatingSummerWoodResource => "夏木用印",
        KillingControlledSelfStrong => "身強煞逢制",
        KillingWithResource => "煞印相生",
        KillingWealthRemovesResource => "財去印存食",
        KillingBorrowsWealth => "借財清格",
        KillingMetByBlade => "無食制用刃當煞",
        HurtingGeneratesWealth => "傷官生財",
        HurtingWithResource => "傷官佩印",
        HurtingStrongSelfWeakKillingResource => "傷旺身弱透煞印",
        HurtingWithKillingNoWealth => "傷官帶煞而無財",
        HurtingMetalWaterOfficer => "金水傷官用官",
        BladeWithOfficerOrKilling => "刃透官煞露財印",
        ProsperityOfficerSupported => "透官逢財印",
        ProsperityWealthWithOutput => "透財逢食傷",
        ProsperityKillingControlled => "透煞遇制伏",
        ProsperityOutputInSeason => "春木秋金用傷食",
    }
);

labelled!(
    /// A clause that breaks (敗) the pattern unless rescued.
    FaultKind, "snake_case", {
        OfficerMetByHurting => "官逢傷",
        OfficerStruck => "官逢刑衝",
        OfficerCombined => "官逢合",
        OfficerKillingMixed => "雜煞",
        WealthOutweighedByPeers => "財輕比重",
        WealthWithKilling => "財透七煞",
        WealthOfficerHurtOrCombined => "財旺生官而官逢傷合",
        ResourceLightMeetsWealth => "印輕逢財",
        ResourceHeavyWithKilling => "身強印重透煞",
        ResourceOutputMeetsWealth => "印透食傷又遇財",
        ResourceKillingAndWealth => "透煞又透財",
        OfficerAndKillingMixed => "官煞混",
        EatingMetByOwl => "食神逢梟",
        EatingWealthWithKilling => "生財露煞",
        KillingFedByWealthUncontrolled => "煞逢財無制",
        KillingControlBlockedByResource => "食制逢印",
        KillingMixedWithOfficer => "雜官",
        HurtingMeetsOfficer => "非金水而見官",
        HurtingWealthWithKilling => "生財帶煞",
        HurtingWeakWithResourceSelfStrong => "佩印而傷輕身旺",
        HurtingWealthCombined => "財逢合",
        HurtingResourceDamaged => "佩印而印遭傷",
        BladeWithoutOfficerOrKilling => "刃無官煞",
        BladeOfficerHurt => "官煞逢傷",
        BladeKillingCombined => "透煞又被合",
        ProsperityNoWealthOfficerButKillingResource => "無財官透煞印",
        ProsperityOfficerHurt => "透官逢傷",
        ProsperityWealthWithKilling => "透財逢煞",
    }
);

labelled!(
    /// What rescues (救應) a fault.
    Rescue, "snake_case", {
        ResourceExposed => "透印",
        HurtingCombined => "合傷",
        ReleasedByCombination => "會合解",
        KillingCombined => "合煞",
        OutputControls => "食傷制",
        OutputTransforms => "食傷化劫",
        OfficerControls => "官制劫",
        WealthAbandonedForKilling => "棄財就煞",
        ResourceTransforms => "印化煞",
        PeersRemoveWealth => "比劫去財",
        WealthCombined => "合財",
        Combined => "合去",
        Controlled => "制伏",
        UsesKilling => "就煞",
        WealthProtects => "財護食",
        EatingSeparates => "食以間之",
        PeersKeepResource => "劫財存印",
        OutputCombined => "合食傷",
        WealthRemovesResource => "財去印",
        OutputHeavy => "食傷重",
        ResourceCombined => "合印",
        HurtingTurnedWealth => "化傷為財",
        WealthDamagesResource => "財損印",
        HeavyResourceProtects => "重印以護",
        OutputTurnsBladeToWealth => "轉刃生財",
    }
);

labelled!(
    /// 雜格 of ch. 47. The conditions are reconstructed from the book's examples.
    SpecialPattern, "snake_case", {
        OneDirection => "一方秀氣",
        Transformation => "化氣",
        FollowWealth => "棄命從財",
        FollowKilling => "棄命從煞",
        ReverseClash => "倒沖",
        FacingYang => "朝陽",
        CombineProsperity => "合祿",
        PunishCombine => "刑合",
        WellRail => "井欄叉",
        DistantChouSi => "丑遙巳",
    }
);

impl SpecialPattern {
    /// Patterns that abandon or change the day stem and so always lead.
    const fn replaces_day_stem(self) -> bool {
        matches!(
            self,
            Self::Transformation | Self::FollowWealth | Self::FollowKilling
        )
    }
}

/// One fault and the rescues that apply to it; none means it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fault {
    pub kind: FaultKind,
    pub rescues: Vec<Rescue>,
}

/// The judgement of a natal chart after 子平真詮.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternJudgement {
    pub pattern: ZiPingPattern,
    pub basis: PatternBasis,
    /// Gods of the other exposed month hidden stems (兼格 / 變化); informational.
    pub concurrent: Vec<ZiPingPattern>,
    pub verdict: PatternVerdict,
    pub formations: Vec<Formation>,
    pub faults: Vec<Fault>,
    pub special: Vec<SpecialPattern>,
    /// The special pattern that leads over the regular one, if any.
    pub primary_special: Option<SpecialPattern>,
    /// Stems combined away (合去): the evidence for every "combined" condition.
    pub combined_stems: Vec<PillarPosition>,
    /// False when the judgement was made on six characters.
    pub hour_known: bool,
}

impl PatternJudgement {
    pub fn from_pillars(pillars: &FourPillars) -> Self {
        let chart = Chart::new(pillars);
        let (pattern, basis, concurrent) = chart.determine();
        let (verdict, formations, faults) = chart.judge(pattern);
        let special = chart.special();
        let regular_fails = matches!(verdict, PatternVerdict::Broken | PatternVerdict::Unformed);
        let primary_special = special
            .iter()
            .copied()
            .find(|s| s.replaces_day_stem())
            .or_else(|| special.first().copied().filter(|_| regular_fails));
        let combined_stems = POSITIONS
            .into_iter()
            .zip(chart.bound)
            .filter_map(|(position, bound)| bound.then_some(position))
            .collect();
        Self {
            pattern,
            basis,
            concurrent,
            verdict,
            formations,
            faults,
            special,
            primary_special,
            combined_stems,
            hour_known: pillars.hour.is_some(),
        }
    }

    /// `正官格, 救應 [官逢財印; 官逢刑衝 <- 會合解]`, followed by the 雜格 found.
    pub fn summary(&self) -> String {
        let mut parts: Vec<String> = self
            .formations
            .iter()
            .map(|f| f.hanja().to_string())
            .collect();
        parts.extend(self.faults.iter().map(|fault| {
            let rescues: Vec<&str> = fault.rescues.iter().map(|r| r.hanja()).collect();
            if rescues.is_empty() {
                format!("{} (無救)", fault.kind.hanja())
            } else {
                format!("{} <- {}", fault.kind.hanja(), rescues.join(" + "))
            }
        }));
        let mut text = format!(
            "{}格, {} [{}]",
            self.pattern.hanja(),
            self.verdict.hanja(),
            parts.join("; ")
        );
        if !self.special.is_empty() {
            let names: Vec<&str> = self.special.iter().map(|s| s.hanja()).collect();
            text.push_str(&format!("; 雜格: {}", names.join(", ")));
            if let Some(primary) = self.primary_special {
                text.push_str(&format!(" (主: {})", primary.hanja()));
            }
        }
        text
    }
}

impl FourPillars {
    /// 子平真詮 pattern judgement of this chart.
    pub fn pattern_judgement(&self) -> PatternJudgement {
        PatternJudgement::from_pillars(self)
    }
}

impl Analyzable for PatternJudgement {
    type Output = Self;

    fn analyze(pillars: &FourPillars, _config: &AnalysisConfig) -> Self::Output {
        Self::from_pillars(pillars)
    }
}

// ───────────────────────────── tables ─────────────────────────────

use EarthlyBranch as B;
use HeavenlyStem as S;

const POSITIONS: [PillarPosition; 4] = [
    PillarPosition::Year,
    PillarPosition::Month,
    PillarPosition::Day,
    PillarPosition::Hour,
];
const MONTH: usize = 1;
const DAY: usize = 2;
const HOUR: usize = 3;

/// Hidden stems of 子平真詮: main qi first, then residual, then storage. Unlike
/// [`EarthlyBranch::hidden_stems`] they carry no qi of the previous month.
fn hidden(branch: B) -> &'static [S] {
    match branch {
        B::Zi => &[S::Gui],
        B::Chou => &[S::Ji, S::Gui, S::Xin],
        B::Yin => &[S::Jia, S::Bing, S::Wu],
        B::Mao => &[S::Yi],
        B::Chen => &[S::Wu, S::Yi, S::Gui],
        B::Si => &[S::Bing, S::Geng, S::Wu],
        B::Wu => &[S::Ding, S::Ji],
        B::Wei => &[S::Ji, S::Ding, S::Yi],
        B::Shen => &[S::Geng, S::Ren, S::Wu],
        B::You => &[S::Xin],
        B::Xu => &[S::Wu, S::Xin, S::Ding],
        B::Hai => &[S::Ren, S::Jia],
    }
}

fn main_qi(branch: B) -> S {
    hidden(branch)[0]
}

/// Element number: 0 wood, 1 fire, 2 earth, 3 metal, 4 water.
fn elem(stem: S) -> u8 {
    stem.index() / 2
}

/// The element of `a` controls the element of `b`.
fn controls(a: S, b: S) -> bool {
    (elem(b) + 5 - elem(a)) % 5 == 2
}

/// 祿 branch of a stem.
fn prosperity_branch(stem: S) -> B {
    match stem {
        S::Jia => B::Yin,
        S::Yi => B::Mao,
        S::Bing | S::Wu => B::Si,
        S::Ding | S::Ji => B::Wu,
        S::Geng => B::Shen,
        S::Xin => B::You,
        S::Ren => B::Hai,
        S::Gui => B::Zi,
    }
}

/// 陽刃 branch; yang stems only.
fn blade_branch(stem: S) -> Option<B> {
    match stem {
        S::Jia => Some(B::Mao),
        S::Bing | S::Wu => Some(B::Wu),
        S::Geng => Some(B::You),
        S::Ren => Some(B::Zi),
        _ => None,
    }
}

/// 長生 branch; yang stems only.
fn birth_branch(stem: S) -> Option<B> {
    match stem {
        S::Jia => Some(B::Hai),
        S::Bing | S::Wu => Some(B::Yin),
        S::Geng => Some(B::Si),
        S::Ren => Some(B::Shen),
        _ => None,
    }
}

fn is_storage(branch: B) -> bool {
    matches!(branch, B::Chen | B::Xu | B::Chou | B::Wei)
}

type Pairs = &'static [(B, B)];

const CLASH: Pairs = &[
    (B::Zi, B::Wu),
    (B::Chou, B::Wei),
    (B::Yin, B::Shen),
    (B::Mao, B::You),
    (B::Chen, B::Xu),
    (B::Si, B::Hai),
];
/// 刑 without self-punishment.
const PUNISH: Pairs = &[
    (B::Zi, B::Mao),
    (B::Yin, B::Si),
    (B::Si, B::Shen),
    (B::Shen, B::Yin),
    (B::Chou, B::Xu),
    (B::Xu, B::Wei),
    (B::Wei, B::Chou),
];
/// 破 without 寅亥 and 巳申, which are also 六合 and so do not count.
const BREAK: Pairs = &[
    (B::Zi, B::You),
    (B::Wu, B::Mao),
    (B::Chen, B::Chou),
    (B::Xu, B::Wei),
];
const HARM: Pairs = &[
    (B::Zi, B::Wei),
    (B::Chou, B::Wu),
    (B::Yin, B::Si),
    (B::Mao, B::Chen),
    (B::Shen, B::Hai),
    (B::You, B::Xu),
];
const SIX: Pairs = &[
    (B::Zi, B::Chou),
    (B::Yin, B::Hai),
    (B::Mao, B::Xu),
    (B::Chen, B::You),
    (B::Si, B::Shen),
    (B::Wu, B::Wei),
];

fn paired(table: Pairs, a: B, b: B) -> bool {
    table.iter().any(|&p| p == (a, b) || p == (b, a))
}

/// Full 三合 and 三會 frames with the element they make, 三合 first.
const FRAMES: [([B; 3], u8); 8] = [
    ([B::Shen, B::Zi, B::Chen], 4),
    ([B::Hai, B::Mao, B::Wei], 0),
    ([B::Yin, B::Wu, B::Xu], 1),
    ([B::Si, B::You, B::Chou], 3),
    ([B::Hai, B::Zi, B::Chou], 4),
    ([B::Yin, B::Mao, B::Chen], 0),
    ([B::Si, B::Wu, B::Wei], 1),
    ([B::Shen, B::You, B::Xu], 3),
];

/// The cardinal branch and stem of a frame element (never earth).
fn cardinal(element: u8) -> (B, S) {
    match element {
        0 => (B::Mao, S::Yi),
        1 => (B::Wu, S::Ding),
        3 => (B::You, S::Xin),
        _ => (B::Zi, S::Gui),
    }
}

/// The month branches of the season of `element`.
fn in_season(element: u8, month: B) -> bool {
    FRAMES[4..]
        .iter()
        .any(|(t, e)| *e == element && t.contains(&month))
}

// ───────────────────────────── ten-god sets ─────────────────────────────

/// A set of ten gods.
type Gods = u16;

const fn one(god: TenGod) -> Gods {
    1 << god.index()
}

const PEERS: Gods = one(TenGod::Bijian) | one(TenGod::Jiecai);
const ROBBER: Gods = one(TenGod::Jiecai);
const EATING: Gods = one(TenGod::Shishen);
const HURTING: Gods = one(TenGod::Shangguan);
const OUTPUT: Gods = EATING | HURTING;
const WEALTH: Gods = one(TenGod::Piancai) | one(TenGod::Zhengcai);
const KILLING: Gods = one(TenGod::Pianguan);
const OFFICER: Gods = one(TenGod::Zhengguan);
const OWL: Gods = one(TenGod::Pianyin);
const RESOURCE: Gods = OWL | one(TenGod::Zhengyin);

fn pattern_of(god: TenGod) -> ZiPingPattern {
    use ZiPingPattern as P;
    match god {
        TenGod::Bijian | TenGod::Jiecai => P::PeerMonth,
        TenGod::Shishen => P::EatingGod,
        TenGod::Shangguan => P::HurtingOfficer,
        TenGod::Piancai => P::IndirectWealth,
        TenGod::Zhengcai => P::DirectWealth,
        TenGod::Pianguan => P::SevenKillings,
        TenGod::Zhengguan => P::DirectOfficer,
        TenGod::Pianyin => P::IndirectResource,
        TenGod::Zhengyin => P::DirectResource,
    }
}

// ───────────────────────────── chart ─────────────────────────────

struct Chart {
    stems: [Option<S>; 4],
    branches: [Option<B>; 4],
    day: S,
    month: B,
    /// Stems combined away (合去).
    bound: [bool; 4],
}

/// A branch that strikes the month branch, or one whose strike a combination removed.
type Struck = Vec<usize>;

impl Chart {
    fn new(pillars: &FourPillars) -> Self {
        let all = [
            Some(pillars.year),
            Some(pillars.month),
            Some(pillars.day),
            pillars.hour,
        ];
        let stems = all.map(|p| p.map(|g| g.stem));
        let day = pillars.day.stem;
        // 合去 (ch. 5): year-month, then month-hour, each stem once; the day stem
        // never takes part, and it blocks month-hour when it controls either.
        let mut bound = [false; 4];
        for (a, b) in [(0, MONTH), (MONTH, HOUR)] {
            let (Some(x), Some(y)) = (stems[a], stems[b]) else {
                continue;
            };
            if bound[a] || bound[b] || x.index().abs_diff(y.index()) != 5 {
                continue;
            }
            if b == HOUR && (controls(day, x) || controls(day, y)) {
                continue;
            }
            bound[a] = true;
            bound[b] = true;
        }
        Self {
            stems,
            branches: all.map(|p| p.map(|g| g.branch)),
            day,
            month: pillars.month.branch,
            bound,
        }
    }

    fn god(&self, stem: S) -> TenGod {
        TenGod::from_stems(self.day, stem)
    }

    fn is(&self, stem: S, gods: Gods) -> bool {
        gods & one(self.god(stem)) != 0
    }

    /// Exposed (透) stems: year, month and hour.
    fn exposed_stems(&self) -> impl Iterator<Item = (usize, S)> + '_ {
        [0, MONTH, HOUR]
            .into_iter()
            .filter_map(|i| self.stems[i].map(|s| (i, s)))
    }

    fn branches(&self) -> impl Iterator<Item = (usize, B)> + '_ {
        (0..4).filter_map(|i| self.branches[i].map(|b| (i, b)))
    }

    fn has_branch(&self, branch: B) -> bool {
        self.branches().any(|(_, b)| b == branch)
    }

    fn count_branch(&self, branch: B) -> usize {
        self.branches().filter(|&(_, b)| b == branch).count()
    }

    fn positions(&self, gods: Gods) -> impl Iterator<Item = usize> + '_ {
        self.exposed_stems()
            .filter(move |&(_, s)| self.is(s, gods))
            .map(|(i, _)| i)
    }

    /// 透.
    fn exposed(&self, gods: Gods) -> bool {
        self.positions(gods).next().is_some()
    }

    /// Exposed and not combined.
    fn active(&self, gods: Gods) -> bool {
        self.positions(gods).any(|i| !self.bound[i])
    }

    /// Exposed, and every such stem combined.
    fn all_bound(&self, gods: Gods) -> bool {
        self.exposed(gods) && !self.active(gods)
    }

    fn any_bound(&self, gods: Gods) -> bool {
        self.positions(gods).any(|i| self.bound[i])
    }

    /// Branches whose main qi is in `gods`.
    fn main_count(&self, gods: Gods) -> usize {
        self.branches()
            .filter(|&(_, b)| self.is(main_qi(b), gods))
            .count()
    }

    /// 有: exposed, or the main qi of some branch.
    fn have(&self, gods: Gods) -> bool {
        self.exposed(gods) || self.main_count(gods) > 0
    }

    fn have_active(&self, gods: Gods) -> bool {
        self.active(gods) || self.main_count(gods) > 0
    }

    /// Exposed or in any hidden stem.
    fn anywhere(&self, gods: Gods) -> bool {
        self.exposed(gods)
            || self
                .branches()
                .any(|(_, b)| hidden(b).iter().any(|&s| self.is(s, gods)))
    }

    /// Exposed stems plus branches with such a main qi; a count, not a score.
    fn weight(&self, gods: Gods) -> usize {
        self.positions(gods).count() + self.main_count(gods)
    }

    /// Number of branches that contain `element`.
    fn roots(&self, element: u8) -> usize {
        self.branches()
            .filter(|&(_, b)| hidden(b).iter().any(|&s| elem(s) == element))
            .count()
    }

    /// 身強 (ch. 6).
    fn strong(&self) -> bool {
        let day = self.day;
        let heavy = |b: B| {
            b == prosperity_branch(day)
                || (blade_branch(day).is_some()
                    && (blade_branch(day) == Some(b) || birth_branch(day) == Some(b)))
        };
        self.branches().any(|(_, b)| heavy(b)) || self.roots(elem(day)) >= 2
    }

    fn full_frames(&self) -> impl Iterator<Item = ([B; 3], u8)> + '_ {
        FRAMES
            .into_iter()
            .filter(|(t, _)| t.iter().all(|&b| self.has_branch(b)))
    }

    /// Positions taken by a full 三合/三會, then by 六合.
    fn consumed(&self) -> [bool; 4] {
        let mut used = [false; 4];
        for (frame, _) in self.full_frames() {
            for wanted in frame {
                if let Some((i, _)) = self.branches().find(|&(i, b)| b == wanted && !used[i]) {
                    used[i] = true;
                }
            }
        }
        const ORDER: [usize; 4] = [MONTH, 0, DAY, HOUR];
        for i in ORDER {
            let Some(a) = self.branches[i] else { continue };
            if used[i] {
                continue;
            }
            let partner = ORDER.into_iter().find(|&j| {
                j != i && !used[j] && self.branches[j].is_some_and(|b| paired(SIX, a, b))
            });
            if let Some(j) = partner {
                used[i] = true;
                used[j] = true;
            }
        }
        used
    }

    /// 沖 or 刑, and with `all` also 破 and 害, between `branch` and the month.
    fn relates(&self, branch: B, all: bool) -> bool {
        let m = self.month;
        paired(CLASH, m, branch)
            || paired(PUNISH, m, branch)
            || (all && (paired(BREAK, m, branch) || paired(HARM, m, branch)))
    }

    /// Effective strikes on the month branch (ch. 7).
    fn strikes(&self, all: bool) -> Struck {
        let used = self.consumed();
        let month = self.month;
        if used[MONTH] {
            return Vec::new();
        }
        self.branches()
            .filter(|&(i, b)| {
                if i == MONTH || used[i] || b == month || !self.relates(b, all) {
                    return false;
                }
                // ch. 17: 四墓 do not mind 刑沖; 害 between them still counts.
                if is_storage(month) && is_storage(b) && !paired(HARM, month, b) {
                    return false;
                }
                // 二不沖一.
                let free = |wanted: B| {
                    self.branches()
                        .filter(|&(k, v)| v == wanted && !used[k])
                        .count()
                };
                if free(month) != free(b) {
                    return false;
                }
                // The striker is itself struck by a third branch.
                !self.branches().any(|(k, v)| {
                    k != MONTH
                        && k != i
                        && !used[k]
                        && v != b
                        && v != month
                        && (paired(CLASH, b, v) || paired(PUNISH, b, v))
                })
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// 沖刑 that only a combination removes (會合以解之).
    fn released_by_combination(&self) -> bool {
        let used = self.consumed();
        let live = self.strikes(false);
        self.branches().any(|(i, b)| {
            i != MONTH
                && self.relates(b, false)
                && !(is_storage(self.month) && is_storage(b))
                && !live.contains(&i)
                && (used[i] || used[MONTH])
        })
    }

    // ───────────── 取格 ─────────────

    /// The exposed stems standing for hidden stem `x`; in storage months a
    /// stem of the same element also counts.
    fn shown(&self, x: S) -> Option<S> {
        self.exposed_stems()
            .map(|(_, s)| s)
            .find(|&s| s == x)
            .or_else(|| {
                is_storage(self.month)
                    .then(|| {
                        self.exposed_stems()
                            .map(|(_, s)| s)
                            .find(|&s| elem(s) == elem(x))
                    })
                    .flatten()
            })
    }

    fn determine(&self) -> (ZiPingPattern, PatternBasis, Vec<ZiPingPattern>) {
        let mut concurrent: Vec<ZiPingPattern> = hidden(self.month)
            .iter()
            .filter(|&&x| elem(x) != elem(self.day))
            .filter_map(|&x| self.shown(x))
            .map(|s| pattern_of(self.god(s)))
            .collect();
        let (pattern, basis) = self.pattern();
        if let Some(i) = concurrent.iter().position(|&p| p == pattern) {
            concurrent.remove(i);
        }
        (pattern, basis, concurrent)
    }

    fn pattern(&self) -> (ZiPingPattern, PatternBasis) {
        use PatternBasis as Why;
        use ZiPingPattern as P;
        let (day, month) = (self.day, self.month);
        let hid = hidden(month);
        let main = main_qi(month);
        let god = |s: S| pattern_of(self.god(s));

        if blade_branch(day) == Some(month) {
            return (P::YangBlade, Why::Blade);
        }
        if month == prosperity_branch(day) {
            return (P::Prosperity, Why::Prosperity);
        }
        if elem(main) != elem(day) {
            if let Some(s) = self.shown(main) {
                return (god(s), Why::MainQiExposed);
            }
        }
        for (frame, element) in self.full_frames() {
            if !frame.contains(&month) || elem(main) == element {
                continue;
            }
            if element == elem(day) {
                if self.exposed(OFFICER | KILLING) {
                    continue;
                }
                return (P::PeerMonth, Why::Frame);
            }
            let stem = hid
                .iter()
                .filter(|&&x| elem(x) == element)
                .find_map(|&x| self.shown(x))
                .unwrap_or(cardinal(element).1);
            return (god(stem), Why::Frame);
        }
        if is_storage(month) {
            // ch. 16 透干取清: prefer a stem that is not combined.
            let shown: Vec<S> = hid[1..]
                .iter()
                .filter(|&&x| elem(x) != elem(day))
                .filter_map(|&x| self.shown(x))
                .collect();
            let free = |wanted: &S| {
                self.exposed_stems()
                    .any(|(i, s)| s == *wanted && !self.bound[i])
            };
            if let Some(&s) = shown.iter().find(|s| free(s)).or(shown.first()) {
                return (god(s), Why::StorageExposed);
            }
        }
        if elem(main) == elem(day) {
            return (P::PeerMonth, Why::MonthPeer);
        }
        (god(main), Why::MainQi)
    }

    // ───────────── 成敗救應 ─────────────

    fn judge(&self, pattern: ZiPingPattern) -> (PatternVerdict, Vec<Formation>, Vec<Fault>) {
        use ZiPingPattern as P;
        let mut out = Findings::default();
        match pattern {
            P::DirectOfficer => self.judge_officer(&mut out),
            P::DirectWealth | P::IndirectWealth => self.judge_wealth(&mut out),
            P::DirectResource | P::IndirectResource => self.judge_resource(&mut out),
            P::EatingGod => self.judge_eating(&mut out),
            P::SevenKillings => self.judge_killing(&mut out),
            P::HurtingOfficer => self.judge_hurting(&mut out),
            P::YangBlade => self.judge_blade(&mut out),
            P::Prosperity | P::PeerMonth => self.judge_prosperity(&mut out),
        }
        let verdict = if out.faults.iter().any(|f| f.rescues.is_empty()) {
            PatternVerdict::Broken
        } else if !out.faults.is_empty() {
            PatternVerdict::Rescued
        } else if !out.formations.is_empty() {
            PatternVerdict::Formed
        } else {
            PatternVerdict::Unformed
        };
        (verdict, out.formations, out.faults)
    }

    /// 財 stem in the position next to an 印 (or 食) stem; month and hour are
    /// separated by the day stem and are not adjacent.
    fn adjacent(&self, a: Gods, b: Gods) -> bool {
        self.positions(a).any(|i| {
            self.positions(b)
                .any(|j| i.abs_diff(j) == 1 && i != DAY && j != DAY)
        })
    }

    fn judge_officer(&self, out: &mut Findings) {
        use FaultKind as K;
        use Rescue as R;
        out.form(
            Formation::OfficerWealthOrResource,
            (self.have_active(WEALTH) || self.have_active(RESOURCE))
                && self.strikes(true).is_empty(),
        );
        let hurting_frame = self
            .full_frames()
            .any(|(_, e)| self.is(main_qi(cardinal(e).0), HURTING));
        out.fault(
            K::OfficerMetByHurting,
            self.exposed(HURTING) || hurting_frame,
            &[
                (R::ResourceExposed, self.active(RESOURCE)),
                (R::HurtingCombined, self.all_bound(HURTING)),
            ],
        );
        let struck = !self.strikes(false).is_empty();
        out.fault(K::OfficerStruck, struck, &[]);
        out.fault(
            K::OfficerStruck,
            !struck && self.released_by_combination(),
            &[(R::ReleasedByCombination, true)],
        );
        out.fault(K::OfficerCombined, self.any_bound(OFFICER), &[]);
        out.fault(
            K::OfficerKillingMixed,
            self.exposed(KILLING),
            &[
                (R::KillingCombined, self.any_bound(KILLING)),
                (R::OutputControls, self.active(EATING)),
            ],
        );
    }

    fn judge_wealth(&self, out: &mut Findings) {
        use FaultKind as K;
        use Formation as F;
        use Rescue as R;
        out.form(
            F::WealthGeneratesOfficer,
            self.have(OFFICER) && self.strong() && !self.exposed(HURTING | KILLING),
        );
        out.form(
            F::WealthFedByEating,
            self.exposed(EATING) && self.strong() && self.have(PEERS) && !self.exposed(OFFICER),
        );
        out.form(
            F::WealthWithResource,
            self.exposed(RESOURCE) && !self.adjacent(WEALTH, RESOURCE),
        );
        let hidden_officer = self
            .branches()
            .any(|(_, b)| hidden(b).iter().any(|&s| self.is(s, OFFICER)));
        out.form(
            F::WealthWithEatingAndResource,
            self.exposed(EATING)
                && self.exposed(RESOURCE)
                && (!self.adjacent(EATING, RESOURCE) || hidden_officer),
        );
        out.form(
            F::WealthHiddenOfficer,
            ((self.day == S::Ren && matches!(self.month, B::Wu | B::Si))
                || (self.day == S::Gui && self.month == B::Si))
                && self.exposed(WEALTH),
        );
        let outweighed = self.weight(WEALTH) <= 1 && self.weight(PEERS) >= 2;
        out.fault(
            K::WealthOutweighedByPeers,
            outweighed,
            &[
                (R::OutputTransforms, self.exposed(OUTPUT)),
                (R::OfficerControls, self.exposed(OFFICER)),
                (R::WealthAbandonedForKilling, self.exposed(KILLING)),
            ],
        );
        out.fault(
            K::WealthWithKilling,
            self.exposed(KILLING),
            &[
                (R::OutputControls, self.exposed(OUTPUT)),
                (R::KillingCombined, self.any_bound(KILLING)),
                // ch. 33: 財煞並透 is not rescued.
                (
                    R::ResourceTransforms,
                    self.exposed(RESOURCE) && !self.active(WEALTH),
                ),
                (R::WealthAbandonedForKilling, outweighed),
            ],
        );
        out.fault(
            K::WealthOfficerHurtOrCombined,
            self.exposed(OFFICER) && (self.exposed(HURTING) || self.any_bound(OFFICER)),
            &[
                (R::ResourceExposed, self.active(RESOURCE)),
                (R::HurtingCombined, self.all_bound(HURTING)),
            ],
        );
    }

    fn judge_resource(&self, out: &mut Findings) {
        use FaultKind as K;
        use Formation as F;
        use Rescue as R;
        let heavy = self.weight(RESOURCE) >= 2;
        let killing = self.exposed(KILLING);
        let wealth = self.exposed(WEALTH);
        let output = self.exposed(OUTPUT);
        out.form(F::ResourceLightWithKilling, !heavy && killing);
        out.form(F::ResourceWithOfficer, self.exposed(OFFICER));
        out.form(
            F::ResourceStrongWithOutput,
            self.strong() && heavy && output,
        );
        out.form(
            F::ResourceHeavyWealthRootless,
            heavy && wealth && self.main_count(WEALTH) == 0,
        );
        let (resource, peers) = (self.weight(RESOURCE), self.weight(PEERS));
        out.form(
            F::ResourceUsesKilling,
            killing && (resource >= peers + 2 || peers > resource),
        );
        out.form(F::ResourceKillingWithOutput, killing && output);
        out.form(
            F::ResourceKillingWithRobbery,
            killing && self.exposed(ROBBER),
        );
        let peers_remove = (R::PeersRemoveWealth, self.exposed(PEERS));
        let wealth_combined = (R::WealthCombined, self.all_bound(WEALTH));
        let killing_combined = (R::KillingCombined, self.any_bound(KILLING));
        out.fault(
            K::ResourceLightMeetsWealth,
            !heavy && wealth,
            &[peers_remove, wealth_combined],
        );
        out.fault(
            K::ResourceHeavyWithKilling,
            self.strong() && heavy && killing,
            &[
                (R::OutputControls, output),
                killing_combined,
                (R::PeersKeepResource, self.exposed(ROBBER)),
            ],
        );
        out.fault(
            K::ResourceOutputMeetsWealth,
            output && wealth,
            &[
                peers_remove,
                wealth_combined,
                (R::OutputCombined, self.all_bound(OUTPUT)),
            ],
        );
        out.fault(
            K::ResourceKillingAndWealth,
            killing && wealth,
            &[peers_remove, wealth_combined, killing_combined],
        );
        self.judge_mixed(
            out,
            K::OfficerAndKillingMixed,
            self.exposed(OFFICER) && killing,
        );
    }

    /// 官 and 煞 together: rescued when one is combined or 食傷 controls.
    fn judge_mixed(&self, out: &mut Findings, kind: FaultKind, fires: bool) {
        out.fault(
            kind,
            fires,
            &[
                (Rescue::Combined, self.any_bound(OFFICER | KILLING)),
                (Rescue::Controlled, self.have(OUTPUT)),
            ],
        );
    }

    fn judge_eating(&self, out: &mut Findings) {
        use FaultKind as K;
        use Formation as F;
        use Rescue as R;
        let killing = self.exposed(KILLING);
        let wealth = self.exposed(WEALTH);
        out.form(F::EatingGeneratesWealth, self.have(WEALTH));
        out.form(F::EatingWithKillingNoWealth, killing && !wealth);
        out.form(
            F::EatingGivenUpForKillingResource,
            killing && self.exposed(RESOURCE),
        );
        out.form(
            F::EatingSummerWoodResource,
            elem(self.day) == 0
                && matches!(self.month, B::Si | B::Wu | B::Wei)
                && self.exposed(RESOURCE),
        );
        out.fault(
            K::EatingMetByOwl,
            self.exposed(OWL),
            &[(R::UsesKilling, killing), (R::WealthProtects, wealth)],
        );
        let separated = self.positions(WEALTH).any(|a| {
            self.positions(KILLING).any(|b| {
                self.positions(EATING)
                    .any(|m| (a < m && m < b) || (b < m && m < a))
            })
        });
        out.fault(
            K::EatingWealthWithKilling,
            wealth && killing,
            &[
                (R::EatingSeparates, separated),
                (R::KillingCombined, self.any_bound(KILLING)),
                (R::WealthCombined, self.all_bound(WEALTH)),
            ],
        );
    }

    fn judge_killing(&self, out: &mut Findings) {
        use FaultKind as K;
        use Formation as F;
        use Rescue as R;
        let controlled = self.have(OUTPUT);
        let wealth = self.exposed(WEALTH);
        let resource = self.exposed(RESOURCE);
        let output = self.exposed(OUTPUT);
        out.form(F::KillingControlledSelfStrong, self.strong() && controlled);
        out.form(F::KillingWithResource, resource);
        out.form(
            F::KillingWealthRemovesResource,
            wealth && resource && output,
        );
        out.form(
            F::KillingBorrowsWealth,
            self.strong() && self.weight(RESOURCE) >= 2 && wealth,
        );
        out.form(
            F::KillingMetByBlade,
            blade_branch(self.day).is_some_and(|b| self.has_branch(b))
                && !output
                && self.have(KILLING),
        );
        out.fault(
            K::KillingFedByWealthUncontrolled,
            wealth && !controlled,
            &[(R::WealthCombined, self.all_bound(WEALTH))],
        );
        out.fault(
            K::KillingControlBlockedByResource,
            output && resource,
            &[
                (R::WealthRemovesResource, wealth),
                (R::OutputHeavy, self.weight(OUTPUT) >= 3),
                (R::ResourceCombined, self.all_bound(RESOURCE)),
            ],
        );
        self.judge_mixed(out, K::KillingMixedWithOfficer, self.exposed(OFFICER));
    }

    fn judge_hurting(&self, out: &mut Findings) {
        use FaultKind as K;
        use Formation as F;
        use Rescue as R;
        let metal_water = elem(self.day) == 3 && matches!(self.month, B::Hai | B::Zi);
        let heavy = self.weight(OUTPUT) >= 2;
        let wealth = self.exposed(WEALTH);
        let resource = self.exposed(RESOURCE);
        let killing = self.exposed(KILLING);
        let officer = self.exposed(OFFICER);
        out.form(F::HurtingGeneratesWealth, self.have(WEALTH));
        out.form(
            F::HurtingWithResource,
            resource && heavy && self.roots((elem(self.day) + 4) % 5) > 0,
        );
        out.form(
            F::HurtingStrongSelfWeakKillingResource,
            heavy && self.weight(OUTPUT) > self.weight(PEERS) && killing && self.have(RESOURCE),
        );
        out.form(F::HurtingWithKillingNoWealth, killing && !wealth);
        out.form(
            F::HurtingMetalWaterOfficer,
            // ch. 41
            metal_water
                && officer
                && !self.exposed(HURTING)
                && (self.have(WEALTH) || self.have(RESOURCE)),
        );
        // 化傷為財: the main qi stays hidden and a secondary stem of 財 shows.
        let main = main_qi(self.month);
        let transformed = !self.exposed_stems().any(|(_, s)| s == main)
            && self
                .exposed_stems()
                .any(|(_, s)| hidden(self.month)[1..].contains(&s) && self.is(s, WEALTH));
        out.fault(
            K::HurtingMeetsOfficer,
            officer && !metal_water,
            &[
                (R::ResourceExposed, self.active(RESOURCE)),
                (
                    R::Combined,
                    self.any_bound(OFFICER) || self.all_bound(HURTING),
                ),
                (R::HurtingTurnedWealth, transformed),
            ],
        );
        out.fault(
            K::HurtingWealthWithKilling,
            wealth && killing,
            &[(R::KillingCombined, self.any_bound(KILLING))],
        );
        out.fault(
            K::HurtingWeakWithResourceSelfStrong,
            resource && !heavy && self.strong(),
            &[(R::WealthDamagesResource, wealth)],
        );
        out.fault(K::HurtingWealthCombined, self.all_bound(WEALTH), &[]);
        out.fault(
            K::HurtingResourceDamaged,
            heavy && resource && (self.adjacent(WEALTH, RESOURCE) || self.all_bound(RESOURCE)),
            &[],
        );
    }

    fn judge_blade(&self, out: &mut Findings) {
        use FaultKind as K;
        use Rescue as R;
        let any = self.anywhere(OFFICER | KILLING);
        out.form(
            Formation::BladeWithOfficerOrKilling,
            self.active(OFFICER | KILLING)
                && (self.have(WEALTH) || self.have(RESOURCE))
                && !self.exposed(HURTING),
        );
        // ch. 43: 用傷食轉刃生財.
        out.fault(
            K::BladeWithoutOfficerOrKilling,
            !any,
            &[(
                R::OutputTurnsBladeToWealth,
                self.exposed(OUTPUT) && self.main_count(WEALTH) > 0,
            )],
        );
        out.fault(
            K::BladeOfficerHurt,
            self.exposed(HURTING) && any,
            &[
                (R::HeavyResourceProtects, self.weight(RESOURCE) >= 2),
                (R::HurtingCombined, self.all_bound(HURTING)),
            ],
        );
        out.fault(
            K::BladeKillingCombined,
            self.any_bound(KILLING) && !self.active(KILLING) && !self.exposed(OFFICER),
            &[],
        );
        self.judge_mixed(
            out,
            K::OfficerAndKillingMixed,
            self.exposed(OFFICER) && self.exposed(KILLING),
        );
    }

    fn judge_prosperity(&self, out: &mut Findings) {
        use FaultKind as K;
        use Formation as F;
        use Rescue as R;
        let officer = self.exposed(OFFICER);
        let wealth = self.exposed(WEALTH);
        let killing = self.exposed(KILLING);
        out.form(
            F::ProsperityOfficerSupported,
            officer && (self.have(WEALTH) || self.have(RESOURCE)),
        );
        out.form(F::ProsperityWealthWithOutput, wealth && self.have(OUTPUT));
        out.form(F::ProsperityKillingControlled, killing && self.have(OUTPUT));
        let season = match elem(self.day) {
            0 => matches!(self.month, B::Yin | B::Mao | B::Chen),
            3 => matches!(self.month, B::Shen | B::You | B::Xu),
            _ => false,
        };
        out.form(
            F::ProsperityOutputInSeason,
            season && !officer && !killing && !wealth && self.exposed(OUTPUT),
        );
        out.fault(
            K::ProsperityNoWealthOfficerButKillingResource,
            !self.have(WEALTH) && !self.have(OFFICER) && (killing || self.exposed(RESOURCE)),
            &[(R::KillingCombined, self.any_bound(KILLING))],
        );
        out.fault(
            K::ProsperityOfficerHurt,
            officer && self.exposed(HURTING),
            &[
                (R::HurtingCombined, self.all_bound(HURTING)),
                (R::ResourceExposed, self.active(RESOURCE)),
            ],
        );
        out.fault(
            K::ProsperityWealthWithKilling,
            wealth && killing,
            &[
                (R::KillingCombined, self.any_bound(KILLING)),
                (R::WealthCombined, self.all_bound(WEALTH)),
            ],
        );
        self.judge_mixed(out, K::OfficerAndKillingMixed, officer && killing);
    }

    // ───────────── 雜格 (ch. 47) ─────────────

    fn special(&self) -> Vec<SpecialPattern> {
        use SpecialPattern as P;
        let day = self.day;
        let element = elem(day);
        let officer_free = !self.exposed(OFFICER | KILLING);
        // 財根深或兩位: the chart is then judged by its wealth.
        let wealth_dominates =
            self.exposed(WEALTH) && (self.weight(WEALTH) >= 2 || self.main_count(WEALTH) > 0);
        let gate = officer_free && !wealth_dominates;
        let all_storage = self.branches().all(|(_, b)| is_storage(b)) && is_storage(self.month);
        let mut out = Vec::new();

        let one_direction = if element == 2 {
            all_storage
        } else {
            in_season(element, self.month) && self.full_frames().any(|(_, e)| e == element)
        };
        if one_direction && gate {
            out.push(P::OneDirection);
        }

        for k in [MONTH, HOUR] {
            let Some(partner) = self.stems[k] else {
                continue;
            };
            if day.index().abs_diff(partner.index()) != 5 {
                continue;
            }
            // 甲己 earth, 乙庚 metal, 丙辛 water, 丁壬 wood, 戊癸 fire.
            let result = [2, 3, 4, 0, 1][usize::from(day.index() % 5)];
            let framed = if result == 2 {
                all_storage
            } else {
                self.full_frames()
                    .any(|(t, e)| e == result && t.contains(&self.month))
            };
            let controlled = self
                .exposed_stems()
                .any(|(i, s)| i != k && (elem(s) + 5 - result) % 5 == 3);
            if framed && !controlled {
                out.push(P::Transformation);
                break;
            }
        }

        if self.roots(element) == 0 && !self.active(RESOURCE) {
            let month_is = |gods: Gods| self.is(main_qi(self.month), gods);
            if self.weight(WEALTH) >= 3 && officer_free && month_is(WEALTH) {
                out.push(P::FollowWealth);
            }
            if self.weight(OFFICER | KILLING) >= 3
                && !self.exposed(OUTPUT)
                && month_is(OFFICER | KILLING)
            {
                out.push(P::FollowKilling);
            }
        }

        if !gate {
            return out;
        }
        let shows = |stems: &[S]| self.exposed_stems().any(|(_, s)| stems.contains(&s));

        let reverse = B::ALL.into_iter().any(|b| {
            let opposite = B::from_index(i32::from(b.index()) + 6);
            if self.count_branch(b) < 3 || self.has_branch(opposite) {
                return false;
            }
            let sought = self.god(main_qi(opposite));
            [WEALTH, OFFICER, KILLING]
                .into_iter()
                .any(|class| class & one(sought) != 0 && !self.anywhere(class))
        });
        if reverse {
            out.push(P::ReverseClash);
        }

        if let (Some(hour_stem), Some(hour_branch)) = (self.stems[HOUR], self.branches[HOUR]) {
            if day == S::Xin
                && (hour_stem, hour_branch) == (S::Wu, B::Zi)
                && self.exposed_stems().all(|(_, s)| elem(s) > 1)
            {
                out.push(P::FacingYang);
            }
            if matches!(day, S::Wu | S::Gui)
                && (hour_stem, hour_branch) == (S::Geng, B::Shen)
                && !self.exposed(OFFICER)
            {
                out.push(P::CombineProsperity);
            }
            if day == S::Gui
                && hour_branch == B::Yin
                && !self.has_branch(B::Shen)
                && !shows(&[S::Geng, S::Wu, S::Ji])
            {
                out.push(P::PunishCombine);
            }
        }
        if day == S::Geng
            && matches!(self.month, B::Shen | B::Chen)
            && [B::Shen, B::Zi, B::Chen]
                .into_iter()
                .all(|b| self.has_branch(b))
            && !self.has_branch(B::Si)
            && !self.has_branch(B::Wu)
            && !shows(&[S::Bing, S::Ding])
        {
            out.push(P::WellRail);
        }
        if matches!(day, S::Xin | S::Gui)
            && self.branches[DAY] == Some(B::Chou)
            && self.count_branch(B::Chou) >= 3
            && !self.has_branch(B::Zi)
            && !self.has_branch(B::Si)
            && !shows(&[S::Bing, S::Ding, S::Wu, S::Ji])
        {
            out.push(P::DistantChouSi);
        }
        out
    }
}

#[derive(Default)]
struct Findings {
    formations: Vec<Formation>,
    faults: Vec<Fault>,
}

impl Findings {
    fn form(&mut self, formation: Formation, holds: bool) {
        if holds {
            self.formations.push(formation);
        }
    }

    fn fault(&mut self, kind: FaultKind, fires: bool, rescues: &[(Rescue, bool)]) {
        if fires {
            let rescues = rescues
                .iter()
                .filter_map(|&(rescue, applies)| applies.then_some(rescue))
                .collect();
            self.faults.push(Fault { kind, rescues });
        }
    }
}
