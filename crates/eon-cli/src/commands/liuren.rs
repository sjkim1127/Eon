use anyhow::Result;
use clap::{Args, ValueEnum};
use eon_liuren::{LiurenChart, NoblemanTable, NoblemanTime, SheHaiRule};
use eon_saju::EarthlyBranch;
use eon_service::dto::LiurenAnalysisInput;
use eon_service::facade;
use std::fmt::Write as _;

use super::{BirthArgs, EngineFormat, Rendered};

/// Declares a choice that the CLI and the MCP tool spell the same way.
macro_rules! choice {
    ($(#[$meta:meta])* $name:ident => $target:ty { $($(#[$vmeta:meta])* $variant:ident => $value:expr,)+ }) => {
        $(#[$meta])*
        #[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $name {
            $($(#[$vmeta])* $variant,)+
        }

        impl $name {
            /// Parses the MCP spelling.
            pub fn parse(text: &str) -> Option<Self> {
                Self::from_str(text, false).ok()
            }
        }

        impl From<$name> for $target {
            fn from(arg: $name) -> Self {
                match arg {
                    $($name::$variant => $value,)+
                }
            }
        }
    };
}

choice!(
    /// Day or night 貴人.
    NoblemanArg => NoblemanTime {
        /// Day from the 卯 hour to the 申 hour
        #[default]
        Auto => NoblemanTime::ByHourBranch,
        Day => NoblemanTime::Day,
        Night => NoblemanTime::Night,
    }
);

choice!(
    /// The 貴人 table.
    NoblemanTableArg => NoblemanTable {
        /// 甲戊庚牛羊
        #[default]
        Standard => NoblemanTable::Standard,
        /// 甲羊戊庚牛
        JiaYang => NoblemanTable::JiaYang,
    }
);

choice!(
    /// The 涉害 rule.
    SheHaiArg => SheHaiRule {
        /// Count the harm met on the way home
        #[default]
        Depth => SheHaiRule::Depth,
        /// 孟 before 仲 before 季
        MengZhongJi => SheHaiRule::MengZhongJi,
    }
);

/// A branch in hanzi (`子`) or pinyin (`zi`).
pub fn parse_branch(text: &str) -> Result<EarthlyBranch, String> {
    let text = text.trim();
    EarthlyBranch::ALL
        .into_iter()
        .find(|b| b.hanja() == text || b.english().eq_ignore_ascii_case(text))
        .ok_or_else(|| format!("'{text}' is not a branch (子..亥 or zi..hai)"))
}

#[derive(Args, Debug)]
pub struct LiurenCommand {
    #[command(flatten)]
    pub birth: BirthArgs,

    /// Cast the board for this moment instead of the birth moment ('YYYY-MM-DD HH:MM', local time
    /// of the birthplace). The place and timezone still come from the birth options.
    #[arg(long)]
    pub at: Option<String>,

    /// Cast with this hour branch instead of that of the moment (活時): 子..亥 or zi..hai
    #[arg(long, value_parser = parse_branch)]
    pub hour_branch: Option<EarthlyBranch>,

    /// Month general (月將) instead of the one from the Sun: 子..亥 or zi..hai
    #[arg(long, value_parser = parse_branch)]
    pub month_general: Option<EarthlyBranch>,

    /// Day or night 貴人
    #[arg(long, value_enum, default_value = "auto")]
    pub nobleman: NoblemanArg,

    /// 貴人 table
    #[arg(long, value_enum, default_value = "standard")]
    pub nobleman_table: NoblemanTableArg,

    /// 涉害 rule
    #[arg(long, value_enum, default_value = "depth")]
    pub shehai: SheHaiArg,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

pub fn execute(cmd: &LiurenCommand) -> Result<Rendered> {
    // A divination board reuses the birth options for place and timezone but not its date.
    let mut cast_birth = cmd.birth.clone();
    if let Some(at) = &cmd.at {
        cast_birth.birth = at.clone();
        cast_birth.lunar = false;
        cast_birth.leap = false;
        cast_birth.julian = false;
    }
    let mut input = LiurenAnalysisInput::new(cast_birth.to_analysis_input()?);
    input.hour_branch = cmd.hour_branch;
    input.month_general = cmd.month_general;
    input.options.nobleman_time = cmd.nobleman.into();
    input.options.nobleman_table = cmd.nobleman_table.into();
    input.options.she_hai = cmd.shehai.into();

    let out = facade::analyze_liuren(input)?;
    let text = summary(&out.chart, cmd.at.as_deref())?;
    Ok(Rendered::new(&out, text)?.warned(cast_birth.time_warnings()))
}

fn summary(chart: &LiurenChart, at: Option<&str>) -> Result<String> {
    let mut t = String::new();
    writeln!(t, "== Da Liu Ren ==")?;
    if let Some(at) = at {
        writeln!(t, "Cast for {at}")?;
    }
    writeln!(
        t,
        "Day {}{}  hour {}  month general {} ({})  month {}",
        chart.day.stem.hanja(),
        chart.day.branch.hanja(),
        chart.hour.hanja(),
        chart.month_general.hanja(),
        eon_liuren::month_general_name(chart.month_general),
        chart.month.hanja(),
    )?;
    let nobleman = chart.nobleman;
    writeln!(
        t,
        "貴人 {} ({}, {})",
        nobleman.branch.hanja(),
        if nobleman.night { "夜" } else { "晝" },
        if nobleman.forward { "順" } else { "逆" },
    )?;

    // The traditional layout reads from right to left: the fourth lesson comes first.
    writeln!(t, "四課 (4 3 2 1):")?;
    let row = |cells: Vec<&str>| cells.join("  ");
    let lessons = || chart.lessons.iter().rev();
    writeln!(
        t,
        "  {}",
        row(lessons().map(|l| l.general.hanja()).collect())
    )?;
    writeln!(t, "  {}", row(lessons().map(|l| l.upper.hanja()).collect()))?;
    writeln!(t, "  {}", row(lessons().map(|l| l.lower.hanja()).collect()))?;

    writeln!(t, "三傳 (六親, 遁干, 支, 天將, 旺衰):")?;
    for (name, x) in ["初", "中", "末"].iter().zip(chart.transmissions) {
        writeln!(
            t,
            "  {name}  {} {} {} {} {}{}",
            x.kin.hanja(),
            x.hidden_stem.map_or("-", |s| s.hanja()),
            x.branch.hanja(),
            x.general.hanja(),
            x.state.hanja(),
            if x.void { " 空" } else { "" },
        )?;
    }
    writeln!(
        t,
        "Method: {} / {}{}",
        chart.method.hanja(),
        chart.pattern.hanja(),
        if chart.blocked_transmission {
            " / 杜傳"
        } else {
            ""
        },
    )?;
    writeln!(
        t,
        "Day stem {}, day branch {}",
        chart.day_stem_state.hanja(),
        chart.day_branch_state.hanja()
    )?;
    let tags: Vec<&str> = chart.tags.iter().map(|tag| tag.hanja()).collect();
    writeln!(t, "課體: {}", tags.join(" "))?;
    let stars: Vec<String> = chart
        .stars
        .iter()
        .map(|s| format!("{}{}", s.kind.hanja(), s.value.hanja()))
        .collect();
    writeln!(t, "神煞: {}", stars.join(" "))?;

    // The heaven plate on its ring: 巳午未申 on top, 寅丑子亥 at the bottom.
    let cell = |ground: EarthlyBranch| {
        let p = chart.plate[usize::from(ground.index())];
        format!("{}{}", p.heaven.hanja(), p.general.hanja())
    };
    use EarthlyBranch::{Chen, Chou, Hai, Mao, Shen, Si, Wei, Wu, Xu, Yin, You, Zi};
    writeln!(t, "天盤:")?;
    let gap = "　".repeat(8);
    writeln!(t, "  {}", [Si, Wu, Wei, Shen].map(cell).join("  "))?;
    for (left, right) in [(Chen, You), (Mao, Xu)] {
        writeln!(t, "  {}{gap}{}", cell(left), cell(right))?;
    }
    writeln!(t, "  {}", [Yin, Chou, Zi, Hai].map(cell).join("  "))?;
    Ok(t)
}

pub fn run(cmd: LiurenCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
