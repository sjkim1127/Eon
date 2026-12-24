//! End-to-end checks of the stdio MCP server (JSON-RPC 2.0).

#[path = "mcp_protocol/input_guards.rs"]
mod input_guards;
#[path = "mcp_protocol/protocol_vectors.rs"]
mod protocol_vectors;
#[path = "mcp_protocol/structured_output.rs"]
mod structured_output;
#[path = "mcp_protocol/support.rs"]
mod support;
#[path = "mcp_protocol/zwds.rs"]
mod zwds;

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
fn vedic_dashas_are_available_from_the_cli_and_mcp() {
    let r = exchange(&[
        &tool_call(
            "eon_vedic",
            r#"{"birth":"1990-05-15 10:30","dashas":["sudasa"],"format":"json"}"#,
        ),
        &tool_call(
            "eon_vedic",
            r#"{"birth":"1990-05-15 10:30","dashas":["all"],"drig_years":"chara","dasha_levels":1}"#,
        ),
    ]);
    let json: Value = serde_json::from_str(text_of(&r[0])).expect("JSON result");
    assert!(json["dashas"]["sudasa"]["periods"].is_array());
    assert!(json["dashas"].get("drig").is_none());
    let text = text_of(&r[1]);
    for line in ["sthira dasha:", "drig dasha:", "sudarshana dasha:"] {
        assert!(text.contains(line), "missing {line} in:\n{text}");
    }

    let out = Command::new(env!("CARGO_BIN_EXE_eon"))
        .args([
            "vedic",
            "--birth",
            "1990-05-15 10:30",
            "--dasha",
            "applicable",
        ])
        .args(["-f", "text"])
        .output()
        .expect("run eon");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Applicable conditional dashas:"), "{text}");

    let unknown = cli_json(&["vedic", "--birth", "1990-05-15 10:30", "--dasha", "yogini"]);
    assert!(unknown.unwrap_err().contains("yogini"));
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
        "eon_liuren",
        "eon_numerology",
        "eon_iching",
        "eon_compatibility",
        "eon_rise_set",
        "eon_cast",
        "eon_hexagram",
        "eon_panchanga",
        "eon_almanac",
        "eon_select_dates",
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
fn panchanga_tool_reports_one_day() {
    let r = exchange(&[
        &tool_call(
            "eon_panchanga",
            r#"{"date":"2024-05-15","lat":28.63576,"lon":77.22445,"timezone":"Asia/Kolkata","janma_nakshatra":10,"format":"json"}"#,
        ),
        &tool_call("eon_panchanga", r#"{"janma_rasi":13}"#),
        &tool_call(
            "eon_panchanga",
            r#"{"date":"2024-05-15","at":"2024-05-15 10:00"}"#,
        ),
        &tool_call("eon_panchanga", r#"{"birth_city":"Busan"}"#),
    ]);
    assert_eq!(r.len(), 4);
    let json: Value = serde_json::from_str(text_of(&r[0])).expect("json format is valid JSON");
    assert_eq!(json["day"]["tithis"][0]["name"], "Ashtami");
    assert_eq!(json["muhurta"]["tarabala"][0]["transitNakshatra"], 9);
    assert_eq!(json["muhurta"]["choghadiya"].as_array().unwrap().len(), 16);
    for resp in &r[1..] {
        assert_eq!(resp["result"]["isError"], true, "{}", text_of(resp));
    }
}

#[test]
fn almanac_and_date_selection_tools() {
    let r = exchange(&[
        &tool_call(
            "eon_almanac",
            r#"{"date":"2026-12-23","tz":"Asia/Shanghai","format":"json"}"#,
        ),
        &tool_call(
            "eon_select_dates",
            r#"{"from":"2026-12-01","to":"2026-12-31","timezone":"Asia/Shanghai","activities":["marriage"],"format":"json"}"#,
        ),
        &tool_call(
            "eon_almanac",
            r#"{"date":"2026-12-23","tz":"Asia/Shanghai","hours":true}"#,
        ),
        &tool_call(
            "eon_select_dates",
            r#"{"from":"2026-12-01","to":"2026-12-31","activities":[1]}"#,
        ),
        &tool_call(
            "eon_select_dates",
            r#"{"from":"2026-12-01","to":"2026-12-31","limit":0}"#,
        ),
    ]);
    let almanac: Value = serde_json::from_str(text_of(&r[0])).expect("json");
    assert_eq!(almanac["days"][0]["officer"], "wei");
    assert_eq!(almanac["yiJiSource"], "6tail");
    let selected: Value = serde_json::from_str(text_of(&r[1])).expect("json");
    assert_eq!(selected["days"].as_array().unwrap().len(), 4);
    let text = text_of(&r[2]);
    for line in [
        "2026-12-23 (Wed)  丙午年 庚子月 辛未日",
        "危日  勾陳(黑道)  壁宿(吉)  沖乙丑(牛) 煞西",
        "九星 年一白 月七赤 日八白   冬至 初候 蚯蚓結",
        "忌 作灶 安門 造橋 開市 安葬",
        "彭祖 辛不合醬主人不嘗 / 未不服藥毒氣入腸",
        "子時 戊子",
    ] {
        assert!(text.contains(line), "missing {line:?} in\n{text}");
    }
    assert!(text_of(&r[3]).contains("array of strings"));
    assert!(text_of(&r[4]).contains("at least 1"));
    for refused in &r[3..] {
        assert_eq!(refused["result"]["isError"], true);
    }
}

#[test]
fn rise_set_tool_reports_one_local_day() {
    let r = exchange(&[
        &tool_call(
            "eon_rise_set",
            r#"{"date":"2024-03-20","city":"Seoul","format":"json"}"#,
        ),
        &tool_call(
            "eon_rise_set",
            r#"{"date":"2024-06-21","lat":69.6492,"lon":18.9553,"tz":"Europe/Oslo","disc":"center"}"#,
        ),
        &tool_call("eon_rise_set", "{}"),
        &tool_call("eon_rise_set", r#"{"date":"2024-03-20","disc":"limb"}"#),
        &tool_call("eon_rise_set", r#"{"horizon_height_m":"high"}"#),
        &tool_call("eon_rise_set", r#"{"horizon_height_m":-1}"#),
        &tool_call("eon_rise_set", r#"{"birth":"1990-05-15"}"#),
    ]);
    assert_eq!(r.len(), 7);
    for resp in &r[..3] {
        assert!(resp["result"]["isError"].is_null(), "{}", text_of(resp));
    }
    let day: Value = serde_json::from_str(text_of(&r[0])).expect("json");
    // astronomy-engine: sunrise 06:35:39 KST.
    let rise = day["sun"]["rises"][0]["local"].as_str().unwrap();
    assert!(
        ("2024-03-20T06:35:29+09:00"..="2024-03-20T06:35:49+09:00").contains(&rise),
        "{rise}"
    );
    assert_eq!(day["sun"]["status"], "crosses");

    let polar = text_of(&r[1]);
    assert!(
        polar.starts_with("== Sun and Moon: 2024-06-21 (Europe/Oslo) =="),
        "{polar}"
    );
    assert!(polar.contains("disc: centre"), "{polar}");
    assert!(polar.contains("Sun   up all day"), "{polar}");
    assert!(polar.contains("Moon  down all day   transit -"), "{polar}");

    assert!(
        text_of(&r[2]).contains("(Asia/Seoul)"),
        "{}",
        text_of(&r[2])
    );
    for (resp, name) in r[3..]
        .iter()
        .zip(["disc", "'horizon_height_m'", "height", "'birth'"])
    {
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert!(text_of(resp).contains(name), "{}", text_of(resp));
    }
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
fn numerology_tool_reports_cycles_essence_and_grid() {
    let birth =
        r#""birth":"1962-07-03","name":"Thomas Cruise Mapother","target_date":"2003-07-04""#;
    let r = exchange(&[
        &tool_call(
            "eon_numerology",
            &format!(r#"{{{birth},"essence_from_age":40,"essence_to_age":41,"format":"text"}}"#),
        ),
        &tool_call(
            "eon_numerology",
            &format!(r#"{{{birth},"essence_from_age":0,"essence_to_age":121}}"#),
        ),
        &tool_call(
            "eon_numerology",
            &format!(r#"{{{birth},"essence_from_age":-1,"essence_to_age":5}}"#),
        ),
        &tool_call(
            "eon_numerology",
            &format!(r#"{{{birth},"essence_from_age":1}}"#),
        ),
    ]);
    let text = text_of(&r[0]);
    for block in [
        "Universal Year: 5\nUniversal Month: 3\nUniversal Day: 7\n",
        "Letter Transits and Essence (Physical THOMAS, Mental CRUISE, Spiritual MAPOTHER):\n\
         - Age 40 (from 2002): Physical M 4, Mental R 9, Spiritual R 9 -> 22\n\
         - Age 41 (from 2003): Physical M 4, Mental R 9, Spiritual R 9 -> 22\n",
        "Birth Grid (rows 3-6-9 / 2-5-8 / 1-4-7):\n  \
         3        6        9\n  \
         2        -        -\n  \
         1        -        7\n\
         Arrows: Intellect (3-6-9), Planner (1-2-3)\n\
         Empty Arrows: none",
    ] {
        assert!(text.contains(block), "missing {block:?} in\n{text}");
    }
    assert!(
        text_of(&r[1]).contains("essence_to_age"),
        "{}",
        text_of(&r[1])
    );
    assert!(
        text_of(&r[2]).contains("essence_from_age"),
        "{}",
        text_of(&r[2])
    );
    assert!(text_of(&r[3]).contains("both a first and a last age"));
    for refused in &r[1..] {
        assert_eq!(refused["result"]["isError"], true);
    }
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
fn qimen_tool_casts_other_scopes_and_methods() {
    let base = r#""birth":"2026-12-23 12:00","lat":31.2,"lon":120.0,"tz":"Asia/Shanghai""#;
    let with = |extra: &str| tool_call("eon_qimen", &format!("{{{base}{extra}}}"));
    let r = exchange(&[
        &with(r#","ju_method":"zhirun""#),
        &with(r#","scope":"day","hidden_stems":"door""#),
        &with(r#","scope":"year","format":"json""#),
        &with(r#","scope":"decade""#),
        &with(r#","ju_method":"maoshan""#),
        &with(r#","hidden_stems":"none""#),
        &with(r#","scope":"month","question":"wealth""#),
    ]);

    let hour = text_of(&r[0]);
    for needle in [
        "Plate: hour plate (時家), 置閏, 冬至 中元, 超神 6 days",
        "2 坤  天壬+丙/地壬+丙",
        "天芮+天禽",
        "暗",
        "[羅網自纏, 蛇入冶爐, 孛亂來臨, 月奇勃格]",
    ] {
        assert!(hour.contains(needle), "missing {needle:?} in:\n{hour}");
    }
    let day = text_of(&r[1]);
    for needle in ["Plate: day plate (日家), 冬至 上元", "lead (day)"] {
        assert!(day.contains(needle), "missing {needle:?} in:\n{day}");
    }
    let year: Value = serde_json::from_str(text_of(&r[2])).expect("json output");
    assert_eq!(year["report"]["pan"]["scope"], "year");
    assert_eq!(year["report"]["pan"]["juNumber"], 7);
    assert_eq!(year["report"]["pan"]["juDetail"], Value::Null);
    for (resp, needle) in r[3..].iter().zip([
        "Invalid scope",
        "Invalid ju_method",
        "Invalid hidden_stems",
        "hour plate only",
    ]) {
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert!(text_of(resp).contains(needle), "{}", text_of(resp));
    }
}

#[test]
fn liuren_tool_casts_and_validates_its_arguments() {
    let r = exchange(&[
        &tool_call(
            "eon_liuren",
            r#"{"birth":"2024-02-19 13:00","tz":"Asia/Shanghai","lat":31.0,"lon":120.0,"format":"json"}"#,
        ),
        &tool_call(
            "eon_liuren",
            r#"{"birth":"2024-02-19 13:00","hour_branch":"mao","month_general":"辰","nobleman":"night","nobleman_table":"jia-yang","shehai":"meng-zhong-ji"}"#,
        ),
        &tool_call(
            "eon_liuren",
            r#"{"birth":"2024-02-19 13:00","month_general":"dragon"}"#,
        ),
        &tool_call(
            "eon_liuren",
            r#"{"birth":"2024-02-19 13:00","shehai":"deep"}"#,
        ),
        &tool_call(
            "eon_liuren",
            r#"{"birth":"2024-02-19 13:00","question":"wealth"}"#,
        ),
        &tool_call("eon_liuren", r#"{"birth":"2024-02-19"}"#),
    ]);

    let chart: Value = serde_json::from_str(text_of(&r[0])).unwrap();
    let branches: Vec<&str> = chart["chart"]["transmissions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["branch"].as_str().unwrap())
        .collect();
    assert_eq!(branches, ["You", "Chou", "Si"]);
    assert_eq!(chart["chart"]["monthGeneral"], "Hai");

    let text = text_of(&r[1]);
    assert!(text.contains("hour 卯  month general 辰"), "{text}");
    assert!(text.contains("夜"), "{text}");

    for (response, needle) in r[2..].iter().zip([
        "month_general",
        "shehai",
        "unknown argument 'question'",
        "Da Liu Ren",
    ]) {
        assert_eq!(response["result"]["isError"], true, "{response}");
        assert!(text_of(response).contains(needle), "{response}");
    }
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

/// 1990-05-15 10:30, male: hour pillar 辛巳, so 小運 at age 38 (2027) is 己未 from the hour
/// pillar and 癸卯 from 丙寅.
#[test]
fn minor_luck_rule_is_the_same_from_the_cli_and_mcp() {
    let birth = "1990-05-15 10:30";
    let saju = |extra: &[&str]| {
        let mut args = vec!["saju", "--birth", birth, "--format", "json"];
        args.extend_from_slice(extra);
        cli_json(&args).unwrap()
    };
    let transit = |extra: &[&str]| {
        let mut args = vec![
            "transit",
            "--birth",
            birth,
            "--at",
            "2027-03-01 10:00",
            "--format",
            "json",
        ];
        args.extend_from_slice(extra);
        cli_json(&args).unwrap()
    };
    let (hour, fixed) = (saju(&[]), saju(&["--minor-luck", "fixed"]));
    assert_eq!(hour["report"]["minorLuck"]["method"], "hourPillar");
    assert_eq!(fixed["report"]["minorLuck"]["method"], "fixedStart");

    let (luck_hour, luck_fixed) = (transit(&[]), transit(&["--minor-luck", "fixed"]));
    for (luck, stem, branch) in [(&luck_hour, "Ji", "Wei"), (&luck_fixed, "Gui", "Mao")] {
        assert_eq!(luck["minorLuck"]["age"], 38);
        assert_eq!(luck["minorLuck"]["year"], 2027);
        assert_eq!(
            luck["minorLuck"]["ganzi"],
            serde_json::json!({ "stem": stem, "branch": branch })
        );
    }

    let base = r#""birth":"1990-05-15 10:30","format":"json""#;
    let at = r#""at":"2027-03-01 10:00""#;
    let r = exchange(&[
        &tool_call("eon_saju", &format!("{{{base}}}")),
        &tool_call("eon_saju", &format!(r#"{{{base},"minor_luck":"fixed"}}"#)),
        &tool_call("eon_saju_luck", &format!("{{{base},{at}}}")),
        &tool_call(
            "eon_saju_luck",
            &format!(r#"{{{base},{at},"minor_luck":"fixed"}}"#),
        ),
        &tool_call("eon_saju", &format!(r#"{{{base},"minor_luck":"moon"}}"#)),
        &tool_call("eon_saju", r#"{"birth":"1990-05-15 10:30"}"#),
        &tool_call(
            "eon_saju_luck",
            r#"{"birth":"1990-05-15 10:30","at":"2027-03-01 10:00"}"#,
        ),
    ]);
    for (response, expected) in r.iter().zip([&hour, &fixed, &luck_hour, &luck_fixed]) {
        let got: Value = serde_json::from_str(text_of(response)).expect("JSON result");
        assert_eq!(&got, expected);
    }
    assert_eq!(r[4]["result"]["isError"], true, "{}", r[4]);
    assert!(text_of(&r[4]).contains("minor_luck"), "{}", text_of(&r[4]));

    let summary = text_of(&r[5]);
    for line in [
        "TaiYuan / TaiXi: 壬申 / 乙酉",
        "Tiaohou: ",
        "Spirit markers: ",
    ] {
        assert!(summary.contains(line), "missing {line:?} in:\n{summary}");
    }
    assert!(
        text_of(&r[6]).contains("Minor Luck: 己未 (age 38)"),
        "{}",
        text_of(&r[6])
    );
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
        ("eon_saju", r#""minor_luck":1"#, "'minor_luck'", "string"),
        (
            "eon_saju_luck",
            r#""minor_luck":true"#,
            "'minor_luck'",
            "string",
        ),
        ("eon_saju", r#""gender":1"#, "'gender'", "string"),
        ("eon_saju_luck", r#""at":2026"#, "'at'", "string"),
        ("eon_vedic", r#""dashas":"all""#, "'dashas'", "array"),
        ("eon_vedic", r#""dashas":[1]"#, "'dashas'", "array"),
        (
            "eon_vedic",
            r#""dasha_levels":4"#,
            "'dasha_levels'",
            "integer",
        ),
        (
            "eon_vedic",
            r#""brahma_sign":0"#,
            "'brahma_sign'",
            "integer",
        ),
        ("eon_vedic", r#""drig_years":1"#, "'drig_years'", "string"),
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
    // January 3100 BCE: the design moment, about 88 days earlier, precedes the
    // ephemeris, so Human Design fails; Numerology needs a positive year.
    for (label, text) in combined_outputs("-3100-01-20 10:30") {
        let lines = skipped_lines(&text);
        assert_eq!(lines.len(), 2, "{label}: {lines:?}");
        for (engine, reason) in [
            ("Human Design", "3100 BCE"),
            ("Numerology", "Birth year must be positive"),
        ] {
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains(engine) && l.contains(reason)),
                "{label}: {engine} missing in {lines:?}"
            );
        }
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

/// `tools/list` advertises line fixation, which every chart carries.
#[test]
fn line_fixation_is_advertised() {
    let r = exchange(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let description = r[0]["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|t| t["name"] == "eon_human_design")
        .and_then(|t| t["description"].as_str())
        .expect("eon_human_design description");
    assert!(description.contains("line fixation"), "{description}");
}

fn stdout_of(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_eon"))
        .args(args)
        .output()
        .expect("run eon");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

/// The text output of a natal Human Design chart, composed by hand from the reference activations
/// (JPL DE440s), the name tables and the output format. Chiron's gate 39 is an active gate.
const HD_TEXT_1990_05_15: &str = "\
== Human Design ==
Type: Projector
Profile: 6/2
Strategy: To Wait for the Invitation
Signature: Success
Not-Self Theme: Bitterness
Authority: Emotional (감정 권위)
Defined Centers (Total 7): Head, Ajna, Throat, Self, Root, Spleen, Solar Plexus
Active Channels (Total 5):
  13-33 The Prodigal: Self - Throat, Projected
  23-43 Structuring: Throat - Ajna, Projected
  24-61 Awareness: Ajna - Head, Projected
  30-41 Recognition: Solar Plexus - Root, Projected
  32-54 Transformation: Spleen - Root, Projected
Active Gates: 1 Self-Expression, 7 The Role of the Self in Interaction, 13 The Listener, \
15 Extremes, 19 Wanting, 21 The Hunter/Huntress, 22 Openness, 23 Assimilation, \
24 Rationalization, 29 Perseverance, 30 Feelings, 32 Continuity, 33 Privacy, 38 The Fighter, \
39 Provocation, 41 Contraction, 43 Insight, 52 Stillness, 54 Drive, 58 Vitality, 61 Mystery
Dominant Circuit: Mixed (tie)
  Tribal (부족 회로): 1
  Individual (개인 회로): 2
  Collective (집단 회로): 2
Circuit Groups:
  Ego / 에고 회로 [Tribal]: 32-54
  Knowing / 앎의 회로 [Individual]: 23-43, 24-61
  Sensing / 감각(추상) 회로 [Collective]: 13-33, 30-41
Line Fixing:
  Personality Earth 43.6: Exalted (exalted by Personality Sun 23.6)
  Personality Moon 61.2: Exalted (exalted by Personality Moon 61.2)
  Personality Saturn 61.5: Exalted (exalted by Personality Saturn 61.5)
  Design Sun 30.2: Exalted (exalted by Design Sun 30.2)
  Design Moon 32.5: Exalted (exalted by Design Moon 32.5)
  Design Venus 61.2: Exalted (exalted by Personality Moon 61.2)
  Design Saturn 54.6: Exalted (exalted by Design Saturn 54.6)";

#[test]
fn human_design_text_output() {
    let text = stdout_of(&[
        "hd",
        "--birth",
        "1990-05-15 01:30",
        "--tz",
        "UTC",
        "-f",
        "text",
    ]);
    assert_eq!(text.trim_end(), HD_TEXT_1990_05_15);
}

#[test]
fn human_design_section_of_agent_and_markdown_reports() {
    for (format, first) in [
        (
            "agent",
            "- **Type**: Projector | **Profile**: 6/2 | **Strategy**: To Wait for the Invitation",
        ),
        ("markdown", "- **Chart Type**: Projector | **Profile**: 6/2"),
    ] {
        let text = stdout_of(&[
            "analyze",
            "--birth",
            "1990-05-15 01:30",
            "--tz",
            "UTC",
            "--gender",
            "m",
            "-f",
            format,
        ]);
        let section = text
            .split("## 5. Human Design\n")
            .nth(1)
            .expect("Human Design section")
            .split("\n\n")
            .next()
            .unwrap_or_default();
        let lines: Vec<&str> = section.lines().collect();
        assert!(lines[0].starts_with(first), "{format}: {section}");
        for expected in [
            "- **Signature**: Success | **Not-Self Theme**: Bitterness | **Authority**: Emotional",
            "- **Defined Centers**: 7 (Head, Ajna, Throat, Self, Root, Spleen, Solar Plexus)",
            "- **Active Channels**: 5 (13-33 The Prodigal, 23-43 Structuring, 24-61 Awareness, \
             30-41 Recognition, 32-54 Transformation)",
            "- **Fixed Lines**: Personality Earth 43.6 Exalted, Personality Moon 61.2 Exalted, \
             Personality Saturn 61.5 Exalted, Design Sun 30.2 Exalted, Design Moon 32.5 Exalted, \
             Design Venus 61.2 Exalted, Design Saturn 54.6 Exalted",
        ] {
            assert!(lines.contains(&expected), "{format}: {section}");
        }
    }
}

/// Every tool that takes a birth takes the calendar it is written in.
#[test]
fn schema_advertises_the_julian_and_lunar_calendar_arguments() {
    let r = exchange(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let tools = r[0]["result"]["tools"].as_array().unwrap();
    let mut with_birth = 0;
    for tool in tools {
        let props = &tool["inputSchema"]["properties"];
        for prefix in ["", "partner_"] {
            if props.get(format!("{prefix}birth")).is_none() {
                continue;
            }
            with_birth += 1;
            let name = &tool["name"];
            assert_eq!(
                props[format!("{prefix}julian")]["type"],
                "boolean",
                "{name}"
            );
            assert_eq!(
                props[format!("{prefix}lunar_calendar")]["enum"],
                serde_json::json!(["korean", "chinese"]),
                "{name}"
            );
        }
    }
    assert!(with_birth > 10, "{with_birth}");
}

#[test]
fn report_headers_name_a_calendar_other_than_the_gregorian() {
    let cases = [
        (
            r#"{"birth":"1642-12-25 12:00","julian":true}"#,
            "1642-12-25 (Julian calendar; Gregorian 1643-01-04) 12:00",
        ),
        (
            r#"{"birth":"2012-03-11 12:00","lunar":true,"leap":true}"#,
            "2012-L03-11 (Korean lunar calendar, leap month; Gregorian 2012-05-01) 12:00",
        ),
        (
            r#"{"birth":"2012-04-01 12:00","lunar":true,"leap":true,"lunar_calendar":"chinese"}"#,
            "2012-L04-01 (Chinese lunar calendar, leap month; Gregorian 2012-05-21) 12:00",
        ),
        (
            r#"{"birth":"1988-02-15 10:00","lunar":true}"#,
            "1988-02-15 (Korean lunar calendar; Gregorian 1988-04-01) 10:00",
        ),
        (r#"{"birth":"1990-05-15 10:30"}"#, "1990-05-15 10:30"),
    ];
    for format in ["agent", "markdown"] {
        let requests: Vec<String> = cases
            .iter()
            .map(|(args, _)| {
                let args = args.trim_end_matches('}');
                call(&format!(r#"{args},"format":"{format}"}}"#))
            })
            .collect();
        let r = exchange(&requests.iter().map(String::as_str).collect::<Vec<_>>());
        for (resp, (_, header)) in r.iter().zip(&cases) {
            let text = text_of(resp);
            let line = text
                .lines()
                .find(|l| l.contains("**Birth**"))
                .unwrap_or_else(|| panic!("no birth line: {text}"));
            let expected = match format {
                "agent" => format!("> **Birth**: {header} ("),
                _ => format!("**Birth**: {header} |"),
            };
            assert!(line.starts_with(&expected), "{line}\nexpected {expected}");
        }
    }
}

#[test]
fn engine_tools_read_julian_dates_and_check_the_calendar_arguments() {
    let r = exchange(&[
        &tool_call(
            "eon_saju",
            r#"{"birth":"1564-04-23 12:00","julian":true,"timezone":"Etc/GMT-8","lon":120,"lat":30,"format":"json"}"#,
        ),
        &tool_call(
            "eon_saju",
            r#"{"birth":"1564-04-23 12:00","julian":true,"lunar":true}"#,
        ),
        &tool_call("eon_saju", r#"{"birth":"1901-02-29 12:00","julian":true}"#),
        &tool_call(
            "eon_zwds",
            r#"{"birth":"2012-06-21 10:00","lunar_calendar":"lunisolar"}"#,
        ),
    ]);
    let json: Value = serde_json::from_str(text_of(&r[0])).expect("json");
    assert_eq!(json["meta"]["inputCalendar"], "julian");
    assert_eq!(json["meta"]["inputTime"], "1564-04-23 12:00");
    assert_eq!(json["meta"]["correctedTime"], "1564-05-03 12:00");
    for (resp, message) in r[1..].iter().zip([
        "julian and lunar cannot be combined",
        "Invalid Julian calendar date",
        "lunar_calendar",
    ]) {
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert!(text_of(resp).contains(message), "{}", text_of(resp));
    }
}

#[test]
fn western_searches_returns_and_sidereal_work_through_mcp() {
    let birth = r#""birth":"1990-05-15 10:30""#;
    let r = exchange(&[
        &tool_call(
            "eon_western",
            &format!(
                r#"{{{birth},"search_transits":"2024-06-01","until":"2025-12-01","bodies":"mars","points":"asc","aspects":"conjunction"}}"#
            ),
        ),
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"search_eclipses":"2018-07-01","until":"2018-08-01"}}"#),
        ),
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"planet_return":"venus","return_after":"1993-01-01"}}"#),
        ),
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"zodiac":"sidereal","ayanamsa":"Lahiri"}}"#),
        ),
        &tool_call(
            "eon_western",
            &format!(
                r#"{{{birth},"search_eclipses":"2018-07-01","until":"2018-08-01","format":"json"}}"#
            ),
        ),
    ]);
    for resp in &r {
        assert!(resp["result"]["isError"].is_null(), "{}", text_of(resp));
    }
    let transits = text_of(&r[0]);
    assert!(
        transits.contains("Mars conjunction Natal Ascendant  Leo 05.02  D  pass 1/3"),
        "{transits}"
    );
    let eclipses = text_of(&r[1]);
    assert!(
        eclipses.contains("LunarTotal  Aquarius 04.76  opposition Ascendant (orb 0.26)"),
        "{eclipses}"
    );
    assert!(text_of(&r[2]).contains("Pass 1 of 3"), "{}", text_of(&r[2]));
    assert!(
        text_of(&r[3]).contains("Zodiac: sidereal (Lahiri ayanamsa)"),
        "{}",
        text_of(&r[3])
    );
    let eclipses: Value = serde_json::from_str(text_of(&r[4])).expect("JSON");
    assert!(eclipses["result"].is_array(), "{eclipses}");
}

#[test]
fn western_search_options_are_validated_through_mcp() {
    let birth = r#""birth":"1990-05-15 10:30""#;
    let r = exchange(&[
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"search_transits":"2024-01-01"}}"#),
        ),
        &tool_call("eon_western", &format!(r#"{{{birth},"bodies":"mars"}}"#)),
        &tool_call(
            "eon_western",
            &format!(
                r#"{{{birth},"search_transits":"2024-01-01","planet_return":"mars","until":"2025-01-01"}}"#
            ),
        ),
        &tool_call(
            "eon_western",
            &format!(r#"{{{birth},"ayanamsa":"Lahiri"}}"#),
        ),
    ]);
    for (resp, needle) in r
        .iter()
        .zip(["--until", "--search-transits", "only one", "sidereal"])
    {
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert!(text_of(resp).contains(needle), "{}", text_of(resp));
    }
}
