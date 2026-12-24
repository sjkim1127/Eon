//! `eon cast`, `eon hexagram` and the hexagram names of `eon iching`.

mod liuren;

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

fn text(args: &[&str]) -> String {
    let (ok, stdout, stderr) = eon(args);
    assert!(ok, "{args:?}: {stderr}");
    stdout
}

fn has_all(output: &str, parts: &[&str]) {
    for part in parts {
        assert!(output.contains(part), "missing {part:?} in:\n{output}");
    }
}

#[test]
fn cast_with_a_liu_yao_chart_in_text() {
    let out = text(&[
        "cast",
        "--lines",
        "789678",
        "--liuyao",
        "--month-branch",
        "卯",
        "--day",
        "戊寅",
        "-f",
        "text",
    ]);
    has_all(
        &out,
        &[
            "== I Ching cast (lines 789678) ==",
            "Primary: 63 ䷾ 既濟 (坎 over 離)",
            "Moving lines: 3, 4",
            "Changed: 17 ䷐ 隨",
            "互 64 未濟 | 錯 64 未濟 | 綜 64 未濟",
            "[Liu Yao] 坎宮 三世  month 卯  day 戊寅  void 申酉",
            "line 6  朱雀 兄弟 戊子水 應 休",
            "line 1  勾陳 子孫 己卯木",
            "伏神: line 3 妻財 戊午火 (飛 己亥)",
            "[卦辭]",
        ],
    );
}

#[test]
fn json_is_the_default_and_uses_camel_case() {
    let out = json(&["cast", "--numbers", "34,9", "--texts", "none"]);
    assert_eq!(out["method"], "numbers");
    assert_eq!(out["meihua"]["upperSum"], 34);
    assert_eq!(out["meihua"]["source"]["pair"]["hourBranch"], Value::Null);
    assert!(out["meihua"]["source"]["pair"]
        .as_object()
        .is_some_and(|p| p.contains_key("hourBranch")));
    assert_eq!(out["texts"], serde_json::json!([]));
    assert!(out["movingLines"].is_array());

    let out = json(&[
        "cast",
        "--time",
        "--at",
        "2024-02-07 12:00",
        "--topic",
        "lostProperty",
    ]);
    assert_eq!(out["primary"]["number"], 55);
    assert_eq!(out["calendar"]["lunar"]["year"], 2023);
    assert_eq!(out["liuyao"]["primary"], 55);
    assert_eq!(out["selection"]["relative"], "wealth");
    assert_eq!(out["meta"]["inputTime"], "2024-02-07 12:00");
}

#[test]
fn number_coin_seed_and_hour_branch_methods() {
    for hour in ["卯", "mao", "Mao"] {
        let out = json(&["cast", "--numbers", "10", "--hour-branch", hour]);
        assert_eq!(out["primary"]["number"], 17, "{hour}");
    }
    let out = json(&[
        "cast",
        "--sound",
        "10",
        "--hour-branch",
        "卯",
        "--texts",
        "both",
    ]);
    assert_eq!(out["primary"]["number"], 47);
    assert!(out["texts"][0]["en"]["judgment"].is_string());
    let out = json(&["cast", "--coins", "322,332,333,222,333,332"]);
    assert_eq!(out["primary"]["number"], 63);
    let out = json(&["cast", "--seed", "1234567"]);
    assert_eq!(out["primary"]["number"], 1);
    let out = json(&[
        "cast",
        "--lines",
        "877768",
        "--month-branch",
        "shen",
        "--day",
        "guimao",
        "--use",
        "officer",
    ]);
    assert_eq!(out["selection"]["visible"], serde_json::json!([3, 5]));
}

#[test]
fn bad_invocations_fail() {
    for args in [
        vec!["cast"],
        vec!["cast", "--lines", "789678", "--seed", "1"],
        vec!["cast", "--lines", "78967"],
        vec!["cast", "--numbers", "1,2,3"],
        vec!["cast", "--numbers", "0,1"],
        vec!["cast", "--sound", "1", "--add-hour"],
        vec!["cast", "--time"],
        vec!["cast", "--time", "--at", "2024-03-15"],
        vec!["cast", "--lines", "789678", "--city", "Busan"],
        vec!["cast", "--lines", "789678", "--topic", "wealth"],
        vec![
            "cast",
            "--lines",
            "789678",
            "--month-branch",
            "卯",
            "--day",
            "甲丑",
            "--liuyao",
        ],
        vec![
            "cast",
            "--lines",
            "789678",
            "--month-branch",
            "x",
            "--day",
            "甲子",
            "--liuyao",
        ],
        vec![
            "cast",
            "--lines",
            "789678",
            "--at",
            "2024-03-15 10:00",
            "--topic",
            "spouse",
        ],
        vec!["hexagram", "Ko"],
    ] {
        let (ok, stdout, stderr) = eon(&args);
        assert!(!ok, "{args:?} succeeded: {stdout}");
        assert!(!stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn date_time_casting_shows_the_corrected_time_and_the_reading() {
    let out = text(&["cast", "--time", "--at", "2024-03-15 10:00", "-f", "text"]);
    has_all(
        &out,
        &[
            "2024-03-15 10:00",
            "2024-03-15 09:",
            "Primary: 37 ䷤ 家人",
            "Changed: 53 ䷴ 漸",
            "體 巽",
            "用 離",
        ],
    );
}

#[test]
fn hexagram_lookup() {
    let out = json(&["hexagram", "49", "--texts", "both"]);
    assert_eq!(out["hexagram"]["name"], "革");
    assert_eq!(out["palace"], "kan");
    assert_eq!(
        out["text"]["zh"]["greatImage"],
        "澤中有火，革；君子以治歷明時。"
    );
    let out = text(&["hexagram", "恆", "-f", "text"]);
    has_all(&out, &["32 ䷟ 恒", "震宮 三世", "[卦辭]", "[彖]", "[大象]"]);
}

#[test]
fn the_heluo_report_names_its_hexagrams() {
    let birth = ["--birth", "1990-05-15 10:30"];
    let out = json(&["iching", birth[0], birth[1]]);
    let number = out["result"]["preNatalHexagram"].as_u64().expect("number");
    let name = out["hexagramNames"]["preNatal"].as_str().expect("name");
    let looked_up = json(&["hexagram", &number.to_string()]);
    assert_eq!(looked_up["hexagram"]["name"], name);
    let out = text(&["iching", birth[0], birth[1], "-f", "text"]);
    has_all(
        &out,
        &[&format!("Pre-natal Hexagram (先天卦): #{number} {name}")],
    );
}

#[test]
fn mcp_tools_reject_ineffective_and_mistyped_arguments() {
    use std::io::Write;
    let call = |id: u32, name: &str, arguments: Value| {
        serde_json::json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
                           "params": {"name": name, "arguments": arguments}})
        .to_string()
    };
    let requests = [
        call(1, "eon_cast", serde_json::json!({})),
        call(
            2,
            "eon_cast",
            serde_json::json!({"seed": 1, "add_hour": true}),
        ),
        call(3, "eon_cast", serde_json::json!({"seed": -1})),
        call(4, "eon_cast", serde_json::json!({"numbers": [1, 2, 3]})),
        call(
            5,
            "eon_cast",
            serde_json::json!({"lines": "789678", "seed": 1}),
        ),
        call(6, "eon_hexagram", serde_json::json!({"query": "Ko"})),
        call(
            7,
            "eon_cast",
            serde_json::json!({"seed": 42, "format": "json"}),
        ),
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_eon"))
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("mcp server");
    let mut stdin = child.stdin.take().expect("stdin");
    writeln!(stdin, "{}", requests.join("\n")).expect("write");
    drop(stdin);
    let out = child.wait_with_output().expect("output");
    let responses: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).expect("response"))
        .collect();
    assert_eq!(responses.len(), requests.len());
    for response in &responses[..6] {
        assert_eq!(response["result"]["isError"], true, "{response}");
    }
    let text = responses[6]["result"]["content"][0]["text"]
        .as_str()
        .expect("text");
    let data: Value = serde_json::from_str(text).expect("JSON result");
    assert_eq!(data["primary"]["number"], 43);
}

/// 子酉 is a 鬼門 pair: the month is 酉 and the day is 子.
#[test]
fn saju_reports_the_gwimun_pairs_of_the_natal_chart() {
    let args = ["saju", "-b", "1990-09-08 10:30"];
    let report = json(&args);
    assert_eq!(
        report["gwimunPairs"],
        serde_json::json!([["month", "day"]]),
        "{}",
        report["report"]["pillars"]
    );
    has_all(
        &text(&["saju", "-b", "1990-09-08 10:30", "-f", "text"]),
        &["Gwimun (鬼門): month-day"],
    );
    for format in ["agent", "markdown"] {
        has_all(
            &text(&["analyze", "-b", "1990-09-08 10:30", "-f", format]),
            &["Gwimun (鬼門)", "month-day"],
        );
    }
}
