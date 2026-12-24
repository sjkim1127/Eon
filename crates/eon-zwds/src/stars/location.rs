//! Zi Wei Dou Shu Minor Stars placement module.
//!
//! Places LuCun, QingYang, TuoLuo, TianMa, HuoXing, LingXing, DiKong, DiJie, and ~30 minor stars.

use crate::palace::{fix_index, std_idx_to_zwds_idx};
use crate::types::{PalaceIndex, ZwdsStar};
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::stem::HeavenlyStem;

/// Calculate LuCun, QingYang, TuoLuo branch indices
pub fn place_lucun_qingyang_tuoluo(
    year_stem: HeavenlyStem,
) -> (PalaceIndex, PalaceIndex, PalaceIndex) {
    let lucun = match year_stem {
        HeavenlyStem::Jia => 0,  // 寅
        HeavenlyStem::Yi => 1,   // 卯
        HeavenlyStem::Bing => 3, // 巳
        HeavenlyStem::Ding => 4, // 午
        HeavenlyStem::Wu => 3,   // 巳
        HeavenlyStem::Ji => 4,   // 午
        HeavenlyStem::Geng => 6, // 申
        HeavenlyStem::Xin => 7,  // 酉
        HeavenlyStem::Ren => 9,  // 亥
        HeavenlyStem::Gui => 10, // 子
    };
    let qingyang = fix_index(lucun as i32 + 1);
    let tuoluo = fix_index(lucun as i32 - 1);
    (lucun, qingyang, tuoluo)
}

/// Calculate TianMa branch index
pub fn place_tianma(year_branch_std_idx: usize) -> PalaceIndex {
    let branch = EarthlyBranch::from_index(year_branch_std_idx as i32);
    match branch {
        EarthlyBranch::Yin | EarthlyBranch::Wu | EarthlyBranch::Xu => 6, // 申
        EarthlyBranch::Shen | EarthlyBranch::Zi | EarthlyBranch::Chen => 0, // 寅
        EarthlyBranch::Si | EarthlyBranch::You | EarthlyBranch::Chou => 9, // 亥
        EarthlyBranch::Hai | EarthlyBranch::Mao | EarthlyBranch::Wei => 3, // 巳
    }
}

/// Calculate HuoXing and LingXing branch indices
pub fn place_huoxing_lingxing(
    year_branch_std_idx: usize,
    time_branch_std_idx: usize,
) -> (PalaceIndex, PalaceIndex) {
    let branch = EarthlyBranch::from_index(year_branch_std_idx as i32);
    let t = time_branch_std_idx as i32;

    let (huo_start, ling_start) = match branch {
        EarthlyBranch::Yin | EarthlyBranch::Wu | EarthlyBranch::Xu => (11, 1), // =丑(11), =卯(1)
        EarthlyBranch::Shen | EarthlyBranch::Zi | EarthlyBranch::Chen => (0, 8), // =寅(0), =戌(8)
        EarthlyBranch::Si | EarthlyBranch::You | EarthlyBranch::Chou => (1, 8), // =卯(1), =戌(8)
        EarthlyBranch::Hai | EarthlyBranch::Mao | EarthlyBranch::Wei => (7, 8), // =酉(7), =戌(8)
    };

    let huoxing = fix_index(huo_start + t);
    let lingxing = fix_index(ling_start + t);

    (huoxing, lingxing)
}

/// (地劫) (地空) ZWDS   
pub fn place_dijie_dikong(time_branch_std_idx: usize) -> (PalaceIndex, PalaceIndex) {
    let t = time_branch_std_idx as i32;
    let dijie = fix_index(9 + t); // 亥(9)
    let dikong = fix_index(9 - t); // 亥(9)
    (dijie, dikong)
}

/// Places auxiliary stars based on lunar month.
pub fn place_month_stars(lunar_month: u32) -> Vec<(ZwdsStar, PalaceIndex)> {
    let m = lunar_month as i32;
    let mut stars = Vec::new();

    // (天刑): 酉(7)
    stars.push((ZwdsStar::TianXing, fix_index(7 + m - 1)));
    // (天姚): 丑(11)
    stars.push((ZwdsStar::TianYao, fix_index(11 + m - 1)));

    // (解神): 1,2->申(6), 3,4->戌(8), two palaces on every two months.
    let jieshen = fix_index(6 + 2 * ((lunar_month - 1) / 2) as i32);
    stars.push((ZwdsStar::JieShen, jieshen));

    // (陰煞): 1->寅(0), 2->子(10)...
    let yinsha = fix_index(-2 * (((lunar_month - 1) % 6) as i32));
    stars.push((ZwdsStar::YinSha, yinsha));

    // (天月): 戌 巳 辰 寅 未 卯 亥 未 寅 午 戌 寅 for months 1-12.
    let tianyue_table = [8, 3, 2, 0, 5, 1, 9, 5, 0, 4, 8, 0];
    let tianyue = tianyue_table[(lunar_month as usize - 1) % 12];
    stars.push((ZwdsStar::TianYueStar, tianyue));

    // (天巫): 1,5,9->巳(3)...
    let tianwu = match (lunar_month - 1) % 4 {
        0 => 3, // 巳
        1 => 6, // 申
        2 => 0, // 寅
        3 => 9, // 亥
        _ => unreachable!(),
    };
    stars.push((ZwdsStar::TianWu, tianwu));

    stars
}

/// Places auxiliary stars based on birth hour branch.
pub fn place_hour_stars(time_branch_std_idx: usize) -> Vec<(ZwdsStar, PalaceIndex)> {
    let t = time_branch_std_idx as i32;
    let mut stars = Vec::new();

    // (台輔): 午(4)
    stars.push((ZwdsStar::TaiFu, fix_index(4 + t)));
    // (封誥): 寅(0)
    stars.push((ZwdsStar::FengGao, fix_index(t)));

    stars
}

/// Places auxiliary stars based on lunar day.
pub fn place_day_stars(
    lunar_day: u32,
    zuofu_idx: PalaceIndex,
    youbi_idx: PalaceIndex,
    wenchang_idx: PalaceIndex,
    wenqu_idx: PalaceIndex,
) -> Vec<(ZwdsStar, PalaceIndex)> {
    let d = lunar_day as i32;
    let mut stars = Vec::new();

    // (三台):
    stars.push((ZwdsStar::SanTai, fix_index(zuofu_idx as i32 + d - 1)));
    // (八座):
    stars.push((ZwdsStar::BaZuo, fix_index(youbi_idx as i32 - d + 1)));
    // (恩光):
    stars.push((ZwdsStar::EnGuang, fix_index(wenchang_idx as i32 + d - 2)));
    // (天貴):
    stars.push((ZwdsStar::TianGui, fix_index(wenqu_idx as i32 + d - 2)));

    stars
}

/// Places auxiliary stars based on year branch.
pub fn place_year_branch_stars(year_branch_std_idx: usize) -> Vec<(ZwdsStar, PalaceIndex)> {
    // The rules below count the year branch from 子 = 0; only the resulting
    // palace index is 寅-based.
    let y = year_branch_std_idx as i32;
    let mut stars = Vec::new();

    // (紅鸞): 卯(1)
    let hongluan = fix_index(1 - y);
    stars.push((ZwdsStar::HongLuan, hongluan));
    // (天喜):
    stars.push((ZwdsStar::TianXi, fix_index(hongluan as i32 + 6)));

    // (華蓋) & (咸池) & (劫殺)
    let branch = EarthlyBranch::from_index(year_branch_std_idx as i32);
    let (huagai, xianchi, jiesha) = match branch {
        EarthlyBranch::Yin | EarthlyBranch::Wu | EarthlyBranch::Xu => (8, 1, 9), // 戌, 卯, 亥
        EarthlyBranch::Shen | EarthlyBranch::Zi | EarthlyBranch::Chen => (2, 7, 3), // 辰, 酉, 巳
        EarthlyBranch::Si | EarthlyBranch::You | EarthlyBranch::Chou => (11, 4, 0), // 丑, 午, 寅
        EarthlyBranch::Hai | EarthlyBranch::Mao | EarthlyBranch::Wei => (5, 10, 6), // 未, 子, 申
    };
    stars.push((ZwdsStar::HuaGai, huagai));
    stars.push((ZwdsStar::XianChi, xianchi));
    stars.push((ZwdsStar::JieSha, jiesha));

    // (孤辰) & (寡宿)
    let (guchen, guasu) = match branch {
        EarthlyBranch::Yin | EarthlyBranch::Mao | EarthlyBranch::Chen => (3, 11), // 巳, 丑
        EarthlyBranch::Si | EarthlyBranch::Wu | EarthlyBranch::Wei => (6, 2),     // 申, 辰
        EarthlyBranch::Shen | EarthlyBranch::You | EarthlyBranch::Xu => (9, 5),   // 亥, 未
        EarthlyBranch::Hai | EarthlyBranch::Zi | EarthlyBranch::Chou => (0, 8),   // 寅, 戌
    };
    stars.push((ZwdsStar::GuChen, guchen));
    stars.push((ZwdsStar::GuaSu, guasu));

    // (龍池): 辰(2)
    stars.push((ZwdsStar::LongChi, fix_index(2 + y)));
    // (鳳閣): 戌(8)
    stars.push((ZwdsStar::FengGe, fix_index(8 - y)));

    // (天哭): 午(4)
    stars.push((ZwdsStar::TianKu, fix_index(4 - y)));
    // (天虛): 午(4)
    stars.push((ZwdsStar::TianXu, fix_index(4 + y)));

    // (天空): the palace after the year branch (寅-based palace y - 2)
    stars.push((ZwdsStar::TianKong, fix_index(y - 2 + 1)));

    // The tables below give standard branch indices (子 = 0) by year branch 子..亥.
    let yb = year_branch_std_idx % 12;
    const FEI_LIAN: [usize; 12] = [8, 9, 10, 5, 6, 7, 2, 3, 4, 11, 0, 1];
    for (star, std) in [
        // 天德: 酉 counted forward from 子.
        (ZwdsStar::TianDe, (9 + yb) % 12),
        // 月德: 巳 counted forward from 子.
        (ZwdsStar::YueDe, (5 + yb) % 12),
        (ZwdsStar::FeiLian, FEI_LIAN[yb]),
        // 破碎: 巳 丑 酉 repeating.
        (ZwdsStar::PoSui, [5, 1, 9][yb % 3]),
        // 年解: 戌 counted backwards.
        (ZwdsStar::NianJie, (10 + 12 - yb) % 12),
    ] {
        stars.push((star, std_idx_to_zwds_idx(std)));
    }

    stars
}

/// Places auxiliary stars based on year stem.
pub fn place_year_stem_stars(
    year_stem: HeavenlyStem,
    year_branch_std_idx: usize,
    soul_idx: PalaceIndex,
    body_idx: PalaceIndex,
) -> Vec<(ZwdsStar, PalaceIndex)> {
    // 天才 and 天壽 count the year branch from 子 = 0.
    let y = year_branch_std_idx as i32;
    let mut stars = Vec::new();

    // (天才):
    stars.push((ZwdsStar::TianCai, fix_index(soul_idx as i32 + y)));
    // (天壽):
    stars.push((ZwdsStar::TianShou, fix_index(body_idx as i32 + y)));

    let s_idx = year_stem.index() as usize;

    // (天官)
    let tianguan_table = [5, 2, 3, 0, 1, 7, 9, 7, 8, 4];
    stars.push((ZwdsStar::TianGuan, tianguan_table[s_idx]));

    // (天福)
    let tianfu_table = [7, 6, 10, 9, 1, 0, 4, 3, 4, 3];
    stars.push((ZwdsStar::TianFu2, tianfu_table[s_idx]));

    // (天廚)
    let tianchu_table = [3, 4, 10, 3, 4, 6, 0, 4, 7, 9];
    stars.push((ZwdsStar::TianChu, tianchu_table[s_idx]));

    // 截路 (yang member of the 截路空亡 pair) and 空亡 (yin member).
    stars.push((ZwdsStar::JieLu, std_idx_to_zwds_idx(JIE_LU[s_idx])));
    stars.push((ZwdsStar::KongWang, std_idx_to_zwds_idx(KONG_WANG[s_idx])));

    // 旬空: of the two branches outside the 旬 of the birth-year ganzhi, the one with the
    // parity of the year branch. `start` is the branch of the 甲 year opening the 旬.
    let yb = year_branch_std_idx % 12;
    let start = (yb + 12 - s_idx) % 12;
    let first = (start + 10) % 12;
    let xunkong = if first % 2 == yb % 2 {
        first
    } else {
        (start + 11) % 12
    };
    stars.push((ZwdsStar::XunKong, std_idx_to_zwds_idx(xunkong)));

    stars
}

/// 截路 by year stem 甲..癸, as standard branch indices.
const JIE_LU: [usize; 10] = [8, 6, 4, 2, 0, 8, 6, 4, 2, 0];
/// 空亡 by year stem 甲..癸, as standard branch indices.
const KONG_WANG: [usize; 10] = [9, 7, 5, 3, 1, 9, 7, 5, 3, 1];

/// The stars only the 中州派 places: 龍德, 截空 and 大耗.
pub fn place_zhongzhou_stars(
    year_stem: HeavenlyStem,
    year_branch_std_idx: usize,
) -> Vec<(ZwdsStar, PalaceIndex)> {
    let yb = year_branch_std_idx % 12;
    let s_idx = year_stem.index() as usize;
    // 大耗 by year branch 子..亥: 未午酉申亥戌丑子卯寅巳辰.
    const DA_HAO: [usize; 12] = [7, 6, 9, 8, 11, 10, 1, 0, 3, 2, 5, 4];
    let jiekong = if s_idx.is_multiple_of(2) {
        JIE_LU[s_idx]
    } else {
        KONG_WANG[s_idx]
    };
    [
        (ZwdsStar::LongDe, (yb + 7) % 12),
        (ZwdsStar::JieKong, jiekong),
        (ZwdsStar::DaHao, DA_HAO[yb]),
    ]
    .into_iter()
    .map(|(star, std)| (star, std_idx_to_zwds_idx(std)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Palace branches in `PalaceIndex` order (寅 = 0).
    const PALACE_BRANCHES: [char; 12] = [
        '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥', '子', '丑',
    ];

    /// The branch each star occupies for year branches 子 through 亥.
    fn positions_by_year(
        star: ZwdsStar,
        place: impl Fn(usize) -> Vec<(ZwdsStar, usize)>,
    ) -> String {
        (0..12)
            .map(|year_branch| {
                let (_, palace) = place(year_branch)
                    .into_iter()
                    .find(|(placed, _)| *placed == star)
                    .expect("star is placed");
                PALACE_BRANCHES[palace]
            })
            .collect()
    }

    #[test]
    fn year_branch_stars_count_from_zi() {
        // Written out from the placement rules, which take 子 as the first
        // year branch; iztro 2.7.1 `src/star/location.ts` uses the same rules.
        let expected = [
            (ZwdsStar::HongLuan, "卯寅丑子亥戌酉申未午巳辰"),
            (ZwdsStar::TianXi, "酉申未午巳辰卯寅丑子亥戌"),
            (ZwdsStar::LongChi, "辰巳午未申酉戌亥子丑寅卯"),
            (ZwdsStar::FengGe, "戌酉申未午巳辰卯寅丑子亥"),
            (ZwdsStar::TianKu, "午巳辰卯寅丑子亥戌酉申未"),
            (ZwdsStar::TianXu, "午未申酉戌亥子丑寅卯辰巳"),
            // 天空 is the palace after the year branch itself.
            (ZwdsStar::TianKong, "丑寅卯辰巳午未申酉戌亥子"),
        ];
        let actual =
            expected.map(|(star, _)| (star, positions_by_year(star, place_year_branch_stars)));
        assert_eq!(actual, expected.map(|(star, row)| (star, row.to_string())));
    }

    #[test]
    fn tiancai_and_tianshou_count_from_zi() {
        // 命宮 in 寅 and 身宮 in 辰: each star starts there for a 子 year and
        // moves forward one palace per year branch.
        let place = |year_branch| place_year_stem_stars(HeavenlyStem::Jia, year_branch, 0, 2);
        let actual = [
            positions_by_year(ZwdsStar::TianCai, place),
            positions_by_year(ZwdsStar::TianShou, place),
        ];
        assert_eq!(
            actual,
            ["寅卯辰巳午未申酉戌亥子丑", "辰巳午未申酉戌亥子丑寅卯"]
        );
    }

    /// The branch `star` occupies for lunar birth months 1 through 12.
    fn positions_by_month(star: ZwdsStar) -> String {
        (1..=12)
            .map(|month| {
                let (_, palace) = place_month_stars(month)
                    .into_iter()
                    .find(|(placed, _)| *placed == star)
                    .expect("star is placed");
                PALACE_BRANCHES[palace]
            })
            .collect()
    }

    #[test]
    fn jie_shen_moves_two_palaces_every_two_months() {
        // 正二在申, 三四在戌, 五六在子, 七八在寅, 九十在辰, 十一十二在午.
        assert_eq!(
            positions_by_month(ZwdsStar::JieShen),
            "申申戌戌子子寅寅辰辰午午"
        );
    }

    #[test]
    fn tian_yue_follows_the_month_verse() {
        // 一犬二蛇三在龍, 四虎五羊六兔宮, 七豬八羊九在虎, 十馬冬犬臘寅中.
        assert_eq!(
            positions_by_month(ZwdsStar::TianYueStar),
            "戌巳辰寅未卯亥未寅午戌寅"
        );
    }
}
