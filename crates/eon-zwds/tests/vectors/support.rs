//! Chart construction and notation shared by the spec vector tests.

use eon_core::birth::{BirthInfo, Gender};
use eon_zwds::calendar::lunar_to_birth_info;
use eon_zwds::chart::{
    build_chart_from_lunar_with_options, LunarStandard, ZwdsOptions, ZwdsSchool,
};
use eon_zwds::{PalaceIndex, ZwdsChart, ZwdsStar};
use serde_json::Value;

/// Branches by palace index (寅 = 0).
const BRANCHES: [char; 12] = [
    '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥', '子', '丑',
];

pub fn branch(palace: PalaceIndex) -> String {
    BRANCHES[palace].to_string()
}

pub fn palace_of(branch: &str) -> PalaceIndex {
    BRANCHES
        .iter()
        .position(|&b| branch.starts_with(b))
        .unwrap_or_else(|| panic!("not a branch: {branch}"))
}

/// Chart of a vector: lunar `Y-M-D`, hour-branch index `t` (non-leap month).
pub fn chart(lunar: &str, t: u32, gender: &str, options: ZwdsOptions) -> ZwdsChart {
    let mut parts = lunar.split('-').map(|p| p.parse::<u32>().unwrap());
    let (y, m, d) = (
        parts.next().unwrap() as i32,
        parts.next().unwrap(),
        parts.next().unwrap(),
    );
    let info = lunar_to_birth_info(y, m, d, false, 2 * t);
    let gender = match gender {
        "m" => Gender::Male,
        "f" => Gender::Female,
        other => panic!("gender {other}"),
    };
    let birth = BirthInfo::solar(y, 1, 1, 2 * t, 0).with_gender(gender);
    build_chart_from_lunar_with_options(&info, &birth, options).unwrap()
}

/// Default options in the Chinese lunar calendar, which the reference implementations use.
pub fn standard() -> ZwdsOptions {
    ZwdsOptions {
        lunar_standard: LunarStandard::Chinese,
        ..ZwdsOptions::default()
    }
}

pub fn zhongzhou() -> ZwdsOptions {
    ZwdsOptions {
        school: ZwdsSchool::ZhongZhou,
        ..standard()
    }
}

/// The star named `hanja`, searched among every star a chart places.
pub fn star_palace(chart: &ZwdsChart, hanja: &str) -> Option<PalaceIndex> {
    chart
        .palaces
        .iter()
        .find(|p| p.stars.iter().any(|s| s.star.hanja() == hanja))
        .map(|p| p.index)
}

pub fn stars_hanja(stars: [ZwdsStar; 4]) -> Vec<String> {
    stars.iter().map(|s| s.hanja().to_string()).collect()
}

pub fn jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

pub fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_else(|| panic!("{key} in {v}"))
}
