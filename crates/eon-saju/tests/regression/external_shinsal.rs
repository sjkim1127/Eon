//! Shinsal rules corrected after comparison with published tables.

use chrono::{TimeZone, Utc};
use eon_core::Gender;
use eon_saju::analysis::periodic_luck::YearlyLuck;
use eon_saju::analysis::spirit_markers::{PillarPosition, SpiritMarker, SpiritMarkerAnalysis};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};

/// A chart from four sexagenary indices (0 = 甲子).
fn chart(year: i32, month: i32, day: i32, hour: i32) -> FourPillars {
    FourPillars {
        year: GanZi::from_index(year),
        month: GanZi::from_index(month),
        day: GanZi::from_index(day),
        hour: Some(GanZi::from_index(hour)),
        birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
        gender: Gender::Male,
        raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
        supplementary_pillars: Default::default(),
    }
}

fn positions(p: &FourPillars, marker: SpiritMarker) -> Vec<PillarPosition> {
    SpiritMarkerAnalysis::from_pillars(p)
        .markers
        .iter()
        .filter(|m| m.marker == marker)
        .map(|m| m.position)
        .collect()
}

#[test]
fn tianwen_is_the_heavenly_gate_xu_and_hai() {
    // Branches: 子, 丑, 戌, 亥.
    let p = chart(0, 1, 10, 11);
    assert_eq!(
        positions(&p, SpiritMarker::Tianwen),
        [PillarPosition::Day, PillarPosition::Hour]
    );
}

#[test]
fn yuanzhen_is_read_from_the_year_and_the_day_branch() {
    // Year 子, day 寅, hour 酉: 寅酉 is a pair of the day branch only.
    let p = chart(0, 0, 2, 9);
    assert_eq!(
        positions(&p, SpiritMarker::Yuanzhen),
        [PillarPosition::Hour]
    );
}

#[test]
fn a_samjae_year_is_named_in_the_yearly_luck() {
    // Born in a 子 year; 寅, 卯 and 辰 years are the three calamity years.
    let natal = chart(0, 2, 4, 6);
    let events = |year: i32| {
        YearlyLuck::calculate(year, &natal)
            .special_events
            .join(", ")
    };
    assert!(events(2022).contains("Entrance Samjae"), "{}", events(2022));
    assert!(events(2023).contains("Dwelling Samjae"));
    assert!(events(2024).contains("Exit Samjae"));
    assert!(!events(2025).contains("Samjae"));
}

#[test]
fn panan_is_written_with_the_saddle_character() {
    assert_eq!(SpiritMarker::Banan.hanja(), "攀鞍煞");
}
