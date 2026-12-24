use anyhow::{anyhow, Result};
use clap::{ArgGroup, Args, ValueEnum};
use eon_iching::{
    ClashEffect, LiuYaoChart, MeihuaCast, Relative, Role, Topic, UseSelection, UseSource,
    UseTarget, YaoLine,
};
use eon_saju::{EarthlyBranch, GanZi};
use eon_service::dto::{
    AnalysisInput, CastMethod, CastingAnalysisInput, CastingAnalysisOutput, TextSelection,
};
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, LunarCalendarArg, Rendered};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextsArg {
    #[default]
    Zh,
    En,
    Both,
    None,
}

impl From<TextsArg> for TextSelection {
    fn from(value: TextsArg) -> Self {
        match value {
            TextsArg::Zh => TextSelection::Zh,
            TextsArg::En => TextSelection::En,
            TextsArg::Both => TextSelection::Both,
            TextsArg::None => TextSelection::None,
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopicArg {
    Oneself,
    Parents,
    Siblings,
    Children,
    Spouse,
    Wealth,
    #[value(name = "lostProperty", alias = "lost-property")]
    LostProperty,
    Career,
    Exam,
    Documents,
    Residence,
    Travel,
    Illness,
    Medicine,
    Pregnancy,
    Litigation,
}

impl From<TopicArg> for Topic {
    fn from(value: TopicArg) -> Self {
        match value {
            TopicArg::Oneself => Topic::Oneself,
            TopicArg::Parents => Topic::Parents,
            TopicArg::Siblings => Topic::Siblings,
            TopicArg::Children => Topic::Children,
            TopicArg::Spouse => Topic::Spouse,
            TopicArg::Wealth => Topic::Wealth,
            TopicArg::LostProperty => Topic::LostProperty,
            TopicArg::Career => Topic::Career,
            TopicArg::Exam => Topic::Exam,
            TopicArg::Documents => Topic::Documents,
            TopicArg::Residence => Topic::Residence,
            TopicArg::Travel => Topic::Travel,
            TopicArg::Illness => Topic::Illness,
            TopicArg::Medicine => Topic::Medicine,
            TopicArg::Pregnancy => Topic::Pregnancy,
            TopicArg::Litigation => Topic::Litigation,
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseArg {
    Parent,
    Sibling,
    Offspring,
    Wealth,
    Officer,
    /// The 世 line
    Subject,
    /// The 應 line
    Object,
}

impl From<UseArg> for UseTarget {
    fn from(value: UseArg) -> Self {
        match value {
            UseArg::Parent => UseTarget::Relative(Relative::Parent),
            UseArg::Sibling => UseTarget::Relative(Relative::Sibling),
            UseArg::Offspring => UseTarget::Relative(Relative::Offspring),
            UseArg::Wealth => UseTarget::Relative(Relative::Wealth),
            UseArg::Officer => UseTarget::Relative(Relative::Officer),
            UseArg::Subject => UseTarget::Subject,
            UseArg::Object => UseTarget::Object,
        }
    }
}

#[derive(Args, Debug, Clone, Default)]
#[command(group(
    ArgGroup::new("method")
        .required(true)
        .multiple(false)
        .args(["lines", "coins", "seed", "numbers", "sound", "time"])
))]
pub struct CastCommand {
    /// Six line values from 6789, line 1 first (e.g. 789678)
    #[arg(long)]
    pub lines: Option<String>,

    /// Six tosses of three coins, line 1 first, e.g. 322,332,333,222,333,332
    /// (3 = 背, the reverse face; 2 = 字, the inscribed face)
    #[arg(long)]
    pub coins: Option<String>,

    /// Virtual three-coin cast from an explicit seed
    #[arg(long)]
    pub seed: Option<u64>,

    /// 梅花易數: one number (with the hour) or two numbers, e.g. 34,9
    #[arg(long, value_delimiter = ',')]
    pub numbers: Option<Vec<u64>>,

    /// Add the hour to the moving line of a two-number cast (尺寸占)
    #[arg(long, requires = "numbers")]
    pub add_hour: bool,

    /// 梅花易數: a count of sounds (with the hour)
    #[arg(long)]
    pub sound: Option<u64>,

    /// 梅花易數: cast from the lunar date and hour of --at
    #[arg(long)]
    pub time: bool,

    /// Local civil time of the cast: 'YYYY-MM-DD HH:MM'. The current time is never used
    #[arg(long)]
    pub at: Option<String>,

    /// Place of the cast (default: Seoul)
    #[arg(long)]
    pub city: Option<String>,

    #[arg(long, allow_negative_numbers = true)]
    pub lat: Option<f64>,

    #[arg(long, allow_negative_numbers = true)]
    pub lon: Option<f64>,

    /// IANA timezone of the place
    #[arg(long)]
    pub tz: Option<String>,

    /// Hour branch in place of --at (number and sound methods), e.g. 子 or zi
    #[arg(long)]
    pub hour_branch: Option<String>,

    /// Month branch for Liu Yao in place of --at (with --day), e.g. 卯 or mao
    #[arg(long)]
    pub month_branch: Option<String>,

    /// Day for Liu Yao in place of --at (with --month-branch), e.g. 戊寅 or wuyin
    #[arg(long)]
    pub day: Option<String>,

    /// Keep the day until midnight (night rat hour) instead of changing it at 23:00
    #[arg(long)]
    pub night_rat: bool,

    /// Use clock time (without daylight saving) instead of true solar time
    #[arg(long)]
    pub civil_time: bool,

    /// Build the Liu Yao (六爻) chart
    #[arg(long)]
    pub liuyao: bool,

    /// Select the 用神 for a kind of question (implies --liuyao)
    #[arg(long, value_enum)]
    pub topic: Option<TopicArg>,

    /// Select this 用神 instead of the topic's (implies --liuyao)
    #[arg(long = "use", value_enum)]
    pub use_target: Option<UseArg>,

    /// Gender of the querent, for --topic spouse: m or f
    #[arg(long)]
    pub gender: Option<String>,

    /// Texts to include: zh (default), en (Legge 1882), both, none
    #[arg(long, value_enum, default_value = "zh")]
    pub texts: TextsArg,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

fn parse_branch(text: &str) -> Result<EarthlyBranch> {
    EarthlyBranch::ALL
        .into_iter()
        .find(|b| b.hanja() == text || b.hangul().eq_ignore_ascii_case(text))
        .ok_or_else(|| anyhow!("Invalid earthly branch '{text}'. Expected e.g. '子' or 'zi'"))
}

fn parse_day(text: &str) -> Result<GanZi> {
    (0..60)
        .map(GanZi::from_index)
        .find(|g| g.hanja() == text || g.hangul().eq_ignore_ascii_case(text))
        .ok_or_else(|| anyhow!("Invalid day '{text}'. Expected e.g. '戊寅' or 'wuyin'"))
}

impl CastCommand {
    fn method(&self) -> Result<CastMethod> {
        let mut methods = Vec::new();
        if let Some(lines) = &self.lines {
            methods.push(CastMethod::Lines(lines.clone()));
        }
        if let Some(coins) = &self.coins {
            methods.push(CastMethod::Coins(coins.clone()));
        }
        if let Some(seed) = self.seed {
            methods.push(CastMethod::Seed(seed));
        }
        if let Some(numbers) = &self.numbers {
            let (first, second) = match numbers[..] {
                [first] => (first, None),
                [first, second] => (first, Some(second)),
                _ => return Err(anyhow!("numbers takes one or two numbers")),
            };
            methods.push(CastMethod::Numbers {
                first,
                second,
                add_hour: self.add_hour,
            });
        } else if self.add_hour {
            return Err(anyhow!("add_hour has no effect without numbers"));
        }
        if let Some(count) = self.sound {
            methods.push(CastMethod::Sound(count));
        }
        if self.time {
            methods.push(CastMethod::Time);
        }
        match (methods.pop(), methods.is_empty()) {
            (Some(method), true) => Ok(method),
            _ => Err(anyhow!(
                "give exactly one of lines, coins, seed, numbers, sound, time"
            )),
        }
    }

    fn moment(&self) -> Result<Option<AnalysisInput>> {
        let Some(at) = &self.at else {
            if self.city.is_some() || self.lat.is_some() || self.lon.is_some() || self.tz.is_some()
            {
                return Err(anyhow!("the place options have no effect without a moment"));
            }
            return Ok(None);
        };
        // The birth options' date and place parsing applies to any local moment.
        let moment = BirthArgs {
            birth: at.clone(),
            gender: "m".to_string(),
            city: self.city.clone(),
            lat: self.lat,
            lon: self.lon,
            tz: self.tz.clone(),
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        };
        Ok(Some(moment.to_analysis_input()?))
    }

    fn to_input(&self) -> Result<CastingAnalysisInput> {
        let mut input = CastingAnalysisInput::new(self.method()?)
            .with_liuyao(self.liuyao)
            .with_night_rat_hour(self.night_rat)
            .with_true_solar_time(!self.civil_time)
            .with_texts(self.texts.into());
        input.at = self.moment()?;
        input.hour_branch = self.hour_branch.as_deref().map(parse_branch).transpose()?;
        input.month_branch = self.month_branch.as_deref().map(parse_branch).transpose()?;
        input.day = self.day.as_deref().map(parse_day).transpose()?;
        input.topic = self.topic.map(Topic::from);
        input.use_target = self.use_target.map(UseTarget::from);
        if let Some(gender) = &self.gender {
            input.gender = Some(match gender.trim().to_lowercase().as_str() {
                "m" | "male" => eon_core::Gender::Male,
                "f" | "female" => eon_core::Gender::Female,
                _ => return Err(anyhow!("Invalid gender: '{gender}'. Expected 'm' or 'f'")),
            });
        }
        Ok(input)
    }
}

fn list(positions: &[u8]) -> String {
    if positions.is_empty() {
        return "-".to_string();
    }
    positions
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn yao_line(line: &YaoLine) -> String {
    let role = match line.role {
        Some(Role::Subject) => "世",
        Some(Role::Object) => "應",
        None => "  ",
    };
    let mut text = format!(
        "line {}  {} {} {}{} {role} {}",
        line.position,
        line.spirit.hanja(),
        line.relative.hanja(),
        line.najia.hanja(),
        line.element.hanja(),
        line.season.hanja()
    );
    for (set, mark) in [
        (line.residual_qi, "餘氣"),
        (line.void, "空"),
        (line.month_break, "月破"),
        (line.on_month, "臨月"),
        (line.on_day, "臨日"),
        (line.day_clash, "日沖"),
    ] {
        if set {
            text.push(' ');
            text.push_str(mark);
        }
    }
    match &line.clash_effect {
        Some(ClashEffect::HiddenMovement { .. }) => text.push_str(" 暗動"),
        Some(ClashEffect::DayBreak) => text.push_str(" 日破"),
        None => {}
    }
    if let Some(changed) = &line.changed {
        let _ = write!(
            text,
            "  動 -> {} {}{}",
            changed.relative.hanja(),
            changed.najia.hanja(),
            changed.element.hanja()
        );
        for tag in &changed.tags {
            text.push(' ');
            text.push_str(match tag {
                eon_iching::ChangeTag::Advance => "進神",
                eon_iching::ChangeTag::Retreat => "退神",
                eon_iching::ChangeTag::ReturnGenerate => "回頭生",
                eon_iching::ChangeTag::ReturnControl => "回頭剋",
            });
        }
        if changed.void {
            text.push_str(" 化空");
        }
        if changed.month_break {
            text.push_str(" 化月破");
        }
    }
    text
}

fn write_meihua(t: &mut String, m: &MeihuaCast) -> Result<()> {
    writeln!(
        t,
        "[梅花] 動爻 {}  體 {}{}  用 {}{}  {}",
        m.moving_line,
        m.ti.name(),
        m.ti.element().hanja(),
        m.yong.name(),
        m.yong.element().hanja(),
        m.relation.hanja()
    )?;
    writeln!(
        t,
        "  互 {} {}{} (下 {} {}, 上 {} {})  變卦用 {} {}",
        m.mutual.king_wen(),
        m.mutual.name(),
        if m.mutual_from_changed {
            " [from 變卦]"
        } else {
            ""
        },
        m.mutual_lower.trigram.name(),
        m.mutual_lower.relation.hanja(),
        m.mutual_upper.trigram.name(),
        m.mutual_upper.relation.hanja(),
        m.changed_yong.trigram.name(),
        m.changed_yong.relation.hanja()
    )?;
    Ok(())
}

fn write_chart(t: &mut String, chart: &LiuYaoChart) -> Result<()> {
    writeln!(
        t,
        "[Liu Yao] {}宮 {}  month {}  day {}  void {}{}",
        chart.palace.name(),
        chart.generation.hanja(),
        chart.calendar.month_branch.hanja(),
        chart.calendar.day.hanja(),
        chart.void_branches[0].hanja(),
        chart.void_branches[1].hanja()
    )?;
    for line in chart.lines.iter().rev() {
        writeln!(t, "{}", yao_line(line))?;
    }
    for h in &chart.hidden {
        writeln!(
            t,
            "伏神: line {} {} {}{} (飛 {}){}{}",
            h.position,
            h.relative.hanja(),
            h.najia.hanja(),
            h.element.hanja(),
            h.flying.hanja(),
            if h.void { " 空" } else { "" },
            if h.month_break { " 月破" } else { "" }
        )?;
    }
    Ok(())
}

fn write_selection(t: &mut String, s: &UseSelection) -> Result<()> {
    let source = match s.source {
        UseSource::Visible => "visible",
        UseSource::Changed => "changed",
        UseSource::Calendar => "month/day",
        UseSource::Hidden => "hidden",
    };
    let target = match s.target {
        UseTarget::Relative(_) => "",
        UseTarget::Subject => " (世)",
        UseTarget::Object => " (應)",
    };
    let mut calendar = String::new();
    if s.month {
        calendar.push_str(" month");
    }
    if s.day {
        calendar.push_str(" day");
    }
    writeln!(
        t,
        "用神: {}{target} from {source}; visible {}, changed {}, hidden {}{calendar}",
        s.relative.hanja(),
        list(&s.visible),
        list(&s.changed),
        list(&s.hidden)
    )?;
    for (other, positions) in &s.secondary {
        let name = match other {
            UseTarget::Relative(r) => r.hanja(),
            UseTarget::Subject => "世",
            UseTarget::Object => "應",
        };
        writeln!(t, "  also {name}: line {}", list(positions))?;
    }
    writeln!(
        t,
        "  元神 {} {} | 忌神 {} {} | 仇神 {} {}",
        s.yuan.relative.hanja(),
        list(&s.yuan.positions),
        s.ji.relative.hanja(),
        list(&s.ji.positions),
        s.chou.relative.hanja(),
        list(&s.chou.positions)
    )?;
    Ok(())
}

/// The judgment and the texts of the moving lines of each returned hexagram; no line is
/// singled out among them.
fn write_texts(t: &mut String, out: &CastingAnalysisOutput) -> Result<()> {
    let all_moving = out.moving_lines.len() == 6;
    for text in &out.texts {
        if let Some(zh) = &text.zh {
            writeln!(t, "[卦辭] {} {}: {}", text.number, text.name, zh.judgment)?;
            for &p in &out.moving_lines {
                writeln!(t, "[爻辭] {}", zh.lines[usize::from(p) - 1])?;
            }
            if let (true, Some(line)) = (all_moving, &zh.use_line) {
                writeln!(t, "[爻辭] {line}")?;
            }
        }
        if let Some(en) = &text.en {
            writeln!(t, "[Judgment] {} {}: {}", text.number, en.name, en.judgment)?;
            for &p in &out.moving_lines {
                writeln!(t, "[Line {p}] {}", en.lines[usize::from(p) - 1])?;
            }
            if let (true, Some(line)) = (all_moving, &en.use_line) {
                writeln!(t, "[All lines] {line}")?;
            }
        }
    }
    Ok(())
}

fn render_text(out: &CastingAnalysisOutput) -> Result<String> {
    let mut t = String::new();
    let lines: String = out.lines.iter().map(u8::to_string).collect();
    writeln!(t, "== I Ching cast (lines {lines}) ==")?;
    if let Some(meta) = &out.meta {
        writeln!(
            t,
            "Time: {} {} -> corrected {}",
            meta.input_time, meta.analysis_timezone, meta.corrected_time
        )?;
    }
    if let Some(calendar) = &out.calendar {
        if let Some(lunar) = &calendar.lunar {
            writeln!(
                t,
                "Lunar: {} ({}年) month {}{} day {}, hour {}",
                lunar.year,
                lunar.year_branch.hanja(),
                lunar.month,
                if lunar.is_leap_month { " (leap)" } else { "" },
                lunar.day,
                calendar.hour_branch.map_or("-", EarthlyBranch::hanja)
            )?;
        }
    }
    let p = &out.primary;
    writeln!(
        t,
        "Primary: {} {} {} ({} over {})",
        p.number,
        p.symbol,
        p.name,
        p.upper.name(),
        p.lower.name()
    )?;
    if let Some(changed) = &out.changed {
        writeln!(t, "Moving lines: {}", list(&out.moving_lines))?;
        writeln!(
            t,
            "Changed: {} {} {}",
            changed.number, changed.symbol, changed.name
        )?;
    } else {
        writeln!(t, "Moving lines: none")?;
    }
    writeln!(
        t,
        "互 {} {} | 錯 {} {} | 綜 {} {}",
        out.nuclear.number,
        out.nuclear.name,
        out.opposite.number,
        out.opposite.name,
        out.reverse.number,
        out.reverse.name
    )?;
    if let Some(meihua) = &out.meihua {
        write_meihua(&mut t, meihua)?;
    }
    if let Some(chart) = &out.liuyao {
        write_chart(&mut t, chart)?;
    }
    if let Some(selection) = &out.selection {
        write_selection(&mut t, selection)?;
    }
    write_texts(&mut t, out)?;
    Ok(t)
}

pub fn execute(cmd: &CastCommand) -> Result<Rendered> {
    let out = facade::analyze_casting(cmd.to_input()?)?;
    let text = render_text(&out)?;
    Rendered::new(&out, text)
}

pub fn run(cmd: CastCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
