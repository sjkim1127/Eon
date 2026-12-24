//! `eon rise-set`: Sun and Moon rise, set, meridian transit and twilight of one
//! local day.

use anyhow::{anyhow, Result};
use chrono::NaiveDate;
use clap::{Args, ValueEnum};
use eon_service::dto::{
    DiscReferenceDto, HorizonStatus, LocalInstant, LuminaryDay, SunMoonInput, SunMoonOutput,
    TwilightDay,
};
use eon_service::facade;
use std::fmt::Write as _;

use super::{parse_date, resolve_place, EngineFormat, Rendered};

/// `--disc` values.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DiscArg {
    /// Upper limb with 34' of refraction (almanac sunrise).
    #[default]
    UpperLimb,
    /// Centre of the disc, no refraction.
    #[value(alias = "center")]
    Centre,
}

#[derive(Args, Debug)]
pub struct RiseSetCommand {
    /// Local civil date 'YYYY-MM-DD' (default: today in the timezone). Years
    /// before 1 use astronomical numbering and need the '=' form: --date=-0500-06-15
    #[arg(long)]
    pub date: Option<String>,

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

    /// What rising and setting refer to: upper-limb or centre
    #[arg(long, value_enum, default_value = "upper-limb")]
    pub disc: DiscArg,

    /// Height of the observer above the visible horizon in metres (0 to 100000)
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub horizon_height: f64,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

pub(super) fn date_of(text: &str) -> Result<NaiveDate> {
    let invalid = || anyhow!("Invalid date '{text}'. Expected 'YYYY-MM-DD'");
    let (year, month, day) = parse_date(text.trim(), text).map_err(|_| invalid())?;
    NaiveDate::from_ymd_opt(year, month, day).ok_or_else(invalid)
}

pub fn execute(cmd: &RiseSetCommand) -> Result<Rendered> {
    let place = resolve_place(cmd.city.as_deref(), cmd.lat, cmd.lon, cmd.tz.as_deref())?;
    for note in &place.notes {
        eprintln!("note: {note}");
    }
    let date = match &cmd.date {
        Some(text) => date_of(text)?,
        // Host boundary: without --date the events are those of today.
        None => facade::local_date_at(chrono::Utc::now(), &place.tz)?,
    };
    let mut input = SunMoonInput::new(date, place.tz, place.lat, place.lon);
    input.disc = match cmd.disc {
        DiscArg::UpperLimb => DiscReferenceDto::UpperLimb,
        DiscArg::Centre => DiscReferenceDto::Centre,
    };
    input.horizon_height_m = cmd.horizon_height;
    let res = facade::analyze_sun_moon(input)?;
    let text = render_text(&res)?;
    Rendered::new(&res, text)
}

/// Local clock time of an instant, from its RFC 3339 form.
fn clock(instant: &LocalInstant) -> &str {
    instant
        .local
        .split_once('T')
        .and_then(|(_, time)| time.get(..8))
        .unwrap_or(&instant.local)
}

fn clocks(instants: &[LocalInstant]) -> String {
    if instants.is_empty() {
        return "-".to_string();
    }
    instants.iter().map(clock).collect::<Vec<_>>().join(", ")
}

/// The two ends of a day, or what replaces them when nothing was crossed.
fn events(status: HorizonStatus, first: String, last: String) -> (String, Option<String>) {
    match status {
        HorizonStatus::Crosses => (first, Some(last)),
        HorizonStatus::AlwaysAbove => ("up all day".to_string(), None),
        HorizonStatus::AlwaysBelow => ("down all day".to_string(), None),
    }
}

fn luminary_line(name: &str, day: &LuminaryDay) -> String {
    let transit = if day.transits.is_empty() {
        "-".to_string()
    } else {
        day.transits
            .iter()
            .map(|t| format!("{} ({:.1}°)", clock(&t.time), t.altitude_deg))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match events(day.status, clocks(&day.rises), clocks(&day.sets)) {
        (rise, Some(set)) => format!("{name:<6}rise {rise}   transit {transit}   set {set}"),
        (all_day, None) => format!("{name:<6}{all_day}   transit {transit}"),
    }
}

fn twilight_line(name: &str, day: &TwilightDay) -> String {
    match events(day.status, clocks(&day.dawns), clocks(&day.dusks)) {
        (dawn, Some(dusk)) => format!("{name:<14}dawn {dawn}   dusk {dusk}"),
        (all_day, None) => format!("{name:<14}{all_day}"),
    }
}

fn render_text(res: &SunMoonOutput) -> Result<String> {
    let mut t = String::new();
    writeln!(t, "== Sun and Moon: {} ({}) ==", res.date, res.timezone)?;
    let disc = match res.disc {
        DiscReferenceDto::UpperLimb => "upper limb",
        DiscReferenceDto::Centre => "centre",
    };
    write!(t, "Place: {:.4}, {:.4}   disc: {disc}", res.lat, res.lon)?;
    if res.horizon_height_m > 0.0 {
        write!(t, "   horizon height: {} m", res.horizon_height_m)?;
    }
    writeln!(t)?;
    writeln!(t, "{}", luminary_line("Sun", &res.sun))?;
    writeln!(t, "{}", luminary_line("Moon", &res.moon))?;
    writeln!(t, "{}", twilight_line("Civil", &res.civil_twilight))?;
    writeln!(t, "{}", twilight_line("Nautical", &res.nautical_twilight))?;
    writeln!(
        t,
        "{}",
        twilight_line("Astronomical", &res.astronomical_twilight)
    )?;
    Ok(t)
}

pub fn run(cmd: RiseSetCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eon_service::dto::MeridianTransit;

    fn at(local: &str) -> LocalInstant {
        LocalInstant {
            utc: chrono::DateTime::parse_from_rfc3339(local)
                .unwrap()
                .with_timezone(&chrono::Utc),
            local: local.to_string(),
        }
    }

    fn times(clocks: &[&str]) -> Vec<LocalInstant> {
        clocks
            .iter()
            .map(|c| at(&format!("2024-03-20T{c}+09:00")))
            .collect()
    }

    fn luminary(rise: &str, transit: &str, altitude_deg: f64, set: &str) -> LuminaryDay {
        LuminaryDay {
            rises: times(&[rise]),
            sets: times(&[set]),
            transits: vec![MeridianTransit {
                time: at(&format!("2024-03-20T{transit}+09:00")),
                altitude_deg,
            }],
            status: HorizonStatus::Crosses,
        }
    }

    fn twilight(dawn: &str, dusk: &str) -> TwilightDay {
        TwilightDay {
            dawns: times(&[dawn]),
            dusks: times(&[dusk]),
            status: HorizonStatus::Crosses,
        }
    }

    fn equinox() -> SunMoonOutput {
        SunMoonOutput {
            date: NaiveDate::from_ymd_opt(2024, 3, 20).unwrap(),
            timezone: "Asia/Seoul".to_string(),
            lat: 37.5665,
            lon: 126.978,
            horizon_height_m: 0.0,
            disc: DiscReferenceDto::UpperLimb,
            window_start: at("2024-03-20T00:00:00+09:00"),
            window_end: at("2024-03-21T00:00:00+09:00"),
            sun: luminary("06:35:39", "12:39:30", 52.441, "18:43:58"),
            moon: luminary("13:53:27", "21:27:13", 75.018, "04:17:54"),
            civil_twilight: twilight("06:09:35", "19:10:05"),
            nautical_twilight: twilight("05:39:07", "19:40:38"),
            astronomical_twilight: twilight("05:08:12", "20:11:37"),
        }
    }

    #[test]
    fn text_layout() {
        assert_eq!(
            render_text(&equinox()).unwrap(),
            "== Sun and Moon: 2024-03-20 (Asia/Seoul) ==\n\
             Place: 37.5665, 126.9780   disc: upper limb\n\
             Sun   rise 06:35:39   transit 12:39:30 (52.4°)   set 18:43:58\n\
             Moon  rise 13:53:27   transit 21:27:13 (75.0°)   set 04:17:54\n\
             Civil         dawn 06:09:35   dusk 19:10:05\n\
             Nautical      dawn 05:39:07   dusk 19:40:38\n\
             Astronomical  dawn 05:08:12   dusk 20:11:37\n"
        );
    }

    #[test]
    fn missing_events_and_polar_days_are_named() {
        let mut out = equinox();
        out.disc = DiscReferenceDto::Centre;
        out.horizon_height_m = 1000.0;
        out.sun.rises.clear();
        out.sun.sets.clear();
        out.sun.status = HorizonStatus::AlwaysAbove;
        out.moon.rises.clear();
        out.moon.transits.clear();
        out.civil_twilight = TwilightDay {
            dawns: Vec::new(),
            dusks: Vec::new(),
            status: HorizonStatus::AlwaysBelow,
        };
        out.nautical_twilight.dusks.clear();
        let text = render_text(&out).unwrap();
        for line in [
            "Place: 37.5665, 126.9780   disc: centre   horizon height: 1000 m",
            "Sun   up all day   transit 12:39:30 (52.4°)",
            "Moon  rise -   transit -   set 04:17:54",
            "Civil         down all day",
            "Nautical      dawn 05:39:07   dusk -",
        ] {
            assert!(
                text.lines().any(|l| l == line),
                "missing {line:?} in:\n{text}"
            );
        }
    }

    #[test]
    fn dates_parse_like_birth_dates() {
        let ymd = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert_eq!(date_of("2024-03-20").unwrap(), ymd(2024, 3, 20));
        assert_eq!(date_of("-0500-06-15").unwrap(), ymd(-500, 6, 15));
        assert_eq!(date_of("2024/3/5").unwrap(), ymd(2024, 3, 5));
        for bad in [
            "2024-03",
            "2024-02-30",
            "2024-13-01",
            "today",
            "2024-03-20 10:00",
            "",
        ] {
            assert!(date_of(bad).is_err(), "{bad:?}");
        }
    }
}
