use chrono::{Duration, TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_western::{
    analyze_dispositors, calculate_almuten_figuris, calculate_declinations,
    calculate_dodecatemoria, calculate_lunar_phase, calculate_western,
    calculate_zodiacal_releasing, detect_chart_shape, find_next_ingress, find_next_lunation,
    find_next_station, planetary_hour, zr_sign_years, ChartShape, LunarPhaseKind, StationKind,
    TermSystem,
};

fn base_chart() -> eon_western::WesternResult {
    let dt = Utc.with_ymd_and_hms(2024, 5, 15, 12, 0, 0).unwrap();
    calculate_western(dt, 37.5665, 126.978, 'P').unwrap()
}

#[test]
fn zodiacal_releasing_covers_levels_and_loosing_of_bond() {
    assert_eq!(zr_sign_years(0), 15);
    assert_eq!(zr_sign_years(10), 30);
    let birth = Utc.with_ymd_and_hms(1990, 5, 15, 12, 0, 0).unwrap();
    // Cancer (25 yrs) start -> L1 includes Cancer, L2 triggers Loosing of the Bond after 12 signs.
    let zr = calculate_zodiacal_releasing(95.0, birth, 50, 2).unwrap();
    assert_eq!(zr[0].sign_index, 3); // Cancer
    assert_eq!(zr[0].ruler, "Moon");
    assert!(zr[0].sub_periods.len() > 12);
    assert!(zr[0].sub_periods.iter().any(|p| p.loosing_of_the_bond));
    assert!(calculate_zodiacal_releasing(95.0, birth, 50, 5).is_err());
}

#[test]
fn almuten_dodecatemoria_declinations_and_planetary_hours() {
    let chart = base_chart();
    let alm = calculate_almuten_figuris(
        &chart,
        100.0,
        Some("Mercury"),
        Some("Sun"),
        TermSystem::Egyptian,
    );
    assert_eq!(alm.scores.len(), 7);
    assert_eq!(alm.ruler, alm.scores[0].planet);
    assert!(alm.scores[0].total_score >= alm.scores[6].total_score);

    let d12 = calculate_dodecatemoria(&chart);
    assert!(!d12.is_empty());
    // 10° Aries -> 12th part = 120° (0° Leo), 13th part = 130° (10° Leo).
    let mut c2 = chart.clone();
    c2.planets[0].longitude = 10.0;
    let dp = &calculate_dodecatemoria(&c2)[0];
    assert!((dp.twelfth_part_longitude - 120.0).abs() < 1e-9);
    assert!((dp.thirteenth_part_longitude - 130.0).abs() < 1e-9);

    let dt = Utc.with_ymd_and_hms(2024, 6, 21, 12, 0, 0).unwrap();
    let decl = calculate_declinations(&AstroEngine::new(), dt, 1.0);
    assert_eq!(decl.planets.len(), 12);
    let sun = decl.planets.iter().find(|p| p.name == "Sun").unwrap();
    assert!((sun.declination_deg - 23.44).abs() < 0.1);

    // Sunday sunrise = Sun's day -> 1st day hour is Sun, 2nd is Venus (Chaldean order).
    let sr = Utc.with_ymd_and_hms(2024, 5, 19, 6, 0, 0).unwrap();
    let ss = sr + Duration::hours(12);
    let h1 = planetary_hour(sr, sr, ss, true, 0).unwrap();
    let h2 = planetary_hour(sr + Duration::hours(1), sr, ss, true, 0).unwrap();
    assert_eq!(h1.day_ruler, "Sun");
    assert_eq!(h1.hour_ruler, "Sun");
    assert_eq!(h2.hour_ruler, "Venus");
}

#[test]
fn chart_shape_dispositors_and_lunar_phase() {
    let mut chart = base_chart();
    // Cluster all 10 planets within 90° -> Bundle.
    for p in chart.planets.iter_mut().filter(|p| (0..=9).contains(&p.id)) {
        p.longitude = 10.0 + (p.id as f64) * 8.0;
    }
    let shape = detect_chart_shape(&chart.planets).unwrap();
    assert_eq!(shape.shape, ChartShape::Bundle);

    // Mutual reception between Mars (Libra) and Venus (Aries) produces a 2-planet loop.
    let disp = analyze_dispositors(&chart, true);
    assert_eq!(disp.edges.len(), 7);

    let new_m = calculate_lunar_phase(100.0, 105.0);
    assert_eq!(new_m.phase, LunarPhaseKind::NewMoon);
    assert!(new_m.is_waxing);
    let full_m = calculate_lunar_phase(100.0, 285.0);
    assert_eq!(full_m.phase, LunarPhaseKind::FullMoon);
    assert!(full_m.illumination > 0.99);
}

#[test]
fn event_finders_locate_lunation_ingress_and_station() {
    let engine = AstroEngine::new();
    let start = Utc.with_ymd_and_hms(2024, 3, 1, 0, 0, 0).unwrap();

    // Spring equinox (Sun enters Aries, sign 0) occurs 2024-03-20 ~03:06 UTC.
    let ing = find_next_ingress(&engine, 0, start, 40).unwrap().unwrap();
    assert_eq!(ing.into_sign, 0);
    let exp_eq = Utc.with_ymd_and_hms(2024, 3, 20, 3, 6, 0).unwrap();
    assert!((ing.time_utc - exp_eq).num_minutes().abs() <= 5);

    // Next New Moon after 2024-03-01 is 2024-03-10 ~09:00 UTC.
    let nm = find_next_lunation(&engine, start, 0.0).unwrap();
    let exp_nm = Utc.with_ymd_and_hms(2024, 3, 10, 9, 0, 0).unwrap();
    assert!((nm - exp_nm).num_minutes().abs() <= 5);

    // Mercury stations retrograde around 2024-04-01.
    let st = find_next_station(&engine, 2, start, 45).unwrap().unwrap();
    assert_eq!(st.kind, StationKind::Retrograde);
    let exp_st = Utc.with_ymd_and_hms(2024, 4, 1, 22, 14, 0).unwrap();
    assert!((st.time_utc - exp_st).num_hours().abs() <= 24);
}
