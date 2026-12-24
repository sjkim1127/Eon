//! JSON-RPC and MCP message handling: the table of `protocol_vectors.json` and the rules
//! around it, for the `initialize` revisions and for 2026-07-28.

use super::support::{initialize, lines, parsed_exchange, raw_exchange};
use serde_json::{json, Value};

const CASES: &str = include_str!("protocol_vectors.json");
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The tools every `tools/list` shows, in order, with their titles.
pub const TOOL_TITLES: [(&str, &str); 16] = [
    ("eon_analyze", "Combined Seven-Engine Analysis"),
    ("eon_saju", "Saju Four Pillars (BaZi) Chart"),
    ("eon_saju_luck", "Saju Luck Cycles"),
    ("eon_vedic", "Vedic (Jyotish) Chart"),
    ("eon_western", "Western Astrology Chart"),
    ("eon_zwds", "Zi Wei Dou Shu Chart"),
    ("eon_human_design", "Human Design Chart"),
    ("eon_human_design_penta", "Human Design Penta"),
    ("eon_qimen", "QiMen DunJia Plate"),
    ("eon_liuren", "Da Liu Ren Board"),
    ("eon_numerology", "Numerology Profile"),
    ("eon_iching", "I Ching HeLuo Hexagrams"),
    ("eon_compatibility", "Two-Person Compatibility"),
    ("eon_rise_set", "Sun and Moon Rise, Set and Twilight"),
    ("eon_almanac", "Daily Almanac"),
    ("eon_select_dates", "Date Selection"),
];

/// Replaces the placeholders of a message to send.
fn substitute(value: &Value) -> Value {
    match value {
        Value::String(s) if s == "$META" => json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {"name": "vector-client", "version": "1.0"},
            "io.modelcontextprotocol/clientCapabilities": {}
        }),
        Value::String(s) if s == "$CLIENTINFO" => {
            json!({"name": "vector-client", "version": "1.0"})
        }
        Value::Array(items) => Value::Array(items.iter().map(substitute).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), substitute(v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Lists the differences between an expected message and the received one.
fn check(expected: &Value, actual: &Value, at: &str, errors: &mut Vec<String>) {
    let server = || json!({"name": "eon-destiny-engine", "version": VERSION});
    let stamp = || json!({"io.modelcontextprotocol/serverInfo": server()});
    match expected {
        Value::String(s) if s == "$SERVER" => check(&server(), actual, at, errors),
        Value::String(s) if s == "$STAMP" => check(&stamp(), actual, at, errors),
        Value::String(s) if s == "$DISCOVER" => {
            let discover = json!({
                "resultType": "complete",
                "supportedVersions": ["2026-07-28"],
                "capabilities": {"tools": {}},
                "ttlMs": 3_600_000,
                "cacheScope": "public",
                "_meta": stamp()
            });
            check(&discover, actual, at, errors);
        }
        Value::String(s) if s == "$STRING" => {
            if actual.as_str().is_none_or(str::is_empty) {
                errors.push(format!("{at}: expected a non-empty string, got {actual}"));
            }
        }
        Value::String(s) if s == "$CONTENT" => {
            let text = actual[0]["text"].as_str().unwrap_or("");
            if text.is_empty() || *actual != json!([{"type": "text", "text": text}]) {
                errors.push(format!("{at}: expected one non-empty text block"));
            }
        }
        Value::String(s) if s.starts_with("$TOOLS:") => check_tools(s, actual, at, errors),
        Value::Object(map) => {
            let Some(got) = actual.as_object() else {
                errors.push(format!("{at}: expected an object, got {actual}"));
                return;
            };
            let want_keys: Vec<&String> = map.keys().collect();
            let got_keys: Vec<&String> = got.keys().collect();
            if want_keys != got_keys {
                errors.push(format!(
                    "{at}: members {got_keys:?}, expected {want_keys:?}"
                ));
                return;
            }
            for (key, value) in map {
                let path = format!("{at}.{key}");
                match value.as_str().and_then(|s| s.strip_prefix("$SC:")) {
                    Some(format) => {
                        check_structured(format, &got[key], &actual["content"], &path, errors)
                    }
                    None => check(value, &got[key], &path, errors),
                }
            }
        }
        Value::Array(items) => match actual.as_array() {
            Some(got) if got.len() == items.len() => {
                for (i, (e, a)) in items.iter().zip(got).enumerate() {
                    check(e, a, &format!("{at}[{i}]"), errors);
                }
            }
            _ => errors.push(format!(
                "{at}: expected {} items, got {actual}",
                items.len()
            )),
        },
        other => {
            if other != actual {
                errors.push(format!("{at}: expected {other}, got {actual}"));
            }
        }
    }
}

/// `$SC:<format>`: the wrapper that mirrors the text block.
fn check_structured(
    format: &str,
    actual: &Value,
    content: &Value,
    at: &str,
    errors: &mut Vec<String>,
) {
    let text = content[0]["text"].as_str().unwrap_or("");
    let expected = if format == "json" {
        match serde_json::from_str::<Value>(text) {
            Ok(data) => json!({"format": "json", "data": data}),
            Err(e) => {
                errors.push(format!("{at}: the content text is not JSON: {e}"));
                return;
            }
        }
    } else {
        json!({"format": format, "text": text})
    };
    if *actual != expected {
        let shown: String = actual.to_string().chars().take(200).collect();
        errors.push(format!("{at}: does not mirror the content: {shown}"));
    }
}

/// `$TOOLS:none|annotations|full`: the members each entry carries. Tools added later may sit
/// between or after the known ones, but carry the same members.
fn check_tools(kind: &str, actual: &Value, at: &str, errors: &mut Vec<String>) {
    let Some(tools) = actual.as_array() else {
        errors.push(format!("{at}: expected the tool list, got {actual}"));
        return;
    };
    let mut keys = vec!["description", "inputSchema", "name"];
    if kind != "$TOOLS:none" {
        keys.push("annotations");
    }
    if kind == "$TOOLS:full" {
        keys.extend(["outputSchema", "title"]);
    }
    keys.sort_unstable();
    for tool in tools {
        let got: Vec<&str> = tool
            .as_object()
            .map(|t| t.keys().map(String::as_str).collect())
            .unwrap_or_default();
        if got != keys {
            errors.push(format!(
                "{at}: {} has {got:?}, expected {keys:?}",
                tool["name"]
            ));
        }
    }

    let mut known = TOOL_TITLES.iter().peekable();
    for tool in tools {
        let Some((name, title)) = known.peek() else {
            break;
        };
        if tool["name"] != *name {
            continue;
        }
        known.next();
        if kind != "$TOOLS:none" {
            let annotations = json!({
                "title": title,
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            });
            check(
                &annotations,
                &tool["annotations"],
                &format!("{at}.{name}.annotations"),
                errors,
            );
        }
        if kind == "$TOOLS:full" {
            if tool["title"] != *title {
                errors.push(format!("{at}.{name}: title {}", tool["title"]));
            }
            if tool["outputSchema"]["type"] != "object" {
                errors.push(format!("{at}.{name}: outputSchema is not an object schema"));
            }
        }
    }
    if let Some((name, _)) = known.next() {
        errors.push(format!("{at}: {name} is missing or out of order"));
    }
}

#[test]
fn protocol_vectors() {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("vector file");
    assert_eq!(cases.len(), 54);
    let mut failures = Vec::new();
    for case in &cases {
        let id = case["id"].as_str().expect("id");
        let send: Vec<String> = case["send"]
            .as_array()
            .expect("send")
            .iter()
            .map(|message| match message {
                Value::String(raw) => raw.clone(),
                other => substitute(other).to_string(),
            })
            .collect();
        let expected = case["expect"].as_array().expect("expect");
        let actual = parsed_exchange(&send);
        let mut errors = Vec::new();
        if actual.len() == expected.len() {
            for (i, (e, a)) in expected.iter().zip(&actual).enumerate() {
                check(e, a, &format!("[{i}]"), &mut errors);
            }
        } else {
            let shown: String = json!(actual).to_string().chars().take(300).collect();
            errors.push(format!(
                "{} replies, expected {}: {shown}",
                actual.len(),
                expected.len()
            ));
        }
        if !errors.is_empty() {
            failures.push(format!("{id}: {}", errors.join("; ")));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} vectors failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn a_line_that_is_not_utf8_is_a_parse_error_and_the_server_goes_on() {
    let mut input = vec![0xff, 0xfe, b'\n'];
    input.extend(lines(&[r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#]));
    let r = raw_exchange(input);
    assert_eq!(r.len(), 2, "{r:?}");
    let error: Value = serde_json::from_str(&r[0]).unwrap();
    assert_eq!(error["id"], Value::Null);
    assert!(error.as_object().unwrap().contains_key("id"));
    assert_eq!(error["error"]["code"], -32700);
    assert_eq!(r[1], r#"{"jsonrpc":"2.0","id":1,"result":{}}"#);
}

/// A 2024-11-05 client, and one that never sends `initialize`, sees the bytes of 2.3.0.
#[test]
fn legacy_responses_keep_their_bytes() {
    let initialize_result = format!(
        r#"{{"jsonrpc":"2.0","id":0,"result":{{"capabilities":{{"tools":{{}}}},"protocolVersion":"2024-11-05","serverInfo":{{"name":"eon-destiny-engine","version":"{VERSION}"}}}}}}"#
    );
    let r = raw_exchange(lines(&[
        initialize("2024-11-05"),
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nope"}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"eon_saju","arguments":{}}}"#
            .to_string(),
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call"}"#.to_string(),
    ]));
    assert_eq!(
        r,
        [
            initialize_result.as_str(),
            r#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
            r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32602,"message":"Unknown tool: nope"}}"#,
            r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"text":"Invalid request: missing required argument 'birth'","type":"text"}],"isError":true}}"#,
            r#"{"jsonrpc":"2.0","id":4,"error":{"code":-32602,"message":"Unknown tool: "}}"#,
        ]
    );
}

#[test]
fn envelope_rules_beyond_the_vectors() {
    let meta = r#""params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}"#;
    let r = parsed_exchange(&[
        // An unknown method with a null id is a request, not a notification.
        r#"{"jsonrpc":"2.0","id":null,"method":"nope"}"#.to_string(),
        // Legacy requests stay lenient: no "jsonrpc", and any id is echoed.
        r#"{"id":{"a":1},"method":"ping"}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"cursor":"x"}}"#.to_string(),
        "42".to_string(),
        format!(r#"{{"jsonrpc":"2.0","id":{{"a":1}},"method":"tools/list",{meta}}}"#),
        r#"{"jsonrpc":"2.0","id":7,"method":"initialize","params":{"protocolVersion":20250618}}"#
            .to_string(),
        r#"{"jsonrpc":"2.0","id":8,"error":{"code":1,"message":"client side"}}"#.to_string(),
        "   ".to_string(),
    ]);
    assert_eq!(r.len(), 6, "{r:?}");
    assert_eq!(r[0]["error"]["code"], -32601);
    assert!(r[0].as_object().unwrap().contains_key("id"));
    assert_eq!(r[0]["id"], Value::Null);
    assert_eq!(
        r[1],
        json!({"jsonrpc": "2.0", "id": {"a": 1}, "result": {}})
    );
    assert!(r[2]["result"]["tools"]
        .as_array()
        .is_some_and(|t| t.len() >= 12));
    assert_eq!(r[3]["error"]["code"], -32600);
    assert_eq!(r[3]["id"], Value::Null);
    assert_eq!(r[4]["error"]["code"], -32600);
    assert!(!r[4].as_object().unwrap().contains_key("id"), "{}", r[4]);
    assert_eq!(r[5]["result"]["protocolVersion"], "2024-11-05");
}

/// Life path 3 and birthday 6 for 1990-05-15, and the pillars Geng-Wu, Xin-Si, Geng-Chen,
/// Xin-Si for 10:30 in Seoul: computed by hand, so `data` is the engine's result.
#[test]
fn structured_data_carries_the_engine_values() {
    let r = parsed_exchange(&[
        initialize("2025-06-18"),
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"eon_numerology","arguments":{"birth":"1990-05-15 10:30","format":"json"}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"eon_saju","arguments":{"birth":"1990-05-15 10:30","format":"json"}}}"#.to_string(),
    ]);
    let core = &r[1]["result"]["structuredContent"]["data"]["result"]["core"];
    assert_eq!(core["lifePath"], 3, "{core}");
    assert_eq!(core["birthday"], 6, "{core}");
    let pillars = &r[2]["result"]["structuredContent"]["data"]["report"]["pillars"];
    for (pillar, stem, branch) in [
        ("year", "Geng", "Wu"),
        ("month", "Xin", "Si"),
        ("day", "Geng", "Chen"),
        ("hour", "Xin", "Si"),
    ] {
        assert_eq!(
            pillars[pillar],
            json!({"stem": stem, "branch": branch}),
            "{pillar}"
        );
    }
}
