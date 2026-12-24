//! `eon almanac`: the daily almanac (黃曆).

use anyhow::{anyhow, Result};
use chrono::NaiveDate;
use clap::Args;
use eon_saju::almanac::{AlmanacDay, AlmanacHour};
use eon_saju::EarthlyBranch;
use eon_service::dto::{AlmanacDayOutput, AlmanacInput};
use eon_service::facade;
use std::fmt::Write as _;

use super::{parse_date, EngineFormat, Rendered};

#[derive(Args, Debug)]
pub struct AlmanacCommand {
    /// Civil date 'YYYY-MM-DD' (default: today in the timezone). Years before 1
    /// use astronomical numbering and need the '=' form: --date=-0500-06-15
    #[arg(long)]
    pub date: Option<String>,

    /// Last date of a range (inclusive, at most 62 days)
    #[arg(long)]
    pub to: Option<String>,

    /// IANA timezone that decides which date a solar term falls on (printed
    /// Chinese almanacs use UTC+8)
    #[arg(long, default_value = "Asia/Seoul")]
    pub tz: String,

    /// Add the twelve double hours of each date
    #[arg(long)]
    pub hours: bool,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

pub(super) fn date_of(text: &str) -> Result<NaiveDate> {
    let invalid = || anyhow!("Invalid date '{text}'. Expected 'YYYY-MM-DD'");
    let (year, month, day) = parse_date(text.trim(), text).map_err(|_| invalid())?;
    NaiveDate::from_ymd_opt(year, month, day).ok_or_else(invalid)
}

/// Zodiac animal of a branch, in Chinese characters.
fn animal(branch: EarthlyBranch) -> &'static str {
    [
        "鼠", "牛", "虎", "兔", "龍", "蛇", "馬", "羊", "猴", "雞", "狗", "豬",
    ][usize::from(branch.index())]
}

fn path(yellow: bool) -> &'static str {
    if yellow {
        "黃道"
    } else {
        "黑道"
    }
}

fn activities(day: &AlmanacDay) -> (String, String) {
    let join = |list: &[eon_saju::almanac::Activity]| {
        if list.is_empty() {
            "-".to_string()
        } else {
            list.iter().map(|a| a.hanja()).collect::<Vec<_>>().join(" ")
        }
    };
    (join(&day.recommends), join(&day.avoids))
}

fn hour_line(hour: &AlmanacHour) -> String {
    format!(
        "{}時 {} {}({}) {} 沖{}({}) 煞{}",
        hour.branch.hanja(),
        hour.pillar.hanja(),
        hour.deity.hanja(),
        path(hour.deity.is_yellow()),
        hour.star.short_hanja(),
        hour.clash.pillar.hanja(),
        animal(hour.clash.pillar.branch),
        hour.clash.sha_direction.hanja(),
    )
}

/// The text block of one date.
pub(super) fn day_text(out: &AlmanacDayOutput) -> Result<String> {
    let day = &out.day;
    let mut t = String::new();
    writeln!(
        t,
        "{} ({})  {}年 {}月 {}日",
        day.date,
        day.date.format("%a"),
        day.year_pillar.hanja(),
        day.month_pillar.hanja(),
        day.day_pillar.hanja()
    )?;
    writeln!(
        t,
        "{}日  {}({})  {}宿({})  沖{}({}) 煞{}",
        day.officer.hanja(),
        day.deity.hanja(),
        path(day.deity.is_yellow()),
        day.mansion.hanja(),
        if day.mansion.auspicious() {
            "吉"
        } else {
            "凶"
        },
        day.clash.pillar.hanja(),
        animal(day.clash.pillar.branch),
        day.clash.sha_direction.hanja()
    )?;
    writeln!(
        t,
        "九星 年{} 月{} 日{}   {} {} {}",
        day.stars.year.short_hanja(),
        day.stars.month.short_hanja(),
        day.stars.day.short_hanja(),
        day.solar_term.name,
        ["初候", "二候", "三候"][usize::from(day.pentad.ordinal_in_term - 1)],
        day.pentad.name
    )?;
    let (yi, ji) = activities(day);
    writeln!(t, "宜 {yi}")?;
    writeln!(t, "忌 {ji}")?;
    writeln!(t, "彭祖 {} / {}", day.peng_zu.stem, day.peng_zu.branch)?;
    if let Some(lunar) = &out.korean_lunar_date {
        writeln!(
            t,
            "Korean lunar date {}-{:02}-{:02}{}",
            lunar.year,
            lunar.month,
            lunar.day,
            if lunar.leap { " (leap month)" } else { "" }
        )?;
    }
    for hour in out.hours.iter().flatten() {
        writeln!(t, "  {}", hour_line(hour))?;
    }
    Ok(t)
}

pub fn execute(cmd: &AlmanacCommand) -> Result<Rendered> {
    let date = match &cmd.date {
        Some(text) => date_of(text)?,
        // Host boundary: without --date the almanac is that of today.
        None => facade::local_date_at(chrono::Utc::now(), &cmd.tz)?,
    };
    let mut input = AlmanacInput::new(date, &cmd.tz);
    if let Some(to) = &cmd.to {
        input = input.with_end(date_of(to)?);
    }
    if cmd.hours {
        input = input.with_hours();
    }
    let res = facade::analyze_almanac(input)?;
    let mut t = format!(
        "== Almanac (黃曆), {}; 宜忌 table: {} ==\n",
        res.timezone, res.yi_ji_source
    );
    for day in &res.days {
        t.push('\n');
        t.push_str(&day_text(day)?);
    }
    Rendered::new(&res, t)
}

pub fn run(cmd: AlmanacCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
