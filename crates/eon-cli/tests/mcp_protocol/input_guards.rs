//! Regressions: out-of-range or ineffective arguments are tool errors, never a
//! crash or a silently ignored option, and identical calls answer identically.

use super::support::{initialize, parsed_exchange};
use super::{exchange, text_of, tool_call};
use serde_json::{json, Value};

const BIRTH: &str = "1990-05-15 10:30";

fn request(id: u64, tool: &str, arguments: &Value) -> String {
    json!({
        "jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    })
    .to_string()
}

fn assert_rejected(cases: &[(&str, Value)]) {
    for (tool, arguments) in cases {
        let ping = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#.to_string();
        let messages = [initialize("2025-11-25"), request(1, tool, arguments), ping];
        let responses = parsed_exchange(&messages);
        assert_eq!(responses.len(), 3, "{tool} {arguments}: {responses:?}");
        assert_eq!(
            responses[1]["result"]["isError"], true,
            "{tool} {arguments}: {}",
            responses[1]
        );
    }
}

#[test]
fn extreme_years_are_errors_and_the_server_survives() {
    let mut cases = vec![(
        "eon_zwds",
        json!({"birth": "262142-05-05 12:00", "gender": "m", "lunar": true}),
    )];
    for year in [i64::from(i32::MIN), 300_000, i64::from(i32::MAX)] {
        cases.push((
            "eon_western",
            json!({"birth": BIRTH, "gender": "m", "solar_return": year}),
        ));
        cases.push((
            "eon_zwds",
            json!({"birth": BIRTH, "gender": "m", "target_year": year}),
        ));
    }
    cases.push((
        "eon_zwds",
        json!({"birth": BIRTH, "gender": "m", "target_year": 1900}),
    ));
    assert_rejected(&cases);
}

#[test]
fn options_without_effect_are_errors() {
    let range = |extra: Value| {
        let mut base = json!({"from": "2026-01-01", "to": "2026-01-02"});
        base.as_object_mut()
            .expect("object")
            .extend(extra.as_object().expect("object").clone());
        base
    };
    let natal = |extra: Value| {
        let mut base = json!({"birth": BIRTH, "gender": "m"});
        base.as_object_mut()
            .expect("object")
            .extend(extra.as_object().expect("object").clone());
        base
    };
    assert_rejected(&[
        ("eon_select_dates", range(json!({"lunar": true}))),
        ("eon_select_dates", range(json!({"leap": true}))),
        ("eon_select_dates", range(json!({"julian": true}))),
        (
            "eon_select_dates",
            range(json!({"lunar_calendar": "chinese"})),
        ),
        ("eon_western", natal(json!({"return_city": "Busan"}))),
        ("eon_western", natal(json!({"relocate_lat": 10.0}))),
        (
            "eon_western",
            natal(json!({"relocate_city": "Busan", "relocate_lat": 10.0, "relocate_lon": 10.0})),
        ),
        (
            "eon_western",
            natal(json!({"relocate_lat": 100.0, "relocate_lon": 10.0})),
        ),
        (
            "eon_western",
            natal(json!({"relocate_city": "Busan", "transit_at": "2027-01-01"})),
        ),
        ("eon_vedic", natal(json!({"dasha_levels": 3}))),
        ("eon_vedic", natal(json!({"brahma_sign": 3}))),
        (
            "eon_vedic",
            natal(json!({"drig_years": "chara", "dashas": ["shodashottari"]})),
        ),
    ]);
}

#[test]
fn a_target_past_the_twelfth_decade_has_no_decade_transforms() {
    let arguments = json!({
        "birth": "1921-07-22 00:15", "gender": "m", "timezone": "Etc/GMT-9",
        "target_date": "2047-09-08", "format": "json"
    });
    let responses =
        parsed_exchange(&[initialize("2025-11-25"), request(1, "eon_zwds", &arguments)]);
    let data = &responses[1]["result"]["structuredContent"]["data"];
    assert!(data["chart"].is_object(), "{}", responses[1]);
    assert!(data["daxianSiHua"].is_null(), "{}", data["daxianSiHua"]);
}

#[test]
fn an_explicitly_empty_cli_search_list_is_an_error() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_eon"))
        .args([
            "western",
            "--birth",
            BIRTH,
            "--gender",
            "m",
            "--search-transits",
        ])
        .args(["2025-01-01", "--until", "2025-02-01", "--bodies", ""])
        .output()
        .expect("run eon western");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--bodies"));
}

#[test]
fn skipped_and_repeated_local_times_are_reported() {
    // London skips 01:00-02:00 on 2026-03-29 and repeats 01:00-02:00 on 2026-10-25.
    let r = exchange(&[
        &tool_call(
            "eon_saju",
            r#"{"birth":"2026-03-29 01:30","timezone":"Europe/London","format":"json"}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2026-10-25 01:30","timezone":"Europe/London"}"#,
        ),
        &tool_call(
            "eon_saju",
            r#"{"birth":"2026-05-15 10:30","timezone":"Europe/London","format":"json"}"#,
        ),
        &tool_call(
            "eon_analyze",
            r#"{"birth":"2026-03-29 01:30","timezone":"Europe/London","gender":"m"}"#,
        ),
    ]);
    assert!(
        text_of(&r[0]).contains("does not exist"),
        "{}",
        text_of(&r[0])
    );
    assert!(
        text_of(&r[1]).starts_with("Warning: "),
        "{}",
        text_of(&r[1])
    );
    assert!(
        text_of(&r[1]).contains("occurs twice"),
        "{}",
        text_of(&r[1])
    );
    assert!(!text_of(&r[2]).contains("warnings"), "{}", text_of(&r[2]));
    assert!(
        text_of(&r[3]).contains("does not exist"),
        "{}",
        text_of(&r[3])
    );
}

#[test]
fn kp_horary_accepts_timezone_and_tz() {
    for key in ["timezone", "tz"] {
        let args = format!(
            r#"{{"number":1,"at":"2026-05-15 10:30","lat":37.5,"lon":127.0,"{key}":"Asia/Tokyo","format":"json"}}"#
        );
        let r = exchange(&[&tool_call("eon_kp_horary", &args)]);
        let json: Value = serde_json::from_str(text_of(&r[0])).expect("json");
        assert_eq!(json["timezone"], "Asia/Tokyo");
    }
}

#[test]
fn iching_text_prints_the_ti_yong_relation_in_words() {
    let r = exchange(&[&tool_call(
        "eon_iching",
        r#"{"birth":"1990-05-15 10:30","gender":"m"}"#,
    )]);
    assert!(!text_of(&r[0]).contains('{'), "{}", text_of(&r[0]));
}
