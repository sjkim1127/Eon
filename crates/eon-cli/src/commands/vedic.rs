use anyhow::Result;
use chrono::{DateTime, Utc};
use clap::Args;
use eon_service::dto::{VedicAnalysisInput, VedicAnalysisOutput, VedicExtraDashas};
use eon_service::facade;
use eon_vedic::dasha::{DashaPeriod, Vimshottari};
use eon_vedic::planets::VedicPlanet;
use eon_vedic::rasi_dashas::RasiDashaPeriod;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};
use crate::format::agent::zodiac_sign_name;

#[derive(Args, Debug)]
pub struct VedicCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Ayanamsa: Lahiri (default), FaganBradley, Raman, Krishnamurti
    #[arg(long)]
    pub ayanamsa: Option<String>,

    /// Year for the solar return (Varshaphala) / Tajika annual chart (defaults to the current year)
    #[arg(long)]
    pub target_year: Option<i32>,

    /// Instant of the transits (gochara, Sarvatobhadra and Kota chakras):
    /// 'YYYY-MM-DD[ HH:MM]' in the birth timezone, or RFC 3339; default now
    #[arg(long)]
    pub transit_date: Option<String>,

    /// Vedic year type: Gregorian (default), Savana, Sidereal
    #[arg(long)]
    pub year_type: Option<String>,

    /// Extra dashas, comma separated: shodashottari, dwadashottari,
    /// panchottari, shatabdika, chaturashiti, dwisaptati, shashtihayani,
    /// shattrimsha, sthira, drig, sudasa, narayana, shoola, sudarshana,
    /// applicable (the conditional systems whose condition holds) or all
    #[arg(long = "dasha", value_delimiter = ',')]
    pub dashas: Vec<String>,

    /// Depth of the extra dashas: 1, 2 (default) or 3
    #[arg(long)]
    pub dasha_levels: Option<u8>,

    /// Years of the Drig dasha: sthira (default) or chara
    #[arg(long)]
    pub drig_years: Option<String>,

    /// Sign (1-12) replacing the Brahma graha's sign in the Sthira dasha
    #[arg(long)]
    pub brahma_sign: Option<u8>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// Graha positions and the Vimshottari dasha, shared by the text and report outputs.
pub(crate) fn chart_fields(
    res: &VedicAnalysisOutput,
    now: DateTime<Utc>,
) -> Vec<(&'static str, String)> {
    let planets: Vec<String> = res
        .chart
        .planets
        .iter()
        .filter(|p| p.planet != VedicPlanet::Ascendant)
        .map(|p| {
            let mut entry = format!("{:?} {} H{}", p.planet, p.describe(), p.house_index);
            if p.is_retrograde {
                entry.push_str(" R");
            }
            if p.is_combust {
                entry.push_str(" combust");
            }
            entry
        })
        .collect();
    let mut fields = vec![("Planets", planets.join("; "))];

    let timeline = &res.report.dasha_timeline;
    if timeline.is_empty() {
        return fields;
    }
    let span = |d: &DashaPeriod| {
        format!(
            "{} to {}",
            d.start_date.format("%Y-%m-%d"),
            d.end_date.format("%Y-%m-%d")
        )
    };
    // Each period starts where the previous one ends.
    let majors: Vec<String> = timeline
        .iter()
        .map(|d| format!("{:?} {}", d.planet, d.end_date.format("%Y-%m-%d")))
        .collect();
    fields.push((
        "Vimshottari mahadashas",
        format!(
            "from {}, each until: {}",
            timeline[0].start_date.format("%Y-%m-%d"),
            majors.join("; ")
        ),
    ));
    let current = Vimshottari::period_at(timeline, now).map_or_else(
        || "none".to_string(),
        |major| match Vimshottari::period_at(&major.sub_periods, now) {
            Some(minor) => format!("{:?} > {:?} ({})", major.planet, minor.planet, span(minor)),
            None => format!("{:?} ({})", major.planet, span(major)),
        },
    );
    fields.push(("Current dasha", current));
    fields
}

pub fn execute(cmd: &VedicCommand) -> Result<Rendered> {
    let input = cmd.birth.to_analysis_input()?;
    // Host boundary: the report, gochara and default solar-return year are evaluated now.
    let now = Utc::now();
    let mut vedic_in = VedicAnalysisInput::new(input.clone(), Some(input.unknown_time), Some(now));
    vedic_in.ayanamsa = cmd.ayanamsa.clone();
    vedic_in.target_year = cmd.target_year;
    vedic_in.year_type = cmd.year_type.clone();
    vedic_in.transit_time = cmd
        .transit_date
        .as_deref()
        .map(|text| eon_service::birth::parse_instant(text, &input.timezone))
        .transpose()?;
    vedic_in.dashas = cmd.dashas.clone();
    vedic_in.dasha_levels = cmd.dasha_levels;
    vedic_in.drig_years = cmd.drig_years.clone();
    vedic_in.brahma_sign = cmd.brahma_sign;
    vedic_in.gender = Some(cmd.birth.parse_gender()?);
    let res = facade::analyze_vedic(vedic_in)?;

    let mut t = String::new();
    writeln!(t, "== Vedic Astrology (Jyotish) ==")?;
    writeln!(t, "Ascendant (Lagna): {}", res.chart.ascendant.describe())?;
    writeln!(t, "Moon Nakshatra Info: {}", res.report.nakshatra_info)?;
    writeln!(t, "Sade Sati: {:?}", res.report.sade_sati)?;
    writeln!(
        t,
        "Overall House Strength: {}",
        res.report.overall_strength_score
    )?;
    if !res.chart.bhava_strengths.is_empty() {
        let line: Vec<String> = res
            .chart
            .bhava_strengths
            .iter()
            .map(|b| format!("H{}={:.1}", b.house, b.total_score))
            .collect();
        writeln!(t, "Bhava Bala: {}", line.join(" "))?;
    }
    let sav = res.chart.sav.points;
    if sav.iter().any(|p| *p > 0) {
        let line: Vec<String> = sav
            .iter()
            .enumerate()
            .map(|(i, p)| format!("H{}={}", i + 1, p))
            .collect();
        writeln!(
            t,
            "Sarvashtakavarga (total {}): {}",
            sav.iter().map(|p| u32::from(*p)).sum::<u32>(),
            line.join(" ")
        )?;
    }
    writeln!(
        t,
        "Detected Yogas (Total {}{}):",
        res.report.yogas.len(),
        category_counts(&res)
    )?;
    for y in res.report.yogas.iter().take(5) {
        // Catalog yogas are not scored.
        let quality = y
            .quality
            .as_ref()
            .map(|q| format!(" ({q:?})"))
            .unwrap_or_default();
        writeln!(t, "- {}{quality}: {}", y.name, y.description)?;
    }
    for (label, value) in chart_fields(&res, now) {
        writeln!(t, "{label}: {value}")?;
    }
    if let Some(dashas) = &res.dashas {
        write_dashas(&mut t, dashas, now)?;
    }
    let applicable: Vec<&str> = res
        .conditional_dasha_applicability
        .iter()
        .filter(|a| a.applies)
        .map(|a| a.system.id())
        .collect();
    writeln!(
        t,
        "Applicable conditional dashas: {}",
        if applicable.is_empty() {
            "none".to_string()
        } else {
            applicable.join(", ")
        }
    )?;

    for (label, value) in sensitive_lines(&res) {
        writeln!(t, "{label}: {value}")?;
    }

    Ok(Rendered::new(&res, t)?.warned(cmd.birth.time_warnings()))
}

/// Labelled lines of the mrityu bhaga, the lords of the 64th navamsa and 22nd
/// drekkana, then the transit chakras.
pub(crate) fn sensitive_lines(res: &VedicAnalysisOutput) -> [(&'static str, String); 5] {
    let points = &res.sensitive_points;
    let afflicted: Vec<String> = points
        .mrityu_bhaga
        .iter()
        .filter(|m| m.within)
        .map(|m| format!("{:?}", m.point))
        .collect();
    let vedha: Vec<String> = res
        .sarvatobhadra
        .natal_stars
        .iter()
        .filter(|s| !s.pierced_by.is_empty())
        .map(|s| format!("{} {} by {:?}", s.name, s.nakshatra.name(), s.pierced_by))
        .collect();
    let kota: Vec<String> = res
        .kota
        .transits
        .iter()
        .map(|k| format!("{:?} {:?}/{:?}", k.planet, k.ring, k.heading))
        .collect();
    [
        ("Mrityu bhaga", or_none(&afflicted)),
        (
            "64th navamsa lord",
            format!(
                "from lagna {:?}, from Moon {}",
                points.navamsa64_from_lagna.lord,
                points
                    .navamsa64_from_moon
                    .map_or_else(|| "-".to_string(), |d| format!("{:?}", d.lord))
            ),
        ),
        (
            "22nd drekkana lord",
            format!(
                "from lagna {:?}, from Moon {}",
                points.drekkana22_from_lagna.lord,
                points
                    .drekkana22_from_moon
                    .map_or_else(|| "-".to_string(), |d| format!("{:?}", d.lord))
            ),
        ),
        ("Sarvatobhadra transit vedha", or_none(&vedha)),
        ("Kota chakra transits", kota.join(", ")),
    ]
}

fn or_none(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items.join(", ")
    }
}

/// `; Legacy 3, Lunar 2, ...` in order of first appearance.
fn category_counts(res: &VedicAnalysisOutput) -> String {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for yoga in &res.report.yogas {
        let category = format!("{:?}", yoga.category);
        match counts.iter_mut().find(|(name, _)| *name == category) {
            Some((_, count)) => *count += 1,
            None => counts.push((category, 1)),
        }
    }
    if counts.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = counts
        .iter()
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    format!("; {}", parts.join(", "))
}

fn date(time: DateTime<Utc>) -> String {
    time.format("%Y-%m-%d").to_string()
}

fn sign(rasi: u8) -> &'static str {
    zodiac_sign_name(usize::from(rasi.saturating_sub(1)))
}

/// One line per requested dasha with the period running at `now`.
fn write_dashas(t: &mut String, dashas: &VedicExtraDashas, now: DateTime<Utc>) -> Result<()> {
    for timeline in &dashas.conditional {
        let condition = if timeline.applies {
            ""
        } else {
            " (condition not met)"
        };
        write!(t, "{} dasha{condition}: ", timeline.system.id())?;
        let running = timeline
            .periods
            .iter()
            .find(|p| p.start_date <= now && now < p.end_date);
        match running {
            Some(md) => {
                write!(
                    t,
                    "{:?} ({} to {})",
                    md.planet,
                    date(md.start_date),
                    date(md.end_date)
                )?;
                if let Some(ad) = md
                    .sub_periods
                    .iter()
                    .find(|p| p.start_date <= now && now < p.end_date)
                {
                    write!(t, ", antardasha {:?}", ad.planet)?;
                }
                writeln!(t)?;
            }
            None => writeln!(t, "no period running")?,
        }
    }

    let sthira = dashas.sthira.as_ref().map(|d| ("sthira", &d.periods));
    let drig = dashas.drig.as_ref().map(|d| ("drig", d));
    let sudasa = dashas.sudasa.as_ref().map(|d| ("sudasa", &d.periods));
    let narayana = dashas.narayana.as_ref().map(|d| ("narayana", d));
    let shoola = dashas.shoola.as_ref().map(|d| ("shoola", d));
    for (name, periods) in [sthira, drig, sudasa, narayana, shoola]
        .into_iter()
        .flatten()
    {
        write_sign_dasha(t, name, periods, now)?;
    }

    if let Some(year) = &dashas.sudarshana {
        writeln!(
            t,
            "sudarshana dasha: year {} (house {}), lagna {} / moon {} / sun {}",
            year.completed_age + 1,
            year.house,
            sign(year.period.signs.lagna),
            sign(year.period.signs.moon),
            sign(year.period.signs.sun)
        )?;
    }
    Ok(())
}

fn write_sign_dasha(
    t: &mut String,
    name: &str,
    periods: &[RasiDashaPeriod],
    now: DateTime<Utc>,
) -> Result<()> {
    let Some(md) = periods
        .iter()
        .find(|p| p.start_time <= now && now < p.end_time)
    else {
        writeln!(t, "{name} dasha: no period running")?;
        return Ok(());
    };
    write!(
        t,
        "{name} dasha: {} ({} to {})",
        sign(md.rasi),
        date(md.start_time),
        date(md.end_time)
    )?;
    if let Some(ad) = md
        .sub_periods
        .iter()
        .find(|p| p.start_time <= now && now < p.end_time)
    {
        write!(t, ", antardasha {}", sign(ad.rasi))?;
    }
    writeln!(t)?;
    Ok(())
}

pub fn run(cmd: VedicCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
