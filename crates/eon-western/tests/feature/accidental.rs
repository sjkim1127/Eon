//! Accidental dignity and reception, hand computed from William Lilly,
//! *Christian Astrology* (1647), pp. 104-115.

use crate::{n1, N1_LAT, N1_LON};
use eon_western::{
    calculate_accidental_dignities, calculate_receptions, calculate_western,
    AccidentalCondition as C, AccidentalDignity, EssentialDignityKind as K, Orientation, Sect,
    SolarCondition, SpeedClass, WesternResult,
};

/// A chart with the Ascendant at 10 Aries, equal houses from it and the seven
/// planets and the node at `(longitude, speed)`.
fn chart(positions: &[(&str, f64, f64)]) -> WesternResult {
    let mut chart = calculate_western(n1(), N1_LAT, N1_LON, 'P').unwrap();
    chart.ascendant = 10.0;
    chart.midheaven = 280.0;
    for (i, house) in chart.houses.iter_mut().enumerate() {
        house.cusp_longitude = 10.0 + 30.0 * i as f64;
    }
    chart
        .planets
        .retain(|p| positions.iter().any(|x| x.0 == p.name));
    for planet in &mut chart.planets {
        let &(_, longitude, speed) = positions.iter().find(|x| x.0 == planet.name).unwrap();
        planet.longitude = longitude;
        planet.speed = speed;
        planet.is_retrograde = speed < 0.0;
        planet.sign_index = (longitude / 30.0) as usize;
        planet.degree_in_sign = longitude % 30.0;
        planet.house_number = ((longitude - 10.0).rem_euclid(360.0) / 30.0) as usize + 1;
    }
    chart
}

fn of<'a>(all: &'a [AccidentalDignity], name: &str) -> &'a AccidentalDignity {
    all.iter().find(|d| d.planet_name == name).unwrap()
}

fn points(d: &AccidentalDignity) -> Vec<(C, i32)> {
    d.testimonies
        .iter()
        .map(|t| (t.condition, t.points))
        .collect()
}

#[test]
fn a_retrograde_slow_saturn_sums_lillys_table() {
    // Sun 15 Capricorn (285), house 10: day chart. Saturn 20 Gemini, house 3,
    // retrograde at 0.02 deg/day; occidental (it is 155 deg ahead of the Sun).
    let c = chart(&[("Sun", 285.0, 1.0), ("Saturn", 80.0, -0.02)]);
    let all = calculate_accidental_dignities(&c, n1());
    let saturn = of(&all, "Saturn");
    assert_eq!(
        points(saturn),
        vec![
            (C::House, 1),
            (C::Retrograde, -5),
            (C::SlowInMotion, -2),
            (C::Occidental, -2),
            (C::FreeFromCombustionAndBeams, 5),
        ]
    );
    assert_eq!(saturn.score, -3);
    assert_eq!(saturn.speed_class, SpeedClass::Slow);
    assert_eq!(saturn.orientation, Some(Orientation::Occidental));
    assert_eq!(saturn.sect, Sect::Diurnal);
    assert!(saturn.in_sect);
}

#[test]
fn sun_and_moon_are_neither_direct_nor_retrograde_points() {
    let c = chart(&[("Sun", 285.0, 1.0), ("Moon", 30.0, 14.0)]);
    let all = calculate_accidental_dignities(&c, n1());
    assert_eq!(
        points(of(&all, "Sun")),
        vec![(C::House, 5), (C::SwiftInMotion, 2)]
    );
    // Moon 105 deg ahead of the Sun: increasing.
    assert_eq!(
        points(of(&all, "Moon")),
        vec![
            (C::House, 5),
            (C::SwiftInMotion, 2),
            (C::Occidental, 2),
            (C::FreeFromCombustionAndBeams, 5),
        ]
    );
}

#[test]
fn combustion_needs_the_same_sign_and_cazimi_is_17_minutes() {
    let condition = |sun: f64, mercury: f64| {
        let c = chart(&[("Sun", sun, 1.0), ("Mercury", mercury, 1.0)]);
        of(&calculate_accidental_dignities(&c, n1()), "Mercury").solar_condition
    };
    assert_eq!(condition(280.0, 280.25), Some(SolarCondition::Cazimi));
    assert_eq!(condition(280.0, 288.4), Some(SolarCondition::Combust));
    assert_eq!(condition(280.0, 288.6), Some(SolarCondition::UnderTheBeams));
    // 4 degrees apart across a sign boundary: under the beams only.
    assert_eq!(condition(298.0, 302.0), Some(SolarCondition::UnderTheBeams));
    assert_eq!(condition(280.0, 297.5), Some(SolarCondition::Free));
}

#[test]
fn a_planet_within_five_degrees_of_the_next_cusp_counts_in_that_house() {
    // Cusp 10 is at 280: Jupiter at 276 is in the 9th house, counted in the 10th.
    let c = chart(&[("Sun", 100.0, 1.0), ("Jupiter", 276.0, 0.1)]);
    let all = calculate_accidental_dignities(&c, n1());
    let jupiter = of(&all, "Jupiter");
    assert_eq!((jupiter.chart_house, jupiter.house), (9, 10));
    assert_eq!(points(jupiter)[0], (C::House, 5));
}

#[test]
fn partile_aspects_use_the_whole_degree() {
    // Venus 9 Aries and Jupiter 9 Leo is Lilly's own partile trine.
    let c = chart(&[
        ("Sun", 285.0, 1.0),
        ("Venus", 9.9, 1.2),
        ("Jupiter", 129.1, 0.1),
        ("Mars", 189.5, 0.5),
    ]);
    let all = calculate_accidental_dignities(&c, n1());
    let venus = of(&all, "Venus");
    let with: Vec<_> = venus
        .testimonies
        .iter()
        .filter_map(|t| t.with.as_deref().map(|w| (t.condition, w, t.points)))
        .collect();
    assert_eq!(
        with,
        vec![
            (C::PartileTrine, "Jupiter", 4),
            (C::PartileOpposition, "Mars", -4)
        ]
    );
}

#[test]
fn besieged_between_saturn_and_mars() {
    // Lilly: Saturn 15 Aries, Mars 10 Aries, Venus 13 Aries.
    let c = chart(&[
        ("Sun", 285.0, 1.0),
        ("Venus", 13.0, 1.2),
        ("Mars", 10.0, 0.5),
        ("Saturn", 15.0, 0.1),
    ]);
    let all = calculate_accidental_dignities(&c, n1());
    assert!(of(&all, "Venus").besieged);
    assert!(points(of(&all, "Venus")).contains(&(C::Besieged, -5)));
    assert!(!of(&all, "Mars").besieged);
}

#[test]
fn hayz_needs_sect_hemisphere_and_sign() {
    // Day chart (Sun above the horizon); Jupiter above in masculine Aquarius.
    let c = chart(&[
        ("Sun", 285.0, 1.0),
        ("Jupiter", 305.0, 0.1),
        ("Mars", 310.0, 0.5),
        ("Venus", 40.0, 1.0),
    ]);
    let all = calculate_accidental_dignities(&c, n1());
    assert_eq!(of(&all, "Jupiter").hayz, Some(true));
    assert_eq!(of(&all, "Venus").hayz, Some(false));
    // Lilly's definition names no case for a masculine nocturnal planet.
    assert_eq!(of(&all, "Mars").hayz, None);
}

#[test]
fn fixed_stars_of_the_table() {
    // Around 1990: Algol 26 Taurus, Regulus 29 Leo, Spica 23 Libra.
    let c = chart(&[
        ("Sun", 285.0, 1.0),
        ("Mars", 53.0, 0.5),
        ("Venus", 149.7, 1.2),
        ("Jupiter", 203.7, 0.1),
    ]);
    let all = calculate_accidental_dignities(&c, n1());
    assert!(points(of(&all, "Mars")).contains(&(C::Algol, -5)));
    assert!(points(of(&all, "Venus")).contains(&(C::Regulus, 6)));
    assert!(points(of(&all, "Jupiter")).contains(&(C::Spica, 5)));
}

#[test]
fn reception_by_triplicity_and_term() {
    // Lilly p. 112: Venus in Aries and Sun in Taurus receive by triplicity by day.
    let c = chart(&[("Sun", 40.0, 1.0), ("Venus", 5.0, 1.0)]);
    let mut day = c.clone();
    day.ascendant = 180.0; // the Sun is above the horizon
    let r = calculate_receptions(&day);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].planet_a, "Sun");
    assert!(r[0].a_in.contains(&K::Triplicity) && r[0].b_in.contains(&K::Triplicity));

    // Venus 24th degree of Aries, Mars 16th of Gemini: reception by term.
    let c = chart(&[("Venus", 23.5, 1.0), ("Mars", 75.5, 0.5)]);
    let r = calculate_receptions(&c);
    assert_eq!(r.len(), 1);
    assert_eq!(
        (r[0].planet_a.as_str(), r[0].planet_b.as_str()),
        ("Venus", "Mars")
    );
    assert_eq!(r[0].a_in, vec![K::Domicile, K::Term]);
    assert_eq!(r[0].b_in, vec![K::Term]);
}
