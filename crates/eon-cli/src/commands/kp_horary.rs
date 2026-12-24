//! `eon kp-horary`: KP horary (prashna) chart of a number from 1 to 249.

use anyhow::Result;
use chrono::Utc;
use clap::Args;
use eon_service::birth::parse_instant;
use eon_service::dto::{KpHoraryInput, KpHoraryOutput};
use eon_service::facade;
use std::fmt::Write as _;

use super::{resolve_place, EngineFormat, Rendered};
use crate::format::agent::zodiac_sign_name;

#[derive(Args, Debug)]
pub struct KpHoraryCommand {
    /// Horary number chosen by the querent, 1 to 249
    #[arg(long)]
    pub number: u16,

    /// Moment the question is judged: 'YYYY-MM-DD HH:MM' in the timezone, or
    /// RFC 3339 (default: now)
    #[arg(long)]
    pub at: Option<String>,

    /// Place name, in English or Korean; resolves latitude, longitude and timezone
    #[arg(short, long)]
    pub city: Option<String>,

    /// Latitude, within 66 degrees of the equator (default: 37.5665 for Seoul, or from --city)
    #[arg(long, allow_negative_numbers = true)]
    pub lat: Option<f64>,

    /// Longitude (default: 126.9780 for Seoul, or resolved from --city)
    #[arg(long, allow_negative_numbers = true)]
    pub lon: Option<f64>,

    /// IANA timezone (default: from --city, else the nearest city to --lat/--lon, else Asia/Seoul)
    #[arg(long)]
    pub tz: Option<String>,

    /// Ayanamsa: Krishnamurti (default), Lahiri, FaganBradley, Raman
    #[arg(long)]
    pub ayanamsa: Option<String>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

pub fn execute(cmd: &KpHoraryCommand) -> Result<Rendered> {
    let place = resolve_place(cmd.city.as_deref(), cmd.lat, cmd.lon, cmd.tz.as_deref())?;
    for note in &place.notes {
        eprintln!("note: {note}");
    }
    let moment = match &cmd.at {
        Some(text) => parse_instant(text, &place.tz)?,
        // Host boundary: without --at the question is judged now.
        None => Utc::now(),
    };
    let mut input = KpHoraryInput::new(cmd.number, moment, place.tz, place.lat, place.lon);
    input.city = place.city;
    input.ayanamsa.clone_from(&cmd.ayanamsa);
    let res = facade::analyze_kp_horary(input)?;
    let text = render_text(&res)?;
    Rendered::new(&res, text)
}

fn render_text(res: &KpHoraryOutput) -> Result<String> {
    let division = &res.chart.division;
    let mut t = String::new();
    writeln!(
        t,
        "== KP Horary {} ({}) ==",
        division.number, res.local_time
    )?;
    writeln!(
        t,
        "Ascendant division: {} {:.4}°-{:.4}°, sign lord {:?}, star lord {:?}, sub lord {:?}",
        zodiac_sign_name(usize::from(division.rasi.saturating_sub(1))),
        division.start,
        division.end,
        division.sign_lord,
        division.star_lord,
        division.sub_lord
    )?;
    writeln!(t, "Ayanamsa: {} {:.4}°", res.ayanamsa, res.chart.ayanamsa)?;
    let analysis = &res.chart.analysis;
    for point in analysis.cusps.iter().chain(&analysis.planets) {
        writeln!(
            t,
            "{:<9}{:>9.4}°  star {:?}, sub {:?}",
            point.name, point.longitude, point.star_lord, point.sub_lord
        )?;
    }
    Ok(t)
}

pub fn run(cmd: KpHoraryCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
