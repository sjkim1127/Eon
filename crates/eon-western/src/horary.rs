//! Traditional Horary Astrology rules (William Lilly / *Christian Astrology*).
//!
//! Pure, deterministic evaluation over a [`WesternResult`]:
//! - Considerations before judgment (strictures): early/late Ascendant, Saturn in 1st/7th,
//!   Via Combusta (Libra 15° – Scorpio 15°), and Void-of-Course Moon.
//! - Solar condition (Cazimi, Combust, Under the Sun's Beams, Free) for classical planets.
//! - Significator assignment (querent = House 1 ruler, quesited = target house ruler, Moon as
//!   co-significator).
//! - Perfection analysis: direct applying major Ptolemaic aspect, translation of light,
//!   collection of light, prohibition, refranation (leaving sign before perfection), and
//!   mutual reception.

use crate::accidental::solar_condition;
use crate::dignities::{calculate_full_essential_dignities, FullEssentialDignity};
use crate::techniques::{calculate_mutual_receptions, separation};
use crate::{
    aspect_dynamics, get_traditional_ruler, AspectDynamics, AspectType, WesternError,
    WesternPlanetData, WesternResult,
};
use serde::{Deserialize, Serialize};

const CLASSICAL_PLANETS: [&str; 7] = [
    "Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
];
const MAJOR_ASPECTS: [AspectType; 5] = [
    AspectType::Conjunction,
    AspectType::Sextile,
    AspectType::Square,
    AspectType::Trine,
    AspectType::Opposition,
];

/// Considerations before judgment (Lilly's strictures against judgment).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoraryStricture {
    /// Ascendant under 3°: question may be premature.
    EarlyAscendant,
    /// Ascendant at or above 27°: matter may already be decided or too late.
    LateAscendant,
    /// Saturn in House 1: querent's situation compromised or astrologer should take care.
    SaturnInFirst,
    /// Saturn in House 7: traditional warning of error in judgment or unreliable matter.
    SaturnInSeventh,
    /// Moon between Libra 15° and Scorpio 15° (195°–225° ecliptic longitude).
    ViaCombusta,
    /// Moon makes no applying major Ptolemaic aspect before leaving its current sign.
    MoonVoidOfCourse,
}

/// Solar proximity condition for a classical planet (excluding the Sun).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SolarCondition {
    /// Within 17' (`0.2833°`) of the Sun's center: extraordinarily strengthened.
    Cazimi,
    /// Within 8.5° of the Sun and in its sign (outside Cazimi): severely weakened.
    Combust,
    /// Within 17° of the Sun without being combust: moderately weakened.
    UnderTheBeams,
    /// Beyond 17° from the Sun.
    Free,
}

/// Per-planet solar condition entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanetSolarCondition {
    pub planet: String,
    pub distance_from_sun: f64,
    pub condition: SolarCondition,
}

/// Manner in which the significators perfect (or fail to perfect).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PerfectionKind {
    /// Direct applying major Ptolemaic aspect before either leaves its sign.
    DirectApplication {
        from: String,
        to: String,
        aspect: AspectType,
        orb: f64,
        degrees_to_exact: f64,
    },
    /// A faster planet separates from one significator and applies to the other.
    TranslationOfLight {
        mediator: String,
        from: String,
        to: String,
        aspect_from: AspectType,
        aspect_to: AspectType,
    },
    /// Both significators apply by major aspect to a slower third planet.
    CollectionOfLight {
        collector: String,
        aspect_querent: AspectType,
        aspect_quesited: AspectType,
    },
    /// A faster planet perfects an aspect with one significator before the main aspect completes.
    Prohibition {
        interferer: String,
        target: String,
        aspect: AspectType,
        degrees_to_exact: f64,
    },
    /// An applying aspect exists, but one significator exits its sign before exactness.
    Refranation {
        from: String,
        to: String,
        aspect: AspectType,
        orb: f64,
    },
    /// No perfection path found among classical planets.
    None,
}

/// Complete traditional Horary analysis of a chart for a target quesited house.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HoraryAnalysis {
    pub quesited_house: u8,
    pub querent_ruler: String,
    pub quesited_ruler: String,
    pub strictures: Vec<HoraryStricture>,
    pub is_moon_void_of_course: bool,
    pub solar_conditions: Vec<PlanetSolarCondition>,
    pub mutual_reception: bool,
    pub primary_perfection: PerfectionKind,
    pub moon_perfection: PerfectionKind,
    pub significator_dignities: Vec<FullEssentialDignity>,
}

fn find_planet<'a>(chart: &'a WesternResult, name: &str) -> Option<&'a WesternPlanetData> {
    chart.planets.iter().find(|p| p.name == name)
}

/// Remaining degrees a planet can travel in its current sign before crossing into the next (or previous if retrograde).
fn degrees_remaining_in_sign(p: &WesternPlanetData) -> f64 {
    let deg = p.longitude.rem_euclid(30.0);
    if p.speed < 0.0 {
        deg
    } else {
        30.0 - deg
    }
}

fn signed_delta(lon_a: f64, lon_b: f64) -> f64 {
    let mut d = (lon_a - lon_b + 180.0).rem_euclid(360.0) - 180.0;
    if d <= -180.0 {
        d += 360.0;
    }
    d
}

fn aspect_state(a: &WesternPlanetData, b: &WesternPlanetData, target: f64) -> AspectDynamics {
    let sep = separation(a.longitude, b.longitude);
    aspect_dynamics(
        sep,
        target,
        signed_delta(a.longitude, b.longitude),
        a.speed - b.speed,
    )
}

/// Time (in days) until an applying aspect between `a` and `b` reaches exactness, plus the degrees
/// each body travels in that time. Returns `None` if separating, zero relative speed, or either
/// body leaves its current sign before exactness.
fn applying_in_sign(
    a: &WesternPlanetData,
    b: &WesternPlanetData,
) -> Option<(AspectType, f64, f64, f64)> {
    let rel_speed = a.speed - b.speed;
    if rel_speed.abs() < 1e-6 {
        return None;
    }
    let mut best: Option<(AspectType, f64, f64, f64)> = None;
    for aspect in MAJOR_ASPECTS {
        if aspect_state(a, b, aspect.angle()) == AspectDynamics::Separating {
            continue;
        }
        let sep = separation(a.longitude, b.longitude);
        let orb = (sep - aspect.angle()).abs();
        let days = orb / rel_speed.abs();
        let da = days * a.speed.abs();
        let db = days * b.speed.abs();
        if da <= degrees_remaining_in_sign(a)
            && db <= degrees_remaining_in_sign(b)
            && best.is_none_or(|(_, _, _, best_days)| days < best_days)
        {
            best = Some((aspect, orb, da, days));
        }
    }
    best
}

/// Checks whether the Moon is Void of Course (no applying major Ptolemaic aspect before leaving its sign).
pub fn is_moon_void_of_course(chart: &WesternResult) -> bool {
    let Some(moon) = find_planet(chart, "Moon") else {
        return false;
    };
    for &name in &CLASSICAL_PLANETS {
        if name == "Moon" {
            continue;
        }
        if let Some(other) = find_planet(chart, name) {
            if applying_in_sign(moon, other).is_some() {
                return false;
            }
        }
    }
    true
}

/// Computes the solar condition (Cazimi / Combust / Under the Sun's Beams / Free) for classical planets.
pub fn calculate_solar_conditions(chart: &WesternResult) -> Vec<PlanetSolarCondition> {
    let Some(sun) = find_planet(chart, "Sun") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for &name in &CLASSICAL_PLANETS {
        if name == "Sun" {
            continue;
        }
        if let Some(p) = find_planet(chart, name) {
            let d = separation(p.longitude, sun.longitude);
            let condition = solar_condition(p.longitude, sun.longitude);
            out.push(PlanetSolarCondition {
                planet: name.to_string(),
                distance_from_sun: d,
                condition,
            });
        }
    }
    out
}

fn check_perfection(
    chart: &WesternResult,
    querent_name: &str,
    quesited_name: &str,
) -> PerfectionKind {
    if querent_name == quesited_name {
        return PerfectionKind::None;
    }
    let (Some(q1), Some(q2)) = (
        find_planet(chart, querent_name),
        find_planet(chart, quesited_name),
    ) else {
        return PerfectionKind::None;
    };

    // 1. Direct application in sign (and check for Prohibition before exactness).
    if let Some((aspect, orb, deg_to_exact, days_to_exact)) = applying_in_sign(q1, q2) {
        // Prohibition: a faster classical body perfects an aspect with q1 or q2 earlier.
        for &name in &CLASSICAL_PLANETS {
            if name == querent_name || name == quesited_name {
                continue;
            }
            if let Some(mid) = find_planet(chart, name) {
                if mid.speed.abs() <= q1.speed.abs().min(q2.speed.abs()) {
                    continue;
                }
                for (target_name, target) in [(querent_name, q1), (quesited_name, q2)] {
                    if let Some((m_asp, _, m_deg, m_days)) = applying_in_sign(mid, target) {
                        if m_days < days_to_exact {
                            return PerfectionKind::Prohibition {
                                interferer: name.to_string(),
                                target: target_name.to_string(),
                                aspect: m_asp,
                                degrees_to_exact: m_deg,
                            };
                        }
                    }
                }
            }
        }
        return PerfectionKind::DirectApplication {
            from: querent_name.to_string(),
            to: quesited_name.to_string(),
            aspect,
            orb,
            degrees_to_exact: deg_to_exact,
        };
    }

    // 2. Check Refranation: applying major aspect within 10° orb that exits sign before perfecting.
    for aspect in MAJOR_ASPECTS {
        let orb = (separation(q1.longitude, q2.longitude) - aspect.angle()).abs();
        if aspect_state(q1, q2, aspect.angle()) == AspectDynamics::Applying
            && orb <= aspect.standard_orb()
        {
            return PerfectionKind::Refranation {
                from: querent_name.to_string(),
                to: quesited_name.to_string(),
                aspect,
                orb,
            };
        }
    }

    // 3. Translation of Light: a faster body separating from one significator and applying to the other.
    for &name in &CLASSICAL_PLANETS {
        if name == querent_name || name == quesited_name {
            continue;
        }
        let Some(mid) = find_planet(chart, name) else {
            continue;
        };
        if mid.speed.abs() <= q1.speed.abs().max(q2.speed.abs()) {
            continue;
        }
        let separating_from = |target: &WesternPlanetData| -> Option<AspectType> {
            MAJOR_ASPECTS.into_iter().find(|&asp| {
                let orb = (separation(mid.longitude, target.longitude) - asp.angle()).abs();
                orb <= asp.standard_orb()
                    && aspect_state(mid, target, asp.angle()) == AspectDynamics::Separating
            })
        };
        if let (Some(a_from), Some((a_to, _, _, _))) =
            (separating_from(q1), applying_in_sign(mid, q2))
        {
            return PerfectionKind::TranslationOfLight {
                mediator: name.to_string(),
                from: querent_name.to_string(),
                to: quesited_name.to_string(),
                aspect_from: a_from,
                aspect_to: a_to,
            };
        }
        if let (Some(a_from), Some((a_to, _, _, _))) =
            (separating_from(q2), applying_in_sign(mid, q1))
        {
            return PerfectionKind::TranslationOfLight {
                mediator: name.to_string(),
                from: quesited_name.to_string(),
                to: querent_name.to_string(),
                aspect_from: a_from,
                aspect_to: a_to,
            };
        }
    }

    // 4. Collection of Light: a slower body receives applying aspects from both significators.
    for &name in &CLASSICAL_PLANETS {
        if name == querent_name || name == quesited_name {
            continue;
        }
        let Some(col) = find_planet(chart, name) else {
            continue;
        };
        if col.speed.abs() >= q1.speed.abs().min(q2.speed.abs()) {
            continue;
        }
        if let (Some((aq, _, _, _)), Some((aqs, _, _, _))) =
            (applying_in_sign(q1, col), applying_in_sign(q2, col))
        {
            return PerfectionKind::CollectionOfLight {
                collector: name.to_string(),
                aspect_querent: aq,
                aspect_quesited: aqs,
            };
        }
    }

    PerfectionKind::None
}

/// Evaluates traditional Horary rules for a question assigned to `quesited_house` (2..=12).
pub fn analyze_horary(
    chart: &WesternResult,
    quesited_house: u8,
) -> Result<HoraryAnalysis, WesternError> {
    if !(2..=12).contains(&quesited_house) {
        return Err(WesternError::InvalidInput(format!(
            "quesited_house must be in 2..=12, got {quesited_house}"
        )));
    }
    if chart.houses.len() < 12 {
        return Err(WesternError::InvalidInput(
            "chart must contain all 12 houses".to_string(),
        ));
    }

    let querent_ruler = get_traditional_ruler(chart.houses[0].sign_index).to_string();
    let quesited_ruler =
        get_traditional_ruler(chart.houses[quesited_house as usize - 1].sign_index).to_string();

    let mut strictures = Vec::new();
    let asc_deg = chart.ascendant.rem_euclid(30.0);
    if asc_deg < 3.0 {
        strictures.push(HoraryStricture::EarlyAscendant);
    } else if asc_deg >= 27.0 {
        strictures.push(HoraryStricture::LateAscendant);
    }
    if let Some(saturn) = find_planet(chart, "Saturn") {
        if saturn.house_number == 1 {
            strictures.push(HoraryStricture::SaturnInFirst);
        } else if saturn.house_number == 7 {
            strictures.push(HoraryStricture::SaturnInSeventh);
        }
    }
    if let Some(moon) = find_planet(chart, "Moon") {
        let mlon = moon.longitude.rem_euclid(360.0);
        if (195.0..=225.0).contains(&mlon) {
            strictures.push(HoraryStricture::ViaCombusta);
        }
    }
    let voc = is_moon_void_of_course(chart);
    if voc {
        strictures.push(HoraryStricture::MoonVoidOfCourse);
    }

    let solar_conditions = calculate_solar_conditions(chart);
    let receptions = calculate_mutual_receptions(&chart.planets);
    let mutual_reception = receptions.iter().any(|r| {
        (r.planet_a == querent_ruler && r.planet_b == quesited_ruler)
            || (r.planet_a == quesited_ruler && r.planet_b == querent_ruler)
    });

    let primary_perfection = check_perfection(chart, &querent_ruler, &quesited_ruler);
    let moon_perfection = check_perfection(chart, "Moon", &quesited_ruler);

    let full_dignities = calculate_full_essential_dignities(
        &chart.planets,
        chart.is_day_birth,
        crate::dignities::TermSystem::Egyptian,
    );
    let significator_dignities = full_dignities
        .into_iter()
        .filter(|d| {
            d.planet_name == querent_ruler
                || d.planet_name == quesited_ruler
                || d.planet_name == "Moon"
        })
        .collect();

    Ok(HoraryAnalysis {
        quesited_house,
        querent_ruler,
        quesited_ruler,
        strictures,
        is_moon_void_of_course: voc,
        solar_conditions,
        mutual_reception,
        primary_perfection,
        moon_perfection,
        significator_dignities,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lilly (Christian Astrology p. 114): combustion does not cross a sign boundary.
    #[test]
    fn combustion_needs_the_sign_of_the_sun() {
        let birth = "1990-05-15T01:30:00Z".parse().unwrap();
        let mut chart = crate::calculate_western(birth, 37.5665, 126.978, 'P').unwrap();
        let condition = |chart: &mut WesternResult, sun: f64, mercury: f64| {
            for p in &mut chart.planets {
                match p.name.as_str() {
                    "Sun" => p.longitude = sun,
                    "Mercury" => p.longitude = mercury,
                    _ => {}
                }
            }
            calculate_solar_conditions(chart)
                .into_iter()
                .find(|c| c.planet == "Mercury")
                .map(|c| c.condition)
        };
        assert_eq!(
            condition(&mut chart, 28.0, 33.0),
            Some(SolarCondition::UnderTheBeams)
        );
        assert_eq!(
            condition(&mut chart, 22.0, 27.0),
            Some(SolarCondition::Combust)
        );
    }
}
