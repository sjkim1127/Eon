use anyhow::{anyhow, Result};
use clap::{ArgGroup, Args};
use eon_service::dto::{BirthTimePrecision, WesternAnalysisInput, WesternSearchFilter};
use eon_service::facade;
use eon_western::{
    AccidentalDignity, DignityReception, WesternAspectData, WesternResult, SIGN_NAMES,
};
use std::fmt::Write as _;

use super::{group_by, BirthArgs, EngineFormat, Rendered};

#[derive(Args, Debug)]
#[command(group(
    ArgGroup::new("technique")
        .args(["progress_to", "transit_at", "solar_arc_to", "profection_at", "solar_return", "lunar_return_after", "search_transits", "search_eclipses", "planet_return", "relocate_city", "relocate_lat"])
        .multiple(false)
))]
pub struct WesternCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// House system: Placidus (default), Koch, WholeSign, Equal, Porphyry, Regiomontanus,
    /// Campanus, Alcabitius, Morinus, Topocentric
    #[arg(long, default_value = "Placidus")]
    pub house_system: String,

    /// Secondary progression (a day for a year) to this date: 'YYYY-MM-DD[ HH:MM]' in the
    /// birth timezone, or RFC 3339
    #[arg(long)]
    pub progress_to: Option<String>,

    /// Transits: the sky at this date over the natal chart
    #[arg(long)]
    pub transit_at: Option<String>,

    /// Solar arc directions to this date
    #[arg(long)]
    pub solar_arc_to: Option<String>,

    /// Annual profection (house and lord of the year) at this date
    #[arg(long)]
    pub profection_at: Option<String>,

    /// Solar return of this calendar year
    #[arg(long)]
    pub solar_return: Option<i32>,

    /// First lunar return on or after this date
    #[arg(long)]
    pub lunar_return_after: Option<String>,

    /// Zodiac: tropical (default) or sidereal; applies to every technique
    #[arg(long)]
    pub zodiac: Option<String>,

    /// Ayanamsa of the sidereal zodiac: FaganBradley (default), Lahiri, Raman, Krishnamurti
    #[arg(long, requires = "zodiac")]
    pub ayanamsa: Option<String>,

    /// Exact transit hits from this date to --until, with retrograde pass numbers
    #[arg(long, value_name = "FROM")]
    pub search_transits: Option<String>,

    /// Solar and lunar eclipses from this date to --until, with natal contacts
    #[arg(long, value_name = "FROM")]
    pub search_eclipses: Option<String>,

    /// End of the search range (exclusive)
    #[arg(long, value_name = "TO")]
    pub until: Option<String>,

    /// Transiting bodies, comma-separated (default Mars to Pluto; 'all' is every body but the
    /// Moon)
    #[arg(long)]
    pub bodies: Option<String>,

    /// Natal points, comma-separated (default every planet, ASC and MC)
    #[arg(long)]
    pub points: Option<String>,

    /// Aspects of a transit search, comma-separated (default the five major ones)
    #[arg(long)]
    pub aspects: Option<String>,

    /// Orb of an eclipse conjunction or opposition to a natal point, 0-10 degrees (default 3;
    /// an Eon convention, not a classical rule)
    #[arg(long, value_name = "DEG")]
    pub eclipse_orb: Option<f64>,

    /// Return of this planet: mercury, venus, mars, jupiter, saturn, chiron
    #[arg(long)]
    pub planet_return: Option<String>,

    /// First planet return pass at or after this date (default the birth)
    #[arg(long)]
    pub return_after: Option<String>,

    /// Cast the return chart for this city instead of the birthplace (relocated return)
    #[arg(long)]
    pub return_city: Option<String>,

    /// Relocated natal chart: the birth instant cast for this city
    #[arg(long, value_name = "CITY")]
    pub relocate_city: Option<String>,

    /// Relocated natal chart: latitude in degrees north (with --relocate-lon)
    #[arg(
        long,
        value_name = "DEG",
        requires = "relocate_lon",
        allow_negative_numbers = true
    )]
    pub relocate_lat: Option<f64>,

    /// Relocated natal chart: longitude in degrees east (with --relocate-lat)
    #[arg(
        long,
        value_name = "DEG",
        requires = "relocate_lat",
        allow_negative_numbers = true
    )]
    pub relocate_lon: Option<f64>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

fn sign(index: usize) -> &'static str {
    SIGN_NAMES[index % 12]
}

fn aspect_lines(t: &mut String, aspects: &[WesternAspectData], limit: usize) -> Result<()> {
    for a in aspects.iter().take(limit) {
        writeln!(
            t,
            "- {} {:?} {} (orb {:.2}°, {:?})",
            a.body_a_name, a.aspect_type, a.body_b_name, a.orb, a.dynamics
        )?;
    }
    if aspects.len() > limit {
        writeln!(
            t,
            "  ... {} more (use --format json)",
            aspects.len() - limit
        )?;
    }
    Ok(())
}

/// The major aspects grouped by kind, tightest first.
pub(crate) fn major_aspects(aspects: &[WesternAspectData]) -> String {
    let mut major: Vec<&WesternAspectData> = aspects.iter().filter(|a| a.is_major).collect();
    major.sort_by(|a, b| a.orb.total_cmp(&b.orb));
    if major.is_empty() {
        return "none".to_string();
    }
    let groups: Vec<String> = group_by(major, |a| format!("{:?}", a.aspect_type))
        .into_iter()
        .map(|(kind, group)| {
            let pairs: Vec<String> = group
                .iter()
                .map(|a| format!("{}-{} {:.2}", a.body_a_name, a.body_b_name, a.orb))
                .collect();
            format!("{kind}: {}", pairs.join(", "))
        })
        .collect();
    format!("(bodies and orb°) {}", groups.join(" | "))
}

/// Every body's sign, degree and house in one line.
pub(crate) fn planet_summary(r: &WesternResult) -> String {
    r.planets
        .iter()
        .map(|p| {
            format!(
                "{} {} {:05.2}° H{}{}",
                p.name,
                sign(p.sign_index),
                p.degree_in_sign,
                p.house_number,
                if p.is_retrograde { " R" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The place of a relocated natal chart, if one was asked for.
fn relocation_target(cmd: &WesternCommand) -> Result<Option<(f64, f64)>> {
    match (&cmd.relocate_city, cmd.relocate_lat, cmd.relocate_lon) {
        (None, None, None) => Ok(None),
        (Some(name), None, None) => eon_core::resolve_city(name)
            .map(|c| Some((c.latitude, c.longitude)))
            .map_err(|e| anyhow!("Relocation city: {e}")),
        (None, Some(lat), Some(lon)) => Ok(Some((lat, lon))),
        _ => Err(anyhow!(
            "relocate with either a city, or both a latitude and a longitude"
        )),
    }
}

/// One line each of the accidental dignity scores and the receptions.
pub(crate) fn dignity_lines(
    dignities: &[AccidentalDignity],
    receptions: &[DignityReception],
) -> [(&'static str, String); 2] {
    let scores: Vec<String> = dignities
        .iter()
        .map(|d| format!("{} {:+}", d.planet_name, d.score))
        .collect();
    let pairs: Vec<String> = receptions
        .iter()
        .map(|x| {
            format!(
                "{} in {:?} of {}, {} in {:?} of {}",
                x.planet_a, x.a_in, x.planet_b, x.planet_b, x.b_in, x.planet_a
            )
        })
        .collect();
    [
        ("Accidental Dignities (Lilly)", scores.join(", ")),
        (
            "Receptions",
            if pairs.is_empty() {
                "none".to_string()
            } else {
                pairs.join("; ")
            },
        ),
    ]
}

/// The chart, accidental dignities and receptions as text.
fn chart_text(
    t: &mut String,
    r: &WesternResult,
    dignities: &[AccidentalDignity],
    receptions: &[DignityReception],
) -> Result<()> {
    writeln!(
        t,
        "Ascendant: {} {:05.2}° | Midheaven: {} {:05.2}°",
        sign((r.ascendant / 30.0) as usize),
        r.ascendant % 30.0,
        sign((r.midheaven / 30.0) as usize),
        r.midheaven % 30.0
    )?;
    for p in &r.planets {
        writeln!(
            t,
            "- {:<10}: {} {:05.2}° (House {})",
            p.name,
            sign(p.sign_index),
            p.degree_in_sign,
            p.house_number
        )?;
    }
    writeln!(t, "Major aspects: {}", major_aspects(&r.aspects))?;
    writeln!(t, "Accidental dignities (Lilly):")?;
    for d in dignities {
        let testimonies: Vec<String> = d
            .testimonies
            .iter()
            .map(|x| {
                let with = x
                    .with
                    .as_deref()
                    .map(|w| format!(" {w}"))
                    .unwrap_or_default();
                format!("{:?}{with} {:+}", x.condition, x.points)
            })
            .collect();
        writeln!(
            t,
            "- {:<8} {:+}: {}",
            d.planet_name,
            d.score,
            testimonies.join(", ")
        )?;
    }
    for x in receptions {
        writeln!(
            t,
            "Reception: {} in {:?} of {}, {} in {:?} of {}",
            x.planet_a, x.a_in, x.planet_b, x.planet_b, x.b_in, x.planet_a
        )?;
    }
    Ok(())
}

fn relocation(city: &Option<String>) -> Result<Option<(f64, f64)>> {
    match city {
        None => Ok(None),
        Some(name) => eon_core::resolve_city(name)
            .map(|c| Some((c.latitude, c.longitude)))
            .map_err(|e| anyhow!("Return city: {e}")),
    }
}

/// A comma-separated list option.
fn list(value: &Option<String>) -> Vec<String> {
    value
        .iter()
        .flat_map(|v| v.split(','))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect()
}

/// Refuses an option whose technique was not asked for, rather than ignoring it.
fn check_options(cmd: &WesternCommand) -> Result<()> {
    let transits = cmd.search_transits.is_some();
    let eclipses = cmd.search_eclipses.is_some();
    for (given, allowed, flag, needs) in [
        (cmd.bodies.is_some(), transits, "bodies", "search-transits"),
        (
            cmd.aspects.is_some(),
            transits,
            "aspects",
            "search-transits",
        ),
        (
            cmd.points.is_some(),
            transits || eclipses,
            "points",
            "search-transits or search-eclipses",
        ),
        (
            cmd.until.is_some(),
            transits || eclipses,
            "until",
            "search-transits or search-eclipses",
        ),
        (
            cmd.eclipse_orb.is_some(),
            eclipses,
            "eclipse-orb",
            "search-eclipses",
        ),
        (
            cmd.return_after.is_some(),
            cmd.planet_return.is_some(),
            "return-after",
            "planet-return",
        ),
        (
            cmd.return_city.is_some(),
            cmd.solar_return.is_some()
                || cmd.lunar_return_after.is_some()
                || cmd.planet_return.is_some(),
            "return-city",
            "solar-return, lunar-return-after or planet-return",
        ),
    ] {
        if given && !allowed {
            return Err(anyhow!("--{flag} needs --{needs}"));
        }
    }
    for (value, flag) in [
        (&cmd.bodies, "bodies"),
        (&cmd.aspects, "aspects"),
        (&cmd.points, "points"),
    ] {
        if value.is_some() && list(value).is_empty() {
            return Err(anyhow!("--{flag} needs at least one name"));
        }
    }
    if (transits || eclipses) && cmd.until.is_none() {
        return Err(anyhow!("a search needs --until"));
    }
    Ok(())
}

fn zodiac_line(t: &mut String, cmd: &WesternCommand) -> Result<()> {
    if cmd
        .zodiac
        .as_deref()
        .is_some_and(|z| z.trim().eq_ignore_ascii_case("sidereal"))
    {
        writeln!(
            t,
            "Zodiac: sidereal ({} ayanamsa)",
            cmd.ayanamsa.as_deref().unwrap_or("FaganBradley")
        )?;
    }
    Ok(())
}

fn minute(time: chrono::DateTime<chrono::Utc>) -> String {
    time.format("%Y-%m-%dT%H:%MZ").to_string()
}

fn search_transits(
    cmd: &WesternCommand,
    west_in: WesternAnalysisInput,
    from: chrono::DateTime<chrono::Utc>,
    to: chrono::DateTime<chrono::Utc>,
) -> Result<Rendered> {
    let filter = WesternSearchFilter {
        bodies: list(&cmd.bodies),
        points: list(&cmd.points),
        aspects: list(&cmd.aspects),
    };
    let res = facade::analyze_western_transit_search(west_in, from, to, filter)?;

    let mut t = String::new();
    writeln!(
        t,
        "== Western: Transit Search {} to {} ==",
        minute(from),
        minute(to)
    )?;
    zodiac_line(&mut t, cmd)?;
    for h in &res.result.hits {
        writeln!(
            t,
            "{}  {} {} Natal {}  {} {:05.2}  {}  pass {}/{}{}",
            minute(h.time),
            h.body,
            format!("{:?}", h.aspect).to_lowercase(),
            h.natal_point,
            sign((h.transit_longitude / 30.0) as usize),
            h.transit_longitude % 30.0,
            if h.retrograde { "R" } else { "D" },
            h.pass,
            h.passes,
            if h.series_complete {
                ""
            } else {
                " (series may be incomplete)"
            }
        )?;
    }
    writeln!(t, "Hits: {}", res.result.hits.len())?;
    for note in &res.result.notes {
        writeln!(t, "Note: {note}")?;
    }
    for skipped in &res.result.skipped {
        writeln!(t, "Skipped: {skipped}")?;
    }
    Rendered::new(&res, t)
}

fn search_eclipses(
    cmd: &WesternCommand,
    west_in: WesternAnalysisInput,
    from: chrono::DateTime<chrono::Utc>,
    to: chrono::DateTime<chrono::Utc>,
) -> Result<Rendered> {
    let res =
        facade::analyze_western_eclipses(west_in, from, to, cmd.eclipse_orb, list(&cmd.points))?;

    let mut t = String::new();
    writeln!(
        t,
        "== Western: Eclipses {} to {} ==",
        minute(from),
        minute(to)
    )?;
    zodiac_line(&mut t, cmd)?;
    if res.meta.precision == BirthTimePrecision::UnknownTimeNoonProxy {
        writeln!(t, "Birth time unknown: no natal contacts")?;
    }
    for hit in &res.result {
        let contacts: Vec<String> = hit
            .natal_contacts
            .iter()
            .map(|c| {
                format!(
                    "{} {} (orb {:.2})",
                    format!("{:?}", c.aspect).to_lowercase(),
                    c.natal_point,
                    c.orb
                )
            })
            .collect();
        let line = format!(
            "{}  {:?}  {} {:05.2}  {}",
            minute(hit.eclipse.maximum),
            hit.eclipse.eclipse_type,
            sign(hit.sign_index),
            hit.degree_in_sign,
            contacts.join(", ")
        );
        writeln!(t, "{}", line.trim_end())?;
    }
    writeln!(t, "Eclipses: {}", res.result.len())?;
    Rendered::new(&res, t)
}

pub fn execute(cmd: &WesternCommand) -> Result<Rendered> {
    Ok(compute(cmd)?.warned(cmd.birth.time_warnings()))
}

fn compute(cmd: &WesternCommand) -> Result<Rendered> {
    check_options(cmd)?;
    let input = cmd.birth.to_analysis_input()?;
    let west_in = WesternAnalysisInput::new(input.clone(), cmd.house_system.clone())
        .with_zodiac(cmd.zodiac.clone(), cmd.ayanamsa.clone());
    let when = |text: &str| eon_service::birth::parse_instant(text, &input.timezone);

    if let Some(from) = &cmd.search_transits {
        let to = when(cmd.until.as_deref().unwrap_or_default())?;
        return search_transits(cmd, west_in, when(from)?, to);
    }

    if let Some(from) = &cmd.search_eclipses {
        let to = when(cmd.until.as_deref().unwrap_or_default())?;
        return search_eclipses(cmd, west_in, when(from)?, to);
    }

    if let Some((lat, lon)) = relocation_target(cmd)? {
        let res = facade::analyze_western_relocation(west_in, lat, lon)?;

        let mut t = String::new();
        writeln!(t, "== Western: Relocated Chart at {lat:.4}, {lon:.4} ==")?;
        zodiac_line(&mut t, cmd)?;
        chart_text(
            &mut t,
            &res.result,
            &res.accidental_dignities,
            &res.receptions,
        )?;
        return Rendered::new(&res, t);
    }

    if let Some(target) = &cmd.progress_to {
        let res = facade::analyze_western_progression(west_in, when(target)?)?;

        let mut t = String::new();
        writeln!(t, "== Western: Secondary Progression to {target} ==")?;
        zodiac_line(&mut t, cmd)?;
        writeln!(
            t,
            "Progressed age: {:.2} years",
            res.result.progressed_age_years
        )?;
        for p in &res.result.progressed_chart.planets {
            writeln!(
                t,
                "- {:<10}: {} {:05.2}° (House {})",
                p.name,
                sign(p.sign_index),
                p.degree_in_sign,
                p.house_number
            )?;
        }
        writeln!(
            t,
            "Progressed-to-natal aspects: {}",
            res.result.active_transit_aspects.len()
        )?;
        aspect_lines(&mut t, &res.result.active_transit_aspects, 10)?;
        return Rendered::new(&res, t);
    }

    if let Some(target) = &cmd.transit_at {
        let res = facade::analyze_western_transit(west_in, when(target)?)?;

        let mut t = String::new();
        writeln!(t, "== Western: Transits at {target} ==")?;
        zodiac_line(&mut t, cmd)?;
        for p in &res.result.planets {
            writeln!(
                t,
                "- {:<10}: {} {:05.2}°{} -> natal house {}",
                p.name,
                sign(p.sign_index),
                p.degree_in_sign,
                if p.is_retrograde { " R" } else { "" },
                p.natal_house
            )?;
        }
        writeln!(t, "Transit-to-natal aspects: {}", res.result.aspects.len())?;
        aspect_lines(&mut t, &res.result.aspects, 15)?;
        return Rendered::new(&res, t);
    }

    if let Some(target) = &cmd.solar_arc_to {
        let res = facade::analyze_western_solar_arc(west_in, when(target)?)?;

        let mut t = String::new();
        writeln!(t, "== Western: Solar Arc Directions to {target} ==")?;
        zodiac_line(&mut t, cmd)?;
        writeln!(
            t,
            "Age {:.2} | solar arc {:.2}°",
            res.result.age_years, res.result.arc_degrees
        )?;
        for d in &res.result.directed {
            writeln!(
                t,
                "- {:<10}: {} {:05.2}°",
                d.name,
                sign(d.sign_index),
                d.degree_in_sign
            )?;
        }
        writeln!(t, "Directed-to-natal aspects: {}", res.result.aspects.len())?;
        aspect_lines(&mut t, &res.result.aspects, 12)?;
        return Rendered::new(&res, t);
    }

    if let Some(target) = &cmd.profection_at {
        let res = facade::analyze_western_profection(west_in, when(target)?)?;
        let r = &res.result;

        let mut t = String::new();
        writeln!(t, "== Western: Annual Profection at {target} ==")?;
        zodiac_line(&mut t, cmd)?;
        writeln!(
            t,
            "Age {} -> profected house {} ({})",
            r.age,
            r.profected_house,
            sign(r.profected_sign_index)
        )?;
        writeln!(
            t,
            "Lord of the year: {} (natal {} in house {})",
            r.year_lord,
            sign(r.year_lord_natal_sign_index),
            r.year_lord_natal_house
        )?;
        if r.planets_in_profected_house.is_empty() {
            writeln!(t, "Natal planets in that house: none")?;
        } else {
            writeln!(
                t,
                "Natal planets in that house: {}",
                r.planets_in_profected_house.join(", ")
            )?;
        }
        return Rendered::new(&res, t);
    }

    let returns = if let Some(year) = cmd.solar_return {
        Some((
            format!("Solar Return {year}"),
            facade::analyze_western_solar_return(
                west_in.clone(),
                year,
                relocation(&cmd.return_city)?,
            )?,
        ))
    } else if let Some(after) = &cmd.lunar_return_after {
        Some((
            format!("Lunar Return after {after}"),
            facade::analyze_western_lunar_return(
                west_in.clone(),
                when(after)?,
                relocation(&cmd.return_city)?,
            )?,
        ))
    } else if let Some(planet) = &cmd.planet_return {
        let after = cmd.return_after.as_deref().map(when).transpose()?;
        let res = facade::analyze_western_planet_return(
            west_in.clone(),
            planet,
            after,
            relocation(&cmd.return_city)?,
        )?;
        Some((format!("{:?} Return", res.result.kind), res))
    } else {
        None
    };
    if let Some((title, res)) = returns {
        let chart = &res.result.return_chart;
        let mut t = String::new();
        writeln!(t, "== Western: {title} ==")?;
        zodiac_line(&mut t, cmd)?;
        writeln!(
            t,
            "Exact time (UTC): {}",
            res.result.exact_time.to_rfc3339()
        )?;
        if let Some(pass) = res.result.pass {
            writeln!(t, "Pass {pass} of {}", res.result.passes.len())?;
            for p in &res.result.passes {
                writeln!(
                    t,
                    "  {}  {}",
                    minute(p.time),
                    if p.retrograde { "R" } else { "D" }
                )?;
            }
        }
        writeln!(
            t,
            "Ascendant: {} {:05.2}° | Midheaven: {} {:05.2}°",
            sign((chart.ascendant / 30.0) as usize),
            chart.ascendant % 30.0,
            sign((chart.midheaven / 30.0) as usize),
            chart.midheaven % 30.0
        )?;
        for p in &chart.planets {
            writeln!(
                t,
                "- {:<10}: {} {:05.2}° (House {})",
                p.name,
                sign(p.sign_index),
                p.degree_in_sign,
                p.house_number
            )?;
        }
        writeln!(
            t,
            "Return-to-natal aspects: {}",
            res.result.aspects_to_natal.len()
        )?;
        aspect_lines(&mut t, &res.result.aspects_to_natal, 12)?;
        return Rendered::new(&res, t);
    }

    let res = facade::analyze_western(west_in)?;
    let r = &res.result;

    let mut t = String::new();
    writeln!(t, "== Western Astrology ==")?;
    zodiac_line(&mut t, cmd)?;
    chart_text(&mut t, r, &res.accidental_dignities, &res.receptions)?;
    writeln!(
        t,
        "Aspects: {} | Aspect Configurations: {}",
        r.aspects.len(),
        r.aspect_patterns.len()
    )?;
    if !r.mutual_receptions.is_empty() {
        let pairs: Vec<String> = r
            .mutual_receptions
            .iter()
            .map(|m| format!("{} <-> {}", m.planet_a, m.planet_b))
            .collect();
        writeln!(t, "Mutual receptions: {}", pairs.join(", "))?;
    }
    if !r.antiscia.is_empty() {
        writeln!(t, "Antiscia contacts: {}", r.antiscia.len())?;
        for c in r.antiscia.iter().take(5) {
            writeln!(
                t,
                "- {} {:?} {} (orb {:.2}°)",
                c.body_a, c.kind, c.body_b, c.orb
            )?;
        }
    }
    if !r.midpoints.is_empty() {
        writeln!(t, "Midpoint contacts: {}", r.midpoints.len())?;
        for m in r.midpoints.iter().take(5) {
            writeln!(
                t,
                "- {} = {}/{} (orb {:.2}°)",
                m.contact_body, m.body_a, m.body_b, m.orb
            )?;
        }
    }

    Rendered::new(&res, t)
}

pub fn run(cmd: WesternCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
