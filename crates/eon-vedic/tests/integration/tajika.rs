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

    // Samjnatantra 1.66: one sign a year, the natal ascendant's own sign in the first year.
    for completed_years in 0..=24 {
        let muntha = TajikaEngine::analyze_muntha(&chart, 1, completed_years);
        assert_eq!(muntha.muntha_rasi, (completed_years % 12) as u8 + 1);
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

/// A chart with all seven planets, the ascendant at `ascendant_deg`.
fn full_chart(ascendant_deg: f64, is_day: bool, longitudes: [f64; 7]) -> VedicChart {
    use VedicPlanet::{Jupiter, Mars, Mercury, Moon, Saturn, Sun, Venus};
    let planets = [Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn];
    let placed: Vec<_> = planets.into_iter().zip(longitudes).collect();
    let rasi = (ascendant_deg / 30.0) as u8 + 1;
    let mut chart = chart_with(rasi, &placed);
    chart.ascendant.sidereal_deg = ascendant_deg;
    chart.panchanga.is_day_birth = is_day;
    for position in &mut chart.planets {
        position.house_index = (position.rasi + 12 - rasi) % 12 + 1;
    }
    let first = f64::from(rasi - 1) * 30.0;
    chart.house_cusps = (0..12)
        .map(|i| (first + f64::from(i) * 30.0) % 360.0)
        .collect();
    chart
}

#[test]
fn harsha_bala_scores_five_for_each_of_the_four_places_of_joy() {
    use VedicPlanet::{Jupiter, Mars, Mercury, Moon, Saturn, Sun, Venus};
    let score = |chart: &VedicChart, planet| {
        eon_vedic::analysis::tajika::TajikaBala::calculate_harsha_bala(chart, planet)
    };
    // Aries rising. Sun in the 9th, Moon in the 3rd, Mars in the 6th, Mercury in the 1st,
    // Jupiter in the 11th, Venus in the 5th, Saturn in the 12th: every first joy.
    let longitudes = [250.0, 70.0, 160.0, 10.0, 310.0, 130.0, 340.0];
    let day = full_chart(5.0, true, longitudes);
    let night = full_chart(5.0, false, longitudes);
    // Male planets (Sun, Mars, Jupiter) rejoice by day and in houses 4-6 and 10-12.
    assert_eq!(score(&day, Sun), 10);
    assert_eq!(score(&night, Sun), 5);
    assert_eq!(score(&day, Mars), 15);
    assert_eq!(score(&day, Jupiter), 15);
    // Female planets (Moon, Mercury, Venus, Saturn) rejoice at night and in 1-3 and 7-9.
    assert_eq!(score(&night, Moon), 15);
    assert_eq!(score(&day, Moon), 10);
    assert_eq!(score(&night, Mercury), 15);
    assert_eq!(score(&night, Venus), 10);
    assert_eq!(score(&night, Saturn), 10);
}

#[test]
fn night_triplicity_rulers_of_the_last_four_signs_are_the_constant_ones() {
    use VedicPlanet::{Jupiter, Mars, Moon, Saturn};
    for (rasi, ruler) in [(9, Saturn), (10, Mars), (11, Jupiter), (12, Moon)] {
        // Every other office belongs to a planet that does not aspect the ascendant:
        // the ruler under test is in the ascendant's sign and the rest in the 2nd.
        let ascendant = f64::from(rasi - 1) * 30.0 + 5.0;
        let other = (ascendant + 40.0) % 360.0;
        let mut longitudes = [other; 7];
        let index = match ruler {
            Moon => 1,
            Mars => 2,
            Jupiter => 4,
            _ => 6,
        };
        longitudes[index] = ascendant;
        // Natal lagna in the sign after the annual one, muntha there too.
        let natal = rasi % 12 + 1;
        for is_day in [true, false] {
            let chart = full_chart(ascendant, is_day, longitudes);
            assert_eq!(
                TajikaEngine::select_year_lord(&chart, natal, 0),
                ruler,
                "sign {rasi}, day {is_day}"
            );
        }
    }
}

#[test]
fn the_annual_lagna_lord_needs_an_aspect_and_the_moon_passes_the_year_on() {
    use VedicPlanet::{Mercury, Moon, Saturn, Venus};
    // Taurus rising, natal lagna and muntha in Cancer. Venus, lord of the annual
    // ascendant, is in the 2nd and does not aspect it; the Moon does.
    // Longitudes: Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn.
    let day = full_chart(35.0, true, [115.0, 100.0, 85.0, 86.0, 87.0, 61.0, 165.0]);
    // By day the Moon is not the triplicity ruler: the planet in Ithasala with her rules.
    assert_eq!(TajikaEngine::select_year_lord(&day, 4, 0), Saturn);
    // Without an Ithasala, the lord of the Moon's sign.
    let alone = full_chart(35.0, true, [115.0, 160.0, 85.0, 86.0, 87.0, 61.0, 207.0]);
    assert_eq!(TajikaEngine::select_year_lord(&alone, 4, 0), Mercury);
    // By night the Moon is the triplicity ruler of Taurus and keeps the year.
    let night = full_chart(35.0, false, [115.0, 100.0, 85.0, 86.0, 87.0, 61.0, 165.0]);
    assert_eq!(TajikaEngine::select_year_lord(&night, 4, 0), Moon);
    assert_ne!(TajikaEngine::select_year_lord(&alone, 4, 0), Venus);
}

#[test]
fn the_strongest_aspecting_candidate_by_pancha_vargiya_bala_rules_the_year() {
    use VedicPlanet::{Mars, Saturn, Venus};
    // Libra rising by day, natal lagna Capricorn (muntha Capricorn), Sun in Aries.
    // Candidates: Saturn (muntha, natal lagna, triplicity of Libra is Mercury), Venus
    // (annual lagna), Mars (lord of the Sun's sign).
    // Saturn is exalted at 20 Libra; Venus and Mars are weak.
    let chart = full_chart(185.0, true, [15.0, 45.0, 100.0, 40.0, 75.0, 160.0, 200.0]);
    let bala = TajikaEngine::calculate_pancha_vargeeya_bala(&chart);
    let total = |p| bala.iter().find(|b| b.planet == p).unwrap().total_virupas;
    assert!(total(Saturn) > total(Venus) && total(Saturn) > total(Mars));
    assert_eq!(TajikaEngine::select_year_lord(&chart, 10, 0), Saturn);
}

/// Longitudes of the sahama test chart: Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn.
const SAHAMA_SKY: [f64; 7] = [17.0, 71.0, 137.0, 29.0, 233.0, 307.0, 353.0];

#[test]
fn sahamas_follow_samjnatantra_by_day_and_by_night() {
    let [sun, moon, mars, mercury, jupiter, venus, saturn] = SAHAMA_SKY;
    // Gemini rising: the lagna lord is Mercury. The Sun is in Aries (Mars) and the
    // Moon in Gemini (Mercury).
    let lagna = 75.0;
    let at = |a: f64, b: f64, c: f64| (a - b + c).rem_euclid(360.0);
    let house = |n: u32| 60.0 + f64::from(n - 1) * 30.0;
    for is_day in [true, false] {
        let chart = full_chart(lagna, is_day, SAHAMA_SKY);
        let sahams = TajikaEngine::calculate_all_sahams(&chart);
        let punya = if is_day {
            at(moon, sun, lagna)
        } else {
            at(sun, moon, lagna)
        };
        let vidya = if is_day {
            at(sun, moon, lagna)
        } else {
            at(moon, sun, lagna)
        };
        // (name, by day, by night)
        let expected = [
            ("Punya", punya, punya),
            ("Vidya", vidya, vidya),
            ("Yash", at(jupiter, punya, lagna), at(punya, jupiter, lagna)),
            ("Mitra", at(vidya, punya, venus), at(punya, vidya, venus)),
            ("Mahatmya", at(punya, mars, lagna), at(mars, punya, lagna)),
            (
                "Samartha",
                at(mars, mercury, lagna),
                at(mercury, mars, lagna),
            ),
            (
                "Bhratri",
                at(jupiter, saturn, lagna),
                at(jupiter, saturn, lagna),
            ),
            ("Gaurava", at(jupiter, moon, sun), at(jupiter, sun, moon)),
            ("Putra", at(jupiter, moon, lagna), at(jupiter, moon, lagna)),
            ("Karma", at(mars, mercury, lagna), at(mercury, mars, lagna)),
            ("Roga", at(lagna, moon, lagna), at(lagna, moon, lagna)),
            ("Bandhu", at(mercury, moon, lagna), at(mercury, moon, lagna)),
            (
                "Mrityu",
                at(house(8), moon, saturn),
                at(house(8), moon, saturn),
            ),
            // The 9th house is Aquarius (Saturn), the 11th Aries (Mars).
            (
                "Paradesa",
                at(house(9), saturn, lagna),
                at(house(9), saturn, lagna),
            ),
            (
                "Labha",
                at(house(11), mars, lagna),
                at(house(11), mars, lagna),
            ),
            ("Vivaha", at(venus, saturn, lagna), at(venus, saturn, lagna)),
            ("Vanik", at(moon, mercury, lagna), at(moon, mercury, lagna)),
            ("Preeti", at(vidya, punya, lagna), at(vidya, punya, lagna)),
            (
                "Karyasiddhi",
                at(saturn, sun, mars),
                at(saturn, moon, mercury),
            ),
            (
                "Jadatha",
                at(mars, saturn, mercury),
                at(saturn, mars, mercury),
            ),
        ];
        for (name, by_day, by_night) in expected {
            let want = if is_day { by_day } else { by_night };
            let got = sahams.iter().find(|s| s.name == name).unwrap();
            assert!(
                (got.longitude - want).abs() < 1e-9,
                "{name} day={is_day}: {} != {want} ({})",
                got.longitude,
                got.formula
            );
        }
    }
}

#[test]
fn samartha_is_read_from_jupiter_when_mars_rules_the_ascendant() {
    let [_, _, mars, _, jupiter, _, _] = SAHAMA_SKY;
    for is_day in [true, false] {
        let chart = full_chart(5.0, is_day, SAHAMA_SKY);
        let sahams = TajikaEngine::calculate_all_sahams(&chart);
        let samartha = sahams.iter().find(|s| s.name == "Samartha").unwrap();
        assert!((samartha.longitude - (jupiter - mars + 5.0).rem_euclid(360.0)).abs() < 1e-9);
        assert_eq!(samartha.formula, "Jupiter - Mars + Lagna");
    }
}

#[test]
fn sahama_formula_strings_name_the_terms_used_for_the_chart() {
    let formula = |is_day, name: &str| {
        TajikaEngine::calculate_all_sahams(&full_chart(75.0, is_day, SAHAMA_SKY))
            .into_iter()
            .find(|s| s.name == name)
            .unwrap()
            .formula
    };
    assert_eq!(formula(true, "Punya"), "Moon - Sun + Lagna");
    assert_eq!(formula(false, "Punya"), "Sun - Moon + Lagna");
    assert_eq!(formula(false, "Vanik"), "Moon - Mercury + Lagna");
    assert_eq!(formula(false, "Gaurava"), "Jupiter - Sun + Moon");
    assert_eq!(formula(true, "Karyasiddhi"), "Saturn - Sun + SunSignLord");
    assert_eq!(
        formula(false, "Karyasiddhi"),
        "Saturn - Moon + MoonSignLord"
    );
}

#[test]
fn whole_sign_cusps_are_sidereal_sign_boundaries() {
    // Several hours of one day, so the ascendant falls at many degrees within its sign.
    for hour in 0..24 {
        let chart = create_test_chart(1990, 5, 15, hour, 37.5, 127.0);
        let first = f64::from(chart.ascendant.rasi - 1) * 30.0;
        let expected: Vec<f64> = (0..12)
            .map(|i| (first + f64::from(i) * 30.0) % 360.0)
            .collect();
        assert_eq!(chart.house_cusps, expected, "hour {hour}");
    }
}
