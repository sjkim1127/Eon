use chrono::{TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_western::{
    ascensional_difference, calculate_primary_directions, oblique_ascension, AngleSignificator,
    DirectionMode, PrimaryKey,
};

#[test]
fn ascensional_difference_and_oblique_ascension_match_spherical_identities() {
    // At the equator (lat = 0°), AD = 0 and OA == RA.
    assert!((ascensional_difference(0.0, 23.4).unwrap()).abs() < 1e-9);
    assert!((oblique_ascension(120.0, 23.4, 0.0).unwrap() - 120.0).abs() < 1e-9);

    // At 45°N, tan(45) = 1, so sin(AD) = tan(dec). For dec = 15°, sin(AD) = tan(15°).
    let expected_ad = 15.0_f64.to_radians().tan().asin().to_degrees();
    assert!((ascensional_difference(45.0, 15.0).unwrap() - expected_ad).abs() < 1e-9);

    // Polar circle circumpolar condition -> None.
    assert!(ascensional_difference(80.0, 23.4).is_none());
}

#[test]
fn primary_directions_are_chronological_and_scale_by_key() {
    let engine = AstroEngine::new();
    let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();

    let naibod =
        calculate_primary_directions(&engine, birth, 37.5665, 126.978, PrimaryKey::Naibod, 80.0)
            .unwrap();
    let ptolemy =
        calculate_primary_directions(&engine, birth, 37.5665, 126.978, PrimaryKey::Ptolemy, 80.0)
            .unwrap();

    assert!(!naibod.is_empty());
    assert!(naibod.windows(2).all(|w| w[0].age_years <= w[1].age_years));
    assert!(naibod
        .iter()
        .any(|h| h.significator == AngleSignificator::Midheaven));
    assert!(naibod
        .iter()
        .any(|h| h.significator == AngleSignificator::Ascendant));
    assert!(naibod.iter().any(|h| h.mode == DirectionMode::Direct));
    assert!(naibod.iter().any(|h| h.mode == DirectionMode::Converse));

    // Same promissor/mode/significator arc has Ptolemy age = Naibod age * Naibod_rate.
    let first_mc = naibod
        .iter()
        .find(|h| h.significator == AngleSignificator::Midheaven && h.mode == DirectionMode::Direct)
        .unwrap();
    let match_pt = ptolemy
        .iter()
        .find(|h| {
            h.promissor == first_mc.promissor
                && h.significator == first_mc.significator
                && h.mode == first_mc.mode
        })
        .unwrap();
    assert!((first_mc.arc_deg - match_pt.arc_deg).abs() < 1e-9);
    assert!((match_pt.age_years - first_mc.arc_deg).abs() < 1e-9);
    assert!(
        (first_mc.age_years - first_mc.arc_deg / PrimaryKey::Naibod.deg_per_year()).abs() < 1e-9
    );

    assert!(
        calculate_primary_directions(&engine, birth, 75.0, 0.0, PrimaryKey::Naibod, 60.0).is_err()
    );
}
