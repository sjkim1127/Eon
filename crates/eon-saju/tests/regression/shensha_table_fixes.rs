//! 天德 (Heavenly Virtue) and 天乙 (Tianyi Noble) table fixes.
//!
//! 天德 follows 神峰通考 「正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚」, where the
//! target is a branch in four months. 天乙 for a 辛 day is 寅午 (三命通會 卷三 「六辛逢馬虎」).

use chrono::{TimeZone, Utc};
use eon_saju::analysis::spirit_markers::{PillarPosition, SpiritMarker};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};

/// A chart written `year month day hour` in Hanja.
fn chart(text: &str) -> FourPillars {
    let pillars: Vec<GanZi> = text
        .split_whitespace()
        .map(|p| {
            (0..60)
                .map(GanZi::from_index)
                .find(|g| g.hanja() == p)
                .unwrap_or_else(|| panic!("unknown pillar {p}"))
        })
        .collect();
    FourPillars {
        year: pillars[0],
        month: pillars[1],
        day: pillars[2],
        hour: Some(pillars[3]),
        birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
        gender: eon_core::Gender::Male,
        raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
        supplementary_pillars: Default::default(),
    }
}

fn positions(pillars: &FourPillars, marker: SpiritMarker) -> Vec<PillarPosition> {
    let found = pillars.spirit_markers();
    [
        PillarPosition::Year,
        PillarPosition::Month,
        PillarPosition::Day,
        PillarPosition::Hour,
    ]
    .into_iter()
    .filter(|p| {
        found
            .markers
            .iter()
            .any(|m| m.marker == marker && m.position == *p)
    })
    .collect()
}

#[test]
fn heavenly_virtue_target_follows_the_classical_months() {
    use PillarPosition::{Day, Hour, Year};
    for (text, month, expected, is_stem) in [
        ("丙子 辛卯 乙亥 甲申", "卯 -> 申", vec![Hour], false),
        ("甲寅 庚午 乙亥 丁丑", "午 -> 亥", vec![Day], false),
        ("壬辰 丁未 癸未 甲寅", "未 -> 甲", vec![Hour], true),
        ("己巳 壬申 戊戌 癸亥", "申 -> 癸", vec![Hour], true),
        ("壬子 己酉 戊寅 庚申", "酉 -> 寅", vec![Day], false),
        ("癸巳 甲子 乙卯 癸未", "子 -> 巳", vec![Year], false),
    ] {
        let pillars = chart(text);
        assert_eq!(
            positions(&pillars, SpiritMarker::Tiande),
            expected,
            "天德 of {text} ({month})"
        );
        let analysis = pillars.spirit_markers();
        assert!(
            analysis
                .markers
                .iter()
                .filter(|m| m.marker == SpiritMarker::Tiande)
                .all(|m| m.is_stem == is_stem),
            "天德 stem/branch of {text} ({month})"
        );
    }
}

#[test]
fn tianyi_of_a_xin_day_is_yin_and_wu() {
    use PillarPosition::{Hour, Month};
    assert_eq!(
        positions(&chart("甲子 丙寅 辛卯 甲午"), SpiritMarker::Tianyi),
        vec![Month, Hour]
    );
    assert_eq!(
        positions(&chart("乙丑 己丑 辛未 乙未"), SpiritMarker::Tianyi),
        Vec::<PillarPosition>::new(),
        "丑 and 未 no longer count for 辛"
    );
}
