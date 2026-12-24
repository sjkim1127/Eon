//! Test vectors of the QiMen specification: plate tables (A, Y, M, D), hidden stems (H),
//! 置閏 schedules (B, C18) and stem pairs (S).

use super::vector_tables::*;
use crate::analysis::insights::{analyze_plate, StemPairHit};
use crate::analysis::lore::{stem_pair, STEM_PAIRS, STEM_PAIR_TABLE};
use crate::builder::ju::*;
use crate::builder::pan::{build_plate, build_qimen_pan};
use crate::core::{Door, HiddenStemMethod, Palace, PalaceState, PlateScope, QimenPan, Star};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem;
use std::collections::HashSet;

fn pillar(hanja: &str) -> GanZi {
    (0..60)
        .map(GanZi::from_index)
        .find(|p| p.hanja() == hanja)
        .unwrap_or_else(|| panic!("no pillar {hanja}"))
}

fn instant() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap()
}

fn plate_with(
    scope: PlateScope,
    year: &str,
    lead: &str,
    yin: bool,
    ju: u8,
    hidden: HiddenStemMethod,
) -> QimenPan {
    let mut pillars = [pillar(year), pillar("甲子"), pillar("甲子"), pillar("甲子")];
    let at = match scope {
        PlateScope::Year => 0,
        PlateScope::Month => 1,
        PlateScope::Day => 2,
        PlateScope::Hour => 3,
    };
    pillars[at] = pillar(lead);
    build_plate(instant(), pillars, scope, yin, ju, hidden)
}

fn plate(scope: PlateScope, lead: &str, yin: bool, ju: u8) -> QimenPan {
    plate_with(scope, "甲子", lead, yin, ju, HiddenStemMethod::ZhiShi)
}

fn stems(primary: Option<HeavenlyStem>, lodged: Option<HeavenlyStem>) -> String {
    match (primary, lodged) {
        (None, None) => "-".to_string(),
        (Some(p), None) => p.hanja().to_string(),
        (p, Some(l)) => format!("{}+{}", p.map_or("-", |p| p.hanja()), l.hanja()),
    }
}

fn row(p: &PalaceState) -> String {
    let star = match (p.star, p.lodged_star) {
        (None, _) => "-".to_string(),
        (Some(s), None) => s.hanja().to_string(),
        (Some(s), Some(l)) => format!("{}+{}", s.hanja(), l.hanja()),
    };
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        p.palace.as_u8(),
        stems(p.earth_stem, p.lodged_earth_stem),
        stems(p.heaven_stem, p.lodged_heaven_stem),
        p.door.map_or("-", |d| &d.hanja()[..3]),
        star,
        p.deity.map_or("-", |d| d.hanja()),
        stems(p.hidden_stem, None),
    )
}

fn assert_table(pan: &QimenPan, expected: &str) {
    let got: Vec<String> = pan.palaces.iter().map(row).collect();
    assert_eq!(got.join("\n"), expected);
}

fn palace_of(pan: &QimenPan, pick: impl Fn(&PalaceState) -> bool) -> u8 {
    pan.palaces.iter().find(|p| pick(p)).unwrap().palace.as_u8()
}

/// Value chief, its palace, value envoy and its palace.
fn chief_and_envoy(pan: &QimenPan) -> (Star, u8, Door, u8) {
    let chief = pan.value_chief_star.unwrap();
    let envoy = pan.value_envoy_door.unwrap();
    (
        chief,
        palace_of(pan, |p| {
            p.star == Some(chief) || p.lodged_star == Some(chief)
        }),
        envoy,
        palace_of(pan, |p| p.door == Some(envoy)),
    )
}

#[test]
fn a_centre_stem_and_value_envoy_plates() {
    use PlateScope::Hour;
    for (lead, yin, ju, table, header) in [
        ("庚午", false, 5, A1, (Star::Qin, 7, Door::Si, 2)),
        ("癸酉", false, 5, A2, (Star::Qin, 1, Door::Si, 2)),
        ("丙寅", true, 7, A3, (Star::Zhu, 9, Door::Jing2, 2)),
    ] {
        let pan = plate(Hour, lead, yin, ju);
        assert_table(&pan, table);
        assert_eq!(chief_and_envoy(&pan), header, "lead {lead}");
    }
}

#[test]
fn a4_a5_value_envoy_counts_from_the_centre() {
    let doors = |pan: &QimenPan| {
        pan.palaces
            .iter()
            .map(|p| {
                p.door
                    .map_or("-".to_string(), |d| d.hanja()[..3].to_string())
            })
            .collect::<String>()
    };
    let a4 = plate(PlateScope::Hour, "丙寅", false, 5);
    assert_eq!(doors(&a4), "開景生傷-驚死休杜");
    let a5 = plate(PlateScope::Hour, "丁卯", true, 5);
    assert_eq!(doors(&a5), "休死傷杜-開驚生景");
}

#[test]
fn y_m_d_plates_of_the_other_scopes() {
    use PlateScope::{Day, Month, Year};
    for (scope, lead, yin, ju, table, header) in [
        (Year, "乙丑", true, 1, Y4, (Star::Peng, 2, Door::Xiu, 9)),
        (Year, "丙午", true, 7, Y5, (Star::Chong, 9, Door::Shang, 1)),
        (Month, "丙寅", true, 1, M1, (Star::Peng, 3, Door::Xiu, 8)),
        (Month, "庚子", true, 4, M2, (Star::Peng, 2, Door::Xiu, 4)),
        (Day, "辛未", false, 1, D1, (Star::Peng, 4, Door::Xiu, 8)),
        (Day, "丙寅", true, 9, D2, (Star::Ying, 2, Door::Jing, 7)),
        (Day, "乙亥", false, 4, D3, (Star::Qin, 3, Door::Si, 6)),
    ] {
        let pan = plate(scope, lead, yin, ju);
        assert_eq!(pan.scope, scope);
        assert_eq!(pan.lead_pillar(), pillar(lead));
        assert_table(&pan, table);
        assert_eq!(chief_and_envoy(&pan), header, "{scope:?} {lead}");
    }
}

fn hidden_row(pan: &QimenPan) -> String {
    pan.palaces
        .iter()
        .map(|p| stems(p.hidden_stem, None))
        .collect()
}

#[test]
fn h_hidden_stems() {
    // H1; H2-H4 are the hidden columns of A1-A3.
    let h1 = plate(PlateScope::Hour, "甲子", false, 1);
    assert_eq!(hidden_row(&h1), "癸丁丙乙戊己庚辛壬");
    let h5 = plate_with(
        PlateScope::Hour,
        "甲子",
        "丙寅",
        true,
        7,
        HiddenStemMethod::DoorHome,
    );
    assert_eq!(h5.hidden_stem_method, HiddenStemMethod::DoorHome);
    assert_eq!(hidden_row(&h5), "乙戊辛丙-丁己壬癸");
}

#[test]
fn every_ju_and_pillar_lodges_the_centre_and_fills_the_hidden_stems() {
    for yin in [false, true] {
        for ju in 1..=9 {
            for index in 0..60 {
                let p = GanZi::from_index(index);
                let pan = build_qimen_pan(instant(), p, p, p, p, yin, ju);
                let centre = &pan.palaces[4];
                assert!(centre.heaven_stem.is_none() && centre.star.is_none());
                assert!(centre.door.is_none() && centre.deity.is_none());
                let rider: Vec<_> = pan
                    .palaces
                    .iter()
                    .filter(|p| p.lodged_star.is_some())
                    .collect();
                assert_eq!(rider.len(), 1);
                assert_eq!(rider[0].star, Some(Star::Rui));
                assert_eq!(rider[0].lodged_heaven_stem, centre.earth_stem);
                assert_eq!(pan.palaces[1].lodged_earth_stem, centre.earth_stem);
                let hidden: HashSet<_> = pan
                    .palaces
                    .iter()
                    .map(|p| p.hidden_stem.unwrap().index())
                    .collect();
                assert_eq!(hidden.len(), 9);
            }
        }
    }
}

// ---- 5.B and C18: 置閏 scheduling ------------------------------------------------------------

fn jdn(y: i32, m: u32, d: u32) -> i64 {
    let date = NaiveDate::from_ymd_opt(y, m, d).unwrap();
    let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).unwrap();
    2_440_588 + (date - epoch).num_days()
}

#[test]
fn b_zhirun_schedule_on_mean_term_days() {
    let base = jdn(1599, 7, 8);
    let terms: Vec<TermDay> = (-12i64..72)
        .map(|k| TermDay {
            term_index: (10 + k).rem_euclid(24) as u8,
            day: base + (k as f64 * 365.2425 / 24.0).floor() as i64,
        })
        .collect();
    for (date, term, leap, lead) in [
        ((1599, 7, 8), 10, false, 0),
        ((1599, 9, 21), 15, false, 1),
        ((1599, 12, 5), 20, false, 2),
        ((1600, 6, 2), 8, false, 4),
        ((1601, 5, 28), 8, false, 10),
        ((1601, 6, 12), 8, true, -5),
        ((1601, 6, 27), 9, false, -5),
        ((1601, 7, 12), 10, false, -5),
    ] {
        let today = jdn(date.0, date.1, date.2);
        let slot = schedule_zhirun(&terms, today).unwrap();
        assert_eq!(
            (slot.term_index, slot.yuan, slot.leap, slot.lead_days),
            (term, 0, leap, lead),
            "{date:?}"
        );
        assert_eq!(slot.cycle_start, today, "{date:?}");
    }
}

#[test]
fn zhirun_schedule_needs_an_anchor_and_enough_terms() {
    // 甲子 is JDN 11 mod 60.
    let jiazi = jdn(1599, 7, 8);
    let term = |term_index, day| TermDay { term_index, day };
    assert_eq!(schedule_zhirun(&[], jiazi), None);
    // No 上元 符頭 among the term days.
    assert_eq!(schedule_zhirun(&[term(10, jiazi + 1)], jiazi + 2), None);
    // The list ends before the scheduled term.
    assert_eq!(schedule_zhirun(&[term(10, jiazi)], jiazi + 40), None);
}

#[test]
fn c18_leap_cycles_between_2005_and_2036() {
    let engine = AstroEngine::new();
    let clock = DayClock {
        offset_minutes: 480,
        day_starts_at_23: true,
    };
    let mut at = Utc.with_ymd_and_hms(2003, 1, 1, 0, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2037, 6, 1, 0, 0, 0).unwrap();
    let mut index = engine.get_solar_term_index(at).unwrap();
    let mut terms = Vec::new();
    while at < end {
        index = (index + 1) % 24;
        at = engine.find_solar_term_time(at, index).unwrap();
        terms.push(TermDay {
            term_index: index,
            day: clock.day_number(at),
        });
        at += chrono::Duration::days(1);
    }
    let mut starts = Vec::new();
    for today in jdn(2005, 1, 1)..=jdn(2035, 12, 31) {
        let slot = schedule_zhirun(&terms, today).unwrap();
        if slot.leap && starts.last() != Some(&slot.cycle_start) {
            starts.push(slot.cycle_start);
        }
    }
    let expected = [
        (2007, 6, 14),
        (2010, 6, 13),
        (2013, 6, 12),
        (2015, 12, 14),
        (2018, 12, 13),
        (2021, 12, 12),
        (2024, 12, 11),
        (2027, 12, 11),
        (2030, 6, 13),
        (2033, 6, 12),
        (2035, 12, 14),
    ]
    .map(|(y, m, d)| jdn(y, m, d));
    assert_eq!(starts, expected);
}

#[test]
fn day_clock_matches_the_day_pillar() {
    // 2000-01-01 is a 戊午 day (index 54).
    let clock = DayClock {
        offset_minutes: 480,
        day_starts_at_23: true,
    };
    let noon = Utc.with_ymd_and_hms(2000, 1, 1, 4, 0, 0).unwrap();
    assert_eq!((clock.day_number(noon) + 49).rem_euclid(60), 54);
    let late = Utc.with_ymd_and_hms(2000, 1, 1, 15, 0, 0).unwrap();
    assert_eq!(clock.day_number(late), clock.day_number(noon) + 1);
    let night_rat = DayClock {
        day_starts_at_23: false,
        ..clock
    };
    assert_eq!(night_rat.day_number(late), clock.day_number(noon));
}

#[test]
fn year_and_month_ju() {
    for (year, ju) in [(1564, 4), (1594, 4), (1864, 1), (1983, 4), (1984, 7)] {
        assert_eq!(year_ju(year), ju, "{year}");
    }
    for (year, ju) in [("己亥", 1), ("丙午", 4), ("甲子", 7)] {
        assert_eq!(month_ju(pillar(year)), ju, "{year}");
    }
}

// ---- 2.4 and 5.S: stem pairs -----------------------------------------------------------------

#[test]
fn stem_pair_table_integrity() {
    let pairs: HashSet<_> = STEM_PAIR_TABLE
        .iter()
        .map(|p| (p.heaven.index(), p.earth.index()))
        .collect();
    assert_eq!(pairs.len(), 81);
    assert!(pairs.iter().all(|&(h, e)| h != 0 && e != 0));
    let names: HashSet<_> = STEM_PAIR_TABLE.iter().map(|p| p.hanja).collect();
    assert_eq!(names.len(), 81);
    let ids: HashSet<_> = STEM_PAIR_TABLE.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 81);
    for p in &STEM_PAIR_TABLE {
        assert_eq!(
            p.hanja.chars().count(),
            p.korean.chars().count(),
            "{}",
            p.hanja
        );
    }
    let count = |kind| STEM_PAIR_TABLE.iter().filter(|p| p.kind == kind).count();
    use crate::analysis::lore::PatternKind;
    assert_eq!(count(Some(PatternKind::Auspicious)), 11);
    assert_eq!(count(Some(PatternKind::Inauspicious)), 38);
    assert_eq!(count(None), 32);

    assert_eq!(
        STEM_PAIR_TABLE
            .iter()
            .filter(|p| p.formation_id.is_some())
            .count(),
        STEM_PAIRS.len()
    );
    for (heaven, earth, info) in STEM_PAIRS {
        let pair = stem_pair(heaven, earth).unwrap();
        assert_eq!(pair.formation_id, Some(info.id));
        assert_eq!(pair.id, info.id);
        assert_eq!(pair.hanja, info.hanja);
        assert_eq!(pair.korean, info.korean);
        assert_eq!(pair.english, info.english);
        assert_eq!(pair.kind, Some(info.kind));
    }
    assert_eq!(
        stem_pair(HeavenlyStem::Yi, HeavenlyStem::Geng).unwrap().id,
        "stem_pair_yi_geng"
    );
    assert!(stem_pair(HeavenlyStem::Jia, HeavenlyStem::Yi).is_none());
}

fn pair_text(hits: &[StemPairHit]) -> Vec<String> {
    hits.iter()
        .map(|h| {
            format!(
                "{}/{} {}{}{}",
                h.heaven.hanja(),
                h.earth.hanja(),
                h.hanja,
                if h.lodged_heaven { " +h" } else { "" },
                if h.lodged_earth { " +e" } else { "" },
            )
        })
        .collect()
}

#[test]
fn s_stem_pairs_include_lodged_stems() {
    let a1 = analyze_plate(&plate(PlateScope::Hour, "庚午", false, 5));
    let a2 = analyze_plate(&plate_with(
        PlateScope::Hour,
        "辛酉",
        "癸酉",
        false,
        5,
        HiddenStemMethod::ZhiShi,
    ));
    let s5 = analyze_plate(&plate(PlateScope::Hour, "甲午", false, 7));
    let pairs = |i: &crate::analysis::insights::QimenInsights, p| {
        pair_text(&i.palace(p).unwrap().stem_pairs)
    };
    assert_eq!(
        pairs(&a1, Palace::Dui7),
        ["丁/庚 織女尋牛", "戊/庚 青龍符格 +h"]
    );
    assert_eq!(
        pairs(&a1, Palace::Kun2),
        ["壬/丁 干合蛇刑", "壬/戊 蛇化為龍 +e"]
    );
    assert_eq!(
        pairs(&a2, Palace::Kan1),
        ["丁/癸 朱雀投江", "戊/癸 青龍華蓋 +h"]
    );
    assert_eq!(
        a2.palace(Palace::Kan1).unwrap().stem_pairs[0].id,
        "zhu_que_tou_jiang"
    );
    assert_eq!(pairs(&a2, Palace::Gen8), ["庚/辛 干格白虎"]);
    assert!(a2
        .palace(Palace::Gen8)
        .unwrap()
        .patterns
        .contains(&"nian_ge".to_string()));
    assert_eq!(
        pairs(&s5, Palace::Kun2),
        [
            "壬/壬 羅網自纏",
            "壬/丙 蛇入冶爐 +e",
            "丙/壬 孛亂來臨 +h",
            "丙/丙 月奇勃格 +h +e"
        ]
    );
    assert!(a1.palace(Palace::Center5).unwrap().stem_pairs.is_empty());
    // The 70 unnamed pairs stay out of the formations, so they never change a score.
    assert!(a1.patterns.iter().all(|h| !h.id.starts_with("stem_pair_")));
}

// ---- 2.8: readings on the new plates ---------------------------------------------------------

#[test]
fn readings_follow_the_lead_pillar_of_the_scope() {
    // Lead 丙午 (甲辰旬, 空 寅卯); hour and day pillars stay 甲子.
    let pan = plate_with(
        PlateScope::Year,
        "甲子",
        "丙午",
        true,
        7,
        HiddenStemMethod::ZhiShi,
    );
    let insights = analyze_plate(&pan);
    assert_eq!(insights.lead_void.palaces, [Palace::Gen8, Palace::Zhen3]);
    assert_eq!(insights.hour_void.palaces, [Palace::Qian6]);
    // 午 horses to 申; 丙 lies in palace 9 of the Yin 7 earth plate.
    assert_eq!(insights.horse_palace, Some(Palace::Kun2));
    assert_eq!(insights.event_palace, Some(Palace::Li9));
    for p in &insights.palaces {
        let base = p.door_score + p.star_score + p.deity_score;
        let formations: i32 = insights
            .patterns
            .iter()
            .filter(|h| h.palace == Some(p.palace))
            .map(|h| match h.kind {
                crate::analysis::lore::PatternKind::Auspicious => 2,
                crate::analysis::lore::PatternKind::Inauspicious => -2,
            })
            .sum();
        let kept = if p.lead_void { base / 2 } else { base };
        let oppressed = if p.door_oppresses_palace { 2 } else { 0 };
        assert_eq!(p.score, kept - oppressed + formations, "{:?}", p.palace);
    }
    let ids: Vec<_> = insights.patterns.iter().map(|h| h.id.as_str()).collect();
    assert!(!ids.contains(&"wu_bu_yu_shi"));
    assert!(!ids.contains(&"shi_ge"));
    assert!(!ids.contains(&"ri_ge"));
    assert!(!ids.contains(&"yue_ge"));
}
