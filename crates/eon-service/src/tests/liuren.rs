//! Da Liu Ren from a date and time to the board.
//!
//! The expected boards were built from independently computed pillars and Sun longitudes.

use crate::dto::{AnalysisInput, LiurenAnalysisInput};
use crate::error::ServiceError;
use crate::facade;
use eon_liuren::{LiurenChart, LowerPosition};
use eon_saju::EarthlyBranch;
use serde_json::Value;

const CASES: &str = include_str!("data/liuren_end_to_end.json");

/// `"E1 1990-05-15 10:30 Asia/Seoul lon 135.0 ..."`.
fn input(case: &str) -> LiurenAnalysisInput {
    let mut words = case.split_whitespace().skip(1);
    let date: Vec<u32> = words
        .next()
        .expect("date")
        .split('-')
        .map(|p| p.parse().expect("date part"))
        .collect();
    let time: Vec<u32> = words
        .next()
        .expect("time")
        .split(':')
        .map(|p| p.parse().expect("time part"))
        .collect();
    let timezone = words.next().expect("timezone");
    let lon: f64 = words.nth(1).expect("longitude").parse().expect("number");
    let year = i32::try_from(date[0]).expect("year");
    let base = AnalysisInput::new(
        year, date[1], date[2], time[0], time[1], timezone, 37.0, lon,
    );
    LiurenAnalysisInput::new(base)
}

fn join<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    parts.into_iter().collect()
}

fn summary(chart: &LiurenChart) -> Value {
    let short = |g: eon_liuren::General| {
        const SHORT: [&str; 12] = [
            "貴", "蛇", "朱", "合", "勾", "龍", "空", "虎", "常", "玄", "陰", "后",
        ];
        SHORT[g as usize]
    };
    let lessons: Vec<String> = chart
        .lessons
        .iter()
        .map(|l| {
            let lower = match l.lower {
                LowerPosition::Stem(s) => s.hanja(),
                LowerPosition::Branch(b) => b.hanja(),
            };
            format!("{}/{lower}", l.upper.hanja())
        })
        .collect();
    let mut by_heaven = chart.plate.to_vec();
    by_heaven.sort_by_key(|p| p.heaven.index());
    let t = chart.transmissions;
    serde_json::json!({
        "day": format!("{}{}", chart.day.stem.hanja(), chart.day.branch.hanja()),
        "hour": chart.hour.hanja(),
        "general": chart.month_general.hanja(),
        "heaven_over_子_to_亥": join(chart.plate.iter().map(|p| p.heaven.hanja())),
        "lessons_1_to_4_upper_over_lower": lessons.join(" "),
        "method": chart.method.hanja(),
        "pattern": chart.pattern.hanja(),
        "transmissions": join(t.iter().map(|t| t.branch.hanja())),
        "nobleman": chart.nobleman.branch.hanja(),
        "night": chart.nobleman.night,
        "direction": if chart.nobleman.forward { "順" } else { "逆" },
        "transmission_generals": join(t.iter().map(|t| short(t.general))),
        "lesson_generals_1_to_4": join(chart.lessons.iter().map(|l| short(l.general))),
        "generals_on_heaven_子_to_亥": join(by_heaven.iter().map(|p| short(p.general))),
        "transmission_dun": t.map(|t| t.hidden_stem.map_or("空", |s| s.hanja())),
        "transmission_kin": t.map(|t| t.kin.hanja()),
        "void": join(chart.void_branches.iter().map(|b| b.hanja())),
        "tags": chart.tags.iter().map(|t| t.hanja()).collect::<Vec<_>>(),
        "month_branch": chart.month.hanja(),
        "transmission_strength": t.map(|t| t.state.hanja()),
    })
}

#[test]
fn end_to_end_vectors() {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("valid JSON");
    assert_eq!(cases.len(), 7);
    for mut expected in cases {
        let case = expected
            .as_object_mut()
            .and_then(|o| o.remove("case"))
            .and_then(|v| v.as_str().map(str::to_string))
            .expect("case name");
        let output = facade::analyze_liuren(input(&case)).expect("cast");
        let actual = summary(&output.chart);
        for (key, value) in expected.as_object().expect("object") {
            assert_eq!(&actual[key], value, "{case}: {key}");
        }
    }
}

#[test]
fn overrides_replace_the_hour_and_the_month_general() {
    let mut request = input("E0 2024-02-19 13:00 Asia/Shanghai lon 120.0");
    request.hour_branch = Some(EarthlyBranch::Mao);
    request.month_general = Some(EarthlyBranch::Chen);
    let chart = facade::analyze_liuren(request).expect("cast").chart;
    assert_eq!(chart.hour, EarthlyBranch::Mao);
    assert_eq!(chart.month_general, EarthlyBranch::Chen);
}

#[test]
fn a_board_needs_the_time_of_day() {
    let mut request = input("E0 2024-02-19 12:00 Asia/Shanghai lon 120.0");
    request.base.unknown_time = true;
    assert!(matches!(
        facade::analyze_liuren(request),
        Err(ServiceError::BirthTimeRequired(_))
    ));
}

#[test]
fn input_serialization_is_flat_and_deterministic() {
    let request = input("E0 2024-02-19 13:00 Asia/Shanghai lon 120.0");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value["year"], 2024);
    let parsed: LiurenAnalysisInput = serde_json::from_value(value).expect("parse");
    let first = facade::analyze_liuren(request).expect("cast");
    let second = facade::analyze_liuren(parsed).expect("cast");
    assert_eq!(
        serde_json::to_string(&first).expect("serialize"),
        serde_json::to_string(&second).expect("serialize")
    );
}
