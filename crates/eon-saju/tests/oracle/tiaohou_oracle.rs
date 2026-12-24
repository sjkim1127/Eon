//! 調候 on real births: the two cells that split at the mid-term, the presence of the stems in a
//! chart, and how the recommendation ranks among the other Yongshin.
//!
//! Split dates and pillars come from `tyme4py` 1.5.3 (CST); the cells come from 窮通寶鑑.

use chrono::{Datelike, NaiveDate, TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_saju::analysis::spirit_markers::PillarPosition::{self, Day, Hour};
use eon_saju::analysis::tiaohou::{Tiaohou, TiaohouStem};
use eon_saju::analysis::yongshin::{
    calculate_humidity_index, calculate_thermal_index, YongshinAnalysis, YongshinType,
};
use eon_saju::core::config::AnalysisConfig;
use eon_saju::core::element::Element;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::core::stem::HeavenlyStem;

fn born(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> FourPillars {
    let input = SajuInput::new_solar(year, month, day, hour, minute).with_timezone_offset(8.0);
    FourPillars::calculate(&input).expect("pillars")
}

fn written(p: &FourPillars) -> String {
    [Some(p.year), Some(p.month), Some(p.day), p.hour]
        .into_iter()
        .flatten()
        .map(|g| g.hanja())
        .collect::<Vec<_>>()
        .join(" ")
}

fn hanja(stems: &[TiaohouStem]) -> String {
    stems.iter().map(|s| s.stem.hanja()).collect()
}

#[test]
fn split_cells_change_at_the_mid_term() {
    for (date, pillars, after, primary, support) in [
        ((2024, 6, 10), "甲辰 庚午 乙巳 壬午", false, "癸", "丙"),
        ((2024, 6, 30), "甲辰 庚午 乙丑 壬午", true, "丙癸", ""),
        ((2024, 9, 18), "甲辰 癸酉 乙酉 壬午", false, "癸", "丙"),
        ((2024, 9, 28), "甲辰 癸酉 乙未 壬午", true, "丙", "癸"),
        // 秋分 was at 02:19 that day.
        ((2025, 9, 23), "乙巳 乙酉 乙未 壬午", true, "丙", "癸"),
    ] {
        let p = born(date.0, date.1, date.2, 12, 0);
        assert_eq!(written(&p), pillars, "{date:?}");
        let tiaohou = Tiaohou::from_pillars(&p);
        assert_eq!(tiaohou.after_mid_term, after, "{date:?}");
        assert_eq!(hanja(&tiaohou.primary), primary, "primary {date:?}");
        assert_eq!(hanja(&tiaohou.support), support, "support {date:?}");
    }
}

#[test]
fn the_instant_of_the_mid_term_belongs_to_the_second_half() {
    let engine = AstroEngine::new();
    let june = Utc.with_ymd_and_hms(2024, 6, 1, 0, 0, 0).unwrap();
    let summer_solstice = engine.find_solar_term_time(june, 9).expect("夏至");
    let mut p = born(2024, 6, 30, 12, 0);
    for (offset, after) in [(-60, false), (0, true), (60, true)] {
        p.birth_time = summer_solstice + chrono::Duration::seconds(offset);
        assert_eq!(
            Tiaohou::from_pillars(&p).after_mid_term,
            after,
            "{offset} s from 夏至"
        );
    }
}

/// 己卯 丙子 丙寅 丙申, born 1879-12-09 16:00 in Shanghai.
fn chart_of_1879() -> FourPillars {
    let p = born(1879, 12, 9, 16, 0);
    assert_eq!(written(&p), "己卯 丙子 丙寅 丙申");
    p
}

#[test]
fn stems_are_located_in_the_chart() {
    let tiaohou = Tiaohou::from_pillars(&chart_of_1879());
    let entry = |stem, visible: &[PillarPosition], hidden: &[PillarPosition]| TiaohouStem {
        stem,
        visible: visible.to_vec(),
        hidden: hidden.to_vec(),
    };
    assert!(!tiaohou.after_mid_term);
    assert_eq!(tiaohou.primary, [entry(HeavenlyStem::Ren, &[], &[Hour])]);
    assert_eq!(
        tiaohou.support,
        [entry(HeavenlyStem::Wu, &[], &[Day, Hour])]
    );
}

#[test]
fn a_visible_stem_is_any_pillar_stem_but_the_day_stem() {
    let mut p = born(2024, 6, 10, 12, 0);
    p.year = GanZi::from_index(0); // 甲子
    p.month = GanZi::from_index(33); // 丁酉
    p.day = GanZi::from_index(42); // 丙午
    p.hour = Some(GanZi::from_index(32)); // 丙申
    let tiaohou = Tiaohou::from_pillars(&p);
    // 丙 day in the 酉 month: 壬 primary, 癸 support.
    assert_eq!(hanja(&tiaohou.primary), "壬");
    assert!(tiaohou.primary[0].visible.is_empty());
    assert_eq!(tiaohou.primary[0].hidden, [Hour]);
    // 癸 is what 子 holds; 酉 holds only 辛.
    assert_eq!(
        tiaohou.support[0].hidden,
        [eon_saju::analysis::spirit_markers::PillarPosition::Year]
    );
}

fn johu(p: &FourPillars) -> eon_saju::analysis::yongshin::RecommendedYongshin {
    p.yongshin()
        .recommendations
        .into_iter()
        .find(|r| r.yongshin_type == YongshinType::Johu)
        .expect("Johu is always recommended")
}

#[test]
fn johu_recommends_the_table_stems_of_a_temperate_chart() {
    let p = chart_of_1879();
    let rec = johu(&p);
    assert_eq!(rec.element, Element::Water);
    assert_eq!(
        rec.preferred_stems,
        Some(vec![HeavenlyStem::Ren, HeavenlyStem::Wu])
    );
    assert_eq!(rec.summary, "Tiaohou (調候): 壬 ; support 戊");
    assert_eq!(
        rec.description,
        "Stems listed by 窮通寶鑑 for a 丙 day master born in the 子 month"
    );
    assert!(rec.reasons.iter().any(|r| r.starts_with("Thermal Index")));
    assert!(rec.reasons.iter().any(|r| r.starts_with("Humidity Index")));
}

/// The larger of the two climate indices, either way.
fn climate_imbalance(p: &FourPillars) -> i32 {
    let config = AnalysisConfig::default();
    calculate_thermal_index(p, &config)
        .abs()
        .max(calculate_humidity_index(p, &config).abs())
}

fn element_of(yongshin: &YongshinAnalysis, kind: YongshinType) -> Option<Element> {
    yongshin
        .recommendations
        .iter()
        .find(|r| r.yongshin_type == kind)
        .map(|r| r.element)
}

/// Johu is below the gate in this chart, so it must not change the primary Yongshin.
#[test]
fn the_chart_of_1879_keeps_the_primary_yongshin_it_had_without_johu() {
    let p = chart_of_1879();
    assert!(climate_imbalance(&p) < 30);
    let yongshin = p.yongshin();
    let without_johu = [
        YongshinType::Tonggwan,
        YongshinType::Byeongyak,
        YongshinType::Eokbu,
    ]
    .into_iter()
    .find_map(|kind| element_of(&yongshin, kind))
    .expect("Eokbu is always recommended");
    assert_eq!(yongshin.primary, without_johu);
}

/// Johu is always recommended, but an index below 30 must not let it displace the balance
/// (Eokbu) Yongshin, although the `moderate` threshold is 25. From 30 it still does.
#[test]
fn johu_outranks_the_balance_yongshin_only_from_an_index_of_30() {
    let (mut near, mut past) = (0, 0);
    let first = NaiveDate::from_ymd_opt(2000, 1, 1).expect("date");
    for date in first.iter_days().take(730) {
        let p = born(date.year(), date.month(), date.day(), 12, 0);
        let yongshin = p.yongshin();
        let element = |kind| element_of(&yongshin, kind);
        if element(YongshinType::Tonggwan).is_some() || element(YongshinType::Byeongyak).is_some() {
            continue;
        }
        let eokbu = element(YongshinType::Eokbu).expect("Eokbu is always recommended");
        let johu = element(YongshinType::Johu).expect("Johu is always recommended");
        if eokbu == johu {
            continue;
        }
        let polarized = yongshin
            .recommendations
            .iter()
            .any(|r| r.summary.starts_with("Follows structure momentum"));
        match climate_imbalance(&p) {
            25..=29 => {
                assert_eq!(yongshin.primary, eokbu, "{date}: {}", written(&p));
                near += 1;
            }
            30..=39 if !polarized => {
                assert_eq!(yongshin.primary, johu, "{date}: {}", written(&p));
                past += 1;
            }
            _ => {}
        }
    }
    assert!(near > 0 && past > 0, "no sample: {near} near, {past} past");
}
