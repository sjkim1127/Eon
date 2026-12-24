//! Zi Wei Dou Shu destiny patterns (格局).
//!
//! Every rule reads a view of one chart layer: the natal chart, or a 大限 / 童限 / 流年 limit
//! whose 命宮, 四化 and flow stars differ while the physical palaces stay the same.
//!
//! Pattern conditions vary widely between books. The rules added beyond Eon's original set are the
//! readings of `x-iztro` 0.10.0 (MIT, Copyright (c) 2026 x-haose); where an original Eon rule is
//! wider than that reading the union is reported, and `variant` or `broken` marks the difference.
//!
//! Where 《紫微斗數全書》 states a condition that reading leaves out or changes, the book is followed
//! (雄宿朝元, 泛水桃花, 梁馬飄蕩, 極居卯酉, 祿衰馬困, 日月夾財). 丹墀桂墀, 鈴昌陀武 and 文桂文華 have
//! no condition in the book and follow modern 中州派 and handbook readings.

mod info;
mod rules;
mod view;

pub(crate) use view::{PatternView, ViewStar};

use crate::types::{DestinyPattern, PalaceData, PalaceIndex, StarInPalace, ZwdsStar};
use std::collections::HashMap;

/// Patterns of a natal chart from its palaces and star positions (no 身宮).
///
/// Stars listed only in `star_positions` are added to the palaces they name.
pub fn analyze_destiny_patterns(
    soul_idx: usize,
    star_positions: &HashMap<ZwdsStar, usize>,
    palaces: &[PalaceData; 12],
) -> Vec<DestinyPattern> {
    let mut palaces = palaces.clone();
    let mut extra: Vec<(ZwdsStar, usize)> = star_positions
        .iter()
        .map(|(&star, &pos)| (star, pos % 12))
        .filter(|&(star, _)| {
            palaces
                .iter()
                .all(|p| p.stars.iter().all(|s| s.star != star))
        })
        .collect();
    // `HashMap` order differs between runs and must not decide evidence order.
    extra.sort_unstable();
    for (star, pos) in extra {
        palaces[pos].stars.push(StarInPalace {
            star,
            si_hua: None,
            brightness: crate::brightness::get_star_brightness(star, pos),
        });
    }
    rules::evaluate(&PatternView::natal(soul_idx % 12, None, &palaces))
}

/// Patterns of a natal chart, reading both the 命宮 and the 身宮.
pub fn analyze_natal_patterns(
    soul_idx: PalaceIndex,
    body_idx: PalaceIndex,
    palaces: &[PalaceData; 12],
) -> Vec<DestinyPattern> {
    rules::evaluate(&PatternView::natal(
        soul_idx % 12,
        Some(body_idx % 12),
        palaces,
    ))
}

/// Patterns of a 大限 / 童限 view; `yearly` and `minor_idx` serve 風雲際會.
pub(crate) fn decadal_patterns(
    decadal: &PatternView,
    yearly: &PatternView,
    minor_idx: PalaceIndex,
) -> Vec<DestinyPattern> {
    rules::evaluate_decadal(decadal, yearly, minor_idx)
}

/// Patterns of a 流年 view.
pub(crate) fn yearly_patterns(view: &PatternView) -> Vec<DestinyPattern> {
    rules::evaluate_yearly(view)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ji_xiang_li_ming() {
        // :  (index 4)    .
        let soul_idx = 4;
        let mut star_positions = HashMap::new();
        star_positions.insert(ZwdsStar::ZiWei, 4);

        let mut palaces = vec![];
        for i in 0..12 {
            let mut stars = vec![];
            if i == 4 {
                stars.push(StarInPalace {
                    star: ZwdsStar::ZiWei,
                    si_hua: None,
                    brightness: None,
                });
            }
            palaces.push(PalaceData {
                index: i,
                name: crate::types::PalaceName::Ming,
                heavenly_stem: "".to_string(),
                earthly_branch: "".to_string(),
                stars,
                daxian_range: None,
                is_current_liu_nian: false,
                twelve_gods: None,
            });
        }
        let palaces_arr: [PalaceData; 12] = palaces.try_into().unwrap();

        let patterns = analyze_destiny_patterns(soul_idx, &star_positions, &palaces_arr);
        assert!(patterns.iter().any(|p| p.name_hanja == "極向離明"));
    }

    #[test]
    fn test_sal_gong_geob_jo() {
        // :   /  .
        // =0(寅),  = 0, 6(), 4(), 8()
        let soul_idx = 0;
        let mut star_positions = HashMap::new();
        star_positions.insert(ZwdsStar::QiSha, 6); // QiSha in opposite palace
        star_positions.insert(ZwdsStar::DiKong, 4); // DiKong in wealth palace

        let mut palaces = vec![];
        for i in 0..12 {
            palaces.push(PalaceData {
                index: i,
                name: crate::types::PalaceName::Ming,
                heavenly_stem: "".to_string(),
                earthly_branch: "".to_string(),
                stars: vec![],
                daxian_range: None,
                is_current_liu_nian: false,
                twelve_gods: None,
            });
        }
        let palaces_arr: [PalaceData; 12] = palaces.try_into().unwrap();

        let patterns = analyze_destiny_patterns(soul_idx, &star_positions, &palaces_arr);
        assert!(patterns.iter().any(|p| p.name_hanja == "殺拱劫照"));
    }

    #[test]
    fn test_gi_wol_dong_ryang() {
        let soul_idx = 0;
        let mut star_positions = HashMap::new();
        star_positions.insert(ZwdsStar::TianJi, 0); // TianJi in Ming
        star_positions.insert(ZwdsStar::TaiYin, 6); // TaiYin in opposite
        star_positions.insert(ZwdsStar::TianTong, 4); // TianTong in wealth
        star_positions.insert(ZwdsStar::TianLiang, 8); // TianLiang in career

        let mut palaces = vec![];
        for i in 0..12 {
            palaces.push(PalaceData {
                index: i,
                name: crate::types::PalaceName::Ming,
                heavenly_stem: "".to_string(),
                earthly_branch: "".to_string(),
                stars: vec![],
                daxian_range: None,
                is_current_liu_nian: false,
                twelve_gods: None,
            });
        }
        let palaces_arr: [PalaceData; 12] = palaces.try_into().unwrap();

        let patterns = analyze_destiny_patterns(soul_idx, &star_positions, &palaces_arr);
        assert!(patterns.iter().any(|p| p.name_hanja == "機月同梁"));
    }

    #[test]
    fn test_zi_fu_lian_wu_xiang() {
        let soul_idx = 0;
        let mut star_positions = HashMap::new();
        star_positions.insert(ZwdsStar::ZiWei, 0); // ZiWei in Ming
        star_positions.insert(ZwdsStar::TianFu, 6); // TianFu in opposite
        star_positions.insert(ZwdsStar::LianZhen, 4); // LianZhen in wealth
        star_positions.insert(ZwdsStar::WuQu, 8); // WuQu in career
        star_positions.insert(ZwdsStar::TianXiang, 0); // TianXiang in Ming

        let mut palaces = vec![];
        for i in 0..12 {
            palaces.push(PalaceData {
                index: i,
                name: crate::types::PalaceName::Ming,
                heavenly_stem: "".to_string(),
                earthly_branch: "".to_string(),
                stars: vec![],
                daxian_range: None,
                is_current_liu_nian: false,
                twelve_gods: None,
            });
        }
        let palaces_arr: [PalaceData; 12] = palaces.try_into().unwrap();

        let patterns = analyze_destiny_patterns(soul_idx, &star_positions, &palaces_arr);
        assert!(patterns.iter().any(|p| p.name_hanja == "紫府廉武相"));
    }

    #[test]
    fn test_ge_ri_dong_gong() {
        // :  寅(0)     .
        let soul_idx = 0;
        let mut star_positions = HashMap::new();
        star_positions.insert(ZwdsStar::JuMen, 0);
        star_positions.insert(ZwdsStar::TaiYang, 0);

        let mut palaces = vec![];
        for i in 0..12 {
            palaces.push(PalaceData {
                index: i,
                name: crate::types::PalaceName::Ming,
                heavenly_stem: "".to_string(),
                earthly_branch: "".to_string(),
                stars: vec![],
                daxian_range: None,
                is_current_liu_nian: false,
                twelve_gods: None,
            });
        }
        let palaces_arr: [PalaceData; 12] = palaces.try_into().unwrap();

        let patterns = analyze_destiny_patterns(soul_idx, &star_positions, &palaces_arr);
        assert!(patterns.iter().any(|p| p.name_hanja == "巨日同宮"));
    }

    #[test]
    fn test_beom_su_dohwa() {
        // :  子(10)    .
        let soul_idx = 10;
        let mut star_positions = HashMap::new();
        star_positions.insert(ZwdsStar::TanLang, 10);

        let mut palaces = vec![];
        for i in 0..12 {
            palaces.push(PalaceData {
                index: i,
                name: crate::types::PalaceName::Ming,
                heavenly_stem: "".to_string(),
                earthly_branch: "".to_string(),
                stars: vec![],
                daxian_range: None,
                is_current_liu_nian: false,
                twelve_gods: None,
            });
        }
        let palaces_arr: [PalaceData; 12] = palaces.try_into().unwrap();

        let patterns = analyze_destiny_patterns(soul_idx, &star_positions, &palaces_arr);
        assert!(patterns.iter().any(|p| p.name_hanja == "泛水桃花"));
    }

    use crate::types::{DestinyPattern, PalaceName};

    /// Patterns of a chart holding only `stars`, each placed by its standard branch (子 = 0).
    /// `soul` is the standard branch of the 命宮.
    fn view_of(stars: &[(ZwdsStar, usize)]) -> [PalaceData; 12] {
        std::array::from_fn(|i| PalaceData {
            index: i,
            name: PalaceName::Ming,
            heavenly_stem: String::new(),
            earthly_branch: String::new(),
            stars: stars
                .iter()
                .filter(|(_, branch)| (branch + 10) % 12 == i)
                .map(|&(star, _)| StarInPalace {
                    star,
                    si_hua: None,
                    brightness: crate::brightness::get_star_brightness(star, i),
                })
                .collect(),
            daxian_range: None,
            is_current_liu_nian: false,
            twelve_gods: None,
        })
    }

    fn natal(soul: usize, stars: &[(ZwdsStar, usize)]) -> Vec<DestinyPattern> {
        rules::evaluate(&PatternView::natal(
            (soul + 10) % 12,
            None,
            &view_of(stars),
        ))
    }

    fn has(patterns: &[DestinyPattern], name: &str) -> bool {
        patterns.iter().any(|p| p.name_hanja == name)
    }

    const CHOU: usize = 1;
    const YIN: usize = 2;
    const MAO: usize = 3;
    const CHEN: usize = 4;
    const SI: usize = 5;
    const WU: usize = 6;
    const WEI: usize = 7;
    const XU: usize = 10;
    const HAI: usize = 11;

    #[test]
    fn xiong_su_chao_yuan_is_at_wei_or_shen() {
        use ZwdsStar::LianZhen;
        assert!(has(&natal(WEI, &[(LianZhen, WEI)]), "雄宿朝元"));
        assert!(!has(&natal(YIN, &[(LianZhen, YIN)]), "雄宿朝元"));
    }

    #[test]
    fn fan_shui_tao_hua_covers_hai() {
        use ZwdsStar::TanLang;
        assert!(has(&natal(HAI, &[(TanLang, HAI)]), "泛水桃花"));
    }

    #[test]
    fn liang_ma_piao_dang_needs_a_fallen_tian_liang() {
        use ZwdsStar::{TianLiang, TianMa};
        assert!(has(
            &natal(SI, &[(TianLiang, SI), (TianMa, SI)]),
            "梁馬飄蕩"
        ));
        assert!(!has(
            &natal(YIN, &[(TianLiang, YIN), (TianMa, YIN)]),
            "梁馬飄蕩"
        ));
    }

    #[test]
    fn dan_chi_gui_chi_needs_the_light_in_its_own_seat() {
        use ZwdsStar::{TaiYang, TaiYin};
        assert!(has(&natal(CHEN, &[(TaiYang, CHEN), (TaiYin, XU)]), "丹墀桂墀"));
        assert!(!has(
            &natal(MAO, &[(TaiYang, MAO), (TaiYin, HAI)]),
            "丹墀桂墀"
        ));
    }

    #[test]
    fn ling_chang_tuo_wu_needs_a_life_palace_at_chen_or_xu() {
        use ZwdsStar::{LingXing, TuoLuo, WenChang, WuQu};
        let at = |b| [(LingXing, b), (WenChang, b), (TuoLuo, b), (WuQu, b)];
        assert!(has(&natal(CHEN, &at(CHEN)), "鈴昌陀武"));
        assert!(!has(&natal(SI, &at(SI)), "鈴昌陀武"));
    }

    #[test]
    fn wen_gui_wen_hua_is_at_chou_or_wei() {
        use ZwdsStar::{WenChang, WenQu};
        assert!(has(
            &natal(CHOU, &[(WenChang, CHOU), (WenQu, CHOU)]),
            "文桂文華"
        ));
        assert!(!has(&natal(WU, &[(WenChang, WU), (WenQu, WU)]), "文桂文華"));
    }

    #[test]
    fn ji_ju_mao_you_needs_a_malefic() {
        use ZwdsStar::{DiKong, TanLang, ZiWei};
        let clean = [(ZiWei, MAO), (TanLang, MAO)];
        assert!(!has(&natal(MAO, &clean), "極居卯酉"));
        let hit = [(ZiWei, MAO), (TanLang, MAO), (DiKong, MAO)];
        assert!(has(&natal(MAO, &hit), "極居卯酉"));
    }

    #[test]
    fn lu_ma_patterns_are_read_from_the_life_palace() {
        use ZwdsStar::{LuCun, TianMa, TianXiang};
        let outside = natal(YIN, &[(LuCun, MAO), (TianMa, MAO), (TianXiang, MAO)]);
        assert!(!has(&outside, "祿馬交馳"));
        assert!(!has(&outside, "祿馬佩印"));
        let inside = natal(YIN, &[(LuCun, WU), (TianMa, WU), (TianXiang, WU)]);
        assert!(has(&inside, "祿馬交馳"));
        assert!(has(&inside, "祿馬佩印"));
    }

    #[test]
    fn ri_yue_jia_cai_covers_wu_qu_in_the_life_palace() {
        use ZwdsStar::{TaiYang, TaiYin, WuQu};
        let patterns = natal(CHOU, &[(WuQu, CHOU), (TaiYang, 0), (TaiYin, YIN)]);
        assert!(patterns
            .iter()
            .any(|p| p.name_hanja == "日月夾財" && p.variant.as_deref() == Some("wu_qu_soul")));
    }

    #[test]
    fn lu_shuai_ma_kun_needs_qi_sha() {
        use ZwdsStar::{DiKong, LuCun, QiSha, QingYang, TianMa};
        let stars = [(LuCun, YIN), (DiKong, YIN), (TianMa, WU), (QingYang, WU)];
        let yearly = |stars: &[(ZwdsStar, usize)]| {
            rules::evaluate_yearly(&PatternView::natal(0, None, &view_of(stars)))
        };
        assert!(!has(&yearly(&stars), "祿衰馬困"));
        let mut with_killer = stars.to_vec();
        with_killer.push((QiSha, YIN));
        assert!(has(&yearly(&with_killer), "祿衰馬困"));
    }
}
