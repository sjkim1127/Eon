//! Traditional Horary Astrology rules (William Lilly / *Christian Astrology*).
//!
//! Pure, deterministic evaluation over a [`WesternResult`]:
//! - Considerations before judgment (strictures): early/late Ascendant, Saturn in 1st/7th,
//!   Via Combusta (Libra 15° – Scorpio 15°), and Void-of-Course Moon.
//! - Solar condition (Cazimi, Combust, Under the Sun's Beams, Free) for classical planets.
//! - Significator assignment (querent = House 1 ruler, quesited = target house ruler, Moon as
//!   co-significator).
//! - Perfection analysis: direct applying major Ptolemaic aspect, translation of light,
//!   collection of light, prohibition, refranation (the applying planet stationing before
//!   perfection), leaving the sign before perfection, and mutual reception.
//!
//! [`analyze_horary`] sees one chart and extrapolates its speeds linearly, so it cannot foresee a
//! station and never reports refranation. [`analyze_horary_at`] also takes the instant of the chart
//! and follows the ephemeris to each perfection.

use crate::accidental::dignities_of;
use crate::accidental::solar_condition;
use crate::dignities::{calculate_full_essential_dignities, FullEssentialDignity};
use crate::techniques::{calculate_mutual_receptions, separation};
use crate::{
    aspect_dynamics, get_traditional_ruler, AspectDynamics, AspectType, WesternError,
    WesternPlanetData, WesternResult,
};
use chrono::{DateTime, Duration, Utc};
use eon_astro::AstroEngine;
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
    /// Both significators apply by major aspect to a slower third planet, and both receive it in
    /// some essential dignity.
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
    /// An applying aspect exists, but the applying (swifter) significator stations before
    /// exactness. Only [`analyze_horary_at`] can tell.
    Refranation {
        from: String,
        to: String,
        aspect: AspectType,
        orb: f64,
        stationing: String,
    },
    /// An applying aspect exists, but a significator exits its sign before exactness.
    LeavesSignBeforePerfection {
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

/// Fate of the aspect one planet applies to another.
enum Application {
    None,
    Perfects {
        aspect: AspectType,
        orb: f64,
        /// Degrees the first planet travels until exactness.
        degrees: f64,
        days: f64,
    },
    Refrains {
        aspect: AspectType,
        orb: f64,
        stationing: String,
    },
    LeavesSign {
        aspect: AspectType,
        orb: f64,
    },
}

/// What happens first while following the ephemeris.
enum Event {
    Perfection { days: f64, degrees: f64 },
    Station,
    SignExit,
}

/// The ephemeris from the instant of the chart.
struct Ephemeris {
    engine: AstroEngine,
    start: DateTime<Utc>,
}

impl Ephemeris {
    const STEP_DAYS: f64 = 0.25;
    const SUBSTEPS: u32 = 32;
    /// Longer than any planet stays in a sign without stationing.
    const HORIZON_DAYS: f64 = 1200.0;

    fn position(&self, planet: &WesternPlanetData, days: f64) -> Result<(f64, f64), WesternError> {
        let time = self.start + Duration::seconds((days * 86_400.0).round() as i64);
        Ok(self.engine.get_planet_full(time, planet.id, 256)?)
    }

    /// First of: `a` and `b` reach `aspect`, the applying planet stations, one leaves its sign.
    fn first_event(
        &self,
        a: &WesternPlanetData,
        b: &WesternPlanetData,
        aspect: AspectType,
    ) -> Result<Event, WesternError> {
        let (start_a, speed_a) = self.position(a, 0.0)?;
        let (start_b, speed_b) = self.position(b, 0.0)?;
        // The chart may be sidereal: signs are those of its own longitudes.
        let (offset_a, offset_b) = (a.longitude - start_a, b.longitude - start_b);
        let sign = |longitude: f64| (longitude.rem_euclid(360.0) / 30.0).floor();
        let (sign_a, sign_b) = (sign(a.longitude), sign(b.longitude));
        let a_applies = a.speed.abs() >= b.speed.abs();
        let applying_speed = if a_applies { speed_a } else { speed_b };

        let delta = signed_delta(start_a, start_b);
        let exact = aspect.angle().copysign(delta);
        let start_error = signed_delta(delta, exact);

        // `None` while nothing has happened by `days`.
        let event_at = |days: f64| -> Result<Option<Event>, WesternError> {
            let (lon_a, va) = self.position(a, days)?;
            let (lon_b, vb) = self.position(b, days)?;
            let error = signed_delta(signed_delta(lon_a, lon_b), exact);
            Ok(
                if error.abs() < 90.0 && (error < 0.0) != (start_error < 0.0) {
                    Some(Event::Perfection {
                        days,
                        degrees: signed_delta(lon_a, start_a).abs(),
                    })
                } else if ((if a_applies { va } else { vb }) < 0.0) != (applying_speed < 0.0) {
                    Some(Event::Station)
                } else if sign(lon_a + offset_a) != sign_a || sign(lon_b + offset_b) != sign_b {
                    Some(Event::SignExit)
                } else {
                    None
                },
            )
        };

        let mut days = 0.0;
        while days < Self::HORIZON_DAYS {
            if event_at(days + Self::STEP_DAYS)?.is_some() {
                let fine = Self::STEP_DAYS / f64::from(Self::SUBSTEPS);
                for i in 1..=Self::SUBSTEPS {
                    if let Some(event) = event_at(days + fine * f64::from(i))? {
                        return Ok(event);
                    }
                }
            }
            days += Self::STEP_DAYS;
        }
        Ok(Event::SignExit)
    }
}

/// Judges the application of `a` and `b`: by linear extrapolation of the chart's speeds, or along
/// the ephemeris when there is one.
fn application(
    a: &WesternPlanetData,
    b: &WesternPlanetData,
    ephemeris: Option<&Ephemeris>,
) -> Result<Application, WesternError> {
    let orb_of = |aspect: AspectType| (separation(a.longitude, b.longitude) - aspect.angle()).abs();
    let applying =
        |aspect: &AspectType| aspect_state(a, b, aspect.angle()) == AspectDynamics::Applying;
    let linear = applying_in_sign(a, b);
    let within_orb = MAJOR_ASPECTS
        .into_iter()
        .find(|asp| applying(asp) && orb_of(*asp) <= asp.standard_orb());

    let Some(ephemeris) = ephemeris else {
        return Ok(match (linear, within_orb) {
            (Some((aspect, orb, degrees, days)), _) => Application::Perfects {
                aspect,
                orb,
                degrees,
                days,
            },
            (None, Some(aspect)) => Application::LeavesSign {
                aspect,
                orb: orb_of(aspect),
            },
            (None, None) => Application::None,
        });
    };

    // A perfection inside the signs is less than 30 degrees away.
    let nearest = MAJOR_ASPECTS
        .into_iter()
        .filter(|asp| applying(asp) && orb_of(*asp) < 30.0)
        .min_by(|x, y| orb_of(*x).total_cmp(&orb_of(*y)));
    let Some(aspect) = linear.map(|l| l.0).or(within_orb).or(nearest) else {
        return Ok(Application::None);
    };
    let orb = orb_of(aspect);
    let expected = linear.is_some() || within_orb.is_some();
    Ok(match ephemeris.first_event(a, b, aspect)? {
        Event::Perfection { days, degrees } => Application::Perfects {
            aspect,
            orb,
            degrees,
            days,
        },
        _ if !expected => Application::None,
        Event::Station => Application::Refrains {
            aspect,
            orb,
            stationing: if a.speed.abs() >= b.speed.abs() {
                a.name.clone()
            } else {
                b.name.clone()
            },
        },
        Event::SignExit => Application::LeavesSign { aspect, orb },
    })
}

fn check_perfection(
    chart: &WesternResult,
    querent_name: &str,
    quesited_name: &str,
    ephemeris: Option<&Ephemeris>,
) -> Result<PerfectionKind, WesternError> {
    if querent_name == quesited_name {
        return Ok(PerfectionKind::None);
    }
    let (Some(q1), Some(q2)) = (
        find_planet(chart, querent_name),
        find_planet(chart, quesited_name),
    ) else {
        return Ok(PerfectionKind::None);
    };
    // Aspect, degrees travelled by `a` and days of an application that perfects.
    let perfects = |a: &WesternPlanetData,
                    b: &WesternPlanetData|
     -> Result<Option<(AspectType, f64, f64)>, WesternError> {
        Ok(match application(a, b, ephemeris)? {
            Application::Perfects {
                aspect,
                degrees,
                days,
                ..
            } => Some((aspect, degrees, days)),
            _ => None,
        })
    };
    let from = || querent_name.to_string();
    let to = || quesited_name.to_string();

    // 1. Direct application in sign (and check for Prohibition before exactness).
    match application(q1, q2, ephemeris)? {
        Application::Perfects {
            aspect,
            orb,
            degrees,
            days,
        } => {
            // Prohibition: a faster classical body perfects an aspect with q1 or q2 earlier; the
            // one that perfects first prohibits.
            let mut first: Option<(f64, PerfectionKind)> = None;
            for &name in &CLASSICAL_PLANETS {
                if name == querent_name || name == quesited_name {
                    continue;
                }
                let Some(mid) = find_planet(chart, name) else {
                    continue;
                };
                if mid.speed.abs() <= q1.speed.abs().min(q2.speed.abs()) {
                    continue;
                }
                for (target_name, target) in [(querent_name, q1), (quesited_name, q2)] {
                    let Some((m_asp, m_deg, m_days)) = perfects(mid, target)? else {
                        continue;
                    };
                    if m_days < first.as_ref().map_or(days, |f| f.0) {
                        first = Some((
                            m_days,
                            PerfectionKind::Prohibition {
                                interferer: name.to_string(),
                                target: target_name.to_string(),
                                aspect: m_asp,
                                degrees_to_exact: m_deg,
                            },
                        ));
                    }
                }
            }
            return Ok(match first {
                Some((_, prohibition)) => prohibition,
                None => PerfectionKind::DirectApplication {
                    from: from(),
                    to: to(),
                    aspect,
                    orb,
                    degrees_to_exact: degrees,
                },
            });
        }
        // 2. The aspect is applying but will not be reached.
        Application::Refrains {
            aspect,
            orb,
            stationing,
        } => {
            return Ok(PerfectionKind::Refranation {
                from: from(),
                to: to(),
                aspect,
                orb,
                stationing,
            });
        }
        Application::LeavesSign { aspect, orb } => {
            return Ok(PerfectionKind::LeavesSignBeforePerfection {
                from: from(),
                to: to(),
                aspect,
                orb,
            });
        }
        Application::None => {}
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
        if let (Some(a_from), Some((a_to, _, _))) = (separating_from(q1), perfects(mid, q2)?) {
            return Ok(PerfectionKind::TranslationOfLight {
                mediator: name.to_string(),
                from: querent_name.to_string(),
                to: quesited_name.to_string(),
                aspect_from: a_from,
                aspect_to: a_to,
            });
        }
        if let (Some(a_from), Some((a_to, _, _))) = (separating_from(q2), perfects(mid, q1)?) {
            return Ok(PerfectionKind::TranslationOfLight {
                mediator: name.to_string(),
                from: quesited_name.to_string(),
                to: querent_name.to_string(),
                aspect_from: a_from,
                aspect_to: a_to,
            });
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
        // Lilly: both significators "receive him in some of their essential dignities".
        let received =
            |significator: &str| !dignities_of(significator, col, chart.is_day_birth).is_empty();
        if !received(querent_name) || !received(quesited_name) {
            continue;
        }
        if let (Some((aq, _, _)), Some((aqs, _, _))) = (perfects(q1, col)?, perfects(q2, col)?) {
            return Ok(PerfectionKind::CollectionOfLight {
                collector: name.to_string(),
                aspect_querent: aq,
                aspect_quesited: aqs,
            });
        }
    }

    Ok(PerfectionKind::None)
}

/// Evaluates traditional Horary rules for a question assigned to `quesited_house` (2..=12) from the
/// chart alone. Perfection is extrapolated from the chart's speeds, so stations are not foreseen;
/// use [`analyze_horary_at`] when the instant of the chart is known.
pub fn analyze_horary(
    chart: &WesternResult,
    quesited_house: u8,
) -> Result<HoraryAnalysis, WesternError> {
    judge(chart, quesited_house, None)
}

/// [`analyze_horary`] for a chart cast for `datetime_utc`, following the ephemeris to each
/// perfection: real exactness times, refranation by station and sign exits. The void-of-course Moon
/// is judged as in [`analyze_horary`].
pub fn analyze_horary_at(
    chart: &WesternResult,
    datetime_utc: DateTime<Utc>,
    quesited_house: u8,
) -> Result<HoraryAnalysis, WesternError> {
    let ephemeris = Ephemeris {
        engine: AstroEngine::new(),
        start: datetime_utc,
    };
    judge(chart, quesited_house, Some(&ephemeris))
}

fn judge(
    chart: &WesternResult,
    quesited_house: u8,
    ephemeris: Option<&Ephemeris>,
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

    let primary_perfection = check_perfection(chart, &querent_ruler, &quesited_ruler, ephemeris)?;
    let moon_perfection = check_perfection(chart, "Moon", &quesited_ruler, ephemeris)?;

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
