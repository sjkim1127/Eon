use chrono::{DateTime, Utc};
use eon_western::{
    calculate_composite, calculate_secondary_progression, calculate_synastry, calculate_western,
    AspectDynamics, WesternResult,
};

fn get_test_date(year: i32, month: u32, day: u32, hour: u32) -> DateTime<Utc> {
    format!("{:04}-{:02}-{:02}T{:02}:00:00Z", year, month, day, hour)
        .parse::<DateTime<Utc>>()
        .unwrap()
}

#[test]
fn test_western_minor_aspects_and_dynamics() {
    let birth_date = get_test_date(1990, 5, 15, 10);
    let lat = 37.5665;
    let lon = 126.9780;

    let res = calculate_western(birth_date, lat, lon, 'P').unwrap();

    // Verify minor aspects exist and dynamics (Applying/Separating/Exact) are populated
    let minor_aspects: Vec<_> = res.aspects.iter().filter(|a| !a.is_major).collect();
    assert!(!minor_aspects.is_empty(), "Should calculate minor aspects");

    for asp in &res.aspects {
        assert!(asp.orb <= asp.aspect_type.standard_orb());
        assert!(matches!(
            asp.dynamics,
            AspectDynamics::Applying | AspectDynamics::Separating | AspectDynamics::Exact
        ));
    }
}

#[test]
fn test_western_essential_dignities_scoring() {
    let birth_date = get_test_date(1990, 5, 15, 10);
    let lat = 37.5665;
    let lon = 126.9780;

    let res = calculate_western(birth_date, lat, lon, 'P').unwrap();

    assert!(!res.dignities.is_empty());
    for d in &res.dignities {
        assert!(!d.planet_name.is_empty());
        assert!(!d.status_summary.is_empty());
    }
}

#[test]
fn test_western_house_rulership_network() {
    let birth_date = get_test_date(1990, 5, 15, 10);
    let lat = 37.5665;
    let lon = 126.9780;

    let res = calculate_western(birth_date, lat, lon, 'P').unwrap();

    assert_eq!(res.house_rulerships.len(), 12);
    for hr in &res.house_rulerships {
        assert!(hr.house_number >= 1 && hr.house_number <= 12);
        assert!(hr.ruler_in_house >= 1 && hr.ruler_in_house <= 12);
        assert!(!hr.ruler_planet.is_empty());
        assert!(!hr.interpretation.is_empty());
    }
}

#[test]
fn test_western_arabian_parts() {
    let birth_date = get_test_date(1990, 5, 15, 10);
    let lat = 37.5665;
    let lon = 126.9780;

    let res = calculate_western(birth_date, lat, lon, 'P').unwrap();

    assert_eq!(res.arabian_parts.len(), 3);
    for part in &res.arabian_parts {
        assert!(part.longitude >= 0.0 && part.longitude < 360.0);
        assert!(part.sign_index < 12);
        assert!(part.house_number >= 1 && part.house_number <= 12);
        assert!(!part.formula.is_empty());
    }
}

#[test]
fn test_western_synastry_composite_progression() {
    let date_a = get_test_date(1990, 5, 15, 10);
    let date_b = get_test_date(1992, 8, 20, 14);
    let lat = 37.5665;
    let lon = 126.9780;

    let res_a = calculate_western(date_a, lat, lon, 'P').unwrap();
    let res_b = calculate_western(date_b, lat, lon, 'P').unwrap();

    // 1. Synastry test
    let syn = calculate_synastry(&res_a, &res_b, "Person A", "Person B");
    assert!(syn.harmony_score >= 0.0 && syn.harmony_score <= 100.0);
    assert!(!syn.summary.is_empty());
    assert!(syn.inter_aspects.iter().any(|aspect| {
        matches!(
            aspect.dynamics,
            AspectDynamics::Applying | AspectDynamics::Separating
        )
    }));

    // 2. Composite test
    let comp = calculate_composite(&res_a, &res_b).unwrap();
    assert_eq!(comp.composite_chart.planets.len(), 14);
    assert_eq!(comp.composite_chart.houses.len(), 12);

    // 3. Progression test (Age ~ 30 years later)
    let target_date = get_test_date(2020, 5, 15, 10);
    let prog = calculate_secondary_progression(date_a, lat, lon, target_date, 'P').unwrap();
    assert!((prog.progressed_age_years - 30.0).abs() < 0.5);
    assert_eq!(prog.progressed_chart.planets.len(), 14);
}

/// Signed shortest arc from `from` to `to`, in [-180, 180).
fn arc(from: f64, to: f64) -> f64 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}

/// Checks the composite houses of two charts against the rules of the midpoint method.
fn assert_composite_houses(a: &WesternResult, b: &WesternResult, label: &str) {
    let chart = calculate_composite(a, b).unwrap().composite_chart;
    let cusps: Vec<f64> = chart.houses.iter().map(|h| h.cusp_longitude).collect();
    for i in 0..12 {
        let cusp = cusps[i];
        assert!((0.0..360.0).contains(&cusp), "{label}: {cusps:?}");
        // On the axis halfway between the two natal cusps.
        let to_a = arc(cusp, a.houses[i].cusp_longitude).abs();
        let to_b = arc(cusp, b.houses[i].cusp_longitude).abs();
        assert!((to_a - to_b).abs() < 1e-6, "{label}: cusp {}", i + 1);
        let step = arc(cusp, cusps[(i + 1) % 12]);
        assert!(
            step > 0.0,
            "{label}: cusp {} does not follow cusp {}: {cusps:.1?}",
            (i + 1) % 12 + 1,
            i + 1
        );
        let opposite = arc(cusp, cusps[(i + 6) % 12]).abs();
        assert!((opposite - 180.0).abs() < 1e-6, "{label}: {cusps:.1?}");
    }
    let turn: f64 = (0..12).map(|i| arc(cusps[i], cusps[(i + 1) % 12])).sum();
    assert!((turn - 360.0).abs() < 1e-6, "{label}: {cusps:.1?}");

    // Every planet lies inside the house it is assigned to.
    for p in &chart.planets {
        let start = cusps[p.house_number - 1];
        let size = arc(start, cusps[p.house_number % 12]);
        let offset = (p.longitude - start).rem_euclid(360.0);
        assert!(offset < size, "{label}: {} in {}", p.name, p.house_number);
    }
}

#[test]
fn composite_cusps_stay_in_zodiacal_order() {
    let (lat, lon) = (37.5665, 126.9780);
    let a = calculate_western(get_test_date(1990, 5, 15, 10), lat, lon, 'P').unwrap();
    let b = calculate_western(get_test_date(1992, 8, 20, 14), lat, lon, 'P').unwrap();
    // Some corresponding cusps are just under and others just over 180 degrees apart, so their
    // shortest-arc midpoints fall on opposite sides of the chart.
    let ahead = |i: usize| {
        (b.houses[i].cusp_longitude - a.houses[i].cusp_longitude).rem_euclid(360.0) < 180.0
    };
    assert!((0..12).any(ahead) && !(0..12).all(ahead));
    assert_composite_houses(&a, &b, "1990-05-15 10h / 1992-08-20 14h");
}

#[test]
fn composite_houses_and_angles_agree_for_every_hour_and_house_system() {
    let (lat, lon) = (37.5665, 126.9780);
    for system in ['P', 'K', 'R', 'C', 'O', 'E', 'W'] {
        let a = calculate_western(get_test_date(1990, 5, 15, 10), lat, lon, system).unwrap();
        for hour in 0..24 {
            let label = format!("{system} hour {hour}");
            let b = calculate_western(get_test_date(1992, 8, 20, hour), lat, lon, system).unwrap();
            assert_composite_houses(&a, &b, &label);

            let chart = calculate_composite(&a, &b).unwrap().composite_chart;
            let cusp = |n: usize| chart.houses[n - 1].cusp_longitude;
            match system {
                // Whole Sign: the first cusp opens the sign of the ASC in both natal charts.
                'W' => assert!(
                    (0.0..30.0).contains(&arc(cusp(1), chart.ascendant)),
                    "{label}: ASC {} cusp 1 {}",
                    chart.ascendant,
                    cusp(1)
                ),
                'E' => assert!(arc(cusp(1), chart.ascendant).abs() < 1e-6, "{label}"),
                _ => {
                    assert!(arc(cusp(1), chart.ascendant).abs() < 1e-6, "{label}");
                    assert!(
                        arc(cusp(10), chart.midheaven).abs() < 1e-6,
                        "{label}: MC {} cusp 10 {}",
                        chart.midheaven,
                        cusp(10)
                    );
                }
            }
        }
    }
}

/// Elements, modalities and dominants follow the natal weighting (luminaries 3, personal
/// planets and angles 2, outer planets 1) applied to the composite positions.
#[test]
fn composite_elements_and_modalities_come_from_the_composite_positions() {
    let (lat, lon) = (37.5665, 126.9780);
    let a = calculate_western(get_test_date(1990, 5, 15, 10), lat, lon, 'P').unwrap();
    let b = calculate_western(get_test_date(1992, 8, 20, 14), lat, lon, 'P').unwrap();
    let chart = calculate_composite(&a, &b).unwrap().composite_chart;

    let mut points = vec![(chart.ascendant, 2.0), (chart.midheaven, 2.0)];
    for p in &chart.planets {
        let weight = match p.name.as_str() {
            "Sun" | "Moon" => 3.0,
            "Mercury" | "Venus" | "Mars" => 2.0,
            "Jupiter" | "Saturn" | "Uranus" | "Neptune" | "Pluto" => 1.0,
            _ => continue,
        };
        points.push((p.longitude, weight));
    }
    let total: f64 = points.iter().map(|(_, w)| w).sum();
    assert_eq!(total, 21.0);
    let (mut elements, mut modalities) = ([0.0; 4], [0.0; 3]);
    for (longitude, weight) in points {
        let sign = (longitude / 30.0) as usize;
        elements[sign % 4] += weight * 100.0 / total;
        modalities[sign % 3] += weight * 100.0 / total;
    }

    let e = &chart.elements;
    for (got, want) in [e.fire, e.earth, e.air, e.water].iter().zip(elements) {
        assert!((got - want).abs() < 1e-9, "{e:?} instead of {elements:?}");
    }
    let m = &chart.modalities;
    for (got, want) in [m.cardinal, m.fixed, m.mutable].iter().zip(modalities) {
        assert!((got - want).abs() < 1e-9, "{m:?} instead of {modalities:?}");
    }
    let share = |names: &[&str], shares: &[f64], dominant: &str| {
        shares[names.iter().position(|n| *n == dominant).unwrap()]
    };
    let max = |shares: &[f64]| shares.iter().copied().fold(0.0, f64::max);
    let dominant = share(
        &["Fire", "Earth", "Air", "Water"],
        &elements,
        &chart.dominant_element,
    );
    assert!((dominant - max(&elements)).abs() < 1e-9);
    let dominant = share(
        &["Cardinal", "Fixed", "Mutable"],
        &modalities,
        &chart.dominant_modality,
    );
    assert!((dominant - max(&modalities)).abs() < 1e-9);
}

#[test]
fn composite_day_or_night_follows_the_composite_sun() {
    // 15:00 UTC is midnight in Seoul: both natal charts are night charts.
    let lat = 37.5665;
    let lon = 126.9780;
    let a = calculate_western(get_test_date(1990, 5, 15, 15), lat, lon, 'P').unwrap();
    let b = calculate_western(get_test_date(1992, 8, 20, 15), lat, lon, 'P').unwrap();
    assert!(!a.is_day_birth && !b.is_day_birth);

    let chart = calculate_composite(&a, &b).unwrap().composite_chart;
    let sun = chart.planets.iter().find(|p| p.name == "Sun").unwrap();
    assert!((1..=6).contains(&sun.house_number), "{}", sun.house_number);
    assert!(!chart.is_day_birth);
    assert!(chart
        .arabian_parts
        .iter()
        .all(|part| part.formula.ends_with("(Night)")));
}

#[test]
fn composite_aspects_are_exact_only_within_the_exact_orb() {
    let lat = 37.5665;
    let lon = 126.9780;
    let a = calculate_western(get_test_date(1990, 5, 15, 10), lat, lon, 'P').unwrap();
    let b = calculate_western(get_test_date(1992, 8, 20, 14), lat, lon, 'P').unwrap();
    let chart = calculate_composite(&a, &b).unwrap().composite_chart;
    assert!(!chart.aspects.is_empty());
    for aspect in &chart.aspects {
        assert_eq!(
            matches!(aspect.dynamics, AspectDynamics::Exact),
            aspect.orb < 0.01,
            "{aspect:?}"
        );
    }
}
