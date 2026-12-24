use anyhow::Result;
use clap::Args;
use eon_service::dto::{HexagramReference, HexagramText};
use eon_service::facade;
use std::fmt::Write as _;

use super::cast::TextsArg;
use super::{EngineFormat, Rendered};

#[derive(Args, Debug)]
pub struct HexagramCommand {
    /// King Wen number (1-64), Chinese name (恒, 恆) or hexagram symbol (䷟)
    pub query: String,

    /// Texts to include: zh (default), en (Legge 1882), both, none
    #[arg(long, value_enum, default_value = "zh")]
    pub texts: TextsArg,

    /// Output format: json (default), text
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: EngineFormat,
}

/// The full record of one hexagram.
fn write_text(t: &mut String, text: &HexagramText) -> Result<()> {
    if let Some(zh) = &text.zh {
        writeln!(t, "[卦辭] {}", zh.judgment)?;
        writeln!(t, "[彖] {}", zh.tuan)?;
        writeln!(t, "[大象] {}", zh.great_image)?;
        for (line, image) in zh.lines.iter().zip(&zh.line_images) {
            writeln!(t, "[爻辭] {line} [小象] {image}")?;
        }
        if let Some(line) = &zh.use_line {
            let image = zh.use_line_image.as_deref().unwrap_or_default();
            writeln!(t, "[爻辭] {line} [小象] {image}")?;
        }
    }
    if let Some(en) = &text.en {
        writeln!(t, "[Judgment] {} ({})", en.judgment, en.name)?;
        writeln!(t, "[Tuan] {}", en.tuan.join(" "))?;
        writeln!(t, "[Great Image] {}", en.great_image)?;
        for (i, (line, image)) in en.lines.iter().zip(&en.line_images).enumerate() {
            writeln!(t, "[Line {}] {line} [Image] {image}", i + 1)?;
        }
        if let Some(line) = &en.use_line {
            let image = en.use_line_image.as_deref().unwrap_or_default();
            writeln!(t, "[All lines] {line} [Image] {image}")?;
        }
    }
    Ok(())
}

fn render_text(r: &HexagramReference) -> Result<String> {
    let mut t = String::new();
    let h = &r.hexagram;
    writeln!(
        t,
        "{} {} {} ({} over {})",
        h.number,
        h.symbol,
        h.name,
        h.upper.name(),
        h.lower.name()
    )?;
    writeln!(
        t,
        "{}宮 {}  世 {}  應 {}",
        r.palace.name(),
        r.generation.hanja(),
        r.shi,
        r.ying
    )?;
    writeln!(
        t,
        "互 {} {} | 錯 {} {} | 綜 {} {}",
        r.nuclear.number,
        r.nuclear.name,
        r.opposite.number,
        r.opposite.name,
        r.reverse.number,
        r.reverse.name
    )?;
    if let Some(text) = &r.text {
        write_text(&mut t, text)?;
    }
    Ok(t)
}

pub fn execute(cmd: &HexagramCommand) -> Result<Rendered> {
    let reference = facade::hexagram_reference(&cmd.query, cmd.texts.into())?;
    let text = render_text(&reference)?;
    Rendered::new(&reference, text)
}

pub fn run(cmd: HexagramCommand) -> Result<()> {
    println!("{}", execute(&cmd)?.render(cmd.format)?);
    Ok(())
}
