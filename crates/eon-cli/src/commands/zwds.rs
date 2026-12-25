use anyhow::Result;
use clap::{Args, ValueEnum};
use eon_service::dto::ZwdsAnalysisOutput;
use eon_service::dto::{ZwdsAnalysisInput, ZwdsDestinyPattern, ZwdsSchool};
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};

/// Zi Wei Dou Shu lineage (`--school`).
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SchoolArg {
    #[default]
    Standard,
    /// 中州派
    #[value(name = "zhongzhou")]
    ZhongZhou,
}

impl From<SchoolArg> for ZwdsSchool {
    fn from(school: SchoolArg) -> Self {
        match school {
            SchoolArg::Standard => Self::Standard,
            SchoolArg::ZhongZhou => Self::ZhongZhou,
        }
    }
}

/// `name [variant] (broken)` of a destiny pattern.
pub fn pattern_label(p: &ZwdsDestinyPattern) -> String {
    let mut label = p.name_english.clone();
    if let Some(variant) = &p.variant {
        label.push_str(&format!(" [{variant}]"));
    }
    if p.broken {
        label.push_str(" (broken)");
    }
    label
}

#[derive(Args, Debug)]
pub struct ZwdsCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Year for the annual (流年) palace, 小限, 斗君 and four transformations (defaults to the current year)
    #[arg(long)]
    pub target_year: Option<i32>,

    /// Advance leap-month days 16..=30 to the following lunar month (15-day split school)
    #[arg(long)]
    pub leap_month_split: bool,

    /// Shift late-Zi (23:00–23:59) births to the next solar day before lunar conversion
    #[arg(long)]
    pub late_zi_day_shift: bool,

    /// Lineage: standard (default) or zhongzhou (中州派 stars, 命主 and four transformations)
    #[arg(long, value_enum, default_value = "standard")]
    pub school: SchoolArg,

    /// Show the limit layers (大限, 小限, 流年, 流月, 流日, 流時) at 'YYYY-MM-DD[ HH:MM]' in the birth
    /// timezone or an RFC 3339 instant; a date alone means 12:00
    #[arg(long, conflicts_with = "target_year")]
    pub target_date: Option<String>,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// One row per palace: stem-branch, stars with brightness and transformation, and 大限 ages.
pub(crate) fn palace_rows(res: &ZwdsAnalysisOutput) -> Vec<String> {
    res.chart
        .palaces
        .iter()
        .map(|palace| {
            let stars: Vec<String> = palace
                .stars
                .iter()
                .map(|s| {
                    let mut name = s.star.hanja().to_string();
                    if let Some(brightness) = s.brightness {
                        name.push_str(&format!("[{brightness:?}]"));
                    }
                    if let Some(si_hua) = s.si_hua {
                        name.push_str(&format!("({si_hua:?})"));
                    }
                    name
                })
                .collect();
            let ages = palace
                .daxian_range
                .map(|(from, to)| format!(" | 大限 {from}-{to}"))
                .unwrap_or_default();
            format!(
                "{} {}{}: {}{ages}",
                palace.name.english(),
                palace.heavenly_stem,
                palace.earthly_branch,
                if stars.is_empty() {
                    "no stars".to_string()
                } else {
                    stars.join(" ")
                }
            )
        })
        .collect()
}

pub fn execute(cmd: &ZwdsCommand) -> Result<Rendered> {
    let input = cmd.birth.to_analysis_input()?;
    let is_male = cmd.birth.is_male()?;
    let mut zwds_in = ZwdsAnalysisInput::new(input, is_male, cmd.target_year);
    zwds_in.leap_month_split = cmd.leap_month_split;
    zwds_in.late_zi_day_shift = cmd.late_zi_day_shift;
    zwds_in.school = cmd.school.into();
    zwds_in.target_time = cmd
        .target_date
        .as_deref()
        .map(|text| eon_service::birth::parse_instant(text, &zwds_in.base.timezone))
        .transpose()?;
    // Host boundary: without --target-year the current year is used.
    let res = facade::analyze_zwds_at(zwds_in, chrono::Utc::now())?;

    let mut t = String::new();
    let soul = &res.chart.palaces[res.chart.soul_idx];
    let body = &res.chart.palaces[res.chart.body_idx];
    writeln!(t, "== Zi Wei Dou Shu (Purple Star Astrology) ==")?;
    writeln!(
        t,
        "Life Palace: {} | Body Palace: {}",
        soul.name.english(),
        body.name.english()
    )?;
    writeln!(t, "Five Elements Bureau: {:?}", res.chart.five_elements)?;
    if cmd.school == SchoolArg::ZhongZhou {
        writeln!(t, "School: Zhongzhou (中州派)")?;
    }
    writeln!(t, "Twelve palaces:")?;
    for row in palace_rows(&res) {
        writeln!(t, "- {row}")?;
    }
    writeln!(t, "Stars in Life Palace:")?;
    for s in &soul.stars {
        writeln!(t, "- {:?} ({:?})", s.star, s.brightness)?;
    }

    // Current luck periods: 大限 / 流年 / 小限 / 斗君 and the 大限四化.
    let dx = &res.current_daxian;
    if let Some(tx) = &res.tong_xian {
        writeln!(
            t,
            "童限 (age {}): {}{} in {}",
            tx.age,
            tx.stem_hanja,
            tx.branch_hanja,
            tx.palace_name.english()
        )?;
    }
    if res.tong_xian.is_none() && res.daxian_si_hua.is_none() {
        writeln!(t, "Current 大限: none (past the twelfth decade)")?;
    } else {
        writeln!(
            t,
            "{} 大限: ages {}-{} in {}{} ({})",
            if res.tong_xian.is_some() {
                "First"
            } else {
                "Current"
            },
            dx.age_start,
            dx.age_end,
            dx.stem_hanja,
            dx.branch_hanja,
            res.chart.palace_name_at(dx.palace_idx).english()
        )?;
    }
    if let Some(sh) = &res.daxian_si_hua {
        writeln!(t, "大限四化 (stem {}):", sh.stem_hanja)?;
        for l in &sh.landings {
            writeln!(
                t,
                "- {} {} -> {}",
                l.sihua_type.emoji(),
                l.star.hanja(),
                l.palace_name.english()
            )?;
        }
    }
    let ln = &res.current_liu_nian;
    writeln!(
        t,
        "流年 {}: {}{} in {}",
        ln.year,
        ln.stem_hanja,
        ln.branch_hanja,
        res.chart.palace_name_at(ln.palace_idx).english()
    )?;
    if let Some(x) = &res.minor_limit {
        writeln!(
            t,
            "小限 (age {}): {}{} in {}",
            x.age,
            x.stem_hanja,
            x.branch_hanja,
            x.palace_name.english()
        )?;
    }
    if let Some(d) = &res.dou_jun {
        writeln!(
            t,
            "斗君 ({}): {} in {}",
            d.year,
            d.branch_hanja,
            d.palace_name.english()
        )?;
    }
    if let Some(g) = &res.soul_san_fang_si_zheng {
        writeln!(
            t,
            "命宮 三方四正: {} (opposite), {} + {} (trine)",
            g.opposite.english(),
            g.trine[0].english(),
            g.trine[1].english()
        )?;
    }

    if let Some(h) = &res.horoscope {
        writeln!(
            t,
            "Limits at lunar {}-{}{}-{}, hour {} (age {}):",
            h.lunar_year,
            if h.is_leap_month { "leap " } else { "" },
            h.lunar_month,
            h.lunar_day,
            h.hour_branch_idx,
            h.nominal_age
        )?;
        let layers = h
            .decadal
            .iter()
            .chain([&h.minor, &h.annual, &h.monthly, &h.daily, &h.hourly]);
        for layer in layers {
            writeln!(
                t,
                "- {}: {}{} in {}",
                layer.kind.hanja(),
                layer.stem_hanja,
                layer.branch_hanja,
                layer.palace_name.english()
            )?;
            let flights: Vec<String> = layer
                .landings
                .iter()
                .map(|l| {
                    format!(
                        "{} {} -> {}",
                        l.sihua_type.emoji(),
                        l.star.hanja(),
                        l.palace_name.english()
                    )
                })
                .collect();
            writeln!(t, "  四化: {}", flights.join(", "))?;
            if !layer.flow_stars.is_empty() {
                let stars: Vec<String> = layer
                    .flow_stars
                    .iter()
                    .map(|s| {
                        let palace = res.chart.palace_name_at(s.palace_idx);
                        format!("{} -> {}", s.name_hanja, palace.english())
                    })
                    .collect();
                writeln!(t, "  Flow stars: {}", stars.join(", "))?;
            }
            for p in &layer.patterns {
                writeln!(t, "  Pattern: {}", pattern_label(p))?;
            }
        }
    }

    writeln!(t, "Twelve gods (長生 / 博士 / 將前 / 歲前) by palace:")?;
    for p in &res.chart.palaces {
        if let Some(g) = &p.twelve_gods {
            writeln!(
                t,
                "- {}{} {}: {} / {} / {} / {}",
                p.heavenly_stem,
                p.earthly_branch,
                p.name.hanja(),
                g.chang_sheng.hanja(),
                g.bo_shi.hanja(),
                g.jiang_qian.hanja(),
                g.sui_qian.hanja()
            )?;
        }
    }
    if !res.chart.destiny_patterns.is_empty() {
        writeln!(
            t,
            "Key Destiny Formations (Total {}):",
            res.chart.destiny_patterns.len()
        )?;
        for p in &res.chart.destiny_patterns {
            writeln!(t, "- {}: {}", pattern_label(p), p.description_english)?;
        }
    }

    Ok(Rendered::new(&res, t)?.warned(cmd.birth.time_warnings()))
}

pub fn run(cmd: ZwdsCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
