use anyhow::{anyhow, Result};
use eon_service::facade;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

use super::mcp_protocol::{parse_error, Revision, Session};
use super::mcp_tools::{describe, reject_unknown_arguments, Args, ToolOutput};
use super::BirthArgs;
use crate::format::agent::format_agent_context;
use crate::format::markdown::format_markdown_report;

#[derive(clap::Args, Debug)]
pub struct McpCommand {}

/// The `tools/list` entry of the combined analysis; the per-engine entries are in `mcp_tools`.
fn analyze_definition() -> Value {
    let definition = json!({
        "name": "eon_analyze",
        "description": "Execute comprehensive 7-engine destiny analysis (Saju, Vedic, Western, ZWDS, Human Design, QiMen, Numerology).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "birth": {
                    "type": "string",
                    "description": "Birth date and time as 'YYYY-MM-DD HH:MM' (e.g. '1990-05-15 10:30'). Years before 1 use astronomical numbering: '-0500-06-15 12:00' is 501 BCE. A solar date is proleptic Gregorian unless julian is true. A date alone ('1990-05-15') means the birth time is unknown: the Hour pillar and time-dependent engines (Vedic, Western, Zi Wei Dou Shu, Human Design, QiMen) are then not evaluated."
                },
                "gender": {
                    "type": "string",
                    "enum": ["m", "f"],
                    "description": "Gender: 'm' for male, 'f' for female",
                    "default": "m"
                },
                "lunar": {
                    "type": "boolean",
                    "description": "True if 'birth' is a lunar calendar date",
                    "default": false
                },
                "leap": {
                    "type": "boolean",
                    "description": "True if the lunar birth month is a leap month (only with lunar=true)",
                    "default": false
                },
                "julian": crate::commands::mcp_tools::julian_prop(),
                "lunar_calendar": crate::commands::mcp_tools::lunar_calendar_prop(),
                "city": {
                    "type": "string",
                    "description": "Birth city or region for automatic coordinate and timezone resolution (e.g. 'Seoul', 'Busan', 'Tokyo', 'New York', 'London', 'LA')"
                },
                "lat": {
                    "type": "number",
                    "description": "Optional latitude (-90.0 to 90.0)"
                },
                "lon": {
                    "type": "number",
                    "description": "Optional longitude (-180.0 to 180.0)"
                },
                "timezone": {
                    "type": "string",
                    "description": "Optional IANA timezone (e.g. 'Asia/Seoul', 'America/New_York', 'Europe/London')"
                },
                "name": {
                    "type": "string",
                    "description": "Optional English name for Numerology (e.g. 'John Doe')"
                },
                "format": {
                    "type": "string",
                    "enum": ["agent", "json", "markdown"],
                    "description": "Output format: 'agent' for a compact LLM prompt context, 'markdown' for a report with tables, 'json' for the full structured data (very large)",
                    "default": "agent"
                }
            },
            "required": ["birth"]
        }
    });
    describe(
        definition,
        "Combined Seven-Engine Analysis",
        &["agent", "markdown", "json"],
        analyze_data_schema(),
    )
}

/// The `data` of a `format: "json"` result of `eon_analyze`.
fn analyze_data_schema() -> Value {
    let object = json!({ "type": "object" });
    let nullable = json!({ "type": ["object", "null"] });
    json!({
        "type": "object",
        "properties": {
            "input": object,
            "saju": object,
            "vedic": nullable,
            "western": nullable,
            "zwds": nullable,
            "humanDesign": nullable,
            "qimen": nullable,
            "numerology": nullable,
            "handbook": object,
            "skippedEngines": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": { "engine": { "type": "string" }, "reason": { "type": "string" } },
                    "required": ["engine", "reason"]
                }
            }
        },
        "required": ["input", "saju", "vedic", "western", "zwds", "humanDesign", "qimen", "numerology", "handbook", "skippedEngines"]
    })
}

/// Full (latest) definitions of every tool: `eon_analyze` first, then the per-engine tools.
fn tool_definitions() -> Vec<Value> {
    let mut tools = vec![analyze_definition()];
    tools.extend(crate::commands::mcp_tools::definitions());
    tools
}

/// Reads the `eon_analyze` arguments: the birth fields and the output format.
fn analyze_arguments(args: &Value) -> Result<(BirthArgs, String)> {
    let a = Args(args);
    let format = a.raw_str("format")?.unwrap_or_else(|| "agent".to_string());
    if !matches!(format.as_str(), "agent" | "json" | "markdown") {
        return Err(anyhow!(
            "Invalid format: '{format}'. Expected 'agent', 'json' or 'markdown'"
        ));
    }
    // Read both spellings, so a wrong type is reported even when the other one wins.
    let (timezone, tz) = (a.raw_str("timezone")?, a.raw_str("tz")?);
    let birth = BirthArgs {
        birth: a
            .raw_str("birth")?
            .ok_or_else(|| anyhow!("missing required argument 'birth'"))?,
        gender: a.raw_str("gender")?.unwrap_or_else(|| "m".to_string()),
        city: a.raw_str("city")?,
        lat: a.lat("lat")?,
        lon: a.lon("lon")?,
        tz: timezone.or(tz),
        lunar: a.bool("lunar")?,
        leap: a.bool("leap")?,
        julian: a.bool("julian")?,
        lunar_calendar: a.lunar_calendar("lunar_calendar")?,
        name: a.raw_str("name")?,
    };
    Ok((birth, format))
}

/// The definitions with the members that `revision` does not know removed.
pub(super) fn tools_for(revision: Revision) -> Vec<Value> {
    let mut tools = tool_definitions();
    for tool in tools.iter_mut().filter_map(Value::as_object_mut) {
        if !revision.has_structured_output() {
            tool.remove("title");
            tool.remove("outputSchema");
        }
        if !revision.has_annotations() {
            tool.remove("annotations");
        }
    }
    tools
}

/// The `structuredContent` that mirrors the text block of `output`.
pub(super) fn structured_content(output: &ToolOutput) -> serde_json::Result<Value> {
    Ok(if output.format == "json" {
        let data: Value = serde_json::from_str(&output.text)?;
        json!({ "format": output.format, "data": data })
    } else {
        json!({ "format": output.format, "text": output.text })
    })
}

/// Runs a tool. `None`: unknown tool. `Some(Err)`: the message of an `isError` result.
pub(super) fn call_tool(name: &str, args: &Value) -> Option<Result<ToolOutput, String>> {
    let definitions = tool_definitions();
    let tool = definitions.iter().find(|t| t["name"] == name)?;
    if let Err(e) = reject_unknown_arguments(tool, args) {
        return Some(Err(format!("Invalid arguments: {e}")));
    }
    if name == "eon_analyze" {
        return Some(analyze(args));
    }
    crate::commands::mcp_tools::call(name, args)
        .map(|outcome| outcome.map_err(|message| format!("Invalid request: {message}")))
}

/// Runs `eon_analyze`.
fn analyze(args: &Value) -> Result<ToolOutput, String> {
    let invalid = |e: anyhow::Error| format!("Invalid arguments: {e}");
    let failed = |e: &dyn std::fmt::Display| format!("Analysis failed: {e}");
    let (birth_args, format) = analyze_arguments(args).map_err(invalid)?;
    let input = birth_args.to_analysis_input().map_err(invalid)?;
    let is_male = birth_args.is_male().unwrap_or(true);
    // Host boundary: the tool call is evaluated now.
    let omni = facade::analyze_all_synthesized_at(
        input,
        is_male,
        birth_args.name.clone(),
        chrono::Utc::now(),
    )
    .map_err(|e| failed(&e))?;

    let (format, text) = match format.as_str() {
        "json" => (
            "json",
            serde_json::to_string_pretty(&omni).map_err(|e| failed(&e))?,
        ),
        "markdown" => (
            "markdown",
            format_markdown_report(
                &omni.input,
                Some(&omni.saju),
                omni.vedic.as_ref(),
                omni.western.as_ref(),
                omni.zwds.as_ref(),
                omni.human_design.as_ref(),
                omni.qimen.as_ref(),
                omni.numerology.as_ref(),
                Some(&omni.handbook),
                &omni.skipped_engines,
            ),
        ),
        _ => (
            "agent",
            format_agent_context(
                &omni.input,
                Some(&omni.saju),
                omni.vedic.as_ref(),
                omni.western.as_ref(),
                omni.zwds.as_ref(),
                omni.human_design.as_ref(),
                omni.qimen.as_ref(),
                omni.numerology.as_ref(),
                Some(&omni.handbook),
                &omni.skipped_engines,
            ),
        ),
    };
    Ok(ToolOutput { format, text })
}

/// Serves stdin until it ends: one message per line, at most one reply line each.
pub fn run(_cmd: McpCommand) -> Result<()> {
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout();
    let mut session = Session::new();
    let mut line = Vec::new();

    loop {
        line.clear();
        if matches!(stdin.read_until(b'\n', &mut line), Ok(0) | Err(_)) {
            break;
        }
        let reply = match std::str::from_utf8(&line) {
            Ok(text) => session.handle_line(text),
            Err(e) => Some(parse_error(e)),
        };
        if let Some(reply) = reply {
            writeln!(stdout, "{}", serde_json::to_string(&reply)?)?;
            stdout.flush()?;
        }
    }

    Ok(())
}
