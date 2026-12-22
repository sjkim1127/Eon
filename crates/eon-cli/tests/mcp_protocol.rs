//! End-to-end checks of the stdio MCP server (JSON-RPC 2.0).

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

/// Sends one JSON-RPC message per line and returns the parsed responses in order.
fn exchange(requests: &[&str]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_eon"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn eon mcp");
    {
        let stdin = child.stdin.as_mut().unwrap();
        for r in requests {
            writeln!(stdin, "{r}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).expect("each response line is JSON"))
        .collect()
}

fn call(args: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"eon_analyze","arguments":{args}}}}}"#
    )
}

#[test]
fn ping_returns_an_empty_result() {
    let r = exchange(&[r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#]);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["id"], 7);
    assert_eq!(r[0]["result"], serde_json::json!({}));
}

#[test]
fn notifications_get_no_reply() {
    let r = exchange(&[
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
    ]);
    assert_eq!(r.len(), 1, "only the ping request may be answered");
}

#[test]
fn tool_failures_are_reported_in_the_result_not_as_protocol_errors() {
    let r = exchange(&[
        &call(r#"{"birth":"2023-02-30 12:00"}"#),
        &call(r#"{}"#),
        &call(r#"{"birth":"1990-05-15 10:30","format":"bogus"}"#),
    ]);
    assert_eq!(r.len(), 3);
    for resp in &r {
        assert!(
            resp.get("error").is_none(),
            "unexpected protocol error: {resp}"
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(resp["result"]["content"][0]["text"].as_str().unwrap().len() > 10);
    }
}

#[test]
fn unknown_tool_is_a_protocol_error() {
    let r = exchange(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#,
    ]);
    assert_eq!(r[0]["error"]["code"], -32602);
}

#[test]
fn lunar_leap_and_negative_coordinates_work() {
    let r = exchange(&[
        &call(r#"{"birth":"2023-02-01","lunar":true,"leap":true,"format":"markdown"}"#),
        &call(
            r#"{"birth":"1990-05-15 10:30","lat":-33.87,"lon":151.2,"timezone":"Australia/Sydney"}"#,
        ),
    ]);
    assert_eq!(r.len(), 2);
    let md = r[0]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        md.starts_with("# Eon:"),
        "markdown format must use the report renderer"
    );
    assert!(r[0]["result"].get("isError").is_none());
    let agent = r[1]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(agent.contains("Lat: -33") || agent.contains("-33.87"));
}

#[test]
fn schema_advertises_lunar_and_leap() {
    let r = exchange(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let props = &r[0]["result"]["tools"][0]["inputSchema"]["properties"];
    assert!(props.get("lunar").is_some());
    assert!(props.get("leap").is_some());
}

fn tool_call(name: &str, args: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}","arguments":{args}}}}}"#
    )
}

fn text_of(resp: &Value) -> &str {
    resp["result"]["content"][0]["text"].as_str().unwrap_or("")
}

#[test]
fn tools_list_exposes_every_engine_and_the_two_person_tools() {
    let r = exchange(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let tools = r[0]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();

    for expected in [
        "eon_analyze",
        "eon_saju",
        "eon_saju_luck",
        "eon_vedic",
        "eon_western",
        "eon_zwds",
        "eon_human_design",
        "eon_human_design_penta",
        "eon_qimen",
        "eon_numerology",
        "eon_iching",
        "eon_compatibility",
    ] {
        assert!(
            names.contains(&expected),
            "missing tool {expected}: {names:?}"
        );
    }
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object", "{}", tool["name"]);
        assert!(tool["description"].as_str().unwrap().len() > 20);
    }
    let compat = tools
        .iter()
        .find(|t| t["name"] == "eon_compatibility")
        .unwrap();
    let required = compat["inputSchema"]["required"].as_array().unwrap();
    assert!(required.iter().any(|v| v == "partner_birth"));
}

#[test]
fn engine_tools_return_text_summaries_and_json_on_request() {
    let r = exchange(&[
        &tool_call("eon_saju", r#"{"birth":"2004-11-27 22:00","gender":"m"}"#),
        &tool_call(
            "eon_saju",
            r#"{"birth":"2004-11-27 22:00","format":"json"}"#,
        ),
    ]);
    assert!(
        text_of(&r[0]).contains("Four Pillars"),
        "{}",
        text_of(&r[0])
    );
    assert!(r[0]["result"]["isError"].is_null());
    let json: Value = serde_json::from_str(text_of(&r[1])).expect("json format is valid JSON");
    assert!(json["report"]["pillars"].is_object());
}

#[test]
fn compatibility_tool_runs_a_single_system_and_all() {
    let r = exchange(&[
        &tool_call(
            "eon_compatibility",
            r#"{"birth":"2004-11-27 22:00","partner_birth":"1999-03-08 14:20","system":"vedic"}"#,
        ),
        &tool_call(
            "eon_compatibility",
            r#"{"birth":"2004-11-27 22:00","partner_birth":"1999-03-08 14:20"}"#,
        ),
    ]);
    assert!(text_of(&r[0]).contains("/ 36"), "{}", text_of(&r[0]));
    let all = text_of(&r[1]);
    for section in ["Saju", "Vedic", "Western", "Human Design", "Numerology"] {
        assert!(all.contains(section), "missing {section} in:\n{all}");
    }
}

#[test]
fn compatibility_tool_supports_zwds_and_zwds_tool_reports_the_new_data() {
    let r = exchange(&[
        &tool_call(
            "eon_compatibility",
            r#"{"birth":"2004-11-27 22:00","partner_birth":"1999-03-08 14:20","system":"zwds","format":"json"}"#,
        ),
        &tool_call(
            "eon_zwds",
            r#"{"birth":"2004-11-27 22:00","gender":"m","target_year":2026,"format":"json"}"#,
        ),
    ]);
    let compat: Value = serde_json::from_str(text_of(&r[0])).expect("json");
    assert!(
        compat["zwds"]["result"]["harmonyScore"].is_number()
            || compat["zwds"]["result"]["harmony_score"].is_number(),
        "{compat}"
    );
    let zwds: Value = serde_json::from_str(text_of(&r[1])).expect("json");
    assert!(
        zwds["minorLimit"].is_object() || zwds["minor_limit"].is_object(),
        "{zwds}"
    );
    let palaces = zwds["chart"]["palaces"].as_array().unwrap();
    assert!(palaces.iter().all(|p| p["twelve_gods"].is_object()));
}

#[test]
fn compatibility_skips_time_dependent_systems_without_a_birth_time() {
    let r = exchange(&[&tool_call(
        "eon_compatibility",
        r#"{"birth":"2004-11-27","partner_birth":"1999-03-08"}"#,
    )]);
    let text = text_of(&r[0]);
    assert!(r[0]["result"]["isError"].is_null(), "{text}");
    assert!(text.contains("skipped"), "{text}");
    assert!(
        text.contains("Saju"),
        "saju does not need the hour:\n{text}"
    );
}

#[test]
fn numerology_tool_supports_system_target_date_and_compatibility() {
    let r = exchange(&[
        &tool_call(
            "eon_numerology",
            r#"{"birth":"1994-04-04","name":"John Doe","system":"chaldean","target_date":"2026-11-20"}"#,
        ),
        &tool_call(
            "eon_numerology",
            r#"{"birth":"1990-05-28","target_date":"2026-11-20","format":"json"}"#,
        ),
        &tool_call(
            "eon_numerology",
            r#"{"birth":"1990-05-28","system":"bogus"}"#,
        ),
        &tool_call(
            "eon_compatibility",
            r#"{"birth":"1990-05-15","name":"Dave","partner_birth":"1994-04-04","partner_name":"John Doe","system":"numerology"}"#,
        ),
    ]);
    let text = text_of(&r[0]);
    // Hand-computed: Chaldean JOHN DOE = 34 -> 7; life path 13/4 karmic debt; PY 9, PM 2, PD 4.
    assert!(text.contains("== Chaldean Numerology =="), "{text}");
    assert!(text.contains("Expression Number: 7"), "{text}");
    assert!(text.contains("13/4 in lifePath"), "{text}");
    assert!(text.contains("Personal Month Vibration: 2"), "{text}");
    assert!(text.contains("Personal Day Vibration: 4"), "{text}");

    let json: Value = serde_json::from_str(text_of(&r[1])).unwrap();
    assert_eq!(json["result"]["personalYear"], 7);
    assert_eq!(json["result"]["personalMonth"], 9);
    assert_eq!(json["result"]["personalDay"], 2);
    assert_eq!(json["result"]["system"], "pythagorean");

    assert_eq!(r[2]["result"]["isError"], true);
    assert!(text_of(&r[2]).contains("pythagorean or chaldean"));

    let compat = text_of(&r[3]);
    assert!(compat.contains("Numerology (heuristic)"), "{compat}");
    assert!(compat.contains("Total: 57.0 / 100"), "{compat}");
}

#[test]
fn engine_tool_argument_errors_are_tool_errors() {
    let r = exchange(&[
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","house_system":"Bogus"}"#,
        ),
        &tool_call("eon_compatibility", r#"{"birth":"2004-11-27 22:00"}"#),
        &tool_call(
            "eon_human_design_penta",
            r#"{"members":["1990-05-15 10:30"]}"#,
        ),
        &tool_call(
            "eon_human_design",
            r#"{"birth":"2004-11-27 22:00","return":"solar"}"#,
        ),
        &tool_call("eon_saju", r#"{"birth":"2004-11-27 22:00","format":"xml"}"#),
    ]);
    assert_eq!(r.len(), 5);
    for resp in &r {
        assert!(resp.get("error").is_none(), "protocol error: {resp}");
        assert_eq!(resp["result"]["isError"], true, "{resp}");
    }
    assert!(text_of(&r[0]).contains("house system"));
    assert!(text_of(&r[1]).contains("partner_birth"));
    assert!(text_of(&r[3]).contains("--year"), "{}", text_of(&r[3]));
}

#[test]
fn western_progression_and_hd_overlays_work_through_mcp() {
    let r = exchange(&[
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","progress_to":"2027-03-01"}"#,
        ),
        &tool_call(
            "eon_human_design",
            r#"{"birth":"2004-11-27 22:00","transit_at":"2027-03-01 10:00"}"#,
        ),
        &tool_call(
            "eon_human_design",
            r#"{"birth":"2004-11-27 22:00","return":"solar","year":2027}"#,
        ),
        &tool_call(
            "eon_human_design_penta",
            r#"{"members":["1990-05-15 10:30","1988-01-02 08:00@Busan","1995-09-30 21:15"]}"#,
        ),
    ]);
    assert!(
        text_of(&r[0]).contains("Secondary Progression"),
        "{}",
        text_of(&r[0])
    );
    assert!(text_of(&r[1]).contains("Transit"), "{}", text_of(&r[1]));
    assert!(
        text_of(&r[2]).contains("Solar Return"),
        "{}",
        text_of(&r[2])
    );
    assert!(
        text_of(&r[3]).contains("Penta (3 members)"),
        "{}",
        text_of(&r[3])
    );
}

#[test]
fn human_design_exposes_circuitry_and_lunar_authority_through_mcp() {
    let r = exchange(&[
        &tool_call(
            "eon_human_design",
            r#"{"birth":"1990-05-15 10:30","format":"text"}"#,
        ),
        &tool_call(
            "eon_human_design",
            r#"{"birth":"2000-02-23 16:00","tz":"UTC","format":"text"}"#,
        ),
        &tool_call(
            "eon_human_design",
            r#"{"birth":"1990-05-15 10:30","format":"json"}"#,
        ),
    ]);
    let natal = text_of(&r[0]);
    assert!(natal.contains("Circuit Groups:"), "{natal}");
    assert!(natal.contains("Sensing"), "{natal}");
    let reflector = text_of(&r[1]);
    assert!(reflector.contains("Authority: Lunar"), "{reflector}");
    let json = text_of(&r[2]);
    assert!(json.contains("\"circuitry\""), "{json}");
    assert!(json.contains("\"authority_ko\""), "{json}");
}

#[test]
fn western_timing_techniques_work_through_mcp() {
    let r = exchange(&[
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","transit_at":"2026-11-20"}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","solar_return":2027,"return_city":"New York"}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","lunar_return_after":"2026-11-20"}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","solar_arc_to":"2027-03-01"}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","profection_at":"2026-11-20"}"#,
        ),
    ]);
    assert!(text_of(&r[0]).contains("Transits at"), "{}", text_of(&r[0]));
    assert!(
        text_of(&r[1]).contains("Solar Return 2027"),
        "{}",
        text_of(&r[1])
    );
    assert!(
        text_of(&r[2]).contains("Lunar Return after"),
        "{}",
        text_of(&r[2])
    );
    assert!(text_of(&r[3]).contains("Solar Arc"), "{}", text_of(&r[3]));
    assert!(
        text_of(&r[4]).contains("Lord of the year"),
        "{}",
        text_of(&r[4])
    );
}

#[test]
fn western_techniques_are_mutually_exclusive_and_validated_through_mcp() {
    let r = exchange(&[
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","transit_at":"2026-11-20","solar_return":2027}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","solar_return":2004}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","profection_at":"1990-01-01"}"#,
        ),
        &tool_call(
            "eon_western",
            r#"{"birth":"2004-11-27 22:00","solar_return":2027,"return_city":"Sunken Atlantis"}"#,
        ),
    ]);
    for resp in &r {
        assert!(resp.get("error").is_none(), "protocol error: {resp}");
        assert_eq!(resp["result"]["isError"], true, "{resp}");
    }
    assert!(text_of(&r[0]).contains("only one"), "{}", text_of(&r[0]));
}

#[test]
fn qimen_tool_reads_questions_and_divination_charts() {
    let r = exchange(&[
        &tool_call(
            "eon_qimen",
            r#"{"birth":"2004-11-27 22:00","city":"ansan","question":"wealth"}"#,
        ),
        &tool_call(
            "eon_qimen",
            r#"{"birth":"2004-11-27 22:00","city":"ansan","at":"2026-11-20 15:00","question":"lawsuit","format":"json"}"#,
        ),
        &tool_call(
            "eon_qimen",
            r#"{"birth":"2004-11-27 22:00","question":"lottery"}"#,
        ),
        &tool_call(
            "eon_qimen",
            r#"{"birth":"2004-11-27 22:00","at":"someday"}"#,
        ),
    ]);

    let text = text_of(&r[0]);
    for needle in [
        "Void (空亡)",
        "Horse star",
        "Palaces:",
        "Question: Wealth",
        "Overall",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
    }

    let json: Value = serde_json::from_str(text_of(&r[1])).expect("json output");
    assert_eq!(json["reading"]["question"], "lawsuit");
    assert_eq!(
        json["report"]["insights"]["palaces"]
            .as_array()
            .unwrap()
            .len(),
        9
    );
    // The divination chart is cast for the requested moment, not for the birth.
    assert_eq!(json["meta"]["inputTime"], "2026-11-20 15:00");

    for resp in [&r[2], &r[3]] {
        assert_eq!(resp["result"]["isError"], true, "{resp}");
    }
    assert!(text_of(&r[2]).contains("Invalid question"));
}

/// Runs the CLI and returns its JSON output, or the error text on failure.
fn cli_json(args: &[&str]) -> Result<Value, String> {
    let out = Command::new(env!("CARGO_BIN_EXE_eon"))
        .args(args)
        .output()
        .expect("run eon");
    if out.status.success() {
        Ok(serde_json::from_slice(&out.stdout).expect("JSON output"))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// The sexagenary year index is (year - 4) mod 60 in astronomical numbering:
/// -500 gives 36 (庚子) and 500 gives 16 (庚辰), both after Lichun.
#[test]
fn bce_births_reach_the_engines_from_the_cli_and_mcp() {
    let year_pillar = |v: &Value| v["report"]["pillars"]["year"].clone();

    let bce = cli_json(&["saju", "--birth=-0500-06-15 12:00", "--format", "json"]).unwrap();
    let ce = cli_json(&["saju", "--birth=0500-06-15 12:00", "--format", "json"]).unwrap();
    assert_eq!(bce["report"]["pillars"]["rawInput"]["year"], -500);
    assert_eq!(ce["report"]["pillars"]["rawInput"]["year"], 500);
    assert_eq!(
        year_pillar(&bce),
        serde_json::json!({ "stem": "Geng", "branch": "Zi" })
    );
    assert_eq!(
        year_pillar(&ce),
        serde_json::json!({ "stem": "Geng", "branch": "Chen" })
    );

    let r = exchange(&[
        &tool_call(
            "eon_saju",
            r#"{"birth":"-0500-06-15 12:00","format":"json"}"#,
        ),
        &tool_call("eon_numerology", r#"{"birth":"-0500-06-15"}"#),
        &tool_call("eon_saju", r#"{"birth":"1990--05-15 10:30"}"#),
        &call(r#"{"birth":"-0500-06-15 12:00","format":"json"}"#),
    ]);
    let mcp: Value = serde_json::from_str(text_of(&r[0])).expect("JSON result");
    assert_eq!(mcp, bce);
    // Numerology has no rule for years before 1: an error, not the CE reading.
    assert_eq!(r[1]["result"]["isError"], true, "{}", r[1]);
    assert!(text_of(&r[1]).contains("-500"), "{}", text_of(&r[1]));
    assert_eq!(r[2]["result"]["isError"], true, "{}", r[2]);
    let all: Value = serde_json::from_str(text_of(&r[3])).expect("JSON result");
    assert_eq!(all["input"]["year"], -500);
    assert!(all["numerology"].is_null());
}

#[test]
fn wrongly_typed_or_out_of_range_arguments_are_named_in_a_tool_error() {
    // (tool, extra arguments, argument that must be named, expected type)
    let cases = [
        (
            "eon_western",
            r#""lat":"40.71","lon":"-74.01""#,
            "'lat'",
            "number",
        ),
        ("eon_western", r#""lat":40.71,"lon":[1]"#, "'lon'", "number"),
        ("eon_western", r#""lat":95,"lon":10"#, "'lat'", "number"),
        ("eon_western", r#""city":5"#, "'city'", "string"),
        ("eon_western", r#""timezone":9"#, "'timezone'", "string"),
        (
            "eon_western",
            r#""timezone":"UTC","tz":9"#,
            "'tz'",
            "string",
        ),
        (
            "eon_western",
            r#""house_system":1"#,
            "'house_system'",
            "string",
        ),
        (
            "eon_western",
            r#""solar_return":"2027""#,
            "'solar_return'",
            "integer",
        ),
        (
            "eon_western",
            r#""solar_return":2027.5"#,
            "'solar_return'",
            "integer",
        ),
        ("eon_western", r#""format":true"#, "'format'", "string"),
        ("eon_saju", r#""lunar":"true""#, "'lunar'", "boolean"),
        ("eon_saju", r#""night_rat":1"#, "'night_rat'", "boolean"),
        ("eon_saju", r#""gender":1"#, "'gender'", "string"),
        ("eon_saju_luck", r#""at":2026"#, "'at'", "string"),
        (
            "eon_vedic",
            r#""target_year":99999999999"#,
            "'target_year'",
            "integer",
        ),
        (
            "eon_vedic",
            r#""target_year":18446744073709551615"#,
            "'target_year'",
            "integer",
        ),
        (
            "eon_numerology",
            r#""target_year":-5"#,
            "'target_year'",
            "integer",
        ),
        ("eon_human_design", r#""year":"2027""#, "'year'", "integer"),
        ("eon_qimen", r#""question":{}"#, "'question'", "string"),
        (
            "eon_compatibility",
            r#""partner_birth":"1999-03-08 14:20","partner_lat":"1""#,
            "'partner_lat'",
            "number",
        ),
        (
            "eon_compatibility",
            r#""partner_birth":19990308"#,
            "'partner_birth'",
            "string",
        ),
        (
            "eon_human_design_penta",
            r#""members":"1990-05-15 10:30""#,
            "'members'",
            "array of strings",
        ),
        (
            "eon_human_design_penta",
            r#""members":["1990-05-15 10:30",2,3]"#,
            "'members'",
            "array of strings",
        ),
        (
            "eon_analyze",
            r#""lat":"40.71","lon":"-74.01""#,
            "'lat'",
            "number",
        ),
        ("eon_analyze", r#""lat":10,"lon":181"#, "'lon'", "number"),
        ("eon_analyze", r#""city":5"#, "'city'", "string"),
        ("eon_analyze", r#""gender":1"#, "'gender'", "string"),
        ("eon_analyze", r#""name":1"#, "'name'", "string"),
        ("eon_analyze", r#""format":1"#, "'format'", "string"),
        ("eon_analyze", r#""timezone":9"#, "'timezone'", "string"),
        ("eon_analyze", r#""lunar":"true""#, "'lunar'", "boolean"),
        ("eon_analyze", r#""leap":0"#, "'leap'", "boolean"),
    ];
    let mut requests: Vec<String> = cases
        .iter()
        .map(|(tool, extra, _, _)| {
            // The Penta tool takes `members` instead of a birth.
            let birth = match *tool {
                "eon_human_design_penta" => "",
                _ => r#""birth":"2004-11-27 22:00","#,
            };
            tool_call(tool, &format!("{{{birth}{extra}}}"))
        })
        .collect();
    requests.push(tool_call("eon_saju", r#"{"birth":20041127}"#));
    requests.push(tool_call("eon_analyze", r#"{"birth":20041127}"#));
    requests.push(tool_call("eon_saju", r#"["2004-11-27 22:00"]"#));
    requests.push(tool_call("eon_analyze", r#""2004-11-27 22:00""#));

    let expected: Vec<(&str, &str)> = cases
        .iter()
        .map(|(_, _, name, kind)| (*name, *kind))
        .chain([
            ("'birth'", "string"),
            ("'birth'", "string"),
            ("'arguments'", "object"),
            ("'arguments'", "object"),
        ])
        .collect();

    let r = exchange(&requests.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(r.len(), expected.len());
    let mut failures = Vec::new();
    for ((request, resp), (name, kind)) in requests.iter().zip(&r).zip(expected) {
        let text = text_of(resp);
        if resp["result"]["isError"] != true || !text.contains(name) || !text.contains(kind) {
            let shown: String = text.chars().take(120).collect();
            failures.push(format!("{request}\n  -> {shown}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// An ignored argument changes the result without notice: `latitude` for `lat` would cast the
/// chart for the default place.
#[test]
fn unknown_argument_names_are_named_in_a_tool_error() {
    let birth = r#""birth":"2004-11-27 22:00""#;
    let r = exchange(&[
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"latitude":40.71,"longitude":-74.01}}"#),
        ),
        &call(&format!(r#"{{{birth},"latitude":40.71}}"#)),
        &tool_call(
            "eon_human_design_penta",
            &format!(
                r#"{{"members":["1990-05-15 10:30","1988-01-02 08:00","1995-09-30 21:15"],{birth}}}"#
            ),
        ),
    ]);
    assert_eq!(r.len(), 3);
    for (resp, name) in r.iter().zip(["'latitude'", "'latitude'", "'birth'"]) {
        assert!(resp.get("error").is_none(), "protocol error: {resp}");
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert!(text_of(resp).contains(name), "{}", text_of(resp));
    }
    // Every unknown name is reported, with the names the tool does accept.
    let text = text_of(&r[0]);
    assert!(text.contains("'longitude'"), "{text}");
    assert!(text.contains("lat, ") && text.contains("lon, "), "{text}");
}

#[test]
fn timezone_aliases_and_the_partner_name_are_accepted() {
    let r = exchange(&[
        &tool_call(
            "eon_compatibility",
            r#"{"birth":"1990-05-15 10:30","tz":"UTC","partner_birth":"1994-04-04","partner_tz":"UTC","partner_name":"John Doe","system":"numerology"}"#,
        ),
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    ]);
    assert!(r[0]["result"]["isError"].is_null(), "{}", text_of(&r[0]));
    let compat = r[1]["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|t| t["name"] == "eon_compatibility")
        .expect("eon_compatibility");
    for name in ["name", "partner_name"] {
        assert!(
            compat["inputSchema"]["properties"][name].is_object(),
            "{name} is not listed"
        );
    }
}

#[test]
fn null_arguments_mean_not_given_and_integral_numbers_are_integers() {
    let birth = r#""birth":"2004-11-27 22:00","format":"json""#;
    let r = exchange(&[
        &tool_call("eon_western", &format!("{{{birth}}}")),
        &tool_call(
            "eon_western",
            &format!(
                r#"{{{birth},"lat":null,"lon":null,"city":null,"timezone":null,"lunar":null,"solar_return":null,"house_system":null}}"#
            ),
        ),
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"lat":40.71,"lon":-74.01}}"#),
        ),
        // JSON Schema counts 2027.0 as an integer.
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"solar_return":2027}}"#),
        ),
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"solar_return":2027.0}}"#),
        ),
        // A null timezone falls through to its `tz` alias.
        &call(
            r#"{"birth":"2004-11-27 22:00","timezone":null,"tz":"UTC","lat":null,"format":"json"}"#,
        ),
    ]);
    for resp in &r {
        assert!(resp["result"]["isError"].is_null(), "{}", text_of(resp));
    }
    assert_eq!(text_of(&r[0]), text_of(&r[1]));
    assert_ne!(text_of(&r[0]), text_of(&r[2]));
    assert_ne!(text_of(&r[0]), text_of(&r[3]));
    assert_eq!(text_of(&r[3]), text_of(&r[4]));
    let all: Value = serde_json::from_str(text_of(&r[5])).expect("JSON result");
    assert_eq!(all["input"]["timezone"], "UTC");
}

/// Every rendering of the combined analysis for one birth: `analyze` (agent and markdown),
/// `prompt`, and the MCP tool in both text formats.
fn combined_outputs(birth: &str) -> Vec<(&'static str, String)> {
    let birth_flag = format!("--birth={birth}");
    let mut outputs = Vec::new();
    for (label, command) in [
        ("analyze agent", &["analyze"][..]),
        ("analyze markdown", &["analyze", "--format", "markdown"][..]),
        ("prompt", &["prompt"][..]),
    ] {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_eon"));
        cli.args(command).arg(&birth_flag);
        let out = cli.output().expect("run eon");
        assert!(out.status.success(), "{label}");
        outputs.push((label, String::from_utf8(out.stdout).unwrap()));
    }
    let request = |format: &str| call(&format!(r#"{{"birth":"{birth}","format":"{format}"}}"#));
    let r = exchange(&[&request("agent"), &request("markdown")]);
    outputs.push(("mcp agent", text_of(&r[0]).to_string()));
    outputs.push(("mcp markdown", text_of(&r[1]).to_string()));
    outputs
}

/// The list items under the "engines not evaluated" heading.
fn skipped_lines(output: &str) -> Vec<&str> {
    output
        .lines()
        .skip_while(|l| !l.to_lowercase().contains("engines not evaluated"))
        .skip(1)
        .take_while(|l| l.starts_with("> - "))
        .collect()
}

#[test]
fn combined_text_outputs_name_a_failed_engine_with_its_reason() {
    // The ephemeris does not reach the design moment of an 1880 birth, so only
    // Human Design fails.
    for (label, text) in combined_outputs("1880-05-15 10:30") {
        let lines = skipped_lines(&text);
        assert_eq!(lines.len(), 1, "{label}: {lines:?}");
        assert!(
            lines[0].contains("Human Design") && lines[0].contains("outside coverage"),
            "{label}: {lines:?}"
        );
    }
}

#[test]
fn combined_text_outputs_say_nothing_when_every_engine_ran() {
    for (label, text) in combined_outputs("1990-05-15 10:30") {
        assert!(
            !text.to_lowercase().contains("engines not evaluated"),
            "{label}"
        );
    }
}

#[test]
fn skipped_engines_agree_with_the_unknown_birth_time_banner() {
    for (label, text) in combined_outputs("1990-05-15") {
        assert!(
            text.to_lowercase().contains("birth time unknown"),
            "{label}"
        );
        let lines = skipped_lines(&text);
        for engine in ["Vedic", "Western", "Zi Wei", "Human Design", "QiMen"] {
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains(engine) && l.contains("Birth time of day is unknown")),
                "{label}: {engine} missing in {lines:?}"
            );
        }
        assert_eq!(lines.len(), 5, "{label}: {lines:?}");
    }
}

/// The text around the decoders must not cite the sources of engines that did not run.
#[test]
fn combined_text_outputs_cite_no_source_of_a_skipped_engine() {
    for (label, text) in combined_outputs("1990-05-15") {
        for source in ["BPHS", "ZWDS Treatises", "QiMen Treatises", "Verified"] {
            assert!(!text.contains(source), "{label}: {source} is cited");
        }
    }
}

/// `tools/list` must not promise line fixation while the table behind it is empty.
#[test]
fn line_fixation_is_advertised_only_when_the_table_has_data() {
    let populated = (1..=64).any(|gate| {
        (1..=6).any(|line| {
            let entry = eon_human_design::db::get_line_fixation(gate, line);
            entry.exaltation_planet.is_some() || entry.detriment_planet.is_some()
        })
    });
    let r = exchange(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let description = r[0]["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|t| t["name"] == "eon_human_design")
        .and_then(|t| t["description"].as_str())
        .expect("eon_human_design description");
    assert_eq!(
        description.contains("line fixation"),
        populated,
        "{description}"
    );
}
