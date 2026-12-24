//! Accidental dignity, the synastry overlays and relocation through the facade.

use crate::dto::{AnalysisInput, WesternAnalysisInput};
use crate::error::ServiceError;
use crate::facade;

fn input() -> WesternAnalysisInput {
    let base = AnalysisInput::new(
        1990,
        5,
        15,
        10,
        30,
        "Asia/Seoul".to_string(),
        37.5665,
        126.978,
    );
    WesternAnalysisInput::new(base, "Placidus".to_string())
}

#[test]
fn natal_output_carries_accidental_dignity_of_the_seven_planets() {
    let natal = facade::analyze_western(input()).unwrap();
    assert_eq!(natal.accidental_dignities.len(), 7);
    let json = serde_json::to_value(&natal).unwrap();
    assert!(json["accidentalDignities"].is_array());
    assert!(json["receptions"].is_array());
}

#[test]
fn relocation_keeps_the_instant_and_recasts_the_houses() {
    let natal = facade::analyze_western(input()).unwrap();
    let moved = facade::analyze_western_relocation(input(), 40.7128, -74.006).unwrap();
    assert_eq!((moved.latitude, moved.longitude), (40.7128, -74.006));
    assert_eq!(moved.meta.corrected_time, natal.meta.corrected_time);
    assert_ne!(moved.result.ascendant, natal.result.ascendant);
    assert_eq!(
        moved.result.planets[0].longitude,
        natal.result.planets[0].longitude
    );
}

#[test]
fn relocation_outside_the_globe_is_an_error() {
    // The pole itself is in range and must not panic.
    let _ = facade::analyze_western_relocation(input(), 90.0, 0.0);
    for (lat, lon) in [(91.0, 0.0), (0.0, 181.0), (f64::NAN, 0.0)] {
        assert!(matches!(
            facade::analyze_western_relocation(input(), lat, lon),
            Err(ServiceError::InvalidInput(_))
        ));
    }
}
