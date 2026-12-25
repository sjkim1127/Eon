use anyhow::{anyhow, Result};
use clap::{Args, ValueEnum};
use eon_numerology::{
    BirthGrid, EssenceCycles, EssenceYear, GridLineStatus, NumerologyResult, NumerologySystem,
};
use eon_service::dto::NumerologyAnalysisInput;
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};

/// Letter-to-number table for the name numbers.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumerologySystemArg {
    #[default]
    Pythagorean,
    Chaldean,
}

impl From<NumerologySystemArg> for NumerologySystem {
    fn from(arg: NumerologySystemArg) -> Self {
        match arg {
            NumerologySystemArg::Pythagorean => NumerologySystem::Pythagorean,
            NumerologySystemArg::Chaldean => NumerologySystem::Chaldean,
        }
    }
}

#[derive(Args, Debug)]
#[command(mut_arg("name", |arg| arg.help(
    "Latin name written 'First [Middle] Last'; hyphenate multi-word first or last names; \
     leave out suffixes such as Jr"
)))]
pub struct NumerologyCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Target year for Personal Year calculation (defaults to the current year)
    #[arg(long, conflicts_with = "target_date")]
    pub target_year: Option<u32>,

    /// Target date 'YYYY-MM-DD' for Personal Year, Month and Day (defaults to today)
    #[arg(long)]
    pub target_date: Option<String>,

    /// Letter system for the name numbers: pythagorean (default) or chaldean
    #[arg(long, value_enum, default_value = "pythagorean")]
    pub system: NumerologySystemArg,

    /// First age of a letter-transit and essence table (needs --name)
    #[arg(long, requires = "essence_to_age", value_parser = clap::value_parser!(u32).range(0..=120))]
    pub essence_from_age: Option<u32>,

    /// Last age of that table, inclusive
    #[arg(long, requires = "essence_from_age", value_parser = clap::value_parser!(u32).range(0..=120))]
    pub essence_to_age: Option<u32>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// Parses 'YYYY-MM-DD' (the calendar validity is checked by the service).
pub fn parse_target_date(raw: &str) -> Result<(u32, u32, u32)> {
    let invalid = || anyhow!("Invalid target date '{raw}'. Expected 'YYYY-MM-DD'");
    let mut parts = raw.trim().splitn(3, '-');
    let mut next = || -> Result<u32> {
        parts
            .next()
            .ok_or_else(invalid)?
            .parse()
            .map_err(|_| invalid())
    };
    Ok((next()?, next()?, next()?))
}

pub fn execute(cmd: &NumerologyCommand) -> Result<Rendered> {
    let input = cmd.birth.to_analysis_input()?;
    let mut num_in = NumerologyAnalysisInput::new(input, cmd.birth.name.clone(), cmd.target_year)
        .with_system(cmd.system.into());
    if let Some(raw) = &cmd.target_date {
        let (y, m, d) = parse_target_date(raw)?;
        num_in = num_in.with_target_date(y, m, d);
    }
    num_in.essence_from_age = cmd.essence_from_age;
    num_in.essence_to_age = cmd.essence_to_age;
    // Host boundary: without a target date today's date is used.
    let res = facade::analyze_numerology_at(num_in, chrono::Utc::now())?;

    let needs_name = "N/A (pass --name with a Latin name)";
    let core = &res.result.core;
    let opt = |v: Option<u8>| {
        v.map(|v| v.to_string())
            .unwrap_or_else(|| needs_name.to_string())
    };
    let mut t = String::new();
    writeln!(t, "== {} Numerology ==", res.result.system.label())?;
    writeln!(
        t,
        "Life Path Number: {}{}",
        core.life_path,
        if res.result.is_master_life_path {
            " (Master Number)"
        } else {
            ""
        }
    )?;
    writeln!(t, "Expression Number: {}", opt(core.expression))?;
    writeln!(t, "Soul Urge Number: {}", opt(core.soul_urge))?;
    writeln!(t, "Personality Number: {}", opt(core.personality))?;
    writeln!(t, "Birthday Number: {}", core.birthday)?;
    writeln!(t, "Maturity Number: {}", opt(core.maturity))?;
    writeln!(t, "Personal Year Vibration: {}", res.result.personal_year)?;
    if let Some(m) = res.result.personal_month {
        writeln!(t, "Personal Month Vibration: {m}")?;
    }
    if let Some(d) = res.result.personal_day {
        writeln!(t, "Personal Day Vibration: {d}")?;
    }
    writeln!(t, "Universal Year: {}", res.result.universal_year)?;
    if let Some(m) = res.result.universal_month {
        writeln!(t, "Universal Month: {m}")?;
    }
    if let Some(d) = res.result.universal_day {
        writeln!(t, "Universal Day: {d}")?;
    }
    if res.result.karmic_debts.is_empty() {
        writeln!(t, "Karmic Debt: none")?;
    } else {
        writeln!(t, "Karmic Debt:")?;
        for k in &res.result.karmic_debts {
            writeln!(
                t,
                "- {}/{} in {}: {}",
                k.debt_number, k.reduces_to, k.source, k.meaning_en
            )?;
        }
    }
    if let Some(ni) = &res.result.name_insights {
        let list = |v: &[u8]| {
            if v.is_empty() {
                "none".to_string()
            } else {
                v.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
            }
        };
        writeln!(t, "Hidden Passion: {}", list(&ni.hidden_passions))?;
        writeln!(t, "Balance Number: {}", ni.balance)?;
        writeln!(
            t,
            "Cornerstone: {} ({}), Capstone: {} ({})",
            ni.cornerstone.letter, ni.cornerstone.value, ni.capstone.letter, ni.capstone.value
        )?;
        writeln!(
            t,
            "Missing Numbers (Karmic Lessons): {}",
            list(&ni.missing_numbers)
        )?;
    }
    writeln!(t, "Four Pinnacle Cycles:")?;
    for p in &res.result.pinnacles {
        writeln!(t, "- {}", p.description_en)?;
    }
    if let Some(essence) = &res.result.essence {
        write_transits(&mut t, essence)?;
    }
    write_grid(&mut t, &res.result.birth_grid)?;

    Ok(Rendered::new(&res, t)?.warned(cmd.birth.time_warnings()))
}

/// Letter transits and essence: the requested age table, else the target age(s).
fn write_transits(t: &mut String, essence: &EssenceCycles) -> std::fmt::Result {
    let rows = if essence.table.is_empty() {
        &essence.target
    } else {
        &essence.table
    };
    // A target before the birth has no transit rows.
    if rows.is_empty() {
        return Ok(());
    }
    let parts = &essence.name_parts;
    let header: Vec<String> = [
        ("Physical", Some(&parts.first)),
        ("Mental", parts.middle.as_ref()),
        ("Spiritual", parts.last.as_ref()),
    ]
    .into_iter()
    .filter_map(|(plane, name)| name.map(|name| format!("{plane} {name}")))
    .collect();
    writeln!(t, "Letter Transits and Essence ({}):", header.join(", "))?;
    for row in rows {
        writeln!(
            t,
            "- Age {} (from {}): {} -> {}",
            row.age,
            row.start_year,
            transit_letters(row, true),
            row.display_number()
        )?;
    }
    Ok(())
}

/// `Physical M 4, Mental R 9, Spiritual R 9` (values optional), absent parts left out.
fn transit_letters(row: &EssenceYear, with_values: bool) -> String {
    [
        ("Physical", Some(&row.physical)),
        ("Mental", row.mental.as_ref()),
        ("Spiritual", row.spiritual.as_ref()),
    ]
    .into_iter()
    .filter_map(|(plane, transit)| {
        transit.map(|x| {
            if with_values {
                format!("{plane} {} {}", x.letter, x.value)
            } else {
                format!("{plane} {}", x.letter)
            }
        })
    })
    .collect::<Vec<_>>()
    .join(", ")
}

/// Names of the lines with the given status, e.g. `Intellect (3-6-9), Planner (1-2-3)`.
fn arrows(grid: &BirthGrid, status: GridLineStatus) -> String {
    let names: Vec<String> = grid
        .lines
        .iter()
        .filter(|line| line.status == status)
        .map(|line| {
            let [a, b, c] = line.digits;
            match &line.arrow_en {
                Some(name) => format!("{name} ({a}-{b}-{c})"),
                None => format!("{a}-{b}-{c}"),
            }
        })
        .collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(", ")
    }
}

fn write_grid(t: &mut String, grid: &BirthGrid) -> std::fmt::Result {
    writeln!(t, "Birth Grid (rows 3-6-9 / 2-5-8 / 1-4-7):")?;
    let cell = |digit: usize| match grid.counts[digit - 1] {
        0 => "-".to_string(),
        n => digit.to_string().repeat(n as usize),
    };
    for [a, b, c] in [[3, 6, 9], [2, 5, 8], [1, 4, 7]] {
        writeln!(t, "  {:<9}{:<9}{}", cell(a), cell(b), cell(c))?;
    }
    writeln!(t, "Arrows: {}", arrows(grid, GridLineStatus::Present))?;
    writeln!(t, "Empty Arrows: {}", arrows(grid, GridLineStatus::Absent))
}

/// The universal cycle, letter transit and birth grid lines of the `analyze` reports.
pub(crate) fn report_lines(result: &NumerologyResult) -> String {
    let or_dash = |v: Option<u8>| v.map_or("-".to_string(), |v| v.to_string());
    let mut out = format!(
        "- **Universal Year / Month / Day**: {} / {} / {}\n",
        result.universal_year,
        or_dash(result.universal_month),
        or_dash(result.universal_day)
    );
    let transits: Vec<String> = result
        .essence
        .iter()
        .flat_map(|essence| &essence.target)
        .map(|row| {
            format!(
                "age {}: {} -> Essence {}",
                row.age,
                transit_letters(row, false),
                row.display_number()
            )
        })
        .collect();
    if !transits.is_empty() {
        out.push_str(&format!("- **Letter Transits**: {}\n", transits.join("; ")));
    }
    out.push_str(&format!(
        "- **Birth Grid**: arrows {}; empty {}\n",
        arrows(&result.birth_grid, GridLineStatus::Present),
        arrows(&result.birth_grid, GridLineStatus::Absent)
    ));
    let core = &result.core;
    out.push_str(&format!(
        "- **Personality Number**: {}\n- **Birthday Number**: {}\n- **Maturity Number**: {}\n",
        or_dash(core.personality),
        core.birthday,
        or_dash(core.maturity)
    ));
    let debts: Vec<String> = result
        .karmic_debts
        .iter()
        .map(|k| format!("{}/{} in {}", k.debt_number, k.reduces_to, k.source))
        .collect();
    out.push_str(&format!(
        "- **Karmic debt**: {}\n",
        if debts.is_empty() {
            "none".to_string()
        } else {
            debts.join("; ")
        }
    ));
    let pinnacles: Vec<&str> = result
        .pinnacles
        .iter()
        .map(|p| p.description_en.as_str())
        .collect();
    out.push_str(&format!(
        "- **Pinnacle cycles**: {}\n",
        pinnacles.join("; ")
    ));
    out
}

pub fn run(cmd: NumerologyCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
