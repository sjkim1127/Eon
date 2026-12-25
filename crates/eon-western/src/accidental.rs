//! Accidental dignity and reception of the seven classical planets after
//! William Lilly, *Christian Astrology* (1647): the table of fortitudes and
//! debilities (p. 115), the definitions on pp. 106-114, the table of essential
//! dignities (p. 104) and the mean daily motions of the planet chapters.
//! Sect follows Ptolemy, *Tetrabiblos* I.7.
//!
//! `docs/CALCULATION.md` states each rule and where Eon had to choose a reading.

use crate::classical::{precess_longitude_from_j2000, FIXED_STARS};
use crate::dignities::{face_ruler, term_ruler, TermSystem};
use crate::horary::SolarCondition;
use crate::techniques::separation;
use crate::{get_traditional_ruler, WesternPlanetData, WesternResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const CLASSICAL: [&str; 7] = [
    "Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
];

/// Lilly's "within five degrees of the cusp": the planet belongs to that house.
const CUSP_ALLOWANCE: f64 = 5.0;
const CAZIMI: f64 = 17.0 / 60.0;
const COMBUSTION: f64 = 8.5;
const SUN_BEAMS: f64 = 17.0;
const ALGOL_ORB: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SpeedClass {
    /// Moves more in a day than its mean motion.
    Swift,
    /// Moves less in a day than its mean motion.
    Slow,
}

/// Oriental planets rise before the Sun. A waxing Moon is occidental.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    Oriental,
    Occidental,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sect {
    Diurnal,
    Nocturnal,
}

/// A row of Lilly's table of accidental fortitudes and debilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AccidentalCondition {
    House,
    Direct,
    Retrograde,
    SwiftInMotion,
    SlowInMotion,
    Oriental,
    Occidental,
    FreeFromCombustionAndBeams,
    Cazimi,
    Combust,
    UnderTheBeams,
    PartileConjunction,
    PartileNorthNode,
    PartileSouthNode,
    PartileTrine,
    PartileSextile,
    PartileOpposition,
    PartileSquare,
    Besieged,
    Regulus,
    Spica,
    Algol,
}

/// One testimony: the condition met and the points Lilly gives it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AccidentalTestimony {
    pub condition: AccidentalCondition,
    /// The other planet of a partile aspect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    pub points: i32,
}

/// Accidental condition of one classical planet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AccidentalDignity {
    pub planet_name: String,
    /// House as Lilly counts it: the next one within 5 degrees of its cusp.
    pub house: usize,
    /// House between whose cusps the planet stands.
    pub chart_house: usize,
    pub is_retrograde: bool,
    /// Longitude speed, degrees per day.
    pub daily_motion: f64,
    /// Lilly's mean daily motion of this planet, degrees.
    pub mean_daily_motion: f64,
    pub speed_class: SpeedClass,
    /// Absent for the Sun.
    pub orientation: Option<Orientation>,
    /// Absent for the Sun.
    pub solar_condition: Option<SolarCondition>,
    pub sect: Sect,
    /// The planet's sect is that of the chart (day or night).
    pub in_sect: bool,
    pub above_horizon: bool,
    /// Absent for Mars and Mercury, which Lilly's definition does not cover.
    pub hayz: Option<bool>,
    pub besieged: bool,
    pub testimonies: Vec<AccidentalTestimony>,
    /// Sum of the testimonies' points.
    pub score: i32,
}

/// The five essential dignities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EssentialDignityKind {
    Domicile,
    Exaltation,
    Triplicity,
    Term,
    Face,
}

/// Two planets each standing in a dignity of the other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DignityReception {
    pub planet_a: String,
    pub planet_b: String,
    /// Dignities of `planet_b` at the place of `planet_a`.
    pub a_in: Vec<EssentialDignityKind>,
    /// Dignities of `planet_a` at the place of `planet_b`.
    pub b_in: Vec<EssentialDignityKind>,
}

fn find<'a>(chart: &'a WesternResult, name: &str) -> Option<&'a WesternPlanetData> {
    chart.planets.iter().find(|p| p.name == name)
}

/// Degrees from `from` forward to `to`, in [0, 360).
fn ahead(from: f64, to: f64) -> f64 {
    (to - from).rem_euclid(360.0)
}

/// The western half of the horizon circle by ecliptic longitude.
fn above_horizon(chart: &WesternResult, longitude: f64) -> bool {
    ahead(chart.ascendant, longitude) >= 180.0
}

/// Day chart: the Sun above the horizon.
fn is_day(chart: &WesternResult) -> bool {
    find(chart, "Sun").map_or(chart.is_day_birth, |sun| {
        above_horizon(chart, sun.longitude)
    })
}

fn mean_daily_motion(name: &str) -> f64 {
    match name {
        "Moon" => 13.0 + 10.0 / 60.0 + 36.0 / 3600.0,
        "Mars" => 31.0 / 60.0 + 27.0 / 3600.0,
        "Jupiter" => 4.0 / 60.0 + 59.0 / 3600.0,
        "Saturn" => 2.0 / 60.0 + 1.0 / 3600.0,
        // Sun, Venus and Mercury.
        _ => 59.0 / 60.0 + 8.0 / 3600.0,
    }
}

/// The house Lilly assigns: the next one when its cusp is at most 5 degrees
/// ahead. Cusps that are sign boundaries (Whole Sign) take no allowance.
fn lilly_house(chart: &WesternResult, planet: &WesternPlanetData) -> usize {
    let whole_sign = chart
        .houses
        .iter()
        .all(|h| h.cusp_longitude.rem_euclid(30.0) == 0.0);
    if whole_sign || chart.houses.len() != 12 {
        return planet.house_number;
    }
    let next = planet.house_number % 12;
    if ahead(planet.longitude, chart.houses[next].cusp_longitude) <= CUSP_ALLOWANCE {
        next + 1
    } else {
        planet.house_number
    }
}

fn house_points(house: usize) -> i32 {
    match house {
        1 | 10 => 5,
        4 | 7 | 11 => 4,
        2 | 5 => 3,
        9 => 2,
        3 => 1,
        12 => -5,
        _ => -2, // 6 and 8
    }
}

/// Signs apart (0..=6) when both points stand in the same whole degree of
/// their signs, which makes the aspect partile.
fn partile_distance(a: f64, b: f64) -> Option<u8> {
    let degree = |x: f64| x.rem_euclid(30.0).floor();
    if degree(a) != degree(b) {
        return None;
    }
    let sign = |x: f64| (x.rem_euclid(360.0) / 30.0).floor() as i32;
    let apart = (sign(a) - sign(b)).rem_euclid(12);
    Some(apart.min(12 - apart) as u8)
}

/// Lilly combusts only within one sign (p. 114).
pub(crate) fn solar_condition(planet: f64, sun: f64) -> SolarCondition {
    let distance = separation(planet, sun);
    let same_sign = (planet / 30.0).floor() == (sun / 30.0).floor();
    if distance <= CAZIMI {
        SolarCondition::Cazimi
    } else if distance <= COMBUSTION && same_sign {
        SolarCondition::Combust
    } else if distance <= SUN_BEAMS {
        SolarCondition::UnderTheBeams
    } else {
        SolarCondition::Free
    }
}

/// Between Saturn and Mars, all three in one sign (Lilly's example, p. 114).
fn is_besieged(chart: &WesternResult, planet: &WesternPlanetData) -> bool {
    if matches!(planet.name.as_str(), "Saturn" | "Mars") {
        return false;
    }
    let (Some(saturn), Some(mars)) = (find(chart, "Saturn"), find(chart, "Mars")) else {
        return false;
    };
    let low = saturn.longitude.min(mars.longitude);
    let high = saturn.longitude.max(mars.longitude);
    saturn.sign_index == mars.sign_index
        && planet.sign_index == mars.sign_index
        && (low..=high).contains(&planet.longitude)
}

/// Longitude of a catalog star at `datetime` in the zodiac of the chart.
fn star_longitude(chart: &WesternResult, name: &str, datetime: DateTime<Utc>) -> Option<f64> {
    let star = FIXED_STARS.iter().find(|s| s.name == name)?;
    let tropical = precess_longitude_from_j2000(star.lon_j2000, datetime);
    let ayanamsa = chart.sidereal.map_or(0.0, |s| s.value_deg);
    Some((tropical - ayanamsa).rem_euclid(360.0))
}

/// The accidental condition of each classical planet in `chart`, cast for
/// `datetime` (which places the fixed stars).
pub fn calculate_accidental_dignities(
    chart: &WesternResult,
    datetime: DateTime<Utc>,
) -> Vec<AccidentalDignity> {
    CLASSICAL
        .iter()
        .filter_map(|name| find(chart, name))
        .map(|planet| accidental_dignity(chart, planet, datetime))
        .collect()
}

fn accidental_dignity(
    chart: &WesternResult,
    planet: &WesternPlanetData,
    datetime: DateTime<Utc>,
) -> AccidentalDignity {
    use AccidentalCondition as C;

    let name = planet.name.as_str();
    let luminary = matches!(name, "Sun" | "Moon");
    let day = is_day(chart);
    let sun = find(chart, "Sun").filter(|_| name != "Sun");
    let orientation = sun.map(|sun| {
        if ahead(planet.longitude, sun.longitude) < 180.0 {
            Orientation::Oriental
        } else {
            Orientation::Occidental
        }
    });
    let condition = sun.map(|sun| solar_condition(planet.longitude, sun.longitude));
    let mean = mean_daily_motion(name);
    let speed_class = if planet.speed.abs() >= mean {
        SpeedClass::Swift
    } else {
        SpeedClass::Slow
    };
    let house = lilly_house(chart, planet);
    let besieged = is_besieged(chart, planet);

    let mut testimonies = Vec::new();
    let mut add = |condition: AccidentalCondition, with: Option<&str>, points: i32| {
        testimonies.push(AccidentalTestimony {
            condition,
            with: with.map(str::to_string),
            points,
        });
    };

    add(C::House, None, house_points(house));
    if !luminary {
        if planet.is_retrograde {
            add(C::Retrograde, None, -5);
        } else {
            add(C::Direct, None, 4);
        }
    }
    match speed_class {
        SpeedClass::Swift => add(C::SwiftInMotion, None, 2),
        SpeedClass::Slow => add(C::SlowInMotion, None, -2),
    }
    if let Some(orientation) = orientation {
        // Saturn, Jupiter and Mars gain oriental; Venus, Mercury and the Moon
        // gain occidental.
        let favoured = if matches!(name, "Saturn" | "Jupiter" | "Mars") {
            Orientation::Oriental
        } else {
            Orientation::Occidental
        };
        let points = if orientation == favoured { 2 } else { -2 };
        match orientation {
            Orientation::Oriental => add(C::Oriental, None, points),
            Orientation::Occidental => add(C::Occidental, None, points),
        }
    }
    match condition {
        Some(SolarCondition::Free) => add(C::FreeFromCombustionAndBeams, None, 5),
        Some(SolarCondition::Cazimi) => add(C::Cazimi, None, 5),
        Some(SolarCondition::Combust) => add(C::Combust, None, -5),
        Some(SolarCondition::UnderTheBeams) => add(C::UnderTheBeams, None, -4),
        None => {}
    }

    let partile = |other: &str| {
        find(chart, other)
            .filter(|_| other != name)
            .and_then(|o| partile_distance(planet.longitude, o.longitude))
    };
    // Fortunes, then infortunes, in the order of the table.
    for other in ["Jupiter", "Venus"] {
        if partile(other) == Some(0) {
            add(C::PartileConjunction, Some(other), 5);
        }
    }
    if partile("True Node") == Some(0) {
        add(C::PartileNorthNode, None, 4);
    }
    for other in ["Jupiter", "Venus"] {
        match partile(other) {
            Some(4) => add(C::PartileTrine, Some(other), 4),
            Some(2) => add(C::PartileSextile, Some(other), 3),
            _ => {}
        }
    }
    for other in ["Saturn", "Mars"] {
        if partile(other) == Some(0) {
            add(C::PartileConjunction, Some(other), -5);
        }
    }
    if partile("South Node") == Some(0) {
        add(C::PartileSouthNode, None, -4);
    }
    if besieged {
        add(C::Besieged, None, -5);
    }
    for other in ["Saturn", "Mars"] {
        match partile(other) {
            Some(6) => add(C::PartileOpposition, Some(other), -4),
            Some(3) => add(C::PartileSquare, Some(other), -3),
            _ => {}
        }
    }

    let star = |star: &str| star_longitude(chart, star, datetime);
    for (condition, star_name, points) in [(C::Regulus, "Regulus", 6), (C::Spica, "Spica", 5)] {
        if star(star_name).and_then(|s| partile_distance(planet.longitude, s)) == Some(0) {
            add(condition, None, points);
        }
    }
    if star("Algol").is_some_and(|s| separation(planet.longitude, s) <= ALGOL_ORB) {
        add(C::Algol, None, -5);
    }

    let sect = match name {
        "Sun" | "Jupiter" | "Saturn" => Sect::Diurnal,
        "Moon" | "Venus" | "Mars" => Sect::Nocturnal,
        // Mercury is diurnal as a morning star, nocturnal as an evening star.
        _ if orientation == Some(Orientation::Oriental) => Sect::Diurnal,
        _ => Sect::Nocturnal,
    };
    let above = above_horizon(chart, planet.longitude);
    // Signs count from Aries = 0: Aries and every other sign are masculine.
    let masculine_sign = matches!(planet.sign_index % 12, 0 | 2 | 4 | 6 | 8 | 10);
    let hayz = match name {
        "Sun" | "Jupiter" | "Saturn" => Some(day && above && masculine_sign),
        "Moon" | "Venus" => Some(!day && !above && !masculine_sign),
        _ => None,
    };
    let score = testimonies.iter().map(|t| t.points).sum();

    AccidentalDignity {
        planet_name: planet.name.clone(),
        house,
        chart_house: planet.house_number,
        is_retrograde: planet.is_retrograde,
        daily_motion: planet.speed,
        mean_daily_motion: mean,
        speed_class,
        orientation,
        solar_condition: condition,
        sect,
        in_sect: (sect == Sect::Diurnal) == day,
        above_horizon: above,
        hayz,
        besieged,
        testimonies,
        score,
    }
}

/// Dignities of `ruler` at the place of `planet` (Lilly's table, p. 104).
pub(crate) fn dignities_of(
    ruler: &str,
    planet: &WesternPlanetData,
    day: bool,
) -> Vec<EssentialDignityKind> {
    use EssentialDignityKind as K;

    let sign = planet.sign_index % 12;
    let degree = planet.longitude.rem_euclid(30.0);
    let exaltation = match sign {
        0 => Some("Sun"),
        1 => Some("Moon"),
        3 => Some("Jupiter"),
        5 => Some("Mercury"),
        6 => Some("Saturn"),
        9 => Some("Mars"),
        11 => Some("Venus"),
        _ => None,
    };
    let (by_day, by_night) = match sign % 4 {
        0 => ("Sun", "Jupiter"),
        1 => ("Venus", "Moon"),
        2 => ("Saturn", "Mercury"),
        _ => ("Mars", "Mars"),
    };
    [
        (K::Domicile, Some(get_traditional_ruler(sign))),
        (K::Exaltation, exaltation),
        (K::Triplicity, Some(if day { by_day } else { by_night })),
        (
            K::Term,
            Some(term_ruler(sign, degree, TermSystem::Ptolemaic)),
        ),
        (K::Face, Some(face_ruler(sign, degree))),
    ]
    .into_iter()
    .filter(|(_, holder)| *holder == Some(ruler))
    .map(|(kind, _)| kind)
    .collect()
}

/// Mutual receptions between the classical planets by any essential dignity.
pub fn calculate_receptions(chart: &WesternResult) -> Vec<DignityReception> {
    let day = is_day(chart);
    let planets: Vec<&WesternPlanetData> = CLASSICAL
        .iter()
        .filter_map(|name| find(chart, name))
        .collect();
    let mut receptions = Vec::new();
    for (i, a) in planets.iter().enumerate() {
        for b in &planets[i + 1..] {
            let a_in = dignities_of(&b.name, a, day);
            let b_in = dignities_of(&a.name, b, day);
            if !a_in.is_empty() && !b_in.is_empty() {
                receptions.push(DignityReception {
                    planet_a: a.name.clone(),
                    planet_b: b.name.clone(),
                    a_in,
                    b_in,
                });
            }
        }
    }
    receptions
}
