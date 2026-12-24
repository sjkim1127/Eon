//! `eon saju-search`, `eon zwds-search`, `eon city-search` and `eon calendar`.

use serde_json::Value;
use std::process::Command;

fn eon(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eon"))
        .args(args)
        .output()
        .expect("eon runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn json(args: &[&str]) -> Value {
    let (ok, stdout, stderr) = eon(args);
    assert!(ok, "{args:?}: {stderr}");
    serde_json::from_str(&stdout).expect("JSON output")
}

#[test]
fn saju_search_finds_a_birth() {
    let out = json(&[
        "saju-search",
        "--year",
        "庚午",
        "--month",
        "辛巳",
        "--day",
        "庚辰",
        "--from-year",
        "1990",
        "--to-year",
        "1990",
    ]);
    assert_eq!(out["windows"][0]["minutes"], 1440);
    let (ok, text, _) = eon(&[
        "saju-search",
        "--year=庚午",
        "--month=辛巳",
        "--day=庚辰",
        "--hour=辛巳",
        "--from-year=1990",
        "--to-year=1990",
        "--city=Busan",
        "--format=text",
    ]);
    assert!(ok);
    assert!(text.contains("庚午 辛巳 庚辰 辛巳"), "{text}");
}

#[test]
fn zwds_search_lists_slots() {
    let out = json(&[
        "zwds-search",
        "--from-year",
        "1990",
        "--to-year",
        "1990",
        "--soul-branch",
        "子",
        "--star",
        "紫微",
        "--limit",
        "2",
    ]);
    assert_eq!(out["slots"].as_array().unwrap().len(), 2);
    assert_eq!(out["truncated"], true);
}

#[test]
fn city_search_and_calendar() {
    let out = json(&["city-search", "서울", "--limit", "3"]);
    assert_eq!(out["cities"][0]["timezone"], "Asia/Seoul");

    let out = json(&["calendar", "--solar", "2023-03-22"]);
    assert_eq!(out["lunar"]["leapMonth"], true);
    let out = json(&[
        "calendar",
        "--lunar",
        "2023-02-01",
        "--leap",
        "--lunar-calendar",
        "chinese",
    ]);
    assert_eq!(out["solar"], "2023-03-22");
    let (ok, text, _) = eon(&["calendar", "--solar", "2023-03-22", "--format", "text"]);
    assert!(ok && text.contains("leap month 2"), "{text}");
}

#[test]
fn bad_requests_fail_without_panicking() {
    for args in [
        &["calendar"][..],
        &["calendar", "--solar", "2023-01-01", "--lunar", "2023-01-01"],
        &["calendar", "--solar", "2023-01-01", "--leap"],
        &["calendar", "--lunar", "2023-13-01"],
        &["city-search", ""],
        &["zwds-search", "--from-year", "1990", "--to-year", "1990"],
        &[
            "saju-search",
            "--year=甲子",
            "--month=甲子",
            "--day=甲子",
            "--from-year=1",
            "--to-year=9999",
        ],
    ] {
        let (ok, _, stderr) = eon(args);
        assert!(!ok, "{args:?}");
        assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
    }
}
