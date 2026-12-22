//! Classical Saju specification table tests.
//!
//! Separates Eight-Character rule evaluation (saryeong, structure, strength, yongshin)
//! from calendar conversion by constructing `FourPillars` directly from 8-character
//! Hanja input. Fixtures live in `tests/fixtures/classical_cases.json`.

use chrono::{DateTime, Utc};
use eon_saju::analysis::supplementary_pillars::SupplementaryPillars;
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::branch_days::calculate_saryeong;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::core::stem::HeavenlyStem;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct ClassicalFixture {
    saryeong_cases: Vec<SaryeongCase>,
    chart_cases: Vec<ChartCase>,
    johu_matrix_cases: Vec<JohuMatrixCase>,
}

#[derive(Debug, Deserialize)]
struct JohuMatrixCase {
    day_stem: String,
    season: String,
    pillars: PillarStrings,
    birth_utc: String,
    expected_johu: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct SaryeongCase {
    branch: String,
    day: u32,
    stem: String,
    part: String,
    duration_days: u32,
}

#[derive(Debug, Deserialize)]
struct PillarStrings {
    year: String,
    month: String,
    day: String,
    hour: String,
}

#[derive(Debug, Deserialize)]
struct ExpectedChart {
    structure: Option<String>,
    structure_any_of: Option<Vec<String>>,
    strength_any_of: Option<Vec<String>>,
    yongshin_any_of: Option<Vec<String>>,
    johu_or_primary_any_of: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct ChartCase {
    id: String,
    source: String,
    #[allow(dead_code)]
    school: String,
    pillars: PillarStrings,
    birth_utc: String,
    expected: ExpectedChart,
    #[allow(dead_code)]
    note: String,
}

fn parse_stem(ch: char) -> HeavenlyStem {
    match ch {
        '甲' => HeavenlyStem::Jia,
        '乙' => HeavenlyStem::Yi,
        '丙' => HeavenlyStem::Bing,
        '丁' => HeavenlyStem::Ding,
        '戊' => HeavenlyStem::Wu,
        '己' => HeavenlyStem::Ji,
        '庚' => HeavenlyStem::Geng,
        '辛' => HeavenlyStem::Xin,
        '壬' => HeavenlyStem::Ren,
        '癸' => HeavenlyStem::Gui,
        other => panic!("unknown heavenly stem hanja: {other}"),
    }
}

fn parse_branch(ch: char) -> EarthlyBranch {
    match ch {
        '子' => EarthlyBranch::Zi,
        '丑' => EarthlyBranch::Chou,
        '寅' => EarthlyBranch::Yin,
        '卯' => EarthlyBranch::Mao,
        '辰' => EarthlyBranch::Chen,
        '巳' => EarthlyBranch::Si,
        '午' => EarthlyBranch::Wu,
        '未' => EarthlyBranch::Wei,
        '申' => EarthlyBranch::Shen,
        '酉' => EarthlyBranch::You,
        '戌' => EarthlyBranch::Xu,
        '亥' => EarthlyBranch::Hai,
        other => panic!("unknown earthly branch hanja: {other}"),
    }
}

fn parse_branch_name(name: &str) -> EarthlyBranch {
    match name {
        "Zi" => EarthlyBranch::Zi,
        "Chou" => EarthlyBranch::Chou,
        "Yin" => EarthlyBranch::Yin,
        "Mao" => EarthlyBranch::Mao,
        "Chen" => EarthlyBranch::Chen,
        "Si" => EarthlyBranch::Si,
        "Wu" => EarthlyBranch::Wu,
        "Wei" => EarthlyBranch::Wei,
        "Shen" => EarthlyBranch::Shen,
        "You" => EarthlyBranch::You,
        "Xu" => EarthlyBranch::Xu,
        "Hai" => EarthlyBranch::Hai,
        other => panic!("unknown branch name: {other}"),
    }
}

fn parse_ganzi(s: &str) -> GanZi {
    let mut chars = s.chars();
    let stem = parse_stem(chars.next().expect("stem char"));
    let branch = parse_branch(chars.next().expect("branch char"));
    assert!(chars.next().is_none(), "expected 2 hanja chars, got {s}");
    GanZi::new(stem, branch)
}

fn build_pillars(p: &PillarStrings, birth_utc: &str) -> FourPillars {
    let year = parse_ganzi(&p.year);
    let month = parse_ganzi(&p.month);
    let day = parse_ganzi(&p.day);
    let hour = parse_ganzi(&p.hour);
    let dt = DateTime::parse_from_rfc3339(birth_utc)
        .expect("valid RFC 3339 birth_utc")
        .with_timezone(&Utc);
    let supplementary_pillars =
        SupplementaryPillars::calculate_partial(&year, &month, &day, Some(&hour));
    FourPillars {
        year,
        month,
        day,
        hour: Some(hour),
        birth_time: dt,
        gender: eon_core::Gender::Male,
        raw_input: SajuInput::new_solar(2024, 1, 1, 12, 0).with_birth_utc(dt),
        supplementary_pillars,
    }
}

fn load_fixture() -> ClassicalFixture {
    let data = fs::read_to_string("tests/fixtures/classical_cases.json")
        .expect("read classical_cases.json");
    serde_json::from_str(&data).expect("classical_cases.json is valid JSON")
}

#[test]
fn saryeong_matches_ziping_30_day_table() {
    let fixture = load_fixture();
    assert!(fixture.saryeong_cases.len() >= 60);

    for case in &fixture.saryeong_cases {
        let branch = parse_branch_name(&case.branch);
        let (stem, duration_days, part) = calculate_saryeong(branch, case.day);
        assert_eq!(
            format!("{stem:?}"),
            case.stem,
            "saryeong stem mismatch for {} day {}",
            case.branch,
            case.day
        );
        assert_eq!(
            duration_days, case.duration_days,
            "saryeong duration mismatch for {} day {}",
            case.branch, case.day
        );
        assert!(
            part.starts_with(&case.part),
            "saryeong part mismatch for {} day {}: expected prefix {}, got {part}",
            case.branch,
            case.day,
            case.part
        );
    }
}

#[test]
fn classical_chart_specs_match_engine_rules() {
    let fixture = load_fixture();
    assert!(fixture.chart_cases.len() >= 15);

    let mut failures = Vec::new();
    for case in &fixture.chart_cases {
        let pillars = build_pillars(&case.pillars, &case.birth_utc);
        let structure = pillars.structure();
        let strength = pillars.strength();
        let yongshin = pillars.yongshin();

        let actual_struct = format!("{:?}", structure.structure);
        if let Some(ref expected) = case.expected.structure {
            if &actual_struct != expected {
                failures.push(format!(
                    "[{}] ({}) structure mismatch: got {actual_struct}, expected {expected} (support={:.1}%)",
                    case.id, case.source, strength.deuk_se.support_ratio
                ));
            }
        }
        if let Some(ref allowed) = case.expected.structure_any_of {
            if !allowed.contains(&actual_struct) {
                failures.push(format!(
                    "[{}] ({}) structure {actual_struct} not in {allowed:?} (support={:.1}%)",
                    case.id, case.source, strength.deuk_se.support_ratio
                ));
            }
        }
        if let Some(ref allowed) = case.expected.strength_any_of {
            let actual = format!("{:?}", strength.strength_type);
            if !allowed.contains(&actual) {
                failures.push(format!(
                    "[{}] ({}) strength {actual} not in {allowed:?}",
                    case.id, case.source
                ));
            }
        }
        if let Some(ref allowed) = case.expected.yongshin_any_of {
            let actual = format!("{:?}", yongshin.primary);
            if !allowed.contains(&actual) {
                failures.push(format!(
                    "[{}] ({}) primary yongshin {actual} not in {allowed:?}",
                    case.id, case.source
                ));
            }
        }
        if let Some(ref allowed) = case.expected.johu_or_primary_any_of {
            let primary = format!("{:?}", yongshin.primary);
            let johu = yongshin
                .recommendations
                .iter()
                .find(|r| {
                    matches!(
                        r.yongshin_type,
                        eon_saju::analysis::yongshin::YongshinType::Johu
                    )
                })
                .map(|r| format!("{:?}", r.element));
            let matched =
                allowed.contains(&primary) || johu.as_ref().is_some_and(|j| allowed.contains(j));
            if !matched {
                failures.push(format!(
                    "[{}] ({}) neither primary ({primary}) nor johu ({johu:?}) in {allowed:?}",
                    case.id, case.source
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "classical chart spec failures:\n{}",
        failures.join("\n")
    );
}

#[test]
fn qiongtong_seasonal_johu_matrix_covers_all_ten_day_stems() {
    let fixture = load_fixture();
    assert_eq!(fixture.johu_matrix_cases.len(), 20);

    let mut failures = Vec::new();
    for case in &fixture.johu_matrix_cases {
        let pillars = build_pillars(&case.pillars, &case.birth_utc);
        let yongshin = pillars.yongshin();
        let johu = yongshin
            .recommendations
            .iter()
            .find(|r| {
                matches!(
                    r.yongshin_type,
                    eon_saju::analysis::yongshin::YongshinType::Johu
                )
            })
            .map(|r| format!("{:?}", r.element));
        let matched = johu
            .as_ref()
            .is_some_and(|j| case.expected_johu.contains(j));
        if !matched {
            failures.push(format!(
                "[johu {}-{}] expected {:?}, got {johu:?}",
                case.day_stem, case.season, case.expected_johu
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "QiongTongBaoJian Johu matrix failures:\n{}",
        failures.join("\n")
    );
}
