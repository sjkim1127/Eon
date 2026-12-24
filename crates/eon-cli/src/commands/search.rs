//! `eon saju-search`, `eon zwds-search`, `eon city-search` and `eon calendar`.

use std::fmt::Write as _;

use anyhow::{anyhow, Result};
use chrono::NaiveDate;
use clap::Args;
use eon_service::dto::{
    CalendarInput, CitySearchInput, SajuSearchInput, ZwdsSearchInput, DEFAULT_SEARCH_LIMIT,
};
use eon_service::facade;

use super::{parse_date, resolve_place, EngineFormat, LunarCalendarArg, Rendered};

#[derive(Args, Debug)]
pub struct SajuSearchCommand {
    /// Year pillar: 甲子, 갑자 or JiaZi
    #[arg(long)]
    pub year: String,
    /// Month pillar
    #[arg(long)]
    pub month: String,
    /// Day pillar
    #[arg(long)]
    pub day: String,
    /// Hour pillar; without it the windows are whole days
    #[arg(long)]
    pub hour: Option<String>,
    /// First pillar year (the year of its 立春)
    #[arg(long, allow_negative_numbers = true)]
    pub from_year: i32,
    /// Last pillar year, at most 600 years from the first
    #[arg(long, allow_negative_numbers = true)]
    pub to_year: i32,
    /// Birth city (resolves latitude, longitude and timezone; default Seoul)
    #[arg(short, long)]
    pub city: Option<String>,
    #[arg(long, allow_negative_numbers = true)]
    pub lat: Option<f64>,
    #[arg(long, allow_negative_numbers = true)]
    pub lon: Option<f64>,
    /// IANA timezone
    #[arg(long)]
    pub tz: Option<String>,
    /// Keep 23:00-24:00 on the current day (夜子時)
    #[arg(long)]
    pub night_rat: bool,
    /// Add the equation of time to the true solar time correction
    #[arg(long)]
    pub eot: bool,
    /// Most windows returned (1 to 1000)
    #[arg(long, default_value_t = DEFAULT_SEARCH_LIMIT)]
    pub limit: usize,
    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

#[derive(Args, Debug)]
pub struct ZwdsSearchCommand {
    /// First Gregorian year of birth dates
    #[arg(long, allow_negative_numbers = true)]
    pub from_year: i32,
    /// Last year, at most 60 years from the first
    #[arg(long, allow_negative_numbers = true)]
    pub to_year: i32,
    /// 命宮 branch: 子..亥 or zi..hai
    #[arg(long)]
    pub soul_branch: Option<String>,
    /// 身宮 branch
    #[arg(long)]
    pub body_branch: Option<String>,
    /// 五行局: water2, wood3, metal4, earth5 or fire6
    #[arg(long)]
    pub bureau: Option<String>,
    /// Major star in the 命宮 (紫微 or ZiWei); repeat for several
    #[arg(long = "star")]
    pub stars: Vec<String>,
    /// IANA timezone of the civil times
    #[arg(long, default_value = "Asia/Seoul")]
    pub tz: String,
    /// Lunar calendar: korean (UTC+9) or chinese (Beijing)
    #[arg(long, value_enum, default_value = "korean")]
    pub lunar_calendar: LunarCalendarArg,
    /// Advance leap-month days 16..=30 to the next lunar month
    #[arg(long)]
    pub leap_month_split: bool,
    /// Read 23:00-23:59 with the next day's lunar date
    #[arg(long)]
    pub late_zi_day_shift: bool,
    /// Most slots returned (1 to 1000)
    #[arg(long, default_value_t = DEFAULT_SEARCH_LIMIT)]
    pub limit: usize,
    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

#[derive(Args, Debug)]
pub struct CitySearchCommand {
    /// Name or beginning of a name, English or Korean; 'name, country-or-region' narrows it
    pub query: String,
    /// Most places returned (1 to 100)
    #[arg(long, default_value_t = 10)]
    pub limit: usize,
    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

#[derive(Args, Debug)]
#[group(skip)]
pub struct CalendarCommand {
    /// Gregorian date 'YYYY-MM-DD' to convert to the lunar calendar
    #[arg(long, conflicts_with = "lunar", required_unless_present = "lunar")]
    pub solar: Option<String>,
    /// Lunar date 'YYYY-MM-DD' to convert to the Gregorian calendar
    #[arg(long)]
    pub lunar: Option<String>,
    /// The lunar month is the leap month
    #[arg(long, requires = "lunar")]
    pub leap: bool,
    /// Calendar rules: korean (UTC+9) or chinese (Beijing)
    #[arg(long, value_enum, default_value = "korean")]
    pub lunar_calendar: LunarCalendarArg,
    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

pub fn saju_search(cmd: &SajuSearchCommand) -> Result<Rendered> {
    let place = resolve_place(cmd.city.as_deref(), cmd.lat, cmd.lon, cmd.tz.as_deref())?;
    for note in &place.notes {
        eprintln!("note: {note}");
    }
    let mut input = SajuSearchInput::new(
        &cmd.year,
        &cmd.month,
        &cmd.day,
        cmd.from_year,
        cmd.to_year,
        place.tz,
        place.lat,
        place.lon,
    );
    input.hour = cmd.hour.clone();
    input.use_night_rat_hour = cmd.night_rat;
    input.use_equation_of_time = cmd.eot;
    input.limit = cmd.limit;
    let out = facade::search_saju(input)?;

    let mut t = String::new();
    writeln!(t, "== Saju reverse search ==")?;
    writeln!(
        t,
        "Pillars (year month day [hour]): {}",
        out.pillars.join(" ")
    )?;
    writeln!(
        t,
        "Pillar years {}..{} | {} ({:.4}, {:.4})",
        out.from_year, out.to_year, out.timezone, out.lat, out.lon
    )?;
    for w in &out.windows {
        writeln!(
            t,
            "- {} to {} ({} min, {} year)",
            w.start, w.end, w.minutes, w.pillar_year
        )?;
    }
    if out.windows.is_empty() {
        writeln!(t, "No birth time gives these pillars in this range.")?;
    }
    if out.truncated {
        writeln!(t, "(truncated at {} windows)", out.windows.len())?;
    }
    Rendered::new(&out, t)
}

pub fn zwds_search(cmd: &ZwdsSearchCommand) -> Result<Rendered> {
    let mut input = ZwdsSearchInput::new(cmd.from_year, cmd.to_year, &cmd.tz);
    input.soul_branch = cmd.soul_branch.clone();
    input.body_branch = cmd.body_branch.clone();
    input.bureau = cmd.bureau.clone();
    input.stars = cmd.stars.clone();
    input.lunar_calendar = cmd.lunar_calendar.into();
    input.leap_month_split = cmd.leap_month_split;
    input.late_zi_day_shift = cmd.late_zi_day_shift;
    input.limit = cmd.limit;
    let out = facade::search_zwds(input)?;

    let mut t = String::new();
    writeln!(t, "== Zi Wei Dou Shu reverse search ==")?;
    writeln!(
        t,
        "Birth years {}..{} | civil times in {}",
        out.from_year, out.to_year, out.timezone
    )?;
    for s in &out.slots {
        writeln!(
            t,
            "- {} to {} ({}時) lunar {}-{:02}-{:02}{} 命宮{} 身宮{} {:?}",
            s.civil_start,
            s.civil_end,
            s.hour_branch.hanja(),
            s.lunar.year,
            s.lunar.month,
            s.lunar.day,
            if s.lunar.leap_month { " (leap)" } else { "" },
            s.soul_branch.hanja(),
            s.body_branch.hanja(),
            s.bureau
        )?;
    }
    if out.slots.is_empty() {
        writeln!(t, "No slot has these features in this range.")?;
    }
    if out.truncated {
        writeln!(t, "(truncated at {} slots)", out.slots.len())?;
    }
    Rendered::new(&out, t)
}

pub fn city_search(cmd: &CitySearchCommand) -> Result<Rendered> {
    let mut input = CitySearchInput::new(&cmd.query);
    input.limit = cmd.limit;
    let out = facade::search_cities(input)?;

    let mut t = String::new();
    writeln!(t, "== City search: {} ==", out.query)?;
    for c in &out.cities {
        writeln!(
            t,
            "- {}, {}{}{} | {:.4}, {:.4} | {}",
            c.name,
            c.region,
            if c.region.is_empty() { "" } else { ", " },
            c.country_code,
            c.latitude,
            c.longitude,
            c.timezone
        )?;
    }
    if out.cities.is_empty() {
        writeln!(t, "No place matches.")?;
    }
    if out.truncated {
        writeln!(t, "(truncated at {} places)", out.cities.len())?;
    }
    Rendered::new(&out, t)
}

fn date_parts(text: &str) -> Result<(i32, u32, u32)> {
    parse_date(text.trim(), text)
        .map_err(|_| anyhow!("Invalid date '{text}'. Expected 'YYYY-MM-DD'"))
}

pub fn calendar(cmd: &CalendarCommand) -> Result<Rendered> {
    let standard = cmd.lunar_calendar.into();
    let input = match (&cmd.solar, &cmd.lunar) {
        (Some(text), None) => {
            if cmd.leap {
                return Err(anyhow!("'leap' needs a lunar date"));
            }
            let (y, m, d) = date_parts(text)?;
            let date = NaiveDate::from_ymd_opt(y, m, d)
                .ok_or_else(|| anyhow!("Invalid solar date '{text}'"))?;
            CalendarInput::solar(date, standard)
        }
        (None, Some(text)) => {
            let (y, m, d) = date_parts(text)?;
            CalendarInput::lunar(y, m, d, cmd.leap, standard)
        }
        _ => return Err(anyhow!("Give exactly one of 'solar' or 'lunar'")),
    };
    let out = facade::convert_calendar(input)?;

    let mut t = String::new();
    writeln!(t, "== Calendar ({:?} rules) ==", out.calendar)?;
    writeln!(t, "Solar: {} ({})", out.solar, out.weekday)?;
    let l = out.lunar;
    writeln!(
        t,
        "Lunar: {}-{:02}-{:02}{} (month of {} days)",
        l.year,
        l.month,
        l.day,
        if l.leap_month { " leap month" } else { "" },
        out.month_days
    )?;
    match out.leap_month_of_year {
        Some(m) => writeln!(t, "Lunar year {} has leap month {m}", l.year)?,
        None => writeln!(t, "Lunar year {} has no leap month", l.year)?,
    }
    writeln!(t, "Day pillar: {}", out.day_pillar)?;
    Rendered::new(&out, t)
}

pub fn run_saju_search(cmd: SajuSearchCommand) -> Result<()> {
    println!("{}", saju_search(&cmd)?.render(cmd.format)?);
    Ok(())
}

pub fn run_zwds_search(cmd: ZwdsSearchCommand) -> Result<()> {
    println!("{}", zwds_search(&cmd)?.render(cmd.format)?);
    Ok(())
}

pub fn run_city_search(cmd: CitySearchCommand) -> Result<()> {
    println!("{}", city_search(&cmd)?.render(cmd.format)?);
    Ok(())
}

pub fn run_calendar(cmd: CalendarCommand) -> Result<()> {
    println!("{}", calendar(&cmd)?.render(cmd.format)?);
    Ok(())
}
