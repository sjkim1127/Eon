use anyhow::Result;
use clap::Args;
use eon_service::facade;

use super::BirthArgs;

#[derive(Args, Debug)]
pub struct PromptCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Add system prompt instruction prefix for LLMs
    #[arg(short, long)]
    pub system: bool,

    /// Leave the interpretation handbook out; the context keeps the calculated data and is less
    /// than half as long
    #[arg(long)]
    pub no_handbook: bool,
}

pub fn run(cmd: PromptCommand) -> Result<()> {
    let input = cmd.birth.to_analysis_input()?;
    let is_male = cmd.birth.is_male()?;
    let name = cmd.birth.name.clone();

    // Host boundary: every time-dependent part is evaluated now.
    let omni = facade::analyze_all_synthesized_at(input, is_male, name, chrono::Utc::now())?;

    if cmd.system {
        println!("You are an expert Destiny Intelligence AI Counselor powered by the Eon 6-Engine Framework.");
        println!("Below is the verified multi-disciplinary astrological and metaphysical calculation context for the client.");
        println!("Synthesize these cross-engine insights to provide deep, actionable, compassionate, and precise counseling.\n");
    }

    let text =
        super::analyze::report(&omni, "agent", !cmd.no_handbook, &cmd.birth.time_warnings())?;
    println!("{}", text);
    Ok(())
}
