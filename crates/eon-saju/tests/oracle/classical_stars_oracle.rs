//! Chart vectors of the classical spirit markers.
//!
//! `tests/fixtures/shensha_vectors.txt` lists, per marker, charts written
//! `year month day hour gender` and the positions that must be marked, followed by what confirms
//! them: `cantian` / `shunshi` mark exactly these positions (`cantian-tymext`, used for behaviour
//! comparison only, and `shunshi-bazi-core`), `hand` is a derivation from the stated rule.
//! `tests/fixtures/shensha_variants.tsv` holds the names and rule statements of the markers.

use chrono::{TimeZone, Utc};
use eon_core::Gender;
use eon_saju::analysis::spirit_markers::{PillarPosition, SpiritMarker, SpiritMarkerAnalysis};
use eon_saju::analysis::supplementary_pillars::InterpretationLevel;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};

const VECTORS: &str = include_str!("../fixtures/shensha_vectors.txt");
const VARIANTS: &str = include_str!("../fixtures/shensha_variants.tsv");

const POSITIONS: [PillarPosition; 4] = [
    PillarPosition::Year,
    PillarPosition::Month,
    PillarPosition::Day,
    PillarPosition::Hour,
];

fn marker(variant: &str) -> SpiritMarker {
    let mut chars = variant.chars();
    let first = chars.next().expect("variant name").to_ascii_lowercase();
    let name = format!("\"{first}{}\"", chars.as_str());
    serde_json::from_str(&name).unwrap_or_else(|e| panic!("unknown marker {variant}: {e}"))
}

fn ganzi(text: &str) -> GanZi {
    (0..60)
        .map(GanZi::from_index)
        .find(|g| g.hanja() == text)
        .unwrap_or_else(|| panic!("unknown pillar {text}"))
}

fn chart(pillars: &[&str], gender: Gender) -> FourPillars {
    let p: Vec<GanZi> = pillars.iter().map(|t| ganzi(t)).collect();
    FourPillars {
        year: p[0],
        month: p[1],
        day: p[2],
        hour: p.get(3).copied(),
        birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
        gender,
        raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
        supplementary_pillars: Default::default(),
    }
}

/// `"癸丑 乙丑 壬辰 庚戌 F"` and the male chart without a gender letter.
fn parse_chart(text: &str) -> FourPillars {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    let gender = match words.last() {
        Some(&"F") => Gender::Female,
        _ => Gender::Male,
    };
    if matches!(words.last(), Some(&"F" | &"M")) {
        words.pop();
    }
    chart(&words, gender)
}

fn positions(analysis: &SpiritMarkerAnalysis, marker: SpiritMarker) -> Vec<PillarPosition> {
    POSITIONS
        .into_iter()
        .filter(|p| {
            analysis
                .markers
                .iter()
                .any(|m| m.marker == marker && m.position == *p)
        })
        .collect()
}

fn position(name: &str) -> PillarPosition {
    match name {
        "year" => PillarPosition::Year,
        "month" => PillarPosition::Month,
        "day" => PillarPosition::Day,
        "hour" => PillarPosition::Hour,
        other => panic!("unknown position {other}"),
    }
}

/// `(marker, chart, expected positions)` of every vector line.
fn vectors() -> Vec<(SpiritMarker, &'static str, Vec<PillarPosition>)> {
    let mut current = None;
    let mut vectors = Vec::new();
    for line in VECTORS.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(header) = line.strip_prefix("# ") {
            let variant = header.split_whitespace().next().expect("section name");
            current = Some(marker(variant));
            continue;
        }
        let (left, right) = line.split_once(" -> ").expect("vector line");
        let expected = right
            .split_whitespace()
            .next()
            .expect("positions")
            .split(',')
            .map(position)
            .collect();
        vectors.push((current.expect("section before vectors"), left, expected));
    }
    vectors
}

#[test]
fn every_marker_matches_its_chart_vectors() {
    let vectors = vectors();
    assert_eq!(vectors.len(), 108, "three vectors for each of 36 markers");

    let mut failures = Vec::new();
    for (marker, text, expected) in &vectors {
        let analysis = parse_chart(text).spirit_markers();
        let actual = positions(&analysis, *marker);
        if &actual != expected {
            failures.push(format!(
                "{marker:?} on {text}: expected {expected:?}, got {actual:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_marker_has_the_names_and_the_rule_statement_of_the_table() {
    let mut rows = 0;
    for line in VARIANTS.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [variant, hanja, english, sign, description] = fields[..] else {
            panic!("bad row {line}");
        };
        let marker = marker(variant);
        assert_eq!(marker.hanja(), hanja, "{variant}");
        assert_eq!(marker.hangul(), english, "{variant}");
        assert_eq!(marker.is_auspicious(), sign == "+", "{variant}");
        assert_eq!(marker.description(), description, "{variant}");
        rows += 1;
    }
    assert_eq!(rows, 36);
}

/// Worked examples printed in 三命通會 卷三 (male natives).
#[test]
fn hook_entanglement_and_primal_star_match_the_printed_examples() {
    use PillarPosition::{Day, Hour, Month};
    for (text, hook, entanglement, primal) in [
        // 甲子陽命人卯為勾酉為絞; 甲子生男 … 元辰 未
        ("甲子 丁卯 癸酉 己未", Month, Day, Hour),
        // 乙丑陰命人辰為絞戌為勾; 乙丑生男 … 元辰 午
        ("乙丑 庚辰 丙戌 甲午", Day, Month, Hour),
    ] {
        let analysis = parse_chart(text).spirit_markers();
        assert_eq!(
            positions(&analysis, SpiritMarker::Gousha),
            [hook],
            "勾 {text}"
        );
        assert_eq!(
            positions(&analysis, SpiritMarker::Jiaosha),
            [entanglement],
            "絞 {text}"
        );
        assert_eq!(
            positions(&analysis, SpiritMarker::Yuanchen),
            [primal],
            "元辰 {text}"
        );
    }
}

#[test]
fn negative_vectors() {
    for (text, absent) in [
        // 乙丑 is in 甲子旬, void 戌亥; the 祿 of 乙 is 卯, not void.
        ("甲子 乙亥 乙丑 丙子", SpiritMarker::Shiedabai),
        // The adjacent triples 甲丙戊 and 丙戊庚 match no set.
        ("甲子 丙寅 戊辰 庚申", SpiritMarker::Sanqi),
        // 癸亥 day with a 甲寅 hour is not a listed pair.
        ("甲子 丙寅 癸亥 甲寅", SpiritMarker::Gonglu),
    ] {
        let analysis = parse_chart(text).spirit_markers();
        assert_eq!(positions(&analysis, absent), [], "{absent:?} on {text}");
    }
}

#[test]
fn flying_blade_of_a_yin_day_stem_opposes_the_blade_after_the_salary() {
    let analysis = parse_chart("甲子 丙寅 乙卯 丙戌").spirit_markers();
    assert_eq!(
        positions(&analysis, SpiritMarker::Feiren),
        [PillarPosition::Hour]
    );
}

#[test]
fn an_unknown_birth_time_never_yields_an_hour_marker() {
    for (_, text, _) in vectors() {
        let mut pillars = parse_chart(text);
        pillars.hour = None;
        let analysis = pillars.spirit_markers();
        assert!(
            analysis
                .markers
                .iter()
                .all(|m| m.position != PillarPosition::Hour),
            "{text}"
        );
        for absent in [SpiritMarker::Gonglu, SpiritMarker::Gejiao] {
            assert_eq!(positions(&analysis, absent), [], "{absent:?} on {text}");
        }
    }
}

#[test]
fn new_markers_have_a_static_level_and_name_their_rule() {
    // 甲子 year with 寅 as the day branch: 喪門, void or clash making no difference.
    let analysis = parse_chart("甲子 壬申 戊寅 甲寅 M").spirit_markers();
    let details: Vec<_> = analysis
        .mapped_markers
        .iter()
        .filter(|m| m.marker == SpiritMarker::Sangmen)
        .collect();
    assert_eq!(details.len(), 2, "day and hour");
    for detail in details {
        assert_eq!(detail.level, InterpretationLevel::Caution);
        assert_eq!(detail.summary, SpiritMarker::Sangmen.hangul());
        assert_eq!(detail.description, SpiritMarker::Sangmen.description());
        assert!(
            detail
                .reasons
                .iter()
                .any(|r| r == "year branch 子: 喪門 = 寅"),
            "{:?}",
            detail.reasons
        );
        assert!(!detail.is_stem);
        assert!(detail.is_clashed, "寅 is clashed by the month 申");
    }
}

#[test]
fn a_marker_anchored_on_two_stems_is_reported_once_with_both_rules() {
    // 天廚 of both a 戊 day and a 戊 year is 申.
    let analysis = parse_chart("戊子 庚申 戊寅 壬子 M").spirit_markers();
    let found: Vec<_> = analysis
        .mapped_markers
        .iter()
        .filter(|m| m.marker == SpiritMarker::Tianchu)
        .collect();
    assert_eq!(found.len(), 1);
    let reasons = found[0].reasons.join(", ");
    assert!(reasons.contains("day stem 戊"), "{reasons}");
    assert!(reasons.contains("year stem 戊"), "{reasons}");
    assert_eq!(found[0].level, InterpretationLevel::Auspicious);
}
