//! Four-pillar oracle from `lunar_python`'s independent EightChar implementation.
//!
//! Covers solar inputs across 1901–2099 (staying clear of solar-term
//! boundary instants) and lunar inputs including leap months.

use eon_saju::{FourPillars, GanZi, SajuInput};
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct PillarInput {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    is_lunar: bool,
    is_leap_month: bool,
    timezone_offset_h: f32,
}

#[derive(Debug, Deserialize)]
struct ExpectedPillars {
    year: String,
    month: String,
    day: String,
    hour: String,
}

#[derive(Debug, Deserialize)]
struct PillarOracleCase {
    #[serde(rename = "input")]
    input: PillarInput,
    expected: ExpectedPillars,
}

fn ganzi_string(ganzi: &GanZi) -> String {
    format!("{}{}", ganzi.stem.hanja(), ganzi.branch.hanja())
}

#[test]
fn four_pillars_match_lunar_python_oracle() {
    let data = fs::read_to_string("tests/fixtures/pillars_oracle.json")
        .expect("Unable to read pillars_oracle.json");
    let cases: Vec<PillarOracleCase> =
        serde_json::from_str(&data).expect("pillars_oracle.json is not valid JSON");
    assert!(cases.len() >= 100, "expected a broad pillar oracle set");

    let mut saw_lunar = false;
    let mut saw_leap = false;

    for (idx, case) in cases.iter().enumerate() {
        let inp = &case.input;
        saw_lunar |= inp.is_lunar;
        saw_leap |= inp.is_lunar && inp.is_leap_month;
        let input = if inp.is_lunar {
            SajuInput::new_lunar(
                inp.year,
                inp.month,
                inp.day,
                inp.hour,
                inp.minute,
                inp.is_leap_month,
            )
        } else {
            SajuInput::new_solar(inp.year, inp.month, inp.day, inp.hour, inp.minute)
        }
        .with_timezone_offset(inp.timezone_offset_h);

        let pillars = FourPillars::calculate(&input)
            .unwrap_or_else(|e| panic!("case {idx} ({inp:?}) failed: {e}"));
        let hour = pillars
            .hour
            .as_ref()
            .unwrap_or_else(|| panic!("case {idx}: hour pillar missing"));

        assert_eq!(
            ganzi_string(&pillars.year),
            case.expected.year,
            "case {idx} ({inp:?}) year pillar"
        );
        assert_eq!(
            ganzi_string(&pillars.month),
            case.expected.month,
            "case {idx} ({inp:?}) month pillar"
        );
        assert_eq!(
            ganzi_string(&pillars.day),
            case.expected.day,
            "case {idx} ({inp:?}) day pillar"
        );
        assert_eq!(
            ganzi_string(hour),
            case.expected.hour,
            "case {idx} ({inp:?}) hour pillar"
        );
    }

    assert!(saw_lunar, "fixture must include lunar inputs");
    assert!(saw_leap, "fixture must include leap-month inputs");
}
