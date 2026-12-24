//! Zi Wei Dou Shu destiny patterns (格局).
//!
//! Every rule reads a view of one chart layer: the natal chart, or a 大限 / 童限 / 流年 limit
//! whose 命宮, 四化 and flow stars differ while the physical palaces stay the same.
//!
//! Pattern conditions vary widely between books. The rules added beyond Eon's original set are the
//! readings of `x-iztro` 0.10.0 (MIT, Copyright (c) 2026 x-haose); where an original Eon rule is
//! wider than that reading the union is reported, and `variant` or `broken` marks the difference.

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
}
