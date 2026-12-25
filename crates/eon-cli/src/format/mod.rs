pub mod agent;
pub mod markdown;

use crate::commands::group_by;
use chrono::Datelike;
use eon_service::birth::civil_date;
use eon_service::dto::SymbolInterpretation;
use eon_service::dto::{AnalysisInput, InputCalendar, LunarStandard, SkippedEngine};

/// The Gregorian civil date of the birth, which decides the standard meridian.
fn birth_civil_ymd(input: &AnalysisInput) -> (i32, u32, u32) {
    // The engines have accepted the input, so it converts.
    civil_date(input).map_or((input.year, input.month, input.day), |d| {
        (d.year(), d.month(), d.day())
    })
}

/// The birth date of a report header: a Gregorian date as it is, any other calendar with its
/// name and the Gregorian date it stands for.
fn birth_date_label(input: &AnalysisInput) -> String {
    let (year, month, day) = (input.year, input.month, input.day);
    let entered = format!("{year:04}-{month:02}-{day:02}");
    let calendar = InputCalendar::of(input);
    if calendar.is_gregorian() {
        return entered;
    }
    let (gy, gm, gd) = birth_civil_ymd(input);
    let gregorian = format!("{gy:04}-{gm:02}-{gd:02}");
    if calendar == InputCalendar::Julian {
        return format!("{entered} (Julian calendar; Gregorian {gregorian})");
    }
    let name = match input.lunar_calendar {
        LunarStandard::Korean => "Korean",
        LunarStandard::Chinese => "Chinese",
    };
    if input.is_leap_month {
        format!(
            "{year:04}-L{month:02}-{day:02} ({name} lunar calendar, leap month; Gregorian {gregorian})"
        )
    } else {
        format!("{entered} ({name} lunar calendar; Gregorian {gregorian})")
    }
}

/// Handbook decoders with identical text are listed once, under all their symbol names.
fn merged_symbols(symbols: &[SymbolInterpretation]) -> Vec<(String, &SymbolInterpretation)> {
    let text = |s: &SymbolInterpretation| {
        [
            s.engine.clone(),
            s.classical_grounding.clone(),
            s.modern_translation.clone(),
            s.shadow_and_caution.clone(),
            s.tactical_remedy.clone(),
        ]
    };
    group_by(symbols.iter(), |s| text(s))
        .into_iter()
        .map(|(_, group)| {
            let count = group.len();
            let mut names: Vec<&str> = Vec::new();
            for s in &group {
                if !names.contains(&s.symbol.as_str()) {
                    names.push(&s.symbol);
                }
            }
            let mut heading = names.join(" / ");
            if count > 1 {
                heading.push_str(&format!(" ×{count}"));
            }
            (heading, group[0])
        })
        .collect()
}

/// `- **Label**: value` bullets.
fn push_fields(out: &mut String, fields: &[(&str, String)]) {
    for (label, value) in fields {
        out.push_str(&format!("- **{label}**: {value}\n"));
    }
}

/// A labelled bullet with one indented row per entry.
fn push_rows(out: &mut String, label: &str, rows: &[String]) {
    out.push_str(&format!("- **{label}**:\n"));
    for row in rows {
        out.push_str(&format!("  - {row}\n"));
    }
}

/// Block quote that names each engine without a result and why; empty when all ran.
fn skipped_engines_note(heading: &str, skipped: &[SkippedEngine]) -> String {
    if skipped.is_empty() {
        return String::new();
    }
    let mut note = format!("> **{heading}**\n");
    for s in skipped {
        note.push_str(&format!("> - **{}**: {}\n", s.engine, s.reason));
    }
    note.push('\n');
    note
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use eon_service::facade;

    #[test]
    fn readable_formats_show_the_western_vedic_and_qimen_additions() {
        let input = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.978);
        let now = chrono::Utc.with_ymd_and_hms(2024, 3, 15, 0, 0, 0).unwrap();
        let o = facade::analyze_all_synthesized_at(input, true, None, now).unwrap();
        for format in [
            agent::format_agent_context,
            markdown::format_markdown_report,
        ] {
            let text = format(
                &o.input,
                Some(&o.saju),
                o.vedic.as_ref(),
                o.western.as_ref(),
                o.zwds.as_ref(),
                o.qimen.as_ref(),
                o.numerology.as_ref(),
                Some(&o.handbook),
                &o.skipped_engines,
                now,
            );
            for label in [
                "**Accidental Dignities (Lilly)**: Sun ",
                "**Receptions**: ",
                "**Mrityu bhaga**: ",
                "**64th navamsa lord**: ",
                "**22nd drekkana lord**: ",
                "**Sarvatobhadra transit vedha**: ",
                "**Kota chakra transits**: ",
                "**Seasonal strength",
            ] {
                assert!(text.contains(label), "missing {label} in {text}");
            }
        }
    }
}
