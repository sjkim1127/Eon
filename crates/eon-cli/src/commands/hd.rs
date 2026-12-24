use anyhow::{anyhow, Result};
use clap::{Args, ValueEnum};
use eon_human_design::connection::HumanDesignConnectionResult;
use eon_human_design::transit::{HumanDesignTransitResult, ReturnType};
use eon_human_design::{
    channel_name, fixing::ordered_bodies, FixingSource, FixingState, HdCenter, HdPlanetData,
    HumanDesignResult, LineFixation,
};
use eon_service::dto::HumanDesignAnalysisInput;
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdReturn {
    Solar,
    Saturn,
    Chiron,
}

impl From<HdReturn> for ReturnType {
    fn from(value: HdReturn) -> Self {
        match value {
            HdReturn::Solar => ReturnType::Solar,
            HdReturn::Saturn => ReturnType::Saturn,
            HdReturn::Chiron => ReturnType::Chiron,
        }
    }
}

#[derive(Args, Debug)]
pub struct HdCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Overlay the sky of this date on the natal chart: 'YYYY-MM-DD[ HH:MM]' in the birth
    /// timezone, or RFC 3339
    #[arg(long, conflicts_with = "return_type")]
    pub transit_at: Option<String>,

    /// Planetary return chart overlaid on the natal chart (solar needs --year)
    #[arg(long = "return", value_enum, id = "return_type")]
    pub return_type: Option<HdReturn>,

    /// Year of the solar return
    #[arg(long)]
    pub year: Option<i32>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// English center names in enum order, `-` when there is none.
fn center_list(centers: impl IntoIterator<Item = HdCenter>) -> String {
    let mut centers: Vec<HdCenter> = centers.into_iter().collect();
    centers.sort_unstable();
    list_or_dash(centers.iter().map(|c| c.name_en().to_string()).collect())
}

fn list_or_dash(items: Vec<String>) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        items.join(", ")
    }
}

/// `13-33 The Prodigal`.
fn channel_label(a: u8, b: u8) -> String {
    match channel_name(a, b) {
        Some(name) => format!("{a}-{b} {name}"),
        None => format!("{a}-{b}"),
    }
}

/// Fixed activations, Personality then Design, in body order.
fn fixed_lines(
    r: &HumanDesignResult,
) -> Vec<(
    &'static str,
    &str,
    &HdPlanetData,
    &LineFixation,
    FixingState,
)> {
    let mut rows = Vec::new();
    for (side, planets) in [("Personality", &r.personality), ("Design", &r.design)] {
        for name in ordered_bodies(planets) {
            let p = &planets[name];
            if let Some(fix) = &p.fixation {
                if let Some(state) = fix.state {
                    rows.push((side, name, p, fix, state));
                }
            }
        }
    }
    rows
}

/// The five Human Design bullets of the agent and markdown reports.
pub fn report_bullets(type_label: &str, r: &HumanDesignResult) -> String {
    let channels = if r.active_channels.is_empty() {
        "-".to_string()
    } else {
        r.active_channels
            .iter()
            .map(|&(a, b)| channel_label(a, b))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out = format!(
        "- **{type_label}**: {} | **Profile**: {} | **Strategy**: {}\n\
         - **Signature**: {} | **Not-Self Theme**: {} | **Authority**: {}\n\
         - **Defined Centers**: {} ({})\n\
         - **Active Channels**: {} ({channels})\n",
        r.chart_type,
        r.profile,
        r.strategy,
        r.signature,
        r.not_self_theme,
        r.authority,
        r.defined_centers.len(),
        center_list(r.defined_centers.iter().copied()),
        r.active_channels.len(),
    );
    let fixed: Vec<String> = fixed_lines(r)
        .iter()
        .map(|(side, name, p, _, state)| {
            format!("{side} {name} {}.{} {}", p.gate, p.line, state.name_en())
        })
        .collect();
    if !fixed.is_empty() {
        out.push_str(&format!("- **Fixed Lines**: {}\n", fixed.join(", ")));
    }
    out
}

/// One-paragraph summary of how two charts connect (shared by compat, transit and return).
pub fn connection_text(conn: &HumanDesignConnectionResult) -> String {
    let channels =
        |v: &[(u8, u8)]| list_or_dash(v.iter().map(|&(a, b)| channel_label(a, b)).collect());

    format!(
        "Electromagnetic channels: {}\nCompromise channels: {}\nDominance channels: {}\nCompanionship channels: {}\nCombined defined centers ({}): {}\n",
        channels(&conn.electromagnetic_channels),
        channels(&conn.compromise_channels),
        channels(&conn.dominance_channels),
        channels(&conn.companionship_channels),
        conn.defined_centers.len(),
        center_list(conn.defined_centers.iter().copied())
    )
}

fn overlay_text(title: &str, res: &HumanDesignTransitResult) -> Result<String> {
    let mut t = String::new();
    writeln!(t, "== {title} ==")?;
    writeln!(
        t,
        "Natal: {} | Profile {} | Authority {}",
        res.natal_chart.chart_type, res.natal_chart.profile, res.natal_chart.authority
    )?;
    writeln!(t, "Sky at {}", res.target_date)?;
    let mut gates = res.transit_chart.active_gates.clone();
    gates.sort_unstable();
    gates.dedup();
    writeln!(t, "Transit gates: {gates:?}")?;
    write!(t, "{}", connection_text(&res.composite_connection))?;
    Ok(t)
}

pub fn execute(cmd: &HdCommand) -> Result<Rendered> {
    if cmd.year.is_some() && cmd.return_type.is_none() {
        return Err(anyhow!("--year needs --return"));
    }
    let input = cmd.birth.to_analysis_input()?;
    let hd_in = HumanDesignAnalysisInput::new(input.clone());

    if let Some(at) = &cmd.transit_at {
        let when = eon_service::birth::parse_instant(at, &input.timezone)?;
        let res = facade::analyze_hd_transit(hd_in, when)?;
        let text = overlay_text("Human Design Transit", &res)?;
        return Rendered::new(&res, text);
    }

    if let Some(kind) = cmd.return_type {
        let year = match (kind, cmd.year) {
            (_, Some(y)) => y,
            (HdReturn::Solar, None) => {
                return Err(anyhow!("--return solar requires --year <YYYY>"));
            }
            // The year only matters for solar returns.
            (_, None) => input.year,
        };
        let res = facade::analyze_hd_return(hd_in, kind.into(), year)?;
        let text = overlay_text(&format!("Human Design {kind:?} Return"), &res)?;
        return Rendered::new(&res, text);
    }

    let res = facade::analyze_human_design(hd_in)?;

    let mut t = String::new();
    writeln!(t, "== Human Design ==")?;
    writeln!(t, "Type: {}", res.result.chart_type)?;
    writeln!(t, "Profile: {}", res.result.profile)?;
    writeln!(t, "Strategy: {}", res.result.strategy)?;
    writeln!(t, "Signature: {}", res.result.signature)?;
    writeln!(t, "Not-Self Theme: {}", res.result.not_self_theme)?;
    writeln!(
        t,
        "Authority: {} ({})",
        res.result.authority, res.result.authority_ko
    )?;
    writeln!(
        t,
        "Defined Centers (Total {}): {}",
        res.result.defined_centers.len(),
        center_list(res.result.defined_centers.iter().copied())
    )?;
    write_channels_and_gates(&mut t, &res.result)?;
    write_circuitry(&mut t, &res.result)?;
    write_fixations(&mut t, &res.result)?;

    Rendered::new(&res, t)
}

fn write_channels_and_gates(t: &mut String, r: &HumanDesignResult) -> Result<()> {
    if r.channel_details.is_empty() {
        writeln!(t, "Active Channels (Total 0): -")?;
    } else {
        writeln!(t, "Active Channels (Total {}):", r.channel_details.len())?;
    }
    for c in &r.channel_details {
        writeln!(
            t,
            "  {}-{} {}: {} - {}, {}",
            c.channel.0,
            c.channel.1,
            c.name,
            c.centers.0.name_en(),
            c.centers.1.name_en(),
            c.channel_type.name_en()
        )?;
    }
    let gates = r
        .gate_details
        .iter()
        .map(|g| format!("{} {}", g.gate, g.name))
        .collect();
    writeln!(t, "Active Gates: {}", list_or_dash(gates))?;
    Ok(())
}

/// Circuit groups of the defined channels and the dominant circuit.
fn write_circuitry(t: &mut String, r: &HumanDesignResult) -> Result<()> {
    let c = &r.circuitry;
    if c.channels.is_empty() {
        writeln!(t, "Circuitry: - (no defined channels)")?;
        return Ok(());
    }
    let dominant = match c.dominant_circuit {
        Some(d) => format!("{} / {}", d.name_en(), d.name_ko()),
        None => "Mixed (tie)".to_string(),
    };
    writeln!(t, "Dominant Circuit: {dominant}")?;
    for (circuit, n) in &c.circuit_counts {
        writeln!(t, "  {} ({}): {n}", circuit.name_en(), circuit.name_ko())?;
    }
    writeln!(t, "Circuit Groups:")?;
    for group in eon_human_design::CircuitGroup::ALL {
        let members: Vec<String> = c
            .channels
            .iter()
            .filter(|ch| ch.group == group)
            .map(|ch| format!("{}-{}", ch.channel.0, ch.channel.1))
            .collect();
        if !members.is_empty() {
            writeln!(
                t,
                "  {} / {} [{}]: {}",
                group.name_en(),
                group.name_ko(),
                group.circuit().name_en(),
                members.join(", ")
            )?;
        }
    }
    Ok(())
}

/// Activations whose line is exalted, in detriment or juxtaposed, with what fixes each; silent
/// when the chart has none.
fn write_fixations(t: &mut String, r: &HumanDesignResult) -> Result<()> {
    let rows = fixed_lines(r);
    if rows.is_empty() {
        return Ok(());
    }
    let fixers = |label: &str, sources: &[FixingSource]| {
        let list: Vec<String> = sources
            .iter()
            .map(|s| format!("{:?} {} {}.{}", s.side, s.planet, s.gate, s.line))
            .collect();
        (!list.is_empty()).then(|| format!("{label} by {}", list.join(", ")))
    };
    writeln!(t, "Line Fixing:")?;
    for (side, name, p, fix, state) in rows {
        let reasons: Vec<String> = [
            fixers("exalted", &fix.exalted_by),
            fixers("detriment", &fix.detriment_by),
        ]
        .into_iter()
        .flatten()
        .collect();
        writeln!(
            t,
            "  {side} {name} {}.{}: {} ({})",
            p.gate,
            p.line,
            state.name_en(),
            reasons.join("; ")
        )?;
    }
    Ok(())
}

pub fn run(cmd: HdCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eon_human_design::HdCenter;

    #[test]
    fn connection_text_names_channels_and_centers() {
        let conn = HumanDesignConnectionResult {
            electromagnetic_channels: vec![(13, 33), (20, 34)],
            compromise_channels: vec![],
            dominance_channels: vec![(1, 8)],
            companionship_channels: vec![],
            defined_centers: [HdCenter::SolarPlexus, HdCenter::SelfG, HdCenter::Throat]
                .into_iter()
                .collect(),
        };
        assert_eq!(
            connection_text(&conn),
            "Electromagnetic channels: 13-33 The Prodigal, 20-34 Charisma\n\
             Compromise channels: -\n\
             Dominance channels: 1-8 Inspiration\n\
             Companionship channels: -\n\
             Combined defined centers (3): Throat, Self, Solar Plexus\n"
        );
    }
}
