//! `outputSchema` and `structuredContent`: every result conforms to the schema its tool
//! declares, and the structured numbers are the numbers of the text block.

use super::support::{initialize, lines, parsed_exchange, raw_exchange};
use serde_json::{json, Value};

const SCHEMA_VECTORS: &str = include_str!("schema_vectors.json");

/// Checks `value` against the JSON Schema keywords the output schemas use.
///
/// Panics on any other keyword, so a schema cannot use one that goes unchecked.
fn violations(schema: &Value, value: &Value, at: &str) -> Vec<String> {
    let schema = schema.as_object().expect("a schema is an object");
    let mut errors = Vec::new();
    for (keyword, rule) in schema {
        match keyword.as_str() {
            "type" => {
                let allowed: Vec<&str> = match rule {
                    Value::Array(types) => types.iter().filter_map(Value::as_str).collect(),
                    one => one.as_str().into_iter().collect(),
                };
                if !allowed.iter().any(|t| has_type(value, t)) {
                    errors.push(format!("{at}: not of type {allowed:?}"));
                }
            }
            "properties" => {
                for (name, sub) in rule.as_object().expect("properties") {
                    if let Some(member) = value.get(name).filter(|_| value.is_object()) {
                        errors.extend(violations(sub, member, &format!("{at}.{name}")));
                    }
                }
            }
            "required" => {
                if let Some(object) = value.as_object() {
                    for name in rule.as_array().expect("required") {
                        let name = name.as_str().expect("a name");
                        if !object.contains_key(name) {
                            errors.push(format!("{at}: '{name}' is missing"));
                        }
                    }
                }
            }
            "items" => {
                for (i, item) in value.as_array().into_iter().flatten().enumerate() {
                    errors.extend(violations(rule, item, &format!("{at}[{i}]")));
                }
            }
            "enum" => {
                if !rule.as_array().expect("enum").contains(value) {
                    errors.push(format!("{at}: not one of {rule}"));
                }
            }
            "anyOf" => {
                let branches = rule.as_array().expect("anyOf");
                // Check every branch, so none can hide an unsupported keyword.
                let results: Vec<Vec<String>> =
                    branches.iter().map(|s| violations(s, value, at)).collect();
                if results.iter().all(|r| !r.is_empty()) {
                    errors.push(format!("{at}: matches no anyOf branch: {results:?}"));
                }
            }
            "minProperties" => {
                let min = rule.as_u64().expect("minProperties");
                if value.as_object().is_some_and(|o| (o.len() as u64) < min) {
                    errors.push(format!("{at}: fewer than {min} members"));
                }
            }
            "description" => {}
            other => panic!("unsupported schema keyword '{other}' at {at}"),
        }
    }
    errors
}

fn has_type(value: &Value, name: &str) -> bool {
    match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        "number" => value.is_number(),
        "integer" => value.as_f64().is_some_and(|x| x.fract() == 0.0),
        other => panic!("unsupported schema type '{other}'"),
    }
}

/// The `tools/list` entries a client of `version` sees.
fn tools(version: &str) -> Vec<Value> {
    let r = parsed_exchange(&[
        initialize(version),
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#.to_string(),
    ]);
    r[1]["result"]["tools"].as_array().expect("tools").clone()
}

fn output_schema<'a>(tools: &'a [Value], name: &str) -> &'a Value {
    let tool = tools
        .iter()
        .find(|t| t["name"] == name)
        .unwrap_or_else(|| panic!("no tool {name}"));
    let schema = &tool["outputSchema"];
    assert!(schema.is_object(), "{name} has no outputSchema");
    schema
}

#[test]
#[should_panic(expected = "unsupported schema keyword")]
fn the_checker_refuses_keywords_it_does_not_check() {
    violations(&json!({"additionalProperties": false}), &json!({}), "value");
}

#[test]
fn every_tool_declares_a_title_annotations_and_an_output_schema() {
    for version in ["2025-06-18", "2025-11-25"] {
        let tools = tools(version);
        assert!(tools.len() >= 12, "{version}");
        for tool in &tools {
            let name = &tool["name"];
            assert!(tool["title"].is_string(), "{version} {name}");
            assert_eq!(tool["annotations"]["title"], tool["title"], "{name}");
            assert_eq!(tool["annotations"]["readOnlyHint"], true, "{name}");
            assert_eq!(tool["outputSchema"]["type"], "object", "{name}");
            assert_eq!(
                tool["outputSchema"]["required"],
                json!(["format"]),
                "{name}"
            );
        }
    }
}

#[test]
fn schema_vectors() {
    let file: Value = serde_json::from_str(SCHEMA_VECTORS).expect("vector file");
    let placeholders = file["placeholders"].as_object().expect("placeholders");
    fn expand(value: &Value, placeholders: &serde_json::Map<String, Value>) -> Value {
        match value {
            Value::String(s) => match placeholders.get(s) {
                Some(inner) => expand(inner, placeholders),
                None => value.clone(),
            },
            Value::Array(a) => Value::Array(a.iter().map(|v| expand(v, placeholders)).collect()),
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, v)| (k.clone(), expand(v, placeholders)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    let tools = tools("2025-11-25");
    let cases = file["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 11);
    let mut failures = Vec::new();
    for case in cases {
        let tool = case["tool"].as_str().expect("tool");
        let value = expand(&case["value"], placeholders);
        let errors = violations(output_schema(&tools, tool), &value, "value");
        if errors.is_empty() != case["valid"].as_bool().expect("valid") {
            failures.push(format!("{}: {errors:?}", case["id"]));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

const BIRTH: &str = "1990-05-15 10:30";
const ENGINE: [&str; 2] = ["text", "json"];
const ANALYZE: [&str; 3] = ["agent", "markdown", "json"];

/// Every tool, with each argument that changes the shape of its result.
fn variants() -> Vec<(&'static str, Value)> {
    let with = |extra: Value| {
        let mut args = json!({"birth": BIRTH});
        for (k, v) in extra.as_object().expect("object") {
            args[k.as_str()] = v.clone();
        }
        args
    };
    let pair = |extra: Value| {
        let mut args = with(json!({
            "name": "Jane Doe",
            "partner_birth": "1994-04-04 08:00",
            "partner_name": "John Doe"
        }));
        for (k, v) in extra.as_object().expect("object") {
            args[k.as_str()] = v.clone();
        }
        args
    };
    let mut out = vec![
        ("eon_analyze", with(json!({}))),
        ("eon_analyze", json!({"birth": "1990-05-15"})),
        ("eon_saju", with(json!({}))),
        ("eon_saju", json!({"birth": "1990-05-15"})),
        ("eon_saju_luck", with(json!({"at": "2027-03-01 10:00"}))),
        ("eon_vedic", with(json!({"target_year": 2027}))),
        ("eon_western", with(json!({}))),
        ("eon_western", with(json!({"progress_to": "2027-03-01"}))),
        ("eon_western", with(json!({"transit_at": "2027-03-01"}))),
        ("eon_western", with(json!({"solar_arc_to": "2027-03-01"}))),
        ("eon_western", with(json!({"profection_at": "2027-03-01"}))),
        (
            "eon_western",
            with(json!({"solar_return": 2027, "return_city": "New York"})),
        ),
        (
            "eon_western",
            with(json!({"lunar_return_after": "2027-03-01"})),
        ),
        (
            "eon_western",
            with(json!({"search_transits": "2027-01-01", "until": "2027-03-01"})),
        ),
        (
            "eon_western",
            with(json!({"search_eclipses": "2027-01-01", "until": "2028-01-01"})),
        ),
        ("eon_western", with(json!({"planet_return": "mars"}))),
        ("eon_western", with(json!({"relocate_city": "New York"}))),
        (
            "eon_western",
            with(json!({"relocate_lat": -33.87, "relocate_lon": 151.21})),
        ),
        (
            "eon_western",
            with(json!({"zodiac": "sidereal", "ayanamsa": "Lahiri"})),
        ),
        ("eon_zwds", with(json!({"target_year": 2027}))),
        (
            "eon_zwds",
            with(json!({"school": "zhongzhou", "target_date": "2026-08-19 06:00"})),
        ),
        ("eon_qimen", with(json!({}))),
        ("eon_qimen", with(json!({"question": "wealth"}))),
        (
            "eon_numerology",
            with(json!({"name": "John Doe", "target_date": "2027-03-01"})),
        ),
        ("eon_numerology", json!({"birth": "1990-05-15"})),
        ("eon_iching", with(json!({}))),
        ("eon_liuren", with(json!({}))),
        ("eon_cast", json!({"lines": "789678"})),
        (
            "eon_saju_search",
            json!({"year": "庚午", "month": "辛巳", "day": "庚辰", "from_year": 1990, "to_year": 1990}),
        ),
        (
            "eon_zwds_search",
            json!({"from_year": 1990, "to_year": 1990, "soul_branch": "子", "stars": ["紫微"], "limit": 3}),
        ),
        ("eon_city_search", json!({"query": "서울"})),
        ("eon_calendar", json!({"solar": "2023-03-22"})),
        (
            "eon_calendar",
            json!({"lunar": "2024-01-01", "lunar_calendar": "chinese"}),
        ),
        (
            "eon_cast",
            json!({"time": true, "at": "2024-03-15 10:00", "topic": "career", "texts": "both"}),
        ),
        (
            "eon_cast",
            json!({"numbers": [10], "hour_branch": "卯", "month_branch": "卯", "day": "戊寅", "use": "subject"}),
        ),
        (
            "eon_kp_horary",
            json!({"number": 123, "at": "2024-03-15 13:30", "city": "Seoul"}),
        ),
        ("eon_hexagram", json!({"query": "49"})),
        ("eon_hexagram", json!({"query": "恆", "texts": "none"})),
        (
            "eon_rise_set",
            json!({"date": "2024-03-20", "city": "Seoul"}),
        ),
        (
            "eon_rise_set",
            json!({"date": "2024-06-21", "lat": 69.6492, "lon": 18.9553, "tz": "Europe/Oslo"}),
        ),
        ("eon_almanac", json!({"date": "2026-12-23", "hours": true})),
        (
            "eon_almanac",
            json!({"date": "2026-12-01", "to": "2026-12-02"}),
        ),
        (
            "eon_select_dates",
            json!({"from": "2026-12-01", "to": "2026-12-31", "activities": ["嫁娶"], "birth": "1990-05-15"}),
        ),
        (
            "eon_compatibility",
            json!({"birth": "1990-05-15", "partner_birth": "1994-04-04"}),
        ),
        (
            "eon_panchanga",
            json!({"date": "2024-05-15", "city": "New Delhi", "birth": BIRTH}),
        ),
        (
            "eon_panchanga",
            json!({"at": "2024-09-24 12:00", "lat": 69.6492, "lon": 18.9553, "tz": "Europe/Oslo"}),
        ),
    ];
    for system in ["all", "saju", "vedic", "western", "zwds", "numerology"] {
        out.push(("eon_compatibility", pair(json!({"system": system}))));
    }
    out
}

#[test]
fn every_tool_result_matches_its_output_schema() {
    let tools = tools("2025-11-25");
    let variants = variants();
    for tool in &tools {
        assert!(
            variants.iter().any(|(name, _)| tool["name"] == *name),
            "add a variant of {} to this test",
            tool["name"]
        );
    }

    let mut calls = Vec::new();
    for (name, args) in &variants {
        let formats: &[&str] = if *name == "eon_analyze" {
            &ANALYZE
        } else {
            &ENGINE
        };
        for format in formats {
            let mut args = args.clone();
            args["format"] = json!(format);
            calls.push((*name, *format, args));
        }
    }
    let mut requests = vec![initialize("2025-11-25")];
    requests.extend(calls.iter().enumerate().map(|(i, (name, _, args))| {
        json!({"jsonrpc": "2.0", "id": i + 1, "method": "tools/call",
               "params": {"name": name, "arguments": args}})
        .to_string()
    }));

    let r = parsed_exchange(&requests);
    assert_eq!(r.len(), calls.len() + 1);
    let mut failures = Vec::new();
    for ((name, format, args), response) in calls.iter().zip(&r[1..]) {
        let result = &response["result"];
        let text = result["content"][0]["text"].as_str().unwrap_or("");
        if result["isError"] == true {
            let shown: String = text.chars().take(200).collect();
            failures.push(format!("{name} {args}: tool error {shown}"));
            continue;
        }
        let structured = &result["structuredContent"];
        let errors = violations(output_schema(&tools, name), structured, "structuredContent");
        if !errors.is_empty() {
            failures.push(format!("{name} {args}: {errors:?}"));
        }
        let mirrors = if *format == "json" {
            structured.get("text").is_none()
                && serde_json::from_str::<Value>(text).ok().as_ref() == structured.get("data")
        } else {
            structured.get("data").is_none() && structured["text"] == text
        };
        if structured["format"] != *format || !mirrors {
            failures.push(format!("{name} {args}: does not mirror the content"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The number literals of a JSON document, sorted, as written.
fn number_literals(json: &str) -> Vec<&str> {
    let bytes = json.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while bytes[i] != b'"' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                while i < bytes.len()
                    && matches!(bytes[i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                {
                    i += 1;
                }
                found.push(&json[start..i]);
            }
            _ => i += 1,
        }
    }
    found.sort_unstable();
    found
}

/// Parsing the text block into `data` must not move a number by one bit. Compared as written:
/// parse, serialize, parse is stable even when the first parse rounds.
#[test]
fn structured_numbers_are_the_text_numbers() {
    let call = |id: u8, name: &str| {
        format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"{name}","arguments":{{"birth":"{BIRTH}","format":"json"}}}}}}"#
        )
    };
    let r = raw_exchange(lines(&[
        initialize("2025-11-25"),
        call(1, "eon_analyze"),
        call(2, "eon_vedic"),
    ]));
    for line in &r[1..] {
        let response: Value = serde_json::from_str(line).expect("JSON");
        let text = response["result"]["content"][0]["text"]
            .as_str()
            .expect("text");
        let start = r#""structuredContent":{"data":"#;
        let from = line.find(start).expect("structured data") + start.len();
        let to = line.rfind(r#","format":"json"}"#).expect("format member");
        let data = number_literals(&line[from..to]);
        let written = number_literals(text);
        assert!(written.len() > 1000, "{} numbers", written.len());
        assert_eq!(data.len(), written.len());
        let changed: Vec<_> = data
            .iter()
            .zip(&written)
            .filter(|(a, b)| a != b)
            .take(5)
            .collect();
        assert!(changed.is_empty(), "numbers changed: {changed:?}");
    }
}
