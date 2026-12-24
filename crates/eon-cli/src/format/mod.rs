pub mod agent;
pub mod markdown;

use chrono::Datelike;
use eon_service::birth::civil_date;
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
