//! Integration tests for classical Western extensions (`dignities` and `classical`).

use chrono::{TimeZone, Utc};
use eon_western::{
    calculate_davison, calculate_extended_lots, calculate_firdaria,
    calculate_full_essential_dignities, calculate_harmonic, calculate_western, current_firdaria,
    face_ruler, find_fixed_star_conjunctions, find_prenatal_eclipses, precess_longitude_from_j2000,
    term_ruler, triplicity_rulers, EclipseKind, TermSystem, FIXED_STARS,
};

#[test]
fn triplicity_faces_and_terms_cover_full_zodiac() {
    // Dorothean triplicity checks
    assert_eq!(triplicity_rulers(0), ("Sun", "Jupiter", "Saturn"));
    assert_eq!(triplicity_rulers(1), ("Venus", "Moon", "Mars"));
    assert_eq!(triplicity_rulers(2), ("Saturn", "Mercury", "Jupiter"));
    assert_eq!(triplicity_rulers(3), ("Venus", "Mars", "Moon"));

    // Chaldean faces: 36 decans wrap cleanly back to Mars at Pisces 20-30°
    assert_eq!(face_ruler(0, 0.0), "Mars");
    assert_eq!(face_ruler(0, 10.0), "Sun");
    assert_eq!(face_ruler(0, 20.0), "Venus");
    assert_eq!(face_ruler(11, 25.0), "Mars");

    // Term tables cover every degree 0..30 in both Egyptian and Ptolemaic systems
    for system in [TermSystem::Egyptian, TermSystem::Ptolemaic] {
        for sign in 0..12 {
            for deg in 0..30 {
                let ruler = term_ruler(sign, deg as f64 + 0.5, system);
                assert!(
                    matches!(ruler, "Mercury" | "Venus" | "Mars" | "Jupiter" | "Saturn"),
                    "invalid ruler {ruler} at sign {sign} deg {deg} ({system:?})"
                );
            }
        }
    }
    // Spot-check Egyptian vs Ptolemaic difference in Aries (12°..14°)
    assert_eq!(term_ruler(0, 13.0, TermSystem::Egyptian), "Mercury");
    assert_eq!(term_ruler(0, 13.0, TermSystem::Ptolemaic), "Venus");
}

#[test]
fn full_essential_dignities_score_sun_and_extended_lots_reverse_by_sect() {
    let dt = Utc.with_ymd_and_hms(2024, 4, 8, 18, 0, 0).unwrap();
    let chart = calculate_western(dt, 40.7128, -74.0060, 'P').unwrap();
    let full = calculate_full_essential_dignities(&chart.planets, true, TermSystem::Egyptian);
    assert_eq!(full.len(), 7);

    // Sun at ~19° Aries (day): Exaltation(+4) + Fire Triplicity(+3) = +7 (term=Mercury, face=Sun:+1 => +8)
    let sun = full.iter().find(|d| d.planet_name == "Sun").unwrap();
    assert!(sun.is_exaltation);
    assert!(sun.is_triplicity);
    assert_eq!(sun.triplicity_ruler, "Sun");
    assert!(!sun.is_peregrine);
    assert!(sun.score >= 7);

    // Extended lots: 14 lots total; day and night Fortune/Spirit swap
    let day_lots = calculate_extended_lots(chart.ascendant, &chart.planets, &chart.houses, true);
    let night_lots = calculate_extended_lots(chart.ascendant, &chart.planets, &chart.houses, false);
    assert_eq!(day_lots.len(), 14);
    assert_eq!(night_lots.len(), 14);
    assert!((day_lots[0].longitude - night_lots[1].longitude).abs() < 1e-9);
    assert!((day_lots[1].longitude - night_lots[0].longitude).abs() < 1e-9);
}

#[test]
fn harmonics_multiply_longitudes_and_reject_zero() {
    let dt = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
    let natal = calculate_western(dt, 37.5665, 126.9780, 'P').unwrap();

    assert!(calculate_harmonic(&natal, 0).is_err());

    let h1 = calculate_harmonic(&natal, 1).unwrap();
    let natal_sun = natal.planets.iter().find(|p| p.name == "Sun").unwrap();
    let h1_sun = h1.points.iter().find(|p| p.name == "Sun").unwrap();
    assert!((h1_sun.longitude - natal_sun.longitude).abs() < 1e-9);

    let h9 = calculate_harmonic(&natal, 9).unwrap();
    let h9_sun = h9.points.iter().find(|p| p.name == "Sun").unwrap();
    let expected = (natal_sun.longitude * 9.0).rem_euclid(360.0);
    assert!((h9_sun.longitude - expected).abs() < 1e-9);
}

#[test]
fn davison_chart_uses_midpoint_time_and_wraps_antimeridian() {
    let a = Utc.with_ymd_and_hms(1990, 1, 1, 0, 0, 0).unwrap();
    let b = Utc.with_ymd_and_hms(1990, 1, 3, 0, 0, 0).unwrap();
    let dav = calculate_davison(a, 10.0, 170.0, b, 20.0, -170.0, 'P').unwrap();

    assert_eq!(
        dav.midpoint_time,
        Utc.with_ymd_and_hms(1990, 1, 2, 0, 0, 0).unwrap()
    );
    assert!((dav.midpoint_latitude - 15.0).abs() < 1e-9);
    // Shortest midpoint of +170° and -170° is ±180°, not 0°.
    assert!(dav.midpoint_longitude.abs() > 179.9);
}

#[test]
fn firdaria_covers_seventy_five_years_and_sub_periods() {
    let birth = Utc.with_ymd_and_hms(1990, 5, 15, 10, 0, 0).unwrap();

    for is_day in [true, false] {
        let periods = calculate_firdaria(birth, is_day);
        assert_eq!(periods.len(), 9);
        assert_eq!(periods.iter().map(|p| p.years).sum::<u32>(), 75);
        assert_eq!(periods[0].lord, if is_day { "Sun" } else { "Moon" });
        // 7 classical planets have 7 sub-periods each; 2 nodes have none
        for p in &periods[..7] {
            assert_eq!(p.sub_periods.len(), 7);
            assert_eq!(p.sub_periods[0].lord, p.lord);
        }
        assert!(periods[7].sub_periods.is_empty());
        assert!(periods[8].sub_periods.is_empty());
    }

    // Day chart: age 5 is still Sun major period; age 80 wraps back to Sun
    let (maj5, sub5) =
        current_firdaria(birth, true, birth + chrono::Duration::days(365 * 5)).unwrap();
    assert_eq!(maj5, "Sun");
    assert!(sub5.is_some());
    let (maj80, _) =
        current_firdaria(birth, true, birth + chrono::Duration::days(365 * 80)).unwrap();
    assert_eq!(maj80, "Sun");
    assert!(current_firdaria(birth, true, birth - chrono::Duration::days(1)).is_none());
}

#[test]
fn fixed_stars_precess_and_detect_regulus_conjunction() {
    let regulus = FIXED_STARS.iter().find(|s| s.name == "Regulus").unwrap();
    let j2000 = Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap();
    let y2024 = Utc.with_ymd_and_hms(2024, 1, 1, 12, 0, 0).unwrap();

    let lon_2000 = precess_longitude_from_j2000(regulus.lon_j2000, j2000);
    let lon_2024 = precess_longitude_from_j2000(regulus.lon_j2000, y2024);
    assert!((lon_2000 - regulus.lon_j2000).abs() < 1e-4);
    // ~24 years * 50.29"/yr ≈ +0.335° -> Regulus entered Virgo (~150.16°)
    assert!(lon_2024 > 150.1 && lon_2024 < 150.25, "got {lon_2024}");

    let chart = calculate_western(y2024, 37.5665, 126.9780, 'P').unwrap();
    let hits = find_fixed_star_conjunctions(&chart.planets, lon_2024 + 0.2, 0.0, y2024, 1.0);
    assert!(hits
        .iter()
        .any(|h| h.star_name == "Regulus" && h.body_name == "Ascendant"));
}

#[test]
fn prenatal_eclipses_find_2024_great_american_solar_and_lunar_eclipses() {
    // Birth shortly after the 2024-04-08 18:18 UTC total solar eclipse
    // and the 2024-03-25 07:13 UTC penumbral lunar eclipse.
    let birth = Utc.with_ymd_and_hms(2024, 4, 20, 12, 0, 0).unwrap();
    let ec = find_prenatal_eclipses(birth).unwrap();

    let solar = ec.solar.expect("2024-04-08 solar eclipse must be found");
    let solar_ref = Utc.with_ymd_and_hms(2024, 4, 8, 18, 18, 0).unwrap();
    assert!(
        (solar.time - solar_ref).num_minutes().abs() <= 10,
        "solar eclipse time off: {}",
        solar.time
    );
    assert_eq!(solar.kind, EclipseKind::SolarCentral);
    assert!((solar.longitude - 19.4).abs() < 1.0);

    // Exact Full Moon syzygy for the 2024-03-25 penumbral lunar eclipse is ~07:00 UTC
    // (greatest eclipse occurs ~13 min later at 07:13 UTC due to ecliptic latitude).
    let lunar = ec.lunar.expect("2024-03-25 lunar eclipse must be found");
    let lunar_ref = Utc.with_ymd_and_hms(2024, 3, 25, 7, 0, 0).unwrap();
    assert!(
        (lunar.time - lunar_ref).num_minutes().abs() <= 5,
        "lunar eclipse syzygy time off: {}",
        lunar.time
    );
    assert_eq!(lunar.kind, EclipseKind::LunarPenumbral);
}

#[test]
fn prenatal_eclipse_type_follows_the_shadow_not_the_node_distance() {
    // The lunar eclipse of 2023-10-28 was a partial umbral one (NASA catalog), although the
    // Moon stood more than 6 degrees from the node.
    let birth = Utc.with_ymd_and_hms(2023, 11, 15, 0, 0, 0).unwrap();
    let lunar = find_prenatal_eclipses(birth).unwrap().lunar.unwrap();
    assert_eq!(lunar.time.date_naive().to_string(), "2023-10-28");
    assert_eq!(lunar.kind, EclipseKind::LunarUmbral);
}

#[test]
fn the_fifteen_behenian_stars_are_the_traditional_ones() {
    let mut names: Vec<&str> = FIXED_STARS
        .iter()
        .filter(|star| star.is_behenian)
        .map(|star| star.name)
        .collect();
    names.sort_unstable();
    let mut traditional = [
        "Algol",
        "Alcyone (Pleiades)",
        "Aldebaran",
        "Capella",
        "Sirius",
        "Procyon",
        "Regulus",
        "Alkaid",
        "Algorab",
        "Spica",
        "Arcturus",
        "Alphecca",
        "Antares",
        "Vega",
        "Deneb Algedi",
    ];
    traditional.sort_unstable();
    assert_eq!(names, traditional);
}
