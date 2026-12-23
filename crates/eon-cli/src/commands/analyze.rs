use anyhow::Result;
use clap::Args;
use eon_service::facade;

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

    match cmd.format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&omni)?);
        }
        OutputFormat::Agent => {
            let text = format_agent_context(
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
            );
            println!("{}", text);
        }
        OutputFormat::Markdown => {
            let md = format_markdown_report(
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
            );
            println!("{}", md);
        }
    }

    Ok(())
}
