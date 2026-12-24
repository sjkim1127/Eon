//! `eon select-dates`: the dates of a range that meet almanac criteria (擇日).

use anyhow::Result;
use clap::Args;
use eon_service::dto::{DateSelectionInput, SajuAnalysisInput};
use eon_service::facade;
use std::fmt::Write as _;

use super::almanac::{date_of, day_text};
use super::{BirthArgs, EngineFormat, LunarCalendarArg, Rendered};

#[derive(Args, Debug)]
pub struct SelectDatesCommand {
    /// First date 'YYYY-MM-DD'
    #[arg(long)]
    pub from: String,

    /// Last date (inclusive, at most 1100 days after --from)
    #[arg(long)]
    pub to: String,

    /// IANA timezone that decides which date a solar term falls on
    #[arg(long, default_value = "Asia/Seoul")]
    pub tz: String,

    /// Activity that must be in 宜 and not in 忌 (repeatable): traditional or
    /// simplified Chinese, or an alias such as marriage, move-in, open-business,
    /// contract, travel, burial
    #[arg(long = "activity")]
    pub activities: Vec<String>,

    /// Keep only 黃道 days
    #[arg(long)]
    pub yellow: bool,

    /// Day officer to keep (repeatable): 建除滿平定執破危成收開閉 or pinyin
    #[arg(long = "officer")]
    pub officers: Vec<String>,

    /// Day officer to reject (repeatable)
    #[arg(long = "exclude-officer")]
    pub exclude_officers: Vec<String>,

    /// Reject days that clash with this branch (repeatable)
    #[arg(long = "avoid-clash")]
    pub avoid_clash: Vec<String>,

    /// Birth 'YYYY-MM-DD[ HH:MM]' in --tz; rejects days clashing with its year
    /// branch (本命沖)
    #[arg(long)]
    pub birth: Option<String>,

    /// The --birth date is a lunar calendar date
    #[arg(long, requires = "birth")]
    pub lunar: bool,

    /// The lunar birth month is a leap month
    #[arg(long, requires = "birth")]
    pub leap: bool,

    /// The --birth date is a proleptic Julian calendar date
    #[arg(long, requires = "birth", conflicts_with = "lunar")]
    pub julian: bool,

    /// Lunar calendar of --lunar input: korean (UTC+9) or chinese (Beijing)
    #[arg(long = "lunar-calendar", value_enum, default_value = "korean")]
    pub lunar_calendar: LunarCalendarArg,

    /// Weekday to keep (repeatable): mon to sun
    #[arg(long = "weekday")]
    pub weekdays: Vec<String>,

    /// Most dates returned
    #[arg(long, default_value_t = 100)]
    pub limit: usize,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// The year branch of a birth (本命), from its Four Pillars: the year turns at
/// the instant of 立春 and a date alone means noon.
fn birth_year_branch(cmd: &SelectDatesCommand, birth: &str) -> Result<String> {
    let args = BirthArgs {
        birth: birth.to_string(),
        gender: "m".to_string(),
        city: None,
        lat: None,
        lon: None,
        tz: Some(cmd.tz.clone()),
        lunar: cmd.lunar,
        leap: cmd.leap,
        julian: cmd.julian,
        lunar_calendar: cmd.lunar_calendar,
        name: None,
    };
    let input = args.to_analysis_input()?;
    let unknown_time = input.unknown_time;
    let chart = facade::analyze_saju(SajuAnalysisInput::new(
        input,
        true,
        false,
        Some(unknown_time),
    ))?;
    Ok(chart.report.pillars.year.branch.hanja().to_string())
}

pub fn execute(cmd: &SelectDatesCommand) -> Result<Rendered> {
    if cmd.birth.is_none()
        && (cmd.lunar || cmd.leap || cmd.julian || cmd.lunar_calendar != LunarCalendarArg::Korean)
    {
        return Err(anyhow::anyhow!("birth calendar options need --birth"));
    }
    let mut input = DateSelectionInput::new(date_of(&cmd.from)?, date_of(&cmd.to)?, &cmd.tz);
    input.activities.clone_from(&cmd.activities);
    input.yellow_path_only = cmd.yellow;
    input.officers.clone_from(&cmd.officers);
    input.exclude_officers.clone_from(&cmd.exclude_officers);
    input.avoid_clash.clone_from(&cmd.avoid_clash);
    if let Some(birth) = &cmd.birth {
        input.avoid_clash.push(birth_year_branch(cmd, birth)?);
    }
    input.weekdays.clone_from(&cmd.weekdays);
    input.limit = cmd.limit;

    let res = facade::select_dates(input)?;
    let mut t = String::new();
    writeln!(
        t,
        "== Date selection (擇日), {}; 宜忌 table: {} ==",
        res.timezone, res.yi_ji_source
    )?;
    writeln!(
        t,
        "{} match(es) in {} day(s) scanned{}",
        res.days.len(),
        res.scanned,
        if res.truncated {
            "; stopped at the limit"
        } else {
            ""
        }
    )?;
    for day in &res.days {
        t.push('\n');
        t.push_str(&day_text(day)?);
    }
    Rendered::new(&res, t)
}

pub fn run(cmd: SelectDatesCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct Line {
        #[command(flatten)]
        command: SelectDatesCommand,
    }

    #[test]
    fn the_birth_year_turns_at_lichun_and_reads_its_calendar() {
        let branch = |birth: &str, extra: &[&str]| {
            let mut args = vec!["select-dates", "--from", "a", "--to", "b"];
            args.extend_from_slice(extra);
            let cmd = Line::parse_from(args).command;
            birth_year_branch(&cmd, birth).unwrap()
        };
        assert_eq!(branch("1990-05-15 10:30", &[]), "午");
        assert_eq!(branch("1990-01-15", &[]), "巳");
        // Lunar 1990-01-01 is 27 January 1990, still before 立春.
        assert_eq!(branch("1990-01-01", &["--lunar", "--birth", "x"]), "巳");
        // Julian 1990-01-25 is Gregorian 7 February, after 立春.
        assert_eq!(branch("1990-01-25", &["--julian", "--birth", "x"]), "午");
    }
}
