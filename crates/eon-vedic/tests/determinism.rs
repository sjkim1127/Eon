//! The chart and report are pure functions of the birth input, the configuration
//! and an explicit evaluation instant (issue #68): nothing here depends on the
//! system clock.

use chrono::{DateTime, TimeZone, Utc};
use eon_vedic::analysis::dasha::VimshottariDasha;
use eon_vedic::analysis::report::VedicAnalysisReport;
use eon_vedic::chart::{VedicChart, VedicChartCalculator};
use eon_vedic::planets::VedicPlanet;

const LAT: f64 = 37.5665;
const LON: f64 = 126.978;

/// 1990-05-15 10:30 KST. Its Vimshottari Mahadashas run Sun, Moon, Mars, Rahu,
/// then Jupiter from 2030-09-29 02:23 UTC.
fn birth() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap()
}

fn utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap()
}

fn report(chart: &VedicChart) -> &VedicAnalysisReport {
    chart.analysis_report.as_ref().expect("analysis report")
}

#[test]
fn natal_chart_needs_neither_clock_nor_report() {
    let calculator = VedicChartCalculator::new();
    let natal = calculator.calculate_natal(birth(), LAT, LON).unwrap();
    assert!(natal.analysis_report.is_none());

    // The geometry equals that of the full chart at any evaluation instant.
    for evaluation in [utc(2000, 1, 1, 0, 0), utc(2100, 1, 1, 0, 0)] {
        let mut full = calculator
            .calculate_at(birth(), LAT, LON, evaluation)
            .unwrap();
        assert!(full.analysis_report.is_some());
        full.analysis_report = None;
        assert_eq!(format!("{full:?}"), format!("{natal:?}"));
    }
}

#[test]
fn same_evaluation_instant_gives_identical_chart() {
    let calculator = VedicChartCalculator::new();
    let evaluation = utc(2000, 1, 1, 0, 0);

    let first = calculator
        .calculate_at(birth(), LAT, LON, evaluation)
        .unwrap();
    // A call at another instant in between must not leak into the next result.
    calculator
        .calculate_at(birth(), LAT, LON, utc(2100, 1, 1, 0, 0))
        .unwrap();
    let second = calculator
        .calculate_at(birth(), LAT, LON, evaluation)
        .unwrap();

    assert_eq!(format!("{first:?}"), format!("{second:?}"));
    assert_eq!(
        serde_json::to_string(&first).unwrap(),
        serde_json::to_string(&second).unwrap()
    );
    // A fixed expectation fails if the focus were taken from the real clock.
    assert_eq!(report(&first).dasha_focus, "Current Major Period: Moon");
}

#[test]
fn evaluation_instant_only_changes_the_dasha_focus() {
    let calculator = VedicChartCalculator::new();
    let early = calculator
        .calculate_at(birth(), LAT, LON, utc(2000, 1, 1, 0, 0))
        .unwrap();
    let late = calculator
        .calculate_at(birth(), LAT, LON, utc(2100, 1, 1, 0, 0))
        .unwrap();

    assert_eq!(report(&early).dasha_focus, "Current Major Period: Moon");
    assert_eq!(report(&late).dasha_focus, "Current Major Period: Venus");

    let mut late_report = report(&late).clone();
    late_report.dasha_focus = report(&early).dasha_focus.clone();
    assert_eq!(format!("{late_report:?}"), format!("{:?}", report(&early)));
}

#[test]
fn dasha_focus_follows_explicit_instants_around_rahu_jupiter_transition() {
    let calculator = VedicChartCalculator::new();
    let natal = calculator.calculate_natal(birth(), LAT, LON).unwrap();
    let moon = natal
        .planets
        .iter()
        .find(|p| p.planet == VedicPlanet::Moon)
        .unwrap();
    let timeline = VimshottariDasha::calculate_timeline(birth(), moon.sidereal_deg, 1);

    let before = utc(2030, 9, 28, 0, 0);
    let after = utc(2030, 9, 30, 0, 0);

    // The fixture brackets the real Rahu -> Jupiter boundary of this chart.
    let jupiter = timeline
        .iter()
        .position(|d| d.planet == VedicPlanet::Jupiter)
        .unwrap();
    assert_eq!(timeline[jupiter - 1].planet, VedicPlanet::Rahu);
    let boundary = timeline[jupiter].start_date;
    assert!(before < boundary && boundary < after, "boundary {boundary}");

    for (evaluation, lord, focus) in [
        (before, VedicPlanet::Rahu, "Current Major Period: Rahu"),
        (after, VedicPlanet::Jupiter, "Current Major Period: Jupiter"),
    ] {
        assert_eq!(
            VimshottariDasha::period_at(&timeline, evaluation).map(|d| d.planet),
            Some(lord)
        );
        let chart = calculator
            .calculate_at(birth(), LAT, LON, evaluation)
            .unwrap();
        assert_eq!(report(&chart).dasha_focus, focus);
        let generated =
            VedicAnalysisReport::generate_at(&natal, birth(), natal.ascendant.rasi, evaluation);
        assert_eq!(generated.dasha_focus, focus);
    }

    // Periods are half-open: the boundary instant belongs to Jupiter.
    assert_eq!(
        VedicAnalysisReport::dasha_focus_at(&timeline, boundary),
        "Current Major Period: Jupiter"
    );
    assert_eq!(
        VedicAnalysisReport::dasha_focus_at(&timeline, utc(1900, 1, 1, 0, 0)),
        "Dasha info unavailable"
    );
}

#[test]
fn solar_return_is_deterministic_for_an_explicit_instant() {
    let calculator = VedicChartCalculator::new();
    let evaluation = utc(2030, 9, 30, 0, 0);
    let first = calculator
        .calculate_solar_return_at(birth(), LAT, LON, 2030, evaluation)
        .unwrap();
    let second = calculator
        .calculate_solar_return_at(birth(), LAT, LON, 2030, evaluation)
        .unwrap();
    assert_eq!(format!("{first:?}"), format!("{second:?}"));

    let mut later = calculator
        .calculate_solar_return_at(birth(), LAT, LON, 2030, utc(2100, 1, 1, 0, 0))
        .unwrap();
    assert_ne!(report(&later).dasha_focus, report(&first).dasha_focus);
    later.analysis_report.as_mut().unwrap().dasha_focus = report(&first).dasha_focus.clone();
    assert_eq!(format!("{later:?}"), format!("{first:?}"));
}
