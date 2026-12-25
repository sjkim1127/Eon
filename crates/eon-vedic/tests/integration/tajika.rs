use crate::common;

use common::create_test_chart;
use eon_vedic::analysis::report::TajikaReport;
use eon_vedic::analysis::tajika::TajikaEngine;
use eon_vedic::chart::VedicChart;
use eon_vedic::planets::VedicPlanet;

#[test]
fn test_36_sahams_completeness_and_bounds() {
    let chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);
    let sahams = TajikaEngine::calculate_all_sahams(&chart);

    assert_eq!(
        sahams.len(),
        36,
        "Should calculate exactly 36 classical Tajika Sahams"
    );

    for saham in &sahams {
        assert!(
            saham.longitude >= 0.0 && saham.longitude < 360.0,
            "Saham longitude out of bounds: {}",
            saham.longitude
        );
        assert!(
            saham.rasi >= 1 && saham.rasi <= 12,
            "Saham rasi out of bounds: {}",
            saham.rasi
        );
        assert!(
            saham.house >= 1 && saham.house <= 12,
            "Saham house out of bounds: {}",
            saham.house
        );
        assert!(!saham.name.is_empty());
        assert!(!saham.name_kr.is_empty());
        assert!(!saham.formula.is_empty());
    }
}

#[test]
fn test_mudda_dasha_total_duration_invariants() {
    let chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);
    let mudda = TajikaEngine::calculate_mudda_dasha(&chart);

    // All 9 lords, and the first one again for the part of its period that had passed.
    assert_eq!(mudda.len(), 10);
    assert_eq!(mudda[0].planet, mudda[9].planet);

    let total_days: f64 = mudda.iter().map(|m| m.duration_days).sum();
    let expected_days = 365.25;

    assert!(
        (total_days - expected_days).abs() < 1.0,
        "Total Mudda Dasha days ({}) should match annual solar year (~365.25)",
        total_days
    );

    let last_period = mudda.last().unwrap();
    assert!((last_period.end_day_offset - expected_days).abs() < 1.0);
}

#[test]
fn test_pancha_vargeeya_bala_range() {
    let chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);
    let bala = TajikaEngine::calculate_pancha_vargeeya_bala(&chart);

    assert_eq!(
        bala.len(),
        7,
        "Pancha Vargeeya Bala calculates 7 traditional planets"
    );

    for pvb in &bala {
        assert!(pvb.kshetra_bala >= 0.0 && pvb.kshetra_bala <= 30.0);
        assert!(pvb.uchcha_bala >= 0.0 && pvb.uchcha_bala <= 20.0);
        assert!(pvb.hadda_bala >= 0.0 && pvb.hadda_bala <= 15.0);
        assert!(pvb.drekkana_bala >= 0.0 && pvb.drekkana_bala <= 10.0);
        assert!(pvb.navamsha_bala >= 0.0 && pvb.navamsha_bala <= 10.0);
        assert!(pvb.total_virupas >= 0.0 && pvb.total_virupas <= 25.0);
        assert!(!pvb.grade.is_empty());
    }
}

#[test]
fn test_tajika_yogas_detection() {
    let chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);
    let yogas = TajikaEngine::detect_tajika_yogas(&chart);

    assert!(
        !yogas.is_empty(),
        "Should detect at least one Tajika yoga in sample chart"
    );

    for yoga in &yogas {
        assert!(!yoga.name.is_empty());
        assert!(!yoga.name_kr.is_empty());
        assert!(!yoga.description.is_empty());
    }
}

#[test]
fn test_muntha_12_houses_progression() {
    let chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);

    for age in 1..=12 {
        let muntha = TajikaEngine::analyze_muntha(&chart, 1, age);
        assert_eq!(muntha.muntha_rasi, (age - 1) as u8 % 12 + 1);
        assert!(!muntha.summary.is_empty());
        assert!(!muntha.details.is_empty());
    }
}

#[test]
fn test_tajika_report_generate_integration() {
    let chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);
    let report = TajikaReport::generate(&chart, 1, 20);

    assert_eq!(report.sahams.len(), 36);
    assert_eq!(report.mudda_dasha.len(), 10);
    assert_eq!(report.pancha_vargeeya_bala.len(), 7);
    assert!(report.muntha_analysis.is_some());
    assert!(report.year_lord.is_some());
}

/// A chart holding only the listed planets, at the given sidereal longitudes.
fn chart_with(ascendant_rasi: u8, placed: &[(VedicPlanet, f64)]) -> VedicChart {
    let mut chart = create_test_chart(1990, 5, 15, 12, 37.5, 127.0);
    chart.ascendant.rasi = ascendant_rasi;
    chart
        .planets
        .retain(|p| placed.iter().any(|(q, _)| *q == p.planet));
    for position in &mut chart.planets {
        let (_, degrees) = placed.iter().find(|(q, _)| *q == position.planet).unwrap();
        position.sidereal_deg = *degrees;
        position.rasi = (*degrees / 30.0) as u8 + 1;
        position.is_retrograde = false;
    }
    chart
}

fn yoga_names(chart: &VedicChart) -> Vec<(String, Vec<VedicPlanet>)> {
    TajikaEngine::detect_tajika_yogas(chart)
        .into_iter()
        .map(|y| (y.name, y.planets_involved))
        .collect()
}

#[test]
fn ithasala_is_read_from_mean_speed_and_degrees_within_the_sign() {
    use VedicPlanet::{Jupiter, Saturn};
    // Jupiter is faster than Saturn. Trine signs, Jupiter at the lower degree: applying,
    // although the longitudes are 120 degrees apart.
    let applying = chart_with(1, &[(Saturn, 130.0), (Jupiter, 6.0)]);
    let names = yoga_names(&applying);
    assert_eq!(names[0].0, "Ithasala Yoga", "{names:?}");
    assert_eq!(
        names[0].1,
        vec![Jupiter, Saturn],
        "the faster planet comes first"
    );
    // Jupiter past Saturn by 4 degrees: separating.
    let separating = chart_with(1, &[(Saturn, 130.0), (Jupiter, 14.0)]);
    assert_eq!(yoga_names(&separating)[0].0, "Esharapha Yoga");
    // Outside the combined orb (9 + 9) / 2, and in signs without an aspect: nothing.
    assert!(yoga_names(&chart_with(1, &[(Saturn, 145.0), (Jupiter, 1.0)])).is_empty());
    assert!(yoga_names(&chart_with(1, &[(Saturn, 40.0), (Jupiter, 6.0)])).is_empty());
}

#[test]
fn a_retrograde_faster_planet_forms_no_ithasala() {
    use VedicPlanet::{Jupiter, Saturn};
    let mut chart = chart_with(1, &[(Saturn, 130.0), (Jupiter, 6.0)]);
    for position in &mut chart.planets {
        position.is_retrograde = position.planet == Jupiter;
    }
    assert!(yoga_names(&chart).is_empty());
}

#[test]
fn kamboola_needs_the_moon_in_ithasala_with_a_pair_of_the_lagna_lord() {
    use VedicPlanet::{Mars, Moon, Saturn};
    // Aries rising: Mars is the lagna lord and applies to Saturn.
    let pair = [(Mars, 5.0), (Saturn, 128.0)];
    let with_moon = chart_with(1, &[pair[0], pair[1], (Moon, 242.0)]);
    assert!(yoga_names(&with_moon).contains(&("Kamboola Yoga".into(), vec![Mars, Saturn, Moon])));
    // The Moon past both of them forms no Ithasala, so there is no Kamboola.
    let without = chart_with(1, &[pair[0], pair[1], (Moon, 260.0)]);
    assert!(!yoga_names(&without)
        .iter()
        .any(|(n, _)| n == "Kamboola Yoga"));
}

#[test]
fn pancha_vargeeya_bala_follows_the_tajika_tables() {
    // Mars at 10 Aries: own sign; 108 degrees from the debilitation point; 10 Aries lies in Venus's Hadda (6-12 degrees); second decan of Aries
    // belongs to the Sun; the navamsha of 10 Aries is Cancer (Moon).
    let chart = chart_with(
        1,
        &[
            (VedicPlanet::Mars, 10.0),
            (VedicPlanet::Venus, 70.0), // 3rd from Mars: a friend
            (VedicPlanet::Sun, 100.0),  // 4th from Mars: an enemy
            (VedicPlanet::Moon, 40.0),  // 2nd from Mars: neutral
        ],
    );
    let mars = TajikaEngine::calculate_pancha_vargeeya_bala(&chart)
        .into_iter()
        .find(|b| b.planet == VedicPlanet::Mars)
        .unwrap();
    assert_eq!(mars.kshetra_bala, 30.0);
    // Debilitation point 118 degrees: (118 - 10) / 9.
    assert!((mars.uchcha_bala - 12.0).abs() < 1e-9);
    assert_eq!(mars.hadda_bala, 11.25);
    assert_eq!(mars.drekkana_bala, 2.5);
    assert_eq!(mars.navamsha_bala, 2.5);
    assert!((mars.total_virupas - 58.25 / 4.0).abs() < 1e-9);
    assert!(mars.grade.starts_with("Poorna"), "{}", mars.grade);
}

#[test]
fn mudda_dasha_starts_from_the_natal_moon_and_the_completed_years() {
    // Natal Moon a quarter into Ashwini (nakshatra 1), 30 completed years:
    // (30 + 1 - 2) mod 9 = 2, the Moon (30 days), with three quarters left.
    let periods = TajikaEngine::calculate_mudda_dasha_for(360.0 / 27.0 / 4.0, 30, 360.0);
    assert_eq!(periods[0].planet, VedicPlanet::Moon);
    assert!((periods[0].duration_days - 22.5).abs() < 1e-9);
    assert_eq!(periods[1].planet, VedicPlanet::Mars);
    assert_eq!(periods.len(), 10);
    assert_eq!(periods[9].planet, VedicPlanet::Moon);
    assert!((periods[9].duration_days - 7.5).abs() < 1e-9);
    assert!((periods[9].end_day_offset - 360.0).abs() < 1e-9);
}
