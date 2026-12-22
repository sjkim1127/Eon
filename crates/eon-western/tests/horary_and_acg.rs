use chrono::{TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_western::{
    analyze_horary, calculate_acg_map, calculate_solar_conditions, calculate_western,
    find_acg_parans, gmst_degrees, horizon_longitudes, is_moon_void_of_course, nearest_acg_lines,
    AcgLineKind, AspectType, HoraryStricture, PerfectionKind, SolarCondition,
};

fn base_chart() -> eon_western::WesternResult {
    let dt = Utc.with_ymd_and_hms(2024, 5, 15, 12, 0, 0).unwrap();
    calculate_western(dt, 37.5665, 126.978, 'P').unwrap()
}

fn set_planet(
    chart: &mut eon_western::WesternResult,
    name: &str,
    lon: f64,
    speed: f64,
    house: usize,
) {
    let p = chart.planets.iter_mut().find(|p| p.name == name).unwrap();
    p.longitude = lon.rem_euclid(360.0);
    p.sign_index = (p.longitude / 30.0).floor() as usize;
    p.degree_in_sign = p.longitude % 30.0;
    p.speed = speed;
    p.is_retrograde = speed < 0.0;
    p.house_number = house;
}

#[test]
fn horary_detects_strictures_solar_conditions_and_voc_moon() {
    let mut chart = base_chart();
    // House 1 = Aries (ruler Mars), House 7 = Libra (ruler Venus)
    chart.houses[0].sign_index = 0;
    chart.houses[6].sign_index = 6;
    chart.ascendant = 1.5; // Early Ascendant (< 3°)
    set_planet(&mut chart, "Saturn", 10.0, 0.05, 1); // Saturn in 1st
    set_planet(&mut chart, "Sun", 50.0, 1.0, 2);
    set_planet(&mut chart, "Mercury", 50.1, 1.5, 2); // Cazimi (0.1° <= 17')
    set_planet(&mut chart, "Venus", 55.0, 1.2, 2); // Combust (5.0° <= 8.5°)
    set_planet(&mut chart, "Mars", 62.0, 0.7, 2); // Under the Beams (12.0° <= 17°)
    set_planet(&mut chart, "Jupiter", 120.0, 0.1, 5); // Free
                                                      // Moon at 208° (Libra 28° -> Via Combusta & past all aspects before leaving Libra!)
    set_planet(&mut chart, "Moon", 208.0, 13.0, 7);

    let res = analyze_horary(&chart, 7).unwrap();
    assert_eq!(res.querent_ruler, "Mars");
    assert_eq!(res.quesited_ruler, "Venus");
    assert!(res.strictures.contains(&HoraryStricture::EarlyAscendant));
    assert!(res.strictures.contains(&HoraryStricture::SaturnInFirst));
    assert!(res.strictures.contains(&HoraryStricture::ViaCombusta));

    let cond = |name: &str| {
        res.solar_conditions
            .iter()
            .find(|c| c.planet == name)
            .unwrap()
            .condition
    };
    assert_eq!(cond("Mercury"), SolarCondition::Cazimi);
    assert_eq!(cond("Venus"), SolarCondition::Combust);
    assert_eq!(cond("Mars"), SolarCondition::UnderTheBeams);
    assert_eq!(cond("Jupiter"), SolarCondition::Free);
    let _ = calculate_solar_conditions(&chart);
    assert_eq!(res.is_moon_void_of_course, is_moon_void_of_course(&chart));
}

#[test]
fn horary_detects_direct_application_and_translation_of_light() {
    let mut chart = base_chart();
    // House 1 = Aries (Mars), House 7 = Libra (Venus)
    chart.houses[0].sign_index = 0;
    chart.houses[6].sign_index = 6;
    chart.ascendant = 15.0;
    // Place other classical planets out of the way to test clean direct application:
    // Mars at 10° Aries (speed 0.7) applying to sextile Venus at 74° Gemini (orb 4°).
    set_planet(&mut chart, "Sun", 200.0, 1.0, 7);
    set_planet(&mut chart, "Mercury", 210.0, 1.4, 7);
    set_planet(&mut chart, "Jupiter", 260.0, 0.1, 9);
    set_planet(&mut chart, "Saturn", 310.0, 0.05, 11);
    set_planet(&mut chart, "Mars", 10.0, 0.7, 1);
    set_planet(&mut chart, "Venus", 74.0, 0.2, 3);
    // 1. With Moon at 150° (Virgo 0°, speed 13°/day), Moon squares Venus at 74° Gemini in ~1.1 days,
    //    prohibiting Mars's slower sextile to Venus.
    set_planet(&mut chart, "Moon", 150.0, 13.0, 6);
    let prohibited = analyze_horary(&chart, 7).unwrap();
    match prohibited.primary_perfection {
        PerfectionKind::Prohibition {
            interferer,
            target,
            aspect,
            ..
        } => {
            assert_eq!(interferer, "Moon");
            assert_eq!(target, "Venus");
            assert_eq!(aspect, AspectType::Square);
        }
        other => panic!("expected Prohibition, got {other:?}"),
    }

    // 2. Moving Moon past the square to 168° (Virgo 18°) clears the interference -> DirectApplication.
    set_planet(&mut chart, "Moon", 168.0, 13.0, 6);
    let res = analyze_horary(&chart, 7).unwrap();
    match res.primary_perfection {
        PerfectionKind::DirectApplication {
            from, to, aspect, ..
        } => {
            assert_eq!(from, "Mars");
            assert_eq!(to, "Venus");
            assert_eq!(aspect, AspectType::Sextile);
        }
        other => panic!("expected DirectApplication, got {other:?}"),
    }

    // Invalid house rejected.
    assert!(analyze_horary(&chart, 1).is_err());
    assert!(analyze_horary(&chart, 13).is_err());
}

#[test]
fn acg_gmst_and_horizon_math_match_spherical_identities() {
    // At J2000.0 (2000-01-01 12:00:00 UTC), GMST is 280.46061837° (Meeus Ch. 12).
    let j2000 = Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap();
    assert!((gmst_degrees(j2000) - 280.460_618_37).abs() < 1e-4);

    // At the equator (lat = 0°), ASC is exactly 90° west of MC and DSC is 90° east of MC.
    let (asc, dsc) = horizon_longitudes(100.0, 23.4, 100.0, 0.0).unwrap();
    assert!((asc - (-90.0)).abs() < 1e-9);
    assert!((dsc - 90.0).abs() < 1e-9);

    // Above the polar circle for a dec = 23.4° body (lat = 80°), body is circumpolar -> None.
    assert!(horizon_longitudes(100.0, 23.4, 100.0, 80.0).is_none());
}

#[test]
fn acg_map_nearest_lines_and_parans_work_end_to_end() {
    let dt = Utc.with_ymd_and_hms(2024, 6, 21, 12, 0, 0).unwrap();
    let engine = AstroEngine::new();
    let map = calculate_acg_map(&engine, dt, 66.0, 2.0).unwrap();
    assert_eq!(map.bodies.len(), 12);

    // On June Solstice 12:00 UTC, Sun MC must be near the Prime Meridian (~0° longitude).
    let sun = map.bodies.iter().find(|b| b.name == "Sun").unwrap();
    assert!(
        sun.mc_longitude.abs() < 2.0,
        "expected Sun MC near 0° on June Solstice 12:00 UTC, got {}",
        sun.mc_longitude
    );
    assert!((sun.ic_longitude.abs() - 180.0).abs() < 2.0);
    assert!(!sun.asc_curve.is_empty());
    assert!(!sun.dsc_curve.is_empty());

    // Nearest line at (0°, sun.mc_longitude) must be Sun MC with ~0 km distance.
    let nearest = nearest_acg_lines(&map, 0.0, sun.mc_longitude, 10.0);
    assert_eq!(nearest[0].body, "Sun");
    assert_eq!(nearest[0].line, AcgLineKind::MC);
    assert!(nearest[0].distance_km < 1.0);

    // Determinism and non-empty parans on a real sky.
    let parans = find_acg_parans(&map, 66.0, 1.0);
    assert!(!parans.is_empty());
    assert_eq!(parans, find_acg_parans(&map, 66.0, 1.0));
}
