use anyhow::Result;
use clap::{Args, ValueEnum};
use eon_qimen::analysis::insights::PalaceReading;
use eon_qimen::analysis::question::QimenQuestion;
use eon_qimen::analysis::report::QimenAnalysisReport;
use eon_qimen::analysis::strength::{PalaceStrength, QimenStrength, StemStage};
use eon_qimen::core::{JuState, PalaceState, QimenPan};
use eon_service::dto::{HiddenStemMethod, JuMethod, PlateScope, QimenAnalysisInput};
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionArg {
    General,
    Wealth,
    Career,
    Marriage,
    Health,
    Travel,
    Lawsuit,
    Study,
}

impl From<QuestionArg> for QimenQuestion {
    fn from(value: QuestionArg) -> Self {
        match value {
            QuestionArg::General => QimenQuestion::General,
            QuestionArg::Wealth => QimenQuestion::Wealth,
            QuestionArg::Career => QimenQuestion::Career,
            QuestionArg::Marriage => QimenQuestion::Marriage,
            QuestionArg::Health => QimenQuestion::Health,
            QuestionArg::Travel => QimenQuestion::Travel,
            QuestionArg::Lawsuit => QimenQuestion::Lawsuit,
            QuestionArg::Study => QimenQuestion::Study,
        }
    }
}

impl QuestionArg {
    /// Parses the MCP spelling of a question.
    pub fn parse(text: &str) -> Option<Self> {
        Self::from_str(text, true).ok()
    }
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScopeArg {
    #[default]
    Hour,
    Day,
    Month,
    Year,
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JuMethodArg {
    #[default]
    Chaibu,
    Zhirun,
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HiddenStemsArg {
    #[default]
    Zhishi,
    Door,
}

impl ScopeArg {
    /// Parses the MCP spelling of a scope.
    pub fn parse(text: &str) -> Option<Self> {
        Self::from_str(text, true).ok()
    }
}

impl JuMethodArg {
    /// Parses the MCP spelling of a ju method.
    pub fn parse(text: &str) -> Option<Self> {
        Self::from_str(text, true).ok()
    }
}

impl HiddenStemsArg {
    /// Parses the MCP spelling of a hidden stem method.
    pub fn parse(text: &str) -> Option<Self> {
        Self::from_str(text, true).ok()
    }
}

impl From<ScopeArg> for PlateScope {
    fn from(value: ScopeArg) -> Self {
        match value {
            ScopeArg::Hour => PlateScope::Hour,
            ScopeArg::Day => PlateScope::Day,
            ScopeArg::Month => PlateScope::Month,
            ScopeArg::Year => PlateScope::Year,
        }
    }
}

impl From<JuMethodArg> for JuMethod {
    fn from(value: JuMethodArg) -> Self {
        match value {
            JuMethodArg::Chaibu => JuMethod::ChaiBu,
            JuMethodArg::Zhirun => JuMethod::ZhiRun,
        }
    }
}

impl From<HiddenStemsArg> for HiddenStemMethod {
    fn from(value: HiddenStemsArg) -> Self {
        match value {
            HiddenStemsArg::Zhishi => HiddenStemMethod::ZhiShi,
            HiddenStemsArg::Door => HiddenStemMethod::DoorHome,
        }
    }
}

/// Solar terms by index, from 立春.
const TERMS: [&str; 24] = [
    "立春", "雨水", "驚蟄", "春分", "清明", "穀雨", "立夏", "小滿", "芒種", "夏至", "小暑", "大暑",
    "立秋", "處暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至", "小寒", "大寒",
];

/// Scope, method and, for hour and day plates, the solar term and yuan behind the ju.
pub(crate) fn structure_note(pan: &QimenPan) -> String {
    let mut note = match (pan.scope, pan.ju_method) {
        (PlateScope::Hour, JuMethod::ChaiBu) => "hour plate (時家), 拆補".to_string(),
        (PlateScope::Hour, JuMethod::ZhiRun) => "hour plate (時家), 置閏".to_string(),
        (PlateScope::Day, _) => "day plate (日家)".to_string(),
        (PlateScope::Month, _) => "month plate (月家)".to_string(),
        (PlateScope::Year, _) => "year plate (年家)".to_string(),
    };
    let Some(detail) = &pan.ju_detail else {
        return note;
    };
    let term = TERMS[usize::from(detail.solar_term_index) % 24];
    let yuan = ["上元", "中元", "下元"][usize::from(detail.yuan) % 3];
    note.push_str(&format!(", {term} {yuan}"));
    if let (Some(state), Some(days)) = (detail.state, detail.lead_days) {
        let state = match state {
            JuState::ZhengShou => "正授",
            JuState::ChaoShen => "超神",
            JuState::JieQi => "接氣",
        };
        note.push_str(&format!(", {state} {} days", days.abs()));
    }
    if detail.leap {
        note.push_str(", 閏");
    }
    note
}

#[derive(Args, Debug)]
pub struct QimenCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Cast the plate for this moment instead of the birth moment ('YYYY-MM-DD HH:MM', local time
    /// of the birthplace). The place, timezone and gender still come from the birth options.
    #[arg(long)]
    pub at: Option<String>,

    /// Read the palaces that stand for a question: general, wealth, career, marriage, health,
    /// travel, lawsuit or study
    #[arg(long, value_enum)]
    pub question: Option<QuestionArg>,

    /// Which plate to cast for the moment: hour (時家), day (日家), month (月家) or year (年家)
    #[arg(long, value_enum, default_value = "hour")]
    pub scope: ScopeArg,

    /// How the ju of an hour plate is chosen: chaibu (拆補) or zhirun (置閏)
    #[arg(long = "ju-method", value_enum, default_value = "chaibu")]
    pub ju_method: JuMethodArg,

    /// Hidden stems (暗干): zhishi (from the value envoy door) or door (home palace of each door)
    #[arg(long = "hidden-stems", value_enum, default_value = "zhishi")]
    pub hidden_stems: HiddenStemsArg,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

fn verdict_text(v: eon_qimen::analysis::insights::Verdict) -> String {
    format!("{:?}/{}", v, v.korean())
}

fn palace_line(state: &PalaceState, reading: Option<&PalaceReading>) -> String {
    let stem = |s: Option<eon_saju::core::stem::HeavenlyStem>| {
        s.map(|s| s.hanja().to_string())
            .unwrap_or_else(|| "-".into())
    };
    let lodged = |primary, lodged: Option<eon_saju::core::stem::HeavenlyStem>| match lodged {
        Some(l) => format!("{}+{}", stem(primary), l.hanja()),
        None => stem(primary),
    };
    let door = state.door.map(|d| d.hanja()).unwrap_or("--");
    let mut star = state.star.map(|s| s.hanja()).unwrap_or("--").to_string();
    if let Some(rider) = state.lodged_star {
        star = format!("{star}+{}", rider.hanja());
    }
    let deity = state.deity.map(|d| d.hanja()).unwrap_or("--");
    let mut flags = Vec::new();
    if let Some(r) = reading {
        if r.hour_void {
            flags.push("時空");
        }
        if r.day_void {
            flags.push("日空");
        }
        // An hour plate's lead void is its hour void.
        if r.lead_void && !r.hour_void {
            flags.push("主空");
        }
        if r.horse {
            flags.push("馬星");
        }
        if r.door_oppresses_palace {
            flags.push("門迫");
        }
    }
    let mut line = format!(
        "{} {}  天{}/地{}  {} {} {}  暗{}  {}  score {:+} ({})",
        state.palace.as_u8(),
        state.palace.trigram(),
        lodged(state.heaven_stem, state.lodged_heaven_stem),
        lodged(state.earth_stem, state.lodged_earth_stem),
        door,
        star,
        deity,
        stem(state.hidden_stem),
        flags.join(" "),
        reading.map(|r| r.score).unwrap_or(0),
        reading.map(|r| verdict_text(r.verdict)).unwrap_or_default()
    );
    if let Some(r) = reading.filter(|r| !r.stem_pairs.is_empty()) {
        let names: Vec<&str> = r.stem_pairs.iter().map(|p| p.hanja.as_str()).collect();
        line.push_str(&format!("  [{}]", names.join(", ")));
    }
    line
}

/// The nine palaces of the plate, one row each.
pub(crate) fn palace_rows(report: &QimenAnalysisReport) -> Vec<String> {
    report
        .pan
        .palaces
        .iter()
        .map(|state| palace_line(state, report.insights.palace(state.palace)))
        .collect()
}

/// One line of the 旺相休囚 of every palace, door and star; the stem stages are
/// left to the `qimen` command.
pub(crate) fn strength_summary(strength: &QimenStrength) -> String {
    strength
        .palaces
        .iter()
        .map(|p| {
            let door = p.door_phase.map_or("-", |d| d.hanja());
            let mut star = p.star_phase.map_or("-", |s| s.hanja()).to_string();
            if let Some(rider) = p.lodged_star_phase {
                star = format!("{star}+{}", rider.hanja());
            }
            format!(
                "{} 宮{} 門{door} 星{star}",
                p.palace.as_u8(),
                p.palace_phase.hanja()
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn strength_line(p: &PalaceStrength) -> String {
    let phase = |v: Option<&'static str>| v.unwrap_or("-");
    let mut star = phase(p.star_phase.map(|s| s.hanja())).to_string();
    if let Some(rider) = p.lodged_star_phase {
        star = format!("{star}+{}", rider.hanja());
    }
    let stages = |v: &[StemStage]| {
        v.iter()
            .map(|s| format!("{}{}{}", s.stem.hanja(), s.branch.hanja(), s.stage.hanja()))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{} {}  宮{} 門{} 星{star}  天[{}] 地[{}]",
        p.palace.as_u8(),
        p.palace.trigram(),
        p.palace_phase.hanja(),
        phase(p.door_phase.map(|d| d.hanja())),
        stages(&p.heaven_stem_stages),
        stages(&p.earth_stem_stages)
    )
}

pub fn execute(cmd: &QimenCommand) -> Result<Rendered> {
    // A divination chart reuses the birth options for place and timezone but not its date.
    let mut chart_birth = cmd.birth.clone();
    if let Some(at) = &cmd.at {
        chart_birth.birth = at.clone();
        chart_birth.lunar = false;
        chart_birth.leap = false;
    }
    let input = chart_birth.to_analysis_input()?;
    let is_male = cmd.birth.is_male()?;
    let qimen_in = QimenAnalysisInput::new(input, is_male)
        .with_scope(cmd.scope.into())
        .with_ju_method(cmd.ju_method.into())
        .with_hidden_stem_method(cmd.hidden_stems.into());

    let question = cmd.question.map(QimenQuestion::from);
    let (report, reading, json) = match question {
        Some(q) => {
            let out = facade::analyze_qimen_question(qimen_in, q)?;
            let json = serde_json::to_value(&out)?;
            (out.report, Some(out.reading), json)
        }
        None => {
            let out = facade::analyze_qimen(qimen_in)?;
            let json = serde_json::to_value(&out)?;
            (out.report, None, json)
        }
    };
    let (pan, insights) = (&report.pan, &report.insights);

    let mut t = String::new();
    writeln!(t, "== QiMen DunJia ==")?;
    if let Some(at) = &cmd.at {
        writeln!(t, "Divination chart for {at}")?;
    }
    writeln!(
        t,
        "Ju (Structure): {} Ju {}",
        if pan.is_yin_ju {
            "Yin Dun (陰遁)"
        } else {
            "Yang Dun (陽遁)"
        },
        pan.ju_number
    )?;
    writeln!(t, "Plate: {}", structure_note(pan))?;
    if let Some(chief) = &pan.value_chief_star {
        writeln!(
            t,
            "Chief Star (Zhi Fu): {} {}",
            chief.hanja(),
            chief.english()
        )?;
    }
    if let Some(envoy) = &pan.value_envoy_door {
        writeln!(
            t,
            "Envoy Door (Zhi Shi): {} {}",
            envoy.hanja(),
            envoy.english()
        )?;
    }
    writeln!(t, "Palaces Deployed: {} palaces", pan.palaces.len())?;

    let branches = |v: &[eon_saju::core::branch::EarthlyBranch]| {
        v.iter().map(|b| b.hanja()).collect::<Vec<_>>().join("")
    };
    let palaces =
        |v: &[eon_qimen::core::Palace]| v.iter().map(|p| p.trigram()).collect::<Vec<_>>().join("");
    let lead = match pan.scope {
        PlateScope::Hour => "hour",
        PlateScope::Day => "day",
        PlateScope::Month => "month",
        PlateScope::Year => "year",
    };
    let lead_void = if pan.scope == PlateScope::Hour {
        String::new()
    } else {
        format!(
            " | lead ({lead}) {} -> {}",
            branches(&insights.lead_void.branches),
            palaces(&insights.lead_void.palaces)
        )
    };
    writeln!(
        t,
        "Void (空亡): hour {} -> {} | day {} -> {}{lead_void}",
        branches(&insights.hour_void.branches),
        palaces(&insights.hour_void.palaces),
        branches(&insights.day_void.branches),
        palaces(&insights.day_void.palaces)
    )?;
    if let (Some(b), Some(p)) = (insights.horse_branch, insights.horse_palace) {
        writeln!(t, "Horse star (馬星): {} -> {}", b.hanja(), p.trigram())?;
    }
    if let (Some(me), Some(event)) = (insights.self_palace, insights.event_palace) {
        writeln!(
            t,
            "Querent (日干宮): {} {} | Matter of the {lead} ({}干宮): {} {}",
            me.as_u8(),
            me.trigram(),
            match pan.scope {
                PlateScope::Hour => "時",
                PlateScope::Day => "日",
                PlateScope::Month => "月",
                PlateScope::Year => "年",
            },
            event.as_u8(),
            event.trigram()
        )?;
    }

    if !insights.patterns.is_empty() {
        writeln!(t, "Formations (格局): {}", insights.patterns.len())?;
        for p in &insights.patterns {
            let place = p
                .palace
                .map(|p| format!("{} {}", p.as_u8(), p.trigram()))
                .unwrap_or_else(|| "whole plate".to_string());
            writeln!(
                t,
                "- {} {} / {} [{:?}] @ {}: {}",
                p.hanja, p.english, p.korean, p.kind, place, p.detail
            )?;
        }
    }

    writeln!(t, "Palaces:")?;
    for state in &pan.palaces {
        let reading = insights.palace(state.palace);
        writeln!(t, "  {}", palace_line(state, reading))?;
    }

    writeln!(
        t,
        "Seasonal strength (month {}): palace/door/star 旺相休囚, stem 十二長生",
        report.strength.month_branch.hanja()
    )?;
    for p in &report.strength.palaces {
        writeln!(t, "  {}", strength_line(p))?;
    }

    if let Some(r) = &reading {
        writeln!(t, "Question: {:?}", r.question)?;
        if let Some(me) = r.self_palace {
            writeln!(
                t,
                "  Querent palace {} {}: score {:+}",
                me.as_u8(),
                me.trigram(),
                r.self_score
            )?;
        }
        for y in &r.yongshen {
            writeln!(
                t,
                "  {} -> {} {}: score {:+} ({})",
                y.label,
                y.palace.as_u8(),
                y.palace.trigram(),
                y.score,
                verdict_text(y.verdict)
            )?;
        }
        writeln!(
            t,
            "  Overall {:+.1}: {}",
            r.overall_score,
            verdict_text(r.verdict)
        )?;
        writeln!(t, "  {}", r.advice_en)?;
        writeln!(t, "  {}", r.advice_ko)?;
    }
    writeln!(
        t,
        "(Scores are a heuristic over classical tables; see docs/CALCULATION.md section 7a.)"
    )?;

    Ok(Rendered::from_parts(json, t).warned(chart_birth.time_warnings()))
}

pub fn run(cmd: QimenCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
