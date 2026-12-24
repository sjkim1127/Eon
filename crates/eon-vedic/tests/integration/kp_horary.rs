use chrono::{TimeZone, Utc};
use eon_vedic::core::chart::VedicChartCalculator;
use eon_vedic::core::config::{AyanamsaSystem, VedicConfig};
use eon_vedic::core::planets::VedicPlanet;
use eon_vedic::kp_horary::{division, divisions, KpHoraryChart};

#[test]
fn the_zodiac_has_249_contiguous_divisions() {
    let all = divisions();
    assert_eq!(all.len(), 249);
    assert_eq!(all[0].start, 0.0);
    assert!((all[248].end - 360.0).abs() < 1e-9);
    for pair in all.windows(2) {
        assert_eq!(pair[0].end, pair[1].start);
        assert_eq!(pair[0].number + 1, pair[1].number);
    }
}

#[test]
fn known_divisions() {
    use VedicPlanet::{Jupiter, Ketu, Mars, Rahu, Sun, Venus};
    let d = division(1).unwrap();
    assert_eq!((d.sign_lord, d.star_lord, d.sub_lord), (Mars, Ketu, Ketu));
    let d = division(2).unwrap();
    assert_eq!((d.sub_lord, d.start), (Venus, 7.0 / 9.0));
    // Krittika (Sun) Rahu sub crosses 30° and takes two numbers.
    let a = division(22).unwrap();
    let b = division(23).unwrap();
    assert_eq!(
        (a.rasi, a.star_lord, a.sub_lord, a.end),
        (1, Sun, Rahu, 30.0)
    );
    assert_eq!(
        (b.rasi, b.star_lord, b.sub_lord, b.start),
        (2, Sun, Rahu, 30.0)
    );
    let d = division(249).unwrap();
    assert_eq!(
        (d.rasi, d.sign_lord, d.sub_lord),
        (12, Jupiter, eon_vedic::core::planets::VedicPlanet::Saturn)
    );
}

#[test]
fn numbers_outside_the_table_are_errors() {
    assert!(division(0).is_err());
    assert!(division(250).is_err());
}

fn calculator() -> VedicChartCalculator {
    VedicChartCalculator::with_config(VedicConfig {
        ayanamsa: AyanamsaSystem::Krishnamurti,
        ..VedicConfig::default()
    })
}

#[test]
fn the_cast_ascendant_is_the_start_of_the_division() {
    let at = Utc.with_ymd_and_hms(2024, 3, 15, 4, 30, 0).unwrap();
    let calc = calculator();
    for number in [1, 22, 23, 100, 186, 249] {
        for (lat, lon) in [(37.5665, 126.978), (-33.87, 151.21), (65.0, 25.0)] {
            let chart = KpHoraryChart::cast(&calc, number, at, lat, lon).unwrap();
            let asc = chart.analysis.cusps[0].longitude;
            let diff = (asc - chart.division.start + 180.0).rem_euclid(360.0) - 180.0;
            assert!(diff.abs() < 1e-3, "{number} {lat}: {asc}");
            assert_eq!(chart.analysis.cusps[0].sub_lord, chart.division.sub_lord);
            assert_eq!(chart.analysis.cusps[0].rasi, chart.division.rasi);
            assert_eq!(chart.analysis.cusps.len(), 12);
            assert_eq!(chart.analysis.planets.len(), 9);
        }
    }
}

#[test]
fn polar_latitudes_are_rejected() {
    let at = Utc.with_ymd_and_hms(2024, 3, 15, 4, 30, 0).unwrap();
    assert!(KpHoraryChart::cast(&calculator(), 1, at, 70.0, 0.0).is_err());
    assert!(KpHoraryChart::cast(&calculator(), 1, at, f64::NAN, 0.0).is_err());
}
