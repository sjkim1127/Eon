//! 調候 (climate regulation): the stems 窮通寶鑑 asks for, by day stem and solar-term month.
//!
//! The table follows the month sections of 窮通寶鑑 (zh.wikisource 穷通宝鉴, revision 2294674;
//! Wikisource text is available under CC BY-SA). `primary` holds the stems a section names as
//! 用神, in its order; `support` the helpers, fallbacks and remedies named in the same month or
//! season text. Each cell carries its source quote (`//` separates two quotes). Splitting the
//! prose into the two lists is an editorial reading.

use crate::analysis::classical_stars::natal_pillars;
use crate::analysis::spirit_markers::PillarPosition;
use crate::core::branch::EarthlyBranch;
use crate::core::pillars::FourPillars;
use crate::core::stem::HeavenlyStem::{self, *};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};

/// The stems of one cell: `(primary, support)`.
type StemLists = (&'static [HeavenlyStem], &'static [HeavenlyStem]);

/// `TIAOHOU[day_stem][month]`; month 0 = 寅 ... 11 = 丑.
const TIAOHOU: [[StemLists; 12]; 10] = [
    // 甲 Jia
    [
        (&[Bing, Gui], &[Geng, Wu]), // 寅 丙癸+庚戊: 得丙癸逢，富贵双全 // 总之正二月甲木，有庚戊者上命
        (&[Geng], &[Wu, Ding]), // 卯 庚+戊丁: 庚金得所，名阳刃驾杀 // 有庚戊者上命。如有丁透，大富大贵之命也
        (&[Geng], &[Ren]),      // 辰 庚+壬: 先取庚金，次用壬水
        (&[Gui, Ding], &[Geng]), // 巳 癸丁+庚: 先癸后丁 // 或癸丁与庚齐透天干
        (&[Gui, Ding], &[Geng]), // 午 癸丁+庚: 五月先癸后丁庚金次之
        (&[Ding], &[Geng, Gui]), // 未 丁+庚癸: 六月三伏生寒，丁火退气。先丁后庚，无癸亦可
        (&[Ding], &[Geng]),     // 申 丁+庚: 丁火为尊，庚金次之
        (&[Ding], &[Bing, Geng]), // 酉 丁+丙庚: 丁火为先，次用丙火，庚金再次
        (&[Ding, Gui], &[Ren, Geng]), // 戌 丁癸+壬庚: 独爱丁火，壬癸滋扶 // 九月甲木，耑用丁癸 // 凡四季甲木，总不外乎庚金
        (&[Geng, Ding], &[Bing, Wu]), // 亥 庚丁+丙戊: 庚丁为要，丙火次之。忌壬水泛身，须戊土制之
        (&[Ding, Geng], &[Bing]),     // 子 丁庚+丙: 丁先庚后，丙火佐之
        (&[Geng, Ding], &[]),         // 丑 庚丁+-: 先用庚噼甲，方引丁火
    ],
    // 乙 Yi
    [
        (&[Bing], &[Gui]),            // 寅 丙+癸: 故以丙火为先，癸水次之
        (&[Bing], &[Gui]),            // 卯 丙+癸: 以丙为君，癸为臣
        (&[Gui], &[Bing]),            // 辰 癸+丙: 先癸后丙
        (&[Gui], &[Bing, Geng, Xin]), // 巳 癸+丙庚辛: 四月乙木专用癸水，丙火酌用，虽以庚辛佐癸
        (&[Gui], &[Bing]), // 午 癸+丙: 上半月属阳，仍用癸水。下半月属阴，三伏生寒，丙癸齐用
        (&[Gui], &[Bing]), // 未 癸+丙: 总之夏月之乙木，耑用癸水，丙火酌用
        (&[Ji], &[Bing, Gui]), // 申 己+丙癸: 七月喜己土为用，或不见丙癸。己土必不可少
        (&[Gui], &[Bing]), // 酉 癸+丙: 耑用癸水以滋桂萼 // 又宜用丙，癸水次之
        (&[Gui], &[Xin]),  // 戌 癸+辛: 必赖癸水滋养 // 又遇辛金发水之源
        (&[Bing], &[Wu]),  // 亥 丙+戊: 取丙为用，戊土次之
        (&[Bing], &[]),    // 子 丙+-: 故耑用丙火
        (&[Bing], &[]),    // 丑 丙+-: 木寒宜丙
    ],
    // 丙 Bing
    [
        (&[Ren], &[Geng]),          // 寅 壬+庚: 取壬为尊，庚金佐之
        (&[Ren], &[Ji]),            // 卯 壬+己: 耑用壬水 // 或无壬水，己土姑用
        (&[Ren], &[Jia]),           // 辰 壬+甲: 用壬水。或成土局，取甲为辅
        (&[Ren], &[Geng, Gui]),     // 巳 壬+庚癸: 宜专用壬水 // 得庚发水源 // 或无壬水，癸亦姑用
        (&[Ren], &[Geng, Gui]),     // 午 壬+庚癸: 五月亦耑用壬 // 丁多、兼看癸水
        (&[Ren], &[Geng]),          // 未 壬+庚: 壬水为用，取庚辅佐
        (&[Ren], &[Wu]),            // 申 壬+戊: 故仍用壬水，辅映光辉 // 如壬多，取戊制方妙
        (&[Ren], &[Gui]),           // 酉 壬+癸: 仍用壬水辅映 // 若无壬水，癸亦可用
        (&[Jia], &[Ren, Gui]), // 戌 甲+壬癸: 必须先用甲木，次取壬水 // 若无壬水，得癸透干，亦可
        (&[Jia, Wu, Geng], &[Ren]), // 亥 甲戊庚+壬: 得见甲戊庚出干，可云科甲 // 木旺宜庚，水旺宜戊，火旺用壬
        (&[Ren], &[Wu]),            // 子 壬+戊: 壬水为最，戊土佐之
        (&[Ren], &[Jia]),           // 丑 壬+甲: 喜壬为用。己土司令，土多又不可少甲
    ],
    // 丁 Ding
    [
        (&[Geng], &[Jia]),           // 寅 庚+甲: 非庚不能噼甲，何以引丁，姑用庚金
        (&[Geng], &[Jia]),           // 卯 庚+甲: 先庚后甲
        (&[Jia], &[Geng]),           // 辰 甲+庚: 先用甲木引丁制土，次看庚金
        (&[Jia], &[Geng]),           // 巳 甲+庚: 虽取甲引丁，必用庚噼甲
        (&[Ren], &[Geng, Gui]), // 午 壬+庚癸: 得庚壬两透者，科甲定然 // 得一癸透，名独杀当权 // 用壬者，金妻水子
        (&[Jia], &[Ren, Geng]), // 未 甲+壬庚: 专取甲木，壬水次之 // 无庚不妙
        (&[Jia], &[Geng, Bing, Wu]), // 申 甲+庚丙戊: 耑用甲木，金虽乘旺司权，无伤丁之理，仍取庚噼甲，为引火之物，或借丙暖金晒木 // 或一重壬水，又多见癸水，必以戊土为制
        (&[Jia, Bing, Geng], &[Wu]), // 酉 甲丙庚+戊: 八月甲丙庚皆用 // 或一重壬水，又多见癸水，必以戊土为制
        (&[Jia, Geng], &[Wu]), // 戌 甲庚+戊: 九月耑用甲庚 // 或一重壬水，又多见癸水，必以戊土为制
        (&[Jia], &[Geng]),     // 亥 甲+庚: 甲木为尊，庚金佐之
        (&[Jia], &[Geng, Wu, Gui]), // 子 甲+庚戊癸: 甲木为尊，庚金佐之，癸戊权宜酌用可也
        (&[Jia], &[Geng]),     // 丑 甲+庚: 甲木为尊，庚金佐之
    ],
    // 戊 Wu
    [
        (&[Bing], &[Jia, Gui]), // 寅 丙+甲癸: 正二月先丙后甲，癸又次之
        (&[Bing], &[Jia, Gui]), // 卯 丙+甲癸: 正二月先丙后甲，癸又次之
        (&[Jia], &[Bing, Gui]), // 辰 甲+丙癸: 三月先甲后丙，癸又次之
        (&[Jia], &[Bing, Gui]), // 巳 甲+丙癸: 故先用甲疏噼，次取丙癸为佐
        (&[Ren], &[Jia, Bing]), // 午 壬+甲丙: 先看壬水，次取甲木，丙火酌用
        (&[Gui], &[Bing, Jia]), // 未 癸+丙甲: 先看癸水，次用丙火甲木
        (&[Bing], &[Gui, Jia]), // 申 丙+癸甲: 先丙后癸，甲木次之
        (&[Bing], &[Gui]),      // 酉 丙+癸: 先丙后癸，不必木疏
        (&[Jia], &[Gui, Bing]), // 戌 甲+癸丙: 先看甲木，次取癸水 // 见金先用癸水，后取丙火
        (&[Jia], &[Bing]),      // 亥 甲+丙: 先用甲木，次取丙火
        (&[Bing], &[Jia]),      // 子 丙+甲: 丙火为专，甲木为佐
        (&[Bing], &[Jia]),      // 丑 丙+甲: 丙火为专，甲木为佐
    ],
    // 己 Ji
    [
        (&[Bing], &[Gui, Wu]), // 寅 丙+癸戊: 故丙为尊 // 壬多要见戊制 // 加一癸透，科甲自然
        (&[Jia], &[Gui, Bing]), // 卯 甲+癸丙: 先取甲木疏之，忌合。次取癸水润之
        (&[Bing], &[Gui, Jia]), // 辰 丙+癸甲: 先丙后癸，土暖而润，随用甲疏
        (&[Gui], &[Bing, Xin]), // 巳 癸+丙辛: 取癸为要，次用丙火 // 又加辛金生癸
        (&[Gui], &[Bing, Xin]), // 午 癸+丙辛: 取癸为要，次用丙火 // 又加辛金生癸
        (&[Gui], &[Bing, Xin]), // 未 癸+丙辛: 取癸为要，次用丙火 // 又加辛金生癸
        (&[Gui], &[Bing, Xin]), // 申 癸+丙辛: 癸先丙后 // 取辛辅癸
        (&[Gui], &[Bing, Xin]), // 酉 癸+丙辛: 先癸后丙，取辛辅癸
        (&[Jia, Gui], &[Bing, Xin]), // 戌 甲癸+丙辛: 取辛辅癸。九月土盛，宜甲木疏之
        (&[Bing], &[Jia, Wu]), // 亥 丙+甲戊: 取丙为尊，甲木参酌 // 惟初冬壬旺，取戊制之
        (&[Bing], &[Jia, Ding]), // 子 丙+甲丁: 取丙为尊，甲木参酌 // 余皆用丙丁
        (&[Bing], &[Jia, Ding]), // 丑 丙+甲丁: 取丙为尊，甲木参酌 // 余皆用丙丁
    ],
    // 庚 Geng
    [
        (&[Bing, Jia], &[Ding]), // 寅 丙甲+丁: 先用丙暖庚性，又虑土厚埋金，须甲疏洩 // 丙甲为上，丁火次之
        (&[Ding], &[Jia, Geng, Bing]), // 卯 丁+甲庚丙: 专用丁火，借甲引丁，借庚噼甲 // 无丁用丙者
        (&[Jia], &[Ding]),       // 辰 甲+丁: 故先甲后丁，不用庚噼甲
        (&[Ren], &[Wu, Bing]),   // 巳 壬+戊丙: 但先壬水，方得中和 // 次取戊土，丙火佐之
        (&[Ren], &[Gui]),        // 午 壬+癸: 专用壬水，癸又次之
        (&[Ding], &[Jia]),       // 未 丁+甲: 先用丁火，次取甲木
        (&[Ding], &[Jia]),       // 申 丁+甲: 专用丁火煅炼，次取甲木引丁
        (&[Ding, Jia], &[Bing]), // 酉 丁甲+丙: 用丁用甲，丙不可少
        (&[Jia], &[Ren]),        // 戌 甲+壬: 宜先用甲疏，后用壬洗
        (&[Ding], &[Bing, Jia]), // 亥 丁+丙甲: 非丁莫造，非丙不暖。丁甲两透
        (&[Ding, Jia], &[Bing]), // 子 丁甲+丙: 仍取丁甲，次取丙火照暖
        (&[Bing], &[Ding, Jia]), // 丑 丙+丁甲: 先取丙火解冻，次取丁火炼金，甲亦不可少
    ],
    // 辛 Xin
    [
        (&[Ji], &[Ren, Geng]),      // 寅 己+壬庚: 先己后壬。己为君，庚为佐
        (&[Ren], &[Jia]),           // 卯 壬+甲: 壬水为尊，见戊己为病。得甲制伏
        (&[Ren], &[Jia]),           // 辰 壬+甲: 先壬后甲
        (&[Ren], &[Jia, Gui]),      // 巳 壬+甲癸: 喜壬水之洗淘 // 有木制戊 // 癸透壬藏
        (&[Ren, Ji], &[Gui]),       // 午 壬己+癸: 须己壬兼用 // 壬、癸、己、三者皆用
        (&[Ren], &[Geng, Jia]),     // 未 壬+庚甲: 先用壬水，取庚佐之 // 但忌戊出，得甲制之
        (&[Ren], &[Jia, Wu]),       // 申 壬+甲戊: 壬水为尊，甲戊酌用可也
        (&[Ren], &[Jia]),           // 酉 壬+甲: 专用壬水淘洗 // 见甲制土、方妙
        (&[Ren], &[Jia]),           // 戌 壬+甲: 先壬后甲
        (&[Ren], &[Bing]),          // 亥 壬+丙: 先用壬水，次取丙火
        (&[Bing, Ren], &[Wu, Jia]), // 子 丙壬+戊甲: 壬丙两透，不见戊癸 // 或壬多有戊，丙甲出干者
        (&[Bing], &[Ren, Wu, Ji]),  // 丑 丙+壬戊己: 丙先壬后，戊己次之
    ],
    // 壬 Ren
    [
        (&[Geng], &[Bing, Wu]),  // 寅 庚+丙戊: 专用庚金，以丙为佐 // 有庚丙戊三者齐透
        (&[Wu, Xin], &[Geng]),   // 卯 戊辛+庚: 先戊后辛，庚金次之
        (&[Jia], &[Geng]),       // 辰 甲+庚: 先用甲疏季土，次取庚金
        (&[Ren], &[Xin, Geng]),  // 巳 壬+辛庚: 专取壬水比肩为助，次取辛金发源，且暗合丙火，庚金为佐
        (&[Gui], &[Geng, Xin]),  // 午 癸+庚辛: 取癸为用，取庚为佐 // 辛癸亦可参用
        (&[Xin], &[Jia, Gui]),   // 未 辛+甲癸: 先辛后甲，次取癸水
        (&[Wu], &[Ding]),        // 申 戊+丁: 专用戊土，次取丁火佐戊制庚
        (&[Jia], &[Geng]),       // 酉 甲+庚: 专用甲木，庚金次之
        (&[Jia], &[Bing]),       // 戌 甲+丙: 专用甲木，次用丙火
        (&[Wu, Bing], &[Geng]),  // 亥 戊丙+庚: 专用戊丙，次取庚金
        (&[Wu], &[Bing]),        // 子 戊+丙: 先取戊土，次用丙火
        (&[Bing], &[Ding, Jia]), // 丑 丙+丁甲: 先取丙火，丁甲为佐
    ],
    // 癸 Gui
    [
        (&[Xin], &[Bing, Geng]), // 寅 辛+丙庚: 先用辛金，生癸水之源，次用丙火照暖 // 辛金为主，庚金次之，丙亦不可少
        (&[Geng], &[Xin]),       // 卯 庚+辛: 专以庚金为用，辛金次之
        (&[Bing], &[Xin, Jia]),  // 辰 丙+辛甲: 专用丙火 // 尚宜辛甲佐之
        (&[Xin], &[Geng, Ren]),  // 巳 辛+庚壬: 喜辛金为用，无辛用庚 // 加以壬透
        (&[Geng, Xin], &[Ren]),  // 午 庚辛+壬: 庚辛壬参酌并用可也
        (&[Geng, Xin], &[Ren, Gui]), // 未 庚辛+壬癸: 专用庚辛 // 宜比劫助身
        (&[Ding], &[Jia]),       // 申 丁+甲: 必取丁火为用。或丁透有甲
        (&[Xin], &[Bing]),       // 酉 辛+丙: 故取辛金为用，丙火佐之
        (&[Xin, Jia], &[Ren, Gui]), // 戌 辛甲+壬癸: 专用辛金发水之源，要比肩滋甲制戊方妙 // 辛甲并用
        (&[Geng, Xin], &[Wu, Ding]), // 亥 庚辛+戊丁: 宜用庚辛为妙 // 若得戊透 // 得丁出制
        (&[Bing], &[Xin]),          // 子 丙+辛: 专用丙火解冻，庶不致成冰，又要辛金滋扶
        (&[Bing], &[Ding]),         // 丑 丙+丁: 宜丙火解冻 // 有丁出、颇吉
    ],
];

/// A cell that changes at the mid-term (中氣) of its month.
struct MidTermSplit {
    day_stem: HeavenlyStem,
    month_branch: EarthlyBranch,
    /// Solar term that opens the month (0 = 立春, two per month)
    opening_term: u8,
    mid_term: u8,
    primary: &'static [HeavenlyStem],
    support: &'static [HeavenlyStem],
}

const SPLITS: [MidTermSplit; 2] = [
    // 乙午 from 夏至: 上半月属阳，仍用癸水。下半月属阴，三伏生寒，丙癸齐用
    MidTermSplit {
        day_stem: Yi,
        month_branch: EarthlyBranch::Wu,
        opening_term: 8,
        mid_term: 9,
        primary: &[Bing, Gui],
        support: &[],
    },
    // 乙酉 from 秋分: 耑用癸水以滋桂萼 … 秋分后 … 又宜用丙，癸水次之
    MidTermSplit {
        day_stem: Yi,
        month_branch: EarthlyBranch::You,
        opening_term: 14,
        mid_term: 15,
        primary: &[Bing],
        support: &[Gui],
    },
];

fn split_for(day_stem: HeavenlyStem, month_branch: EarthlyBranch) -> Option<&'static MidTermSplit> {
    SPLITS
        .iter()
        .find(|s| s.day_stem == day_stem && s.month_branch == month_branch)
}

/// Whether the birth instant is at or after the mid-term of its month, for the cells that split
/// there: the last mid-term is then later than the last opening term. The instant of the term
/// counts. A birth the ephemeris cannot evaluate keeps the first half of the month.
fn after_mid_term(pillars: &FourPillars) -> bool {
    let Some(split) = split_for(pillars.day.stem, pillars.month.branch) else {
        return false;
    };
    let engine = AstroEngine::new();
    let last = |term| engine.find_previous_solar_term_time(pillars.birth_time, term);
    matches!(
        (last(split.mid_term), last(split.opening_term)),
        (Ok(mid), Ok(opening)) if mid > opening
    )
}

/// 支藏干: the stems a branch holds, main qi first (淵海子平: 「子宮癸水在其中，丑癸辛金己土同…」).
///
/// This is the table 透干 and 藏干 are read with. [`EarthlyBranch::jijanggan`] is the month
/// command table, which also lists the remnant qi a branch carries over (壬 in 子, 甲 in 卯, …).
const fn cang_gan(branch: EarthlyBranch) -> &'static [HeavenlyStem] {
    use EarthlyBranch as B;
    match branch {
        B::Zi => &[Gui],
        B::Chou => &[Ji, Gui, Xin],
        B::Yin => &[Jia, Bing, Wu],
        B::Mao => &[Yi],
        B::Chen => &[Wu, Yi, Gui],
        B::Si => &[Bing, Geng, Wu],
        B::Wu => &[Ding, Ji],
        B::Wei => &[Ji, Ding, Yi],
        B::Shen => &[Geng, Ren, Wu],
        B::You => &[Xin],
        B::Xu => &[Wu, Xin, Ding],
        B::Hai => &[Ren, Jia],
    }
}

/// A 調候 stem and where the chart has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TiaohouStem {
    pub stem: HeavenlyStem,
    /// 透干: pillar stems equal to it, the day pillar excluded
    pub visible: Vec<PillarPosition>,
    /// 藏干: pillar branches whose hidden stems contain it
    pub hidden: Vec<PillarPosition>,
}

/// The 調候 reading of a chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tiaohou {
    pub day_stem: HeavenlyStem,
    pub month_branch: EarthlyBranch,
    /// The mid-term (夏至 / 秋分) split entry applies
    pub after_mid_term: bool,
    pub primary: Vec<TiaohouStem>,
    pub support: Vec<TiaohouStem>,
}

/// Pure table lookup: `(primary, support)`. `after_mid_term` only changes the 乙午 and 乙酉 cells.
pub fn lookup(
    day_stem: HeavenlyStem,
    month_branch: EarthlyBranch,
    after_mid_term: bool,
) -> StemLists {
    if after_mid_term {
        if let Some(split) = split_for(day_stem, month_branch) {
            return (split.primary, split.support);
        }
    }
    // The columns run from 寅.
    let month = (usize::from(month_branch.index()) + 10) % 12;
    TIAOHOU[usize::from(day_stem.index())][month]
}

impl Tiaohou {
    pub fn from_pillars(pillars: &FourPillars) -> Self {
        let day_stem = pillars.day.stem;
        let month_branch = pillars.month.branch;
        let after_mid_term = after_mid_term(pillars);
        let (primary, support) = lookup(day_stem, month_branch, after_mid_term);

        let natal = natal_pillars(pillars);
        let locate = |stem: &HeavenlyStem| TiaohouStem {
            stem: *stem,
            visible: natal
                .iter()
                .filter(|(position, p)| *position != PillarPosition::Day && p.stem == *stem)
                .map(|(position, _)| *position)
                .collect(),
            hidden: natal
                .iter()
                .filter(|(_, p)| cang_gan(p.branch).contains(stem))
                .map(|(position, _)| *position)
                .collect(),
        };

        Self {
            day_stem,
            month_branch,
            after_mid_term,
            primary: primary.iter().map(locate).collect(),
            support: support.iter().map(locate).collect(),
        }
    }

    /// The primary stems in Hanja, e.g. `"丙癸"`.
    pub fn primary_text(&self) -> String {
        stems_text(&self.primary)
    }

    /// The support stems in Hanja, or `"none"`.
    pub fn support_text(&self) -> String {
        stems_text(&self.support)
    }
}

fn stems_text(stems: &[TiaohouStem]) -> String {
    if stems.is_empty() {
        "none".to_string()
    } else {
        stems.iter().map(|s| s.stem.hanja()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::branch::EarthlyBranch as B;

    fn hanja(stems: &[HeavenlyStem]) -> String {
        stems.iter().map(|s| s.hanja()).collect()
    }

    /// Cells quoted in the month sections of 窮通寶鑑: (day, month, primary, support).
    #[test]
    fn lookups_match_the_quoted_cells() {
        for (day, month, primary, support) in [
            (Jia, B::Yin, "丙癸", "庚戊"),
            (Jia, B::Hai, "庚丁", "丙戊"),
            (Bing, B::Zi, "壬", "戊"),
            (Wu, B::Wu, "壬", "甲丙"),
            (Geng, B::Wu, "壬", "癸"),
            (Xin, B::Zi, "丙壬", "戊甲"),
            (Gui, B::Wei, "庚辛", "壬癸"),
            (Jia, B::Chou, "庚丁", ""),
        ] {
            let (p, s) = lookup(day, month, false);
            assert_eq!(
                (hanja(p), hanja(s)),
                (primary.to_string(), support.to_string()),
                "{}{}",
                day.hanja(),
                month.hanja()
            );
        }
    }

    #[test]
    fn only_the_two_split_cells_change_after_the_mid_term() {
        for day in HeavenlyStem::ALL {
            for month in B::ALL {
                let changes = lookup(day, month, false) != lookup(day, month, true);
                let split = day == Yi && (month == B::Wu || month == B::You);
                assert_eq!(changes, split, "{}{}", day.hanja(), month.hanja());
            }
        }
    }

    #[test]
    fn every_cell_lists_each_stem_once_and_has_a_primary() {
        let cells: Vec<_> = TIAOHOU.iter().flatten().copied().collect();
        assert_eq!(cells.len(), 120);
        let splits = SPLITS.iter().map(|s| (s.primary, s.support));
        for (primary, support) in cells.into_iter().chain(splits) {
            assert!(!primary.is_empty());
            let all: Vec<_> = primary.iter().chain(support).collect();
            for (i, stem) in all.iter().enumerate() {
                assert!(
                    !all[i + 1..].contains(stem),
                    "duplicate {} in {} | {}",
                    stem.hanja(),
                    hanja(primary),
                    hanja(support)
                );
            }
        }
    }
}
