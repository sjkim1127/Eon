//! 子平真詮 pattern judgement (取格, 成敗, 救應, 雜格).
//!
//! `ziping_book.jsonl` holds the worked charts of the book and `ziping_faults.jsonl`
//! one chart per fault and rescue. Both come from the specification of the rules,
//! not from this crate's output.

use chrono::{TimeZone, Utc};
use eon_saju::analysis::pattern_judgement::{
    PatternBasis, PatternJudgement, PatternVerdict, SpecialPattern, ZiPingPattern,
};
use eon_saju::analysis::spirit_markers::PillarPosition;
use eon_saju::analysis::supplementary_pillars::SupplementaryPillars;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::core::stem::HeavenlyStem;
use eon_saju::{EarthlyBranch, GanZi};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Row {
    pillars: String,
    #[serde(default)]
    book: String,
    pattern: String,
    #[serde(default)]
    basis: Option<String>,
    verdict: String,
    #[serde(default)]
    formations: Vec<String>,
    #[serde(default)]
    faults: Vec<(String, Vec<String>)>,
    #[serde(default)]
    special: Vec<String>,
}

fn rows(text: &str) -> Vec<Row> {
    text.lines()
        .map(|line| serde_json::from_str(line).expect("fixture row"))
        .collect()
}

fn book() -> Vec<Row> {
    rows(include_str!("../fixtures/ziping_book.jsonl"))
}

fn ganzi(text: &str) -> GanZi {
    let mut chars = text.chars();
    let stem = chars.next().expect("stem").to_string();
    let branch = chars.next().expect("branch").to_string();
    let stem = HeavenlyStem::HANJA.iter().position(|s| *s == stem);
    let branch = EarthlyBranch::HANJA.iter().position(|b| *b == branch);
    GanZi::new(
        HeavenlyStem::from_index(stem.expect("stem hanja") as i32),
        EarthlyBranch::from_index(branch.expect("branch hanja") as i32),
    )
}

/// Pillars written as `year month day [hour]`. The instant is a placeholder.
fn chart(text: &str) -> FourPillars {
    let p: Vec<GanZi> = text.split(' ').map(ganzi).collect();
    let birth_time = Utc.with_ymd_and_hms(2000, 1, 1, 0, 0, 0).unwrap();
    let hour = p.get(3).copied();
    FourPillars {
        year: p[0],
        month: p[1],
        day: p[2],
        hour,
        birth_time,
        gender: eon_core::Gender::Male,
        raw_input: SajuInput::new_solar(2000, 1, 1, 0, 0).with_birth_utc(birth_time),
        supplementary_pillars: SupplementaryPillars::calculate_partial(
            &p[0],
            &p[1],
            &p[2],
            hour.as_ref(),
        ),
    }
}

fn judge(text: &str) -> PatternJudgement {
    PatternJudgement::from_pillars(&chart(text))
}

fn token(pattern: ZiPingPattern) -> &'static str {
    use ZiPingPattern as P;
    match pattern {
        P::DirectOfficer => "官",
        P::SevenKillings => "煞",
        P::DirectWealth => "正財",
        P::IndirectWealth => "偏財",
        P::DirectResource => "正印",
        P::IndirectResource => "梟",
        P::EatingGod => "食",
        P::HurtingOfficer => "傷",
        P::YangBlade => "陽刃",
        P::Prosperity => "建祿",
        P::PeerMonth => "月劫",
    }
}

fn check(row: &Row, with_special: bool) -> Vec<String> {
    let j = judge(&row.pillars);
    let mut wrong = Vec::new();
    let mut expect = |what: &str, got: Value, want: Value| {
        if got != want {
            wrong.push(format!("{} {what}: got {got}, want {want}", row.pillars));
        }
    };
    expect("pattern", json!(token(j.pattern)), json!(row.pattern));
    if let Some(basis) = &row.basis {
        expect("basis", json!(j.basis), json!(basis));
    }
    expect("verdict", json!(j.verdict), json!(row.verdict));
    expect("formations", json!(j.formations), json!(row.formations));
    let faults: Vec<(Value, Value)> = j
        .faults
        .iter()
        .map(|f| (json!(f.kind), json!(f.rescues)))
        .collect();
    expect("faults", json!(faults), json!(row.faults));
    if with_special {
        expect("special", json!(j.special), json!(row.special));
    }
    wrong
}

#[test]
fn the_charts_of_the_book_are_judged_as_tabulated() {
    let rows = book();
    assert_eq!(rows.len(), 93);
    let wrong: Vec<String> = rows.iter().flat_map(|r| check(r, true)).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_fault_and_rescue_fires_on_its_chart() {
    let rows = rows(include_str!("../fixtures/ziping_faults.jsonl"));
    assert_eq!(rows.len(), 81);
    let wrong: Vec<String> = rows.iter().flat_map(|r| check(r, false)).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn ninety_charts_land_in_the_chapter_of_the_book() {
    use SpecialPattern as S;
    use ZiPingPattern as P;
    let differing: Vec<String> = book()
        .iter()
        .filter(|row| {
            let j = judge(&row.pillars);
            let regular = |wanted: &[P]| j.primary_special.is_none() && wanted.contains(&j.pattern);
            let special = |wanted: S| j.primary_special == Some(wanted);
            !match row.book.as_str() {
                "正官格" => regular(&[P::DirectOfficer]),
                "財格" => regular(&[P::DirectWealth, P::IndirectWealth]),
                "印格" => regular(&[P::DirectResource, P::IndirectResource]),
                "食神格" => regular(&[P::EatingGod]),
                "偏官格" => regular(&[P::SevenKillings]),
                "傷官格" => regular(&[P::HurtingOfficer]),
                "陽刃格" => regular(&[P::YangBlade]),
                "祿劫格" => regular(&[P::Prosperity, P::PeerMonth]),
                "一方秀氣格" => special(S::OneDirection),
                "從化格" => special(S::Transformation),
                "倒沖格" => special(S::ReverseClash),
                "朝陽格" => special(S::FacingYang),
                "合祿格" => special(S::CombineProsperity),
                "棄命從財格" => special(S::FollowWealth),
                "棄命從煞格" => special(S::FollowKilling),
                "井欄格" => special(S::WellRail),
                "遙合格" => special(S::DistantChouSi),
                "刑合格" => special(S::PunishCombine),
                other => panic!("unknown chapter {other}"),
            }
        })
        .map(|row| row.pillars.clone())
        .collect();
    assert_eq!(
        differing,
        [
            "乙卯 丁亥 丁未 庚戌",
            "壬辰 甲辰 丙戌 戊戌",
            "甲申 甲戌 甲子 甲子"
        ]
    );
}

/// The two worked charts outside the appendix (ch. 5 and ch. 30).
#[test]
fn charts_outside_the_appendix() {
    let j = judge("庚午 乙酉 甲子 乙亥");
    assert_eq!(j.pattern, ZiPingPattern::DirectOfficer);
    assert_eq!(j.verdict, PatternVerdict::Rescued);
    assert!(j
        .faults
        .iter()
        .any(|f| json!(f.rescues) == json!(["killing_combined"])));

    let j = judge("壬申 癸丑 己丑 甲戌");
    assert_eq!(j.pattern, ZiPingPattern::IndirectWealth);
    assert_eq!(j.verdict, PatternVerdict::Formed);
    assert!(json!(j.formations)
        .as_array()
        .unwrap()
        .contains(&json!("wealth_generates_officer")));
}

#[test]
fn hand_worked_charts() {
    let j = judge("甲申 壬申 乙巳 戊寅");
    assert_eq!(j.basis, PatternBasis::MainQi);
    let j = judge("壬寅 戊申 壬辰 壬寅");
    assert_eq!(j.pattern, ZiPingPattern::IndirectResource);
    assert_eq!(j.concurrent, [ZiPingPattern::SevenKillings]);

    // 合煞留官: the year and month stems combine.
    let j = judge("庚寅 乙酉 甲子 戊辰");
    assert_eq!(
        j.combined_stems,
        [PillarPosition::Year, PillarPosition::Month]
    );

    for (text, special) in [
        ("庚申 乙酉 丙申 己丑", SpecialPattern::FollowWealth),
        ("乙酉 乙酉 乙酉 甲申", SpecialPattern::FollowKilling),
        ("戊午 戊午 戊午 戊午", SpecialPattern::ReverseClash),
        ("甲戌 丁卯 壬寅 甲辰", SpecialPattern::Transformation),
    ] {
        assert_eq!(judge(text).primary_special, Some(special), "{text}");
    }
}

/// The combining partner does not block a transformation; another controller does.
#[test]
fn transformation_and_the_partner_stem() {
    for (text, transforms) in [
        ("丙午 癸巳 戊午 己未", true),
        ("己丑 甲戌 己未 戊辰", true),
        ("甲辰 甲戌 己丑 戊辰", false),
    ] {
        let found = judge(text)
            .special
            .contains(&SpecialPattern::Transformation);
        assert_eq!(found, transforms, "{text}");
    }
}

#[test]
fn an_unknown_hour_is_judged_on_six_characters() {
    let j = judge("甲申 壬申 乙巳");
    assert!(!j.hour_known);
    assert_eq!(j.pattern, ZiPingPattern::DirectOfficer);
    assert!(judge("甲申 壬申 乙巳 戊寅").hour_known);
}

#[test]
fn json_uses_the_ids_of_the_rules() {
    let j = judge("甲申 壬申 乙巳 戊寅");
    let v = serde_json::to_value(&j).unwrap();
    assert_eq!(v["pattern"], "directOfficer");
    assert_eq!(v["basis"], "main_qi");
    assert_eq!(v["verdict"], "rescued");
    assert_eq!(v["faults"][0]["kind"], "officer_struck");
    assert_eq!(v["faults"][0]["rescues"][0], "released_by_combination");
    assert_eq!(v["hourKnown"], true);
    assert_eq!(v["primarySpecial"], Value::Null);
    let back: PatternJudgement = serde_json::from_value(v).unwrap();
    assert_eq!(back, j);
    assert_eq!(j.summary(), "正官格, 救應 [官逢財印; 官逢刑衝 <- 會合解]");
}

/// 6.8: from a birth moment, through the pillar calculation.
#[test]
fn birth_moments_end_to_end() {
    use PatternVerdict as V;
    use SpecialPattern as S;
    use ZiPingPattern as P;
    #[rustfmt::skip]
    let cases = [
        ((1944, 8, 9, 4, 0), "甲申 壬申 乙巳 戊寅", P::DirectOfficer, V::Rescued, None),
        ((1909, 12, 8, 12, 0), "己酉 丙子 壬寅 丙午", P::YangBlade, V::Formed, None),
        ((2010, 9, 11, 8, 0), "庚寅 乙酉 甲子 戊辰", P::DirectOfficer, V::Rescued, None),
        ((1984, 2, 6, 0, 30), "甲子 丙寅 庚午 丙子", P::IndirectWealth, V::Broken, None),
        ((1984, 4, 22, 0, 30), "甲子 戊辰 丙戌 戊子", P::EatingGod, V::Broken, None),
        ((1984, 2, 6, 10, 0), "甲子 丙寅 庚午 辛巳", P::IndirectWealth, V::Rescued, None),
        ((1984, 3, 21, 2, 0), "甲子 丁卯 甲寅 乙丑", P::YangBlade, V::Broken, None),
        ((1980, 9, 20, 2, 0), "庚申 乙酉 丙申 己丑", P::DirectWealth, V::Unformed, Some(S::FollowWealth)),
        ((1994, 3, 17, 8, 0), "甲戌 丁卯 壬寅 甲辰", P::HurtingOfficer, V::Formed, Some(S::Transformation)),
        ((1983, 3, 8, 12, 0), "癸亥 乙卯 乙未 壬午", P::Prosperity, V::Unformed, Some(S::OneDirection)),
    ];
    for ((y, mo, d, h, mi), written, pattern, verdict, primary) in cases {
        let input = SajuInput::new_solar_at(y, mo, d, h, mi, 120.0, 30.0).with_timezone_offset(8.0);
        let pillars = FourPillars::calculate(&input).expect("pillars");
        let got = [
            Some(pillars.year),
            Some(pillars.month),
            Some(pillars.day),
            pillars.hour,
        ]
        .into_iter()
        .flatten()
        .map(|g| g.hanja())
        .collect::<Vec<_>>()
        .join(" ");
        assert_eq!(got, written);
        let j = pillars.pattern_judgement();
        assert_eq!((j.pattern, j.verdict), (pattern, verdict), "{written}");
        assert_eq!(j.primary_special, primary, "{written}");
    }
}
