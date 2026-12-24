//! `eon_zwds` options: school and target date.

use super::support::{initialize, parsed_exchange};
use serde_json::{json, Value};

fn call(arguments: Value) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "eon_zwds", "arguments": arguments }
    });
    parsed_exchange(&[initialize("2025-11-25"), request.to_string()])
        .pop()
        .expect("a response")["result"]
        .take()
}

fn with(extra: Value) -> Value {
    let mut arguments = json!({
        "birth": "1990-05-15 10:30", "gender": "m", "timezone": "Asia/Seoul"
    });
    let object = arguments.as_object_mut().expect("object");
    object.extend(extra.as_object().expect("object").clone());
    arguments
}

#[test]
fn school_and_target_date_reach_the_engine() {
    let result = call(with(json!({
        "school": "zhongzhou", "target_date": "2026-08-19 06:00", "format": "json"
    })));
    let data = &result["structuredContent"]["data"];
    assert_eq!(data["chart"]["options"]["school"], "zhongzhou", "{result}");
    assert_eq!(data["horoscope"]["lunar_year"], 2026);
    assert_eq!(data["horoscope"]["annual"]["kind"], "liu_nian");

    let text = call(with(json!({
        "school": "zhongzhou", "target_date": "2026-08-19", "format": "text"
    })));
    let text = text["content"][0]["text"].as_str().expect("text");
    for part in [
        "School: Zhongzhou",
        "- 流年: 丙午",
        "- 流時:",
        "Flow stars: 運",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
}

#[test]
fn invalid_school_and_conflicting_targets_are_errors() {
    for extra in [
        json!({"school": "north"}),
        json!({"target_year": 2026, "target_date": "2026-08-19"}),
    ] {
        let result = call(with(extra));
        assert_eq!(result["isError"], true, "{result}");
    }
}
