use anyhow::Result;
use clap::{Args, ValueEnum};
use eon_saju::analysis::minor_luck::MinorLuckMethod;
use eon_saju::analysis::shinsal::EvilSpirit;
use eon_saju::analysis::spirit_markers::FoundMarker;
use eon_saju::analysis::tiaohou::Tiaohou;
use eon_saju::core::pillars::FourPillars;
use eon_service::dto::SajuAnalysisInput;
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};

/// Rule for 小運 (minor luck).
#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MinorLuckArg {
    /// Count from the hour pillar (三命通會); needs a birth time
    #[default]
    Hour,
    /// Count from 丙寅 forward (male) or from 壬申 backward (female)
    Fixed,
}

impl MinorLuckArg {
    /// Parses the MCP spelling of the rule.
    pub fn parse(text: &str) -> Option<Self> {
        Self::from_str(text, false).ok()
    }
}

impl From<MinorLuckArg> for MinorLuckMethod {
    fn from(value: MinorLuckArg) -> Self {
        match value {
            MinorLuckArg::Hour => MinorLuckMethod::HourPillar,
            MinorLuckArg::Fixed => MinorLuckMethod::FixedStart,
        }
    }
}

/// `殺名 Position` for every marker in the chart, in the order of the report.
fn marker_list(markers: &[FoundMarker]) -> String {
    // A marker found from two anchors is listed once per position.
    let mut listed: Vec<String> = Vec::new();
    for m in markers {
        let entry = format!("{} {:?}", m.marker.hanja(), m.position);
        if !listed.contains(&entry) {
            listed.push(entry);
        }
    }
    if listed.is_empty() {
        "none".to_string()
    } else {
        listed.join(", ")
    }
}

/// Pillar pairs of the natal chart whose branches form 鬼門, as `[first, second]`.
fn gwimun_pairs(pillars: &FourPillars) -> Vec<[String; 2]> {
    let name = |position: &str| position.trim_end_matches("_branch").to_string();
    pillars
        .shinsal()
        .special_shinsals
        .iter()
        .filter(|(_, _, spirit)| *spirit == EvilSpirit::Gwimun)
        .map(|(first, second, _)| [name(first), name(second)])
        .collect()
}

/// `year-day, month-hour`, or `none`.
pub(crate) fn gwimun_line(pillars: &FourPillars) -> String {
    let pairs: Vec<String> = gwimun_pairs(pillars)
        .iter()
        .map(|pair| pair.join("-"))
        .collect();
    if pairs.is_empty() {
        "none".to_string()
    } else {
        pairs.join(", ")
    }
}

/// `<primary> (support <support>)` of 調候.
pub(crate) fn tiaohou_line(tiaohou: &Tiaohou) -> String {
    format!(
        "{} (support {})",
        tiaohou.primary_text(),
        tiaohou.support_text()
    )
}

#[derive(Args, Debug)]
pub struct SajuCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Night rat hour option (Zi hour split)
    #[arg(long)]
    pub night_rat: bool,

    /// Apply the solar Equation of Time (apparent minus mean solar time) to True Solar Time
    #[arg(long)]
    pub eot: bool,

    /// Rule for 小運 (minor luck)
    #[arg(long, value_enum, default_value = "hour")]
    pub minor_luck: MinorLuckArg,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

pub fn execute(cmd: &SajuCommand) -> Result<Rendered> {
    let input = cmd.birth.to_analysis_input()?;
    let is_male = cmd.birth.is_male()?;
    let saju_in = SajuAnalysisInput::new(
        input.clone(),
        is_male,
        cmd.night_rat,
        Some(input.unknown_time),
    )
    .with_equation_of_time(cmd.eot)
    .with_minor_luck_method(cmd.minor_luck.into());

    let res = facade::analyze_saju(saju_in)?;

    let mut t = String::new();
    let p = &res.report.pillars;
    writeln!(t, "== Four Pillars of Destiny (Saju / BaZi) ==")?;
    let hour_str = match &p.hour {
        Some(h) => format!("{}({}-{})", h, h.stem.hangul(), h.branch.hangul()),
        None => "- (birth time unknown)".to_string(),
    };
    writeln!(
        t,
        "Year: {}({}-{}) | Month: {}({}-{}) | Day: {}({}-{}) | Hour: {}",
        p.year,
        p.year.stem.hangul(),
        p.year.branch.hangul(),
        p.month,
        p.month.stem.hangul(),
        p.month.branch.hangul(),
        p.day,
        p.day.stem.hangul(),
        p.day.branch.hangul(),
        hour_str
    )?;
    writeln!(
        t,
        "Day Master Strength: {:?} (Score: {:.1})",
        res.report.strength.strength_type, res.report.strength.strength_score
    )?;
    writeln!(t, "Structure: {:?}", res.report.structure.structure)?;
    writeln!(
        t,
        "Pattern (子平真詮): {}",
        res.report.pattern_judgement.summary()
    )?;
    writeln!(t, "Yongshin (Primary): {:?}", res.report.yongshin.primary)?;
    let extra = &res.report.supplementary_pillars;
    writeln!(t, "TaiYuan / TaiXi: {} / {}", extra.taewon, extra.taixi)?;
    writeln!(t, "Tiaohou: {}", tiaohou_line(&res.report.tiaohou))?;
    writeln!(
        t,
        "Spirit markers: {}",
        marker_list(&res.report.spirit_markers.markers)
    )?;
    writeln!(t, "Gwimun (鬼門): {}", gwimun_line(p))?;
    let mut json = serde_json::to_value(&res)?;
    json["gwimunPairs"] = serde_json::to_value(gwimun_pairs(p))?;
    Ok(Rendered::from_parts(json, t).warned(cmd.birth.time_warnings()))
}

pub fn run(cmd: SajuCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
