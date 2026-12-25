use crate::common;

use chrono::{TimeZone, Utc};
use common::create_test_chart;
use eon_vedic::chart::VedicChartCalculator;
use eon_vedic::config::{HouseSystem, VedicConfig};
use eon_vedic::planets::VedicPlanet;

/// Sripati cusps are where the houses start, so a graha is in house `n` from cusp `n` up to the
/// next cusp.
#[test]
fn sripati_houses_run_from_cusp_to_cusp() {
    let config = VedicConfig {
        house_system: HouseSystem::Sripati,
        ..VedicConfig::default()
    };
    let calculator = VedicChartCalculator::with_config(config);
    for month in 1..=12 {
        let time = Utc.with_ymd_and_hms(1990, month, 15, 1, 30, 0).unwrap();
        let chart = calculator.calculate_natal(time, 51.5, 0.0).unwrap();
        for position in chart.planets.iter().chain([&chart.ascendant]) {
            let house = usize::from(position.house_index) - 1;
            let start = chart.house_cusps[house];
            let width = (chart.house_cusps[(house + 1) % 12] - start).rem_euclid(360.0);
            let offset = (position.sidereal_deg - start).rem_euclid(360.0);
            assert!(
                offset < width,
                "month {month}: {:?} at {:.2} is not in house {} ({start:.2} + {width:.2})",
                position.planet,
                position.sidereal_deg,
                position.house_index
            );
        }
        assert_eq!(chart.ascendant.house_index, 1);
    }
}

/// BPHS ch. 27 names the total each graha needs to be strong.
#[test]
fn strength_status_uses_the_required_total_of_each_graha() {
    let required = |planet| match planet {
        VedicPlanet::Sun | VedicPlanet::Jupiter => Some(390.0),
        VedicPlanet::Moon => Some(360.0),
        VedicPlanet::Mars | VedicPlanet::Saturn => Some(300.0),
        VedicPlanet::Mercury => Some(420.0),
        VedicPlanet::Venus => Some(330.0),
        _ => None,
    };
    let mut seen = [false; 2];
    for month in 1..=12 {
        let chart = create_test_chart(1990, month, 15, 12, 37.5, 127.0);
        for strength in &chart.shadbalas {
            if matches!(strength.status.as_str(), "Exalted" | "Debilitated") {
                continue;
            }
            let expected = match required(strength.planet) {
                Some(total) if strength.total_score >= total => "Strong",
                Some(_) => "Weak",
                None => "Neutral",
            };
            assert_eq!(strength.status, expected, "{strength:?}");
            seen[usize::from(expected == "Strong")] = true;
        }
    }
    assert_eq!(seen, [true, true]);
}
