use anyhow::Result;
use clap::Args;
use eon_service::{facade, SynthesizedOmniAnalysis};

use super::{BirthArgs, OutputFormat};
use crate::format::agent::format_agent_context;
use crate::format::markdown::format_markdown_report;

#[derive(Args, Debug)]
pub struct AnalyzeCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Output format: agent (LLM context block; `text` is an alias), json (raw structured), markdown (report with tables)
    #[arg(short, long, value_enum, default_value = "agent")]
    pub format: OutputFormat,
}

pub fn run(cmd: AnalyzeCommand) -> Result<()> {
    let input = cmd.birth.to_analysis_input()?;
    let is_male = cmd.birth.is_male()?;
    let name = cmd.birth.name.clone();

    // Host boundary: every time-dependent part is evaluated now.
    let omni = facade::analyze_all_synthesized_at(input, is_male, name, chrono::Utc::now())?;

    let format = match cmd.format {
        OutputFormat::Json => "json",
        OutputFormat::Markdown => "markdown",
        OutputFormat::Agent => "agent",
    };
    println!("{}", report(&omni, format, &cmd.birth.time_warnings())?);
    Ok(())
}

/// The synthesized analysis in `format` (`json`, `markdown`, otherwise the agent context),
/// with any `warnings` about the input.
pub(super) fn report(
    omni: &SynthesizedOmniAnalysis,
    format: &str,
    warnings: &[String],
) -> Result<String> {
    if format == "json" {
        if warnings.is_empty() {
            return Ok(serde_json::to_string_pretty(omni)?);
        }
        let mut value = serde_json::to_value(omni)?;
        value["warnings"] = warnings.to_vec().into();
        return Ok(serde_json::to_string_pretty(&value)?);
    }
    let formatter = if format == "markdown" {
        format_markdown_report
    } else {
        format_agent_context
    };
    let body = formatter(
        &omni.input,
        Some(&omni.saju),
        omni.vedic.as_ref(),
        omni.western.as_ref(),
        omni.zwds.as_ref(),
        omni.qimen.as_ref(),
        omni.numerology.as_ref(),
        Some(&omni.handbook),
        &omni.skipped_engines,
    );
    let lines: String = warnings.iter().map(|w| format!("Warning: {w}\n")).collect();
    Ok(lines + &body)
}
