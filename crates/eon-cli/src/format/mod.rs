pub mod agent;
pub mod markdown;

use eon_service::dto::SkippedEngine;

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
