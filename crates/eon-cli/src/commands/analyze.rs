use anyhow::{bail, Result};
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

    /// Leave the interpretation handbook out of the agent and markdown reports, which keeps the
    /// calculated data and is less than half as long
    #[arg(long)]
    pub no_handbook: bool,
}

pub fn run(cmd: AnalyzeCommand) -> Result<()> {
    let input = cmd.birth.to_analysis_input()?;
    let is_male = cmd.birth.is_male()?;
    let name = cmd.birth.name.clone();

    let format = match cmd.format {
        OutputFormat::Json => "json",
        OutputFormat::Markdown => "markdown",
        OutputFormat::Agent => "agent",
    };
    check_handbook_option(format, cmd.no_handbook)?;
    // Host boundary: every time-dependent part is evaluated now.
    let omni = facade::analyze_all_synthesized_at(input, is_male, name, chrono::Utc::now())?;

    println!(
        "{}",
        report(&omni, format, !cmd.no_handbook, &cmd.birth.time_warnings())?
    );
    Ok(())
}

/// The handbook is part of the JSON structure, so only the readable reports can drop it.
pub(super) fn check_handbook_option(format: &str, no_handbook: bool) -> Result<()> {
    if no_handbook && format == "json" {
        bail!("The handbook can only be left out of the agent and markdown formats, not JSON");
    }
    Ok(())
}

/// The synthesized analysis in `format` (`json`, `markdown`, otherwise the agent context),
/// with any `warnings` about the input.
pub(super) fn report(
    omni: &SynthesizedOmniAnalysis,
    format: &str,
    handbook: bool,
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
        handbook.then_some(&omni.handbook),
        &omni.skipped_engines,
        chrono::Utc::now(),
    );
    let lines: String = warnings.iter().map(|w| format!("Warning: {w}\n")).collect();
    Ok(lines + &body)
}
