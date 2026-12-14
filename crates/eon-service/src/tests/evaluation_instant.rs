//! Every time-dependent service result follows the explicit evaluation instant
//! and never the system clock (issue #68).

use crate::dto::*;
use crate::facade;
use chrono::{DateTime, TimeZone, Utc};

/// 1990-05-15 10:30 KST: its Vimshottari Rahu Mahadasha gives way to Jupiter
/// at 2030-09-29 02:23 UTC.
fn birth() -> AnalysisInput {
    AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.978)
}

fn utc(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap()
}

fn vedic_at(evaluation: DateTime<Utc>) -> VedicAnalysisOutput {
    facade::analyze_vedic(VedicAnalysisInput::new(
        birth(),
        Some(false),
        Some(evaluation),
    ))
    .unwrap()
}

fn json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

#[test]
fn vedic_output_is_identical_for_the_same_evaluation_instant() {
    let evaluation = utc(2030, 9, 28);
    let first = vedic_at(evaluation);
    // A call at a far-away instant in between must not leak into the next result.
    vedic_at(utc(2100, 1, 1));
    let second = vedic_at(evaluation);
    assert_eq!(json(&first), json(&second));
}

#[test]
fn vedic_dasha_focus_switches_across_the_rahu_jupiter_transition() {
    for (evaluation, focus) in [
        (utc(2030, 9, 28), "Current Major Period: Rahu"),
        (utc(2030, 9, 30), "Current Major Period: Jupiter"),
    ] {
        let out = vedic_at(evaluation);
        assert_eq!(out.report.dasha_focus, focus);
        assert_eq!(
            out.chart.analysis_report.as_ref().unwrap().dasha_focus,
            focus
        );
    }
}

#[test]
fn zwds_default_target_year_is_the_evaluation_year() {
    let implicit = facade::analyze_zwds_at(
        ZwdsAnalysisInput::new(birth(), true, None),
        utc(2030, 9, 28),
    )
    .unwrap();
    let explicit = facade::analyze_zwds_at(
        ZwdsAnalysisInput::new(birth(), true, Some(2030)),
        utc(2100, 1, 1),
    )
    .unwrap();
    assert_eq!(implicit.current_liu_nian.year, 2030);
    assert_eq!(json(&implicit), json(&explicit));
}

#[test]
fn numerology_default_target_date_is_the_evaluation_date() {
    let name = Some("John Smith".to_string());
    let implicit = facade::analyze_numerology_at(
        NumerologyAnalysisInput::new(birth(), name.clone(), None),
        utc(2030, 9, 28),
    )
    .unwrap();
    let explicit = facade::analyze_numerology_at(
        NumerologyAnalysisInput::new(birth(), name, None).with_target_date(2030, 9, 28),
        utc(2100, 1, 1),
    )
    .unwrap();
    assert_eq!(json(&implicit), json(&explicit));
}

#[test]
fn tier_age_is_taken_at_the_evaluation_instant() {
    let saju = facade::analyze_saju(SajuAnalysisInput::new(birth(), true, false, None)).unwrap();
    let omni = |evaluation| {
        facade::analyze_destiny_tier_omni_at(
            OmniDestinyTierInput {
                saju: saju.clone(),
                vedic: None,
                western: None,
                zwds: None,
                human_design: None,
                qimen: None,
                numerology: None,
                transit: None,
            },
            evaluation,
        )
        .unwrap()
    };
    // Age 10 in 2000 and 70 in 2060.
    assert_eq!(omni(utc(2000, 1, 1)).profile, "growth");
    assert_eq!(omni(utc(2060, 1, 1)).profile, "stable");
    assert_eq!(json(&omni(utc(2000, 1, 1))), json(&omni(utc(2000, 1, 1))));
}

#[test]
fn love_report_year_window_starts_at_the_evaluation_year() {
    let report = facade::generate_themed_report_at(
        ThemedReportInput {
            base: SajuAnalysisInput::new(birth(), true, false, None),
            theme: ReportTheme::LoveAndMarriage,
            user_name: "You".to_string(),
        },
        utc(2030, 9, 28),
    )
    .unwrap();
    assert!(report.content.contains("| Year 2030 |"));
    assert!(report.content.contains("| Year 2034 |"));
    assert!(!report.content.contains("| Year 2035 |"));
}

#[test]
fn synthesized_analysis_threads_the_evaluation_instant_everywhere() {
    let evaluation = utc(2030, 9, 28);
    let first = facade::analyze_all_synthesized_at(birth(), true, None, evaluation).unwrap();
    let second = facade::analyze_all_synthesized_at(birth(), true, None, evaluation).unwrap();
    assert_eq!(json(&first), json(&second));

    let vedic = first.vedic.as_ref().unwrap();
    assert_eq!(vedic.report.dasha_focus, "Current Major Period: Rahu");
    assert_eq!(json(vedic), json(&vedic_at(evaluation)));
    assert_eq!(first.zwds.as_ref().unwrap().current_liu_nian.year, 2030);

    let later = facade::analyze_all_synthesized_at(birth(), true, None, utc(2030, 9, 30)).unwrap();
    assert_eq!(
        later.vedic.as_ref().unwrap().report.dasha_focus,
        "Current Major Period: Jupiter"
    );
}
