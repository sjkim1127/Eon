//! `eon panchanga`: panchanga and muhurta windows of one day at a place.

use anyhow::{anyhow, Result};
use chrono::{DateTime, NaiveDate, Utc};
use clap::Args;
use eon_service::birth::parse_instant;
use eon_service::dto::{PanchangaInput, PanchangaOutput};
use eon_service::facade;
use std::fmt::Write as _;

use super::rise_set::date_of;
use super::{resolve_place, BirthArgs, EngineFormat, LunarCalendarArg, Rendered};

/// Birth data of the person Tarabala and Chandrabala are wanted for.
#[derive(Args, Debug, Clone, Default)]
pub struct NatalArgs {
    /// Natal birth datetime 'YYYY-MM-DD HH:MM', for Tarabala and Chandrabala
    #[arg(id = "natal_birth", long = "birth")]
    pub birth: Option<String>,

    /// Birth city (resolves latitude, longitude and timezone)
    #[arg(id = "natal_city", long = "birth-city", requires = "natal_birth")]
    pub city: Option<String>,

    #[arg(
        id = "natal_lat",
        long = "birth-lat",
        allow_negative_numbers = true,
        requires = "natal_birth"
    )]
    pub lat: Option<f64>,

    #[arg(
        id = "natal_lon",
        long = "birth-lon",
        allow_negative_numbers = true,
        requires = "natal_birth"
    )]
    pub lon: Option<f64>,

    #[arg(id = "natal_tz", long = "birth-tz", requires = "natal_birth")]
    pub tz: Option<String>,

    /// Whether the birth date is Lunar calendar
    #[arg(id = "natal_lunar", long = "lunar", requires = "natal_birth")]
    pub lunar: bool,

    /// Whether the lunar birth month is a leap month
    #[arg(id = "natal_leap", long = "leap", requires = "natal_birth")]
    pub leap: bool,

    /// The birth date is a proleptic Julian calendar date; --date and --at stay Gregorian
    #[arg(
        id = "natal_julian",
        long = "julian",
        requires = "natal_birth",
        conflicts_with = "natal_lunar"
    )]
    pub julian: bool,

    /// Lunar calendar for --lunar input: korean (UTC+9) or chinese (Beijing)
    #[arg(
        id = "natal_lunar_calendar",
        long = "lunar-calendar",
        value_enum,
        default_value = "korean"
    )]
    pub lunar_calendar: LunarCalendarArg,
}

#[derive(Args, Debug)]
pub struct PanchangaCommand {
    /// Civil date 'YYYY-MM-DD' at the place (default: today in the timezone)
    #[arg(long, conflicts_with = "at")]
    pub date: Option<String>,

    /// Instant whose panchanga day is wanted: 'YYYY-MM-DD[ HH:MM]' in the
    /// timezone, or RFC 3339
    #[arg(long)]
    pub at: Option<String>,

    /// Place name, in English or Korean; resolves latitude, longitude and timezone
    #[arg(short, long)]
    pub city: Option<String>,

    /// Latitude (default: 37.5665 for Seoul, or resolved from --city)
    #[arg(long, allow_negative_numbers = true)]
    pub lat: Option<f64>,

    /// Longitude (default: 126.9780 for Seoul, or resolved from --city)
    #[arg(long, allow_negative_numbers = true)]
    pub lon: Option<f64>,

    /// IANA timezone (default: from --city, else the nearest city to --lat/--lon, else Asia/Seoul)
    #[arg(long)]
    pub tz: Option<String>,

    /// Lahiri (default), FaganBradley, Raman or Krishnamurti
    #[arg(long, value_parser = ["Lahiri", "FaganBradley", "Raman", "Krishnamurti"], ignore_case = true)]
    pub ayanamsa: Option<String>,

    /// panchanga (default: Sun upper limb, Moon centre), almanac or hindu
    #[arg(long, value_parser = ["panchanga", "almanac", "hindu"])]
    pub rise_convention: Option<String>,

    #[command(flatten)]
    pub natal: NatalArgs,

    /// Natal Moon nakshatra (1 to 27), instead of --birth
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=27), conflicts_with = "natal_birth")]
    pub janma_nakshatra: Option<u8>,

    /// Natal Moon rasi (1 = Aries to 12), instead of --birth
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=12), conflicts_with = "natal_birth")]
    pub janma_rasi: Option<u8>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// The natal Moon from `--janma-*` or from `--birth`.
fn janma(cmd: &PanchangaCommand) -> Result<(Option<u8>, Option<u8>)> {
    let natal = &cmd.natal;
    let Some(birth) = &natal.birth else {
        if natal.city.is_some() || natal.lat.is_some() || natal.lon.is_some() || natal.tz.is_some()
        {
            return Err(anyhow!("Birth place arguments need 'birth'"));
        }
        if natal.lunar || natal.leap || natal.julian {
            return Err(anyhow!("Birth calendar arguments need 'birth'"));
        }
        return Ok((cmd.janma_nakshatra, cmd.janma_rasi));
    };
    if cmd.janma_nakshatra.is_some() || cmd.janma_rasi.is_some() {
        return Err(anyhow!("Use either 'birth' or 'janma_*', not both"));
    }
    let input = BirthArgs {
        birth: birth.clone(),
        gender: "m".to_string(),
        city: natal.city.clone(),
        lat: natal.lat,
        lon: natal.lon,
        tz: natal.tz.clone(),
        lunar: natal.lunar,
        leap: natal.leap,
        julian: natal.julian,
        lunar_calendar: natal.lunar_calendar,
        name: None,
    }
    .to_analysis_input()?;
    let (nakshatra, rasi) = facade::natal_moon(&input, cmd.ayanamsa.as_deref())?;
    Ok((Some(nakshatra), Some(rasi)))
}

pub fn execute(cmd: &PanchangaCommand) -> Result<Rendered> {
    if cmd.date.is_some() && cmd.at.is_some() {
        return Err(anyhow!("Use either 'date' or 'at', not both"));
    }
    let place = resolve_place(cmd.city.as_deref(), cmd.lat, cmd.lon, cmd.tz.as_deref())?;
    for note in &place.notes {
        eprintln!("note: {note}");
    }
    let at = cmd
        .at
        .as_deref()
        .map(|text| parse_instant(text, &place.tz))
        .transpose()?;
    let date = match (&cmd.date, at) {
        (Some(text), _) => date_of(text)?,
        (None, Some(at)) => facade::local_date_at(at, &place.tz)?,
        // Host boundary: without --date or --at the day is today.
        (None, None) => facade::local_date_at(Utc::now(), &place.tz)?,
    };
    let (nakshatra, rasi) = janma(cmd)?;
    let mut input =
        PanchangaInput::new(date, place.tz, place.lat, place.lon).with_janma(nakshatra, rasi);
    input.city = place.city;
    input.at = at;
    input.ayanamsa.clone_from(&cmd.ayanamsa);
    input.rise_convention.clone_from(&cmd.rise_convention);
    let res = facade::analyze_panchanga(input)?;
    let text = render_text(&res)?;
    Rendered::new(&res, text)
}

/// Local clock times, marked with the day offset from the panchanga date.
struct Clock<'a> {
    timezone: &'a str,
    date: NaiveDate,
}

impl Clock<'_> {
    fn at(&self, instant: DateTime<Utc>) -> Result<String> {
        let local = facade::local_time_at(instant, self.timezone)?;
        let days = (local.date_naive() - self.date).num_days();
        let mark = if days == 0 {
            String::new()
        } else {
            format!("{days:+}")
        };
        Ok(format!("{}{mark}", local.format("%H:%M")))
    }

    fn span(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<String> {
        Ok(format!("{}-{}", self.at(start)?, self.at(end)?))
    }
}

/// `values`, comma separated, or `-` when there is none.
fn list(values: Vec<String>) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(", ")
    }
}

fn render_text(res: &PanchangaOutput) -> Result<String> {
    let clock = Clock {
        timezone: &res.timezone,
        date: res.date,
    };
    let (day, m) = (&res.day, &res.muhurta);
    let mut t = String::new();

    writeln!(
        t,
        "== Panchanga: {} {} ({}) ==",
        res.date, day.vara, res.timezone
    )?;
    let place = res
        .city
        .as_deref()
        .map(|c| format!("{c}, "))
        .unwrap_or_default();
    writeln!(
        t,
        "Place: {place}{:.4}, {:.4}   ayanamsa: {}   rise: {}",
        res.lat, res.lon, res.ayanamsa, res.rise_convention
    )?;
    let optional = |instant: Option<DateTime<Utc>>| -> Result<String> {
        instant.map_or_else(|| Ok("-".to_string()), |i| clock.at(i))
    };
    writeln!(
        t,
        "Sun   rise {}   set {}   next rise {}",
        clock.at(day.sunrise)?,
        clock.at(day.sunset)?,
        clock.at(day.next_sunrise)?
    )?;
    writeln!(
        t,
        "Moon  rise {}   set {}",
        optional(day.moonrise)?,
        optional(day.moonset)?
    )?;

    for (label, elements) in [
        ("Tithi", &day.tithis),
        ("Nakshatra", &day.nakshatras),
        ("Yoga", &day.yogas),
        ("Karana", &day.karanas),
    ] {
        let mut items = Vec::new();
        for e in elements {
            items.push(format!("{} until {}", e.name, clock.at(e.span.end)?));
        }
        writeln!(t, "{label:<11}{}", list(items))?;
    }

    let month = &day.lunar_month;
    let adhika = |a: bool| if a { "Adhika " } else { "" };
    writeln!(
        t,
        "Month      {}{} (amanta), {}{} (purnimanta), {:?} paksha",
        adhika(month.amanta.adhika),
        month.amanta.name,
        adhika(month.purnimanta.adhika),
        month.purnimanta.name,
        month.paksha
    )?;
    let s = &day.samvatsara;
    writeln!(
        t,
        "Year       Shaka {}, Vikram {}",
        s.shaka_year, s.vikram_year
    )?;
    let until = s
        .barhaspatya_ends
        .map(|ends| -> Result<String> {
            let local = facade::local_time_at(ends, &res.timezone)?;
            Ok(format!(" until {}", local.format("%Y-%m-%d %H:%M")))
        })
        .transpose()?
        .unwrap_or_default();
    writeln!(
        t,
        "Samvatsara {} (southern), {} (northern), {} (barhaspatya{until})",
        s.southern.name, s.northern.name, s.barhaspatya.name
    )?;
    writeln!(
        t,
        "Ritu       {} (solar), {} (lunar)",
        day.ritu_solar, day.ritu_lunar
    )?;
    writeln!(
        t,
        "Ayana      {} (solar), {} (sidereal)",
        day.ayana_solar, day.ayana_sidereal
    )?;

    writeln!(t, "-- Muhurta --")?;
    let mut line = |label: &str, value: String| writeln!(t, "{label:<15}{value}");
    line("Brahma", clock.span(m.brahma.start, m.brahma.end)?)?;
    let note = if m.abhijit.observed {
        ""
    } else {
        " (not used on Wednesday)"
    };
    line(
        "Abhijit",
        format!(
            "{}{note}",
            clock.span(m.abhijit.span.start, m.abhijit.span.end)?
        ),
    )?;
    for (label, span) in [
        ("Rahu Kalam", &m.rahu_kalam),
        ("Yamaganda", &m.yamaganda),
        ("Gulika", &m.gulika),
    ] {
        line(label, clock.span(span.start, span.end)?)?;
    }
    let mut spans = Vec::new();
    for span in &m.durmuhurta {
        spans.push(clock.span(span.start, span.end)?);
    }
    line("Durmuhurta", list(spans))?;
    for (label, windows) in [("Varjya", &m.varjya), ("Amrit Kala", &m.amrit_kala)] {
        let mut spans = Vec::new();
        for w in windows {
            spans.push(clock.span(w.span.start, w.span.end)?);
        }
        line(label, list(spans))?;
    }
    let mut periods = Vec::new();
    for p in &m.panchaka {
        let kind = p.kind.map(|k| format!(" {k:?}")).unwrap_or_default();
        periods.push(format!("{}{kind}", clock.span(p.span.start, p.span.end)?));
    }
    line("Panchaka", list(periods))?;

    writeln!(
        t,
        "-- Choghadiya (start, * Kaal Vela, + Vaar Vela, ! Kaal Ratri) --"
    )?;
    for night in [false, true] {
        let mut slots = Vec::new();
        for c in m.choghadiya.iter().filter(|c| c.night == night) {
            let mut flags = String::new();
            for (set, mark) in [(c.kaal_vela, '*'), (c.vaar_vela, '+'), (c.kaal_ratri, '!')] {
                if set {
                    flags.push(mark);
                }
            }
            slots.push(format!(
                "{} {}{flags}",
                clock.at(c.span.start)?,
                c.kind.name()
            ));
        }
        let label = if night { "Night" } else { "Day" };
        writeln!(t, "{label:<6}{}", list(slots))?;
    }
    writeln!(t, "-- Hora (start) --")?;
    for night in [false, true] {
        let mut slots = Vec::new();
        for h in m.hora.iter().filter(|h| h.night == night) {
            slots.push(format!("{} {:?}", clock.at(h.span.start)?, h.lord));
        }
        let label = if night { "Night" } else { "Day" };
        writeln!(t, "{label:<6}{}", list(slots))?;
    }

    writeln!(t, "-- Panchaka Rahita --")?;
    match &m.panchaka_rahita {
        None => writeln!(t, "not defined at this latitude")?,
        Some(slots) => {
            for slot in slots {
                writeln!(
                    t,
                    "{:<17}{:?}",
                    clock.span(slot.span.start, slot.span.end)?,
                    slot.kind
                )?;
            }
        }
    }

    if !m.tarabala.is_empty() {
        writeln!(t, "-- Tarabala --")?;
        for s in &m.tarabala {
            let verdict = if s.favourable {
                "favourable"
            } else {
                "unfavourable"
            };
            writeln!(
                t,
                "{:<17}{:?}, {verdict}",
                clock.span(s.span.start, s.span.end)?,
                s.tara
            )?;
        }
    }
    if !m.chandrabala.is_empty() {
        writeln!(t, "-- Chandrabala --")?;
        for s in &m.chandrabala {
            let verdict = match (s.ashtama, s.favourable) {
                (true, _) => "ashtama",
                (false, true) => "favourable",
                (false, false) => "unfavourable",
            };
            writeln!(
                t,
                "{:<17}house {}, {verdict}",
                clock.span(s.span.start, s.span.end)?,
                s.house
            )?;
        }
    }
    Ok(t)
}

pub fn run(cmd: PanchangaCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command() -> PanchangaCommand {
        PanchangaCommand {
            date: Some("2024-05-15".to_string()),
            at: None,
            city: None,
            lat: Some(28.63576),
            lon: Some(77.22445),
            tz: Some("Asia/Kolkata".to_string()),
            ayanamsa: None,
            rise_convention: None,
            natal: NatalArgs::default(),
            janma_nakshatra: Some(10),
            janma_rasi: Some(5),
            format: EngineFormat::Text,
        }
    }

    #[test]
    fn text_shows_local_times_and_marks_the_next_date() {
        let text = execute(&command())
            .unwrap()
            .render(EngineFormat::Text)
            .unwrap();
        for part in [
            "== Panchanga: 2024-05-15 Wednesday (Asia/Kolkata) ==",
            "Sun   rise 05:30   set 19:05   next rise 05:29+1",
            "Tithi      Ashtami until 06:23+1",
            "Nakshatra  Ashlesha until 15:25, Magha until 18:14+1",
            "(not used on Wednesday)",
            "-- Tarabala --",
            "-- Chandrabala --",
        ] {
            assert!(text.contains(part), "missing {part:?} in:\n{text}");
        }
    }

    #[test]
    fn natal_birth_is_read_in_its_calendar() {
        let text = |birth: &str, julian: bool| {
            let mut cmd = command();
            (cmd.janma_nakshatra, cmd.janma_rasi) = (None, None);
            cmd.natal.birth = Some(birth.to_string());
            cmd.natal.julian = julian;
            execute(&cmd).unwrap().render(EngineFormat::Text).unwrap()
        };
        assert_eq!(
            text("1990-05-02 10:30", true),
            text("1990-05-15 10:30", false)
        );

        let mut cmd = command();
        cmd.natal.julian = true;
        assert!(execute(&cmd).is_err(), "a calendar without a birth");
    }

    #[test]
    fn natal_arguments_are_exclusive() {
        let mut cmd = command();
        cmd.natal.birth = Some("1990-05-15 10:30".to_string());
        assert!(execute(&cmd).is_err());
        cmd.janma_nakshatra = None;
        cmd.janma_rasi = None;
        assert!(execute(&cmd).is_ok());
        cmd.natal.birth = Some("1990-05-15".to_string());
        assert!(execute(&cmd).is_err(), "unknown birth time");
        cmd.natal.birth = None;
        cmd.natal.city = Some("Busan".to_string());
        assert!(execute(&cmd).is_err());
    }
}
