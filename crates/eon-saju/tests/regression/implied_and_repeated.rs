//! 拱 / 夾 (branches implied by two pillars of one stem) and 伏吟 (repeated pillars).
//!
//! Hand derivations of the rules; 三命通會 卷六 「拱向也夾也 … 須日時同干 … 大忌填實」 for the
//! same-stem condition and 卷二 「歲運壓日謂之伏吟」 for the repetition.

use chrono::{TimeZone, Utc};
use eon_saju::analysis::periodic_luck::{DailyLuck, HourlyLuck, MonthlyLuck, YearlyLuck};
use eon_saju::analysis::relationships::{
    repeated_natal_pillars, ImpliedKind, RelationshipAnalysis,
};
use eon_saju::analysis::spirit_markers::PillarPosition::{self, Day, Hour, Month, Year};
use eon_saju::core::branch::EarthlyBranch as B;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};

fn ganzi(text: &str) -> GanZi {
    (0..60)
        .map(GanZi::from_index)
        .find(|g| g.hanja() == text)
        .unwrap_or_else(|| panic!("unknown pillar {text}"))
}

fn chart(text: &str) -> FourPillars {
    let p: Vec<GanZi> = text.split_whitespace().map(ganzi).collect();
    FourPillars {
        year: p[0],
        month: p[1],
        day: p[2],
        hour: p.get(3).copied(),
        birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
        gender: eon_core::Gender::Male,
        raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
        supplementary_pillars: Default::default(),
    }
}

type Implied = (ImpliedKind, (PillarPosition, PillarPosition), B, bool);

fn implied(analysis: &RelationshipAnalysis) -> Vec<Implied> {
    analysis
        .implied_branches
        .iter()
        .map(|i| (i.kind, i.pillars, i.implied, i.present_in_chart))
        .collect()
}

#[test]
fn implied_branches_of_the_vector_charts() {
    use ImpliedKind::{Gong, Jia};
    let cases: [(&str, Vec<Implied>); 6] = [
        // 庚=庚, 午..辰 two apart -> 巳, which is also the month and hour branch.
        ("庚午 辛巳 庚辰 辛巳", vec![(Jia, (Year, Day), B::Si, true)]),
        // 壬=壬, 申 and 辰 are the ends of 申子辰.
        (
            "壬申 癸丑 壬辰 甲辰",
            vec![(Gong, (Year, Day), B::Zi, false)],
        ),
        // year/month (甲/丙) and month/day differ in stem.
        (
            "甲寅 丙子 甲戌 甲子",
            vec![
                (Gong, (Year, Day), B::Wu, false),
                (Jia, (Year, Hour), B::Chou, false),
                (Jia, (Day, Hour), B::Hai, false),
            ],
        ),
        (
            "乙亥 乙酉 乙未 丙子",
            vec![
                (Jia, (Year, Month), B::Xu, false),
                (Gong, (Year, Day), B::Mao, false),
                (Jia, (Month, Day), B::Shen, false),
            ],
        ),
        // 丑/未 are opposite; 未/卯 are not the two ends of 亥卯未.
        (
            "丁丑 丁未 丁卯 庚子",
            vec![(Jia, (Year, Day), B::Yin, false)],
        ),
        // 甲 and 丙 differ, so no 夾.
        ("甲子 丙寅 戊午 戊午", vec![]),
    ];
    for (text, expected) in cases {
        let analysis = RelationshipAnalysis::from_pillars(&chart(text));
        assert_eq!(implied(&analysis), expected, "{text}");
    }
}

#[test]
fn repeated_natal_pillars_are_listed_in_pairs() {
    for (text, expected) in [
        ("庚午 辛巳 庚辰 辛巳", Some(((Month, Hour), "辛巳"))),
        ("甲子 丙寅 戊午 戊午", Some(((Day, Hour), "戊午"))),
        ("壬申 癸丑 壬辰 甲辰", None),
    ] {
        let analysis = RelationshipAnalysis::from_pillars(&chart(text));
        let found: Vec<_> = analysis
            .repetitions
            .iter()
            .map(|r| (r.pillars, r.ganzi.hanja()))
            .collect();
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(pillars, ganzi)| (pillars, ganzi.to_string()))
            .collect();
        assert_eq!(found, expected, "{text}");
    }
}

#[test]
fn an_unknown_birth_time_leaves_the_hour_out() {
    let analysis = RelationshipAnalysis::from_pillars(&chart("庚午 辛巳 庚辰"));
    assert!(analysis.repetitions.is_empty());
    assert_eq!(analysis.implied_branches.len(), 1);
    // 午 is two apart from 辰 and 巳 is now only the month branch.
    assert!(analysis.implied_branches[0].present_in_chart);
}

#[test]
fn a_luck_pillar_repeats_the_identical_natal_pillars() {
    let natal = chart("庚午 辛巳 庚辰 辛巳");
    for (luck, expected) in [
        ("庚辰", vec![Day]),
        ("庚午", vec![Year]),
        ("辛巳", vec![Month, Hour]),
        ("甲子", vec![]),
    ] {
        assert_eq!(
            repeated_natal_pillars(ganzi(luck), &natal),
            expected,
            "luck {luck}"
        );
    }
}

fn fu_yin(events: &[String]) -> Vec<&str> {
    events
        .iter()
        .filter(|e| e.starts_with("Fu Yin"))
        .map(String::as_str)
        .collect()
}

#[test]
fn periodic_luck_reports_fu_yin_in_its_special_events() {
    let natal = chart("庚午 辛巳 庚辰 辛巳");
    let day = ["Fu Yin (伏吟): repeats the natal Day pillar"];
    let month_and_hour = [
        "Fu Yin (伏吟): repeats the natal Month pillar",
        "Fu Yin (伏吟): repeats the natal Hour pillar",
    ];

    // 2000 is a 庚辰 year, and its third month is 庚辰 too.
    let year = YearlyLuck::calculate(2000, &natal);
    assert_eq!(year.ganzi, ganzi("庚辰"));
    assert_eq!(fu_yin(&year.special_events), day);

    let month = MonthlyLuck::calculate(2000, 4, &natal);
    assert_eq!(month.ganzi, ganzi("庚辰"));
    assert_eq!(fu_yin(&month.special_events), day);

    let at = Utc.with_ymd_and_hms(2000, 4, 15, 12, 0, 0).unwrap();
    let month_at = MonthlyLuck::calculate_at_datetime(at, &natal).expect("month luck");
    assert_eq!(fu_yin(&month_at.special_events), day);

    // 1990-05-15 is a 庚辰 day and its 10:00 hour is 辛巳.
    let daily = DailyLuck::calculate(1990, 5, 15, &natal);
    assert_eq!(daily.ganzi, ganzi("庚辰"));
    assert_eq!(fu_yin(&daily.special_events), day);

    let hourly = HourlyLuck::calculate(1990, 5, 15, 10, &natal);
    assert_eq!(hourly.ganzi, ganzi("辛巳"));
    assert_eq!(fu_yin(&hourly.special_events), month_and_hour);

    let other = YearlyLuck::calculate(1984, &natal);
    assert!(fu_yin(&other.special_events).is_empty());
}

#[test]
fn relationship_report_names_implied_branches_and_repetitions() {
    let text = RelationshipAnalysis::from_pillars(&chart("庚午 辛巳 庚辰 辛巳")).to_string();
    assert!(text.contains("Implied Branches"), "{text}");
    assert!(text.contains("Repeated Pillars"), "{text}");
}

#[test]
fn old_json_without_the_new_fields_still_reads() {
    let analysis = RelationshipAnalysis::from_pillars(&chart("庚午 辛巳 庚辰 辛巳"));
    let mut json = serde_json::to_value(&analysis).expect("serialize");
    assert_eq!(json["impliedBranches"][0]["kind"], "jia");
    assert_eq!(json["impliedBranches"][0]["implied"], "Si");
    assert_eq!(json["impliedBranches"][0]["presentInChart"], true);
    assert_eq!(json["impliedBranches"][0]["pillars"][1], "day");
    assert_eq!(json["repetitions"][0]["ganzi"]["stem"], "Xin");
    let map = json.as_object_mut().expect("object");
    map.remove("impliedBranches");
    map.remove("repetitions");
    let back: RelationshipAnalysis = serde_json::from_value(json).expect("deserialize");
    assert!(back.implied_branches.is_empty() && back.repetitions.is_empty());
}
