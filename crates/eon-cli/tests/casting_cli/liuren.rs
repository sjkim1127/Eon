//! `eon liuren`.

use super::{eon, has_all, json, text};
use serde_json::Value;

fn cast<'a>(time: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "liuren",
        "--birth",
        time,
        "--tz",
        "Asia/Shanghai",
        "--lat",
        "31.0",
        "--lon",
        "120.0",
    ];
    args.extend_from_slice(extra);
    args
}

fn branches(out: &Value) -> Vec<String> {
    out["chart"]["transmissions"]
        .as_array()
        .expect("transmissions")
        .iter()
        .map(|t| t["branch"].as_str().expect("branch").to_string())
        .collect()
}

#[test]
fn json_output_of_two_hours_of_one_day() {
    let out = json(&cast("2024-02-19 13:00", &["--format", "json"]));
    assert_eq!(branches(&out), ["You", "Chou", "Si"]);
    assert_eq!(out["chart"]["monthGeneral"], "Hai");

    // Five quarters of an hour before 雨水 the general is still 子.
    let out = json(&cast("2024-02-19 11:00", &[]));
    assert_eq!(branches(&out), ["Wei", "Chou", "Wei"]);
    assert_eq!(out["chart"]["monthGeneral"], "Zi");
}

#[test]
fn overrides_reproduce_a_classical_board() {
    // 《六壬大全》 卷八 軒蓋: 甲子 day, 卯 hour, general 子 gives 午卯子.
    // 1984-01-31 was a 甲子 day.
    let out = json(&cast(
        "1984-01-31 12:00",
        &["--hour-branch", "卯", "--month-general", "zi"],
    ));
    assert_eq!(out["chart"]["day"]["stem"], "Jia");
    assert_eq!(out["chart"]["day"]["branch"], "Zi");
    assert_eq!(branches(&out), ["Wu", "Mao", "Zi"]);
}

#[test]
fn text_summary_and_divination_moment() {
    let out = text(&cast(
        "1990-05-15 10:30",
        &["--at", "2024-02-19 13:00", "-f", "text"],
    ));
    has_all(
        &out,
        &[
            "== Da Liu Ren ==",
            "Cast for 2024-02-19 13:00",
            "Day 癸丑  hour 未  month general 亥 (登明)  month 寅",
            "貴人 巳 (晝, 順)",
            "四課",
            "三傳",
            "涉害",
            "課體: 從革 六陰",
            "神煞:",
            "天盤",
        ],
    );
}

#[test]
fn bad_arguments_and_an_unknown_time_are_rejected() {
    for args in [
        cast("2024-02-19 13:00", &["--hour-branch", "noon"]),
        cast("2024-02-19 13:00", &["--shehai", "deep"]),
        cast("2024-02-19 13:00", &["--nobleman", "dusk"]),
        cast("2024-02-19", &[]),
    ] {
        let (ok, _, stderr) = eon(&args);
        assert!(!ok, "{args:?}");
        assert!(!stderr.is_empty(), "{args:?}");
    }
}
