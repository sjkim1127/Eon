//! Classical and modern extensions: Harmonics, Davison relationship chart, Firdaria
//! time-lords, precessed Fixed Stars (Royal & Behenian), and prenatal Solar/Lunar Eclipses.

use crate::techniques::separation;
use crate::{
    aspect_dynamics, calculate_western, AspectType, WesternAspectData, WesternError,
    WesternPlanetData, WesternResult,
};
use chrono::{DateTime, Duration, Utc};
use eon_astro::{AstroEngine, EclipseType};
use serde::{Deserialize, Serialize};

const YEAR_DAYS: f64 = 365.2425;
const J2000_JD: f64 = 2_451_545.0;

// ───────────────────────────── Harmonics ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HarmonicPoint {
    pub name: String,
    pub longitude: f64,
    pub sign_index: usize,
    pub degree_in_sign: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HarmonicChart {
    pub harmonic: u32,
    pub points: Vec<HarmonicPoint>,
    pub aspects: Vec<WesternAspectData>,
}

/// Computes the `n`-th harmonic chart by multiplying every natal longitude (and ASC/MC)
/// by `harmonic` modulo 360°, then finding major aspects within a 4° orb (2° sextile).
pub fn calculate_harmonic(
    natal: &WesternResult,
    harmonic: u32,
) -> Result<HarmonicChart, WesternError> {
    if harmonic == 0 {
        return Err(WesternError::InvalidInput(
            "harmonic must be >= 1".to_string(),
        ));
    }
    let h = harmonic as f64;
    let map_point = |name: String, lon: f64| {
        let h_lon = (lon * h).rem_euclid(360.0);
        HarmonicPoint {
            name,
            longitude: h_lon,
            sign_index: (h_lon / 30.0).floor() as usize,
            degree_in_sign: h_lon % 30.0,
        }
    };

    let mut points: Vec<HarmonicPoint> = natal
        .planets
        .iter()
        .filter(|p| p.name != "South Node")
        .map(|p| map_point(p.name.clone(), p.longitude))
        .collect();
    points.push(map_point("Ascendant".to_string(), natal.ascendant));
    points.push(map_point("Midheaven".to_string(), natal.midheaven));

    const MAJOR: [AspectType; 5] = [
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
    ];
    let mut aspects = Vec::new();
    for (i, a) in points.iter().enumerate() {
        for b in points.iter().skip(i + 1) {
            let angle = separation(a.longitude, b.longitude);
            let signed_delta = (a.longitude - b.longitude + 540.0).rem_euclid(360.0) - 180.0;
            for aspect in MAJOR {
                let max_orb = if aspect == AspectType::Sextile {
                    2.0
                } else {
                    4.0
                };
                let orb = (angle - aspect.angle()).abs();
                if orb <= max_orb {
                    aspects.push(WesternAspectData {
                        body_a_name: a.name.clone(),
                        body_b_name: b.name.clone(),
                        aspect_type: aspect,
                        angle_diff: angle,
                        orb,
                        dynamics: aspect_dynamics(angle, aspect.angle(), signed_delta, 0.0),
                        is_major: true,
                    });
                }
            }
        }
    }
    aspects.sort_by(|x, y| x.orb.total_cmp(&y.orb));

    Ok(HarmonicChart {
        harmonic,
        points,
        aspects,
    })
}

// ───────────────────────────── Davison Chart ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DavisonChart {
    pub midpoint_time: DateTime<Utc>,
    pub midpoint_latitude: f64,
    pub midpoint_longitude: f64,
    pub chart: WesternResult,
}

/// Computes the Davison relationship chart: a real chart cast for the exact midpoint
/// instant and midpoint geographic location of two births (wrapping longitude across ±180°).
pub fn calculate_davison(
    a_time: DateTime<Utc>,
    a_lat: f64,
    a_lon: f64,
    b_time: DateTime<Utc>,
    b_lat: f64,
    b_lon: f64,
    house_sys: char,
) -> Result<DavisonChart, WesternError> {
    let mid_secs = (a_time.timestamp() + b_time.timestamp()) / 2;
    let midpoint_time = DateTime::from_timestamp(mid_secs, 0)
        .ok_or_else(|| WesternError::InvalidInput("Davison midpoint time out of range".into()))?;
    let midpoint_latitude = (a_lat + b_lat) / 2.0;

    // Shortest-arc midpoint across the antimeridian (±180°).
    let dlon = (b_lon - a_lon + 540.0).rem_euclid(360.0) - 180.0;
    let midpoint_longitude = (a_lon + dlon / 2.0 + 540.0).rem_euclid(360.0) - 180.0;

    let chart = calculate_western(
        midpoint_time,
        midpoint_latitude,
        midpoint_longitude,
        house_sys,
    )?;
    Ok(DavisonChart {
        midpoint_time,
        midpoint_latitude,
        midpoint_longitude,
        chart,
    })
}

// ───────────────────────────── Firdaria ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FirdariaSubPeriod {
    pub lord: String,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FirdariaPeriod {
    pub lord: String,
    pub years: u32,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    /// Empty for the Lunar Nodes (Rahu/Ketu), which have no sub-periods in classical Firdaria.
    pub sub_periods: Vec<FirdariaSubPeriod>,
}

const FIRDARIA_DAY: [(&str, u32); 9] = [
    ("Sun", 10),
    ("Venus", 8),
    ("Mercury", 13),
    ("Moon", 9),
    ("Saturn", 11),
    ("Jupiter", 12),
    ("Mars", 7),
    ("True Node", 3),
    ("South Node", 2),
];

const FIRDARIA_NIGHT: [(&str, u32); 9] = [
    ("Moon", 9),
    ("Saturn", 11),
    ("Jupiter", 12),
    ("Mars", 7),
    ("Sun", 10),
    ("Venus", 8),
    ("Mercury", 13),
    ("True Node", 3),
    ("South Node", 2),
];

const CHALDEAN_SUB_ORDER: [&str; 7] = [
    "Sun", "Venus", "Mercury", "Moon", "Saturn", "Jupiter", "Mars",
];

/// Computes the full 75-year Persian/medieval Firdaria planetary period sequence
/// (day or night sect order) starting at `birth_time`.
pub fn calculate_firdaria(birth_time: DateTime<Utc>, is_day_birth: bool) -> Vec<FirdariaPeriod> {
    let table = if is_day_birth {
        &FIRDARIA_DAY
    } else {
        &FIRDARIA_NIGHT
    };
    let mut periods = Vec::with_capacity(9);
    let mut cursor = birth_time;

    for &(lord, years) in table {
        let total_secs = (years as f64 * YEAR_DAYS * 86_400.0).round() as i64;
        let end = cursor + Duration::seconds(total_secs);

        let sub_periods =
            if let Some(start_idx) = CHALDEAN_SUB_ORDER.iter().position(|&p| p == lord) {
                let mut subs = Vec::with_capacity(7);
                let sub_len = total_secs / 7;
                let mut sub_cursor = cursor;
                for i in 0..7 {
                    let sub_lord = CHALDEAN_SUB_ORDER[(start_idx + i) % 7];
                    let sub_end = if i == 6 {
                        end
                    } else {
                        sub_cursor + Duration::seconds(sub_len)
                    };
                    subs.push(FirdariaSubPeriod {
                        lord: sub_lord.to_string(),
                        start: sub_cursor,
                        end: sub_end,
                    });
                    sub_cursor = sub_end;
                }
                subs
            } else {
                Vec::new()
            };

        periods.push(FirdariaPeriod {
            lord: lord.to_string(),
            years,
            start: cursor,
            end,
            sub_periods,
        });
        cursor = end;
    }

    periods
}

/// Returns the active Firdaria major period and optional sub-period at `target_time`
/// (repeating every 75 years for ages past 75).
pub fn current_firdaria(
    birth_time: DateTime<Utc>,
    is_day_birth: bool,
    target_time: DateTime<Utc>,
) -> Option<(String, Option<String>)> {
    if target_time < birth_time {
        return None;
    }
    let cycle_secs = (75.0 * YEAR_DAYS * 86_400.0).round() as i64;
    let elapsed = (target_time - birth_time)
        .num_seconds()
        .rem_euclid(cycle_secs);
    let normalized = birth_time + Duration::seconds(elapsed);
    let periods = calculate_firdaria(birth_time, is_day_birth);
    let major = periods
        .iter()
        .find(|p| normalized >= p.start && normalized < p.end)?;
    let sub = major
        .sub_periods
        .iter()
        .find(|s| normalized >= s.start && normalized < s.end)
        .map(|s| s.lord.clone());
    Some((major.lord.clone(), sub))
}

// ───────────────────────────── Fixed Stars ─────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct FixedStar {
    pub name: &'static str,
    /// Tropical ecliptic longitude at J2000.0 (degrees).
    pub lon_j2000: f64,
    /// Apparent visual magnitude.
    pub magnitude: f64,
    /// Traditional planetary temperament (e.g. `"Mars/Jupiter"`).
    pub nature: &'static str,
    pub is_royal: bool,
    pub is_behenian: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FixedStarConjunction {
    pub star_name: &'static str,
    pub star_longitude: f64,
    pub body_name: String,
    pub body_longitude: f64,
    pub orb: f64,
    pub magnitude: f64,
    pub nature: &'static str,
}

/// The 4 Royal Stars of Persia and 15 classic Behenian fixed stars (J2000.0 tropical).
pub const FIXED_STARS: &[FixedStar] = &[
    FixedStar {
        name: "Aldebaran",
        lon_j2000: 69.789,
        magnitude: 0.86,
        nature: "Mars",
        is_royal: true,
        is_behenian: true,
    },
    FixedStar {
        name: "Regulus",
        lon_j2000: 149.829,
        magnitude: 1.35,
        nature: "Mars/Jupiter",
        is_royal: true,
        is_behenian: true,
    },
    FixedStar {
        name: "Antares",
        lon_j2000: 249.766,
        magnitude: 0.96,
        nature: "Mars/Jupiter",
        is_royal: true,
        is_behenian: true,
    },
    FixedStar {
        name: "Fomalhaut",
        lon_j2000: 333.866,
        magnitude: 1.16,
        nature: "Venus/Mercury",
        is_royal: true,
        is_behenian: false,
    },
    FixedStar {
        name: "Algol",
        lon_j2000: 56.171,
        magnitude: 2.12,
        nature: "Saturn/Jupiter",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Alcyone (Pleiades)",
        lon_j2000: 59.997,
        magnitude: 2.87,
        nature: "Moon/Mars",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Capella",
        lon_j2000: 81.860,
        magnitude: 0.08,
        nature: "Mars/Mercury",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Sirius",
        lon_j2000: 104.088,
        magnitude: -1.46,
        nature: "Jupiter/Mars",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Procyon",
        lon_j2000: 115.792,
        magnitude: 0.34,
        nature: "Mercury/Mars",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Spica",
        lon_j2000: 203.841,
        magnitude: 0.97,
        nature: "Venus/Mars",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Arcturus",
        lon_j2000: 204.241,
        magnitude: -0.05,
        nature: "Jupiter/Mars",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Alphecca",
        lon_j2000: 222.266,
        magnitude: 2.23,
        nature: "Venus/Mercury",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Vega",
        lon_j2000: 285.317,
        magnitude: 0.03,
        nature: "Venus/Mercury",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Deneb Algedi",
        lon_j2000: 323.541,
        magnitude: 2.85,
        nature: "Saturn/Jupiter",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Polaris",
        lon_j2000: 88.573,
        magnitude: 1.98,
        nature: "Saturn/Venus",
        is_royal: false,
        is_behenian: false,
    },
    FixedStar {
        name: "Betelgeuse",
        lon_j2000: 88.758,
        magnitude: 0.42,
        nature: "Mars/Mercury",
        is_royal: false,
        is_behenian: false,
    },
    FixedStar {
        name: "Rigel",
        lon_j2000: 76.835,
        magnitude: 0.13,
        nature: "Jupiter/Saturn",
        is_royal: false,
        is_behenian: false,
    },
    FixedStar {
        name: "Altair",
        lon_j2000: 301.780,
        magnitude: 0.76,
        nature: "Mars/Jupiter",
        is_royal: false,
        is_behenian: false,
    },
    FixedStar {
        name: "Algorab",
        lon_j2000: 193.457,
        magnitude: 2.95,
        nature: "Mars/Saturn",
        is_royal: false,
        is_behenian: true,
    },
    FixedStar {
        name: "Zubenelgenubi",
        lon_j2000: 225.084,
        magnitude: 2.75,
        nature: "Saturn/Mars",
        is_royal: false,
        is_behenian: false,
    },
    FixedStar {
        name: "Denebola",
        lon_j2000: 171.622,
        magnitude: 2.13,
        nature: "Saturn/Venus",
        is_royal: false,
        is_behenian: false,
    },
    FixedStar {
        name: "Alkaid",
        lon_j2000: 176.935,
        magnitude: 1.86,
        nature: "Mars/Moon",
        is_royal: false,
        is_behenian: true,
    },
];

/// Precesses a J2000.0 tropical ecliptic longitude to `dt` using the IAU general precession
/// polynomial in longitude (`pA = 5028.796195" T + 1.1054348" T²`).
pub fn precess_longitude_from_j2000(lon_j2000: f64, dt: DateTime<Utc>) -> f64 {
    let jd = dt.timestamp() as f64 / 86_400.0 + 2_440_587.5;
    let t = (jd - J2000_JD) / 36_525.0;
    let p_deg = (5_028.796_195 * t + 1.105_434_8 * t * t) / 3600.0;
    (lon_j2000 + p_deg).rem_euclid(360.0)
}

/// Finds conjunctions between natal points (planets, ASC, MC) and the fixed star catalog
/// precessed to `dt`, sorted tightest orb first.
pub fn find_fixed_star_conjunctions(
    planets: &[WesternPlanetData],
    asc: f64,
    mc: f64,
    dt: DateTime<Utc>,
    max_orb: f64,
) -> Vec<FixedStarConjunction> {
    let mut points: Vec<(String, f64)> = planets
        .iter()
        .filter(|p| p.name != "South Node")
        .map(|p| (p.name.clone(), p.longitude))
        .collect();
    points.push(("Ascendant".to_string(), asc));
    points.push(("Midheaven".to_string(), mc));

    let mut found = Vec::new();
    for star in FIXED_STARS {
        let star_lon = precess_longitude_from_j2000(star.lon_j2000, dt);
        for (name, body_lon) in &points {
            let orb = separation(star_lon, *body_lon);
            if orb <= max_orb {
                found.push(FixedStarConjunction {
                    star_name: star.name,
                    star_longitude: star_lon,
                    body_name: name.clone(),
                    body_longitude: *body_lon,
                    orb,
                    magnitude: star.magnitude,
                    nature: star.nature,
                });
            }
        }
    }
    found.sort_by(|a, b| a.orb.total_cmp(&b.orb));
    found
}

// ───────────────────────────── Prenatal Eclipses ─────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EclipseKind {
    SolarCentral,
    SolarPartial,
    LunarUmbral,
    LunarPenumbral,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EclipseEvent {
    pub kind: EclipseKind,
    pub time: DateTime<Utc>,
    /// Ecliptic longitude of the Sun (solar eclipse) or Moon (lunar eclipse).
    pub longitude: f64,
    /// Angular distance from the nearest Lunar Node (degrees).
    pub node_distance_deg: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PrenatalEclipses {
    pub solar: Option<EclipseEvent>,
    pub lunar: Option<EclipseEvent>,
}

fn signed_elongation(
    engine: &AstroEngine,
    dt: DateTime<Utc>,
    target: f64,
) -> Result<f64, WesternError> {
    let sun = engine.get_planet_position(dt, 0, 0)?;
    let moon = engine.get_planet_position(dt, 1, 0)?;
    let elong = (moon - sun).rem_euclid(360.0);
    Ok((elong - target + 540.0).rem_euclid(360.0) - 180.0)
}

fn refine_syzygy(
    engine: &AstroEngine,
    mut lo: DateTime<Utc>,
    mut hi: DateTime<Utc>,
    target: f64,
) -> Result<DateTime<Utc>, WesternError> {
    let mut f_lo = signed_elongation(engine, lo, target)?;
    for _ in 0..32 {
        let mid_s = (lo.timestamp() + hi.timestamp()) / 2;
        if mid_s == lo.timestamp() || mid_s == hi.timestamp() {
            break;
        }
        let mid = DateTime::from_timestamp(mid_s, 0)
            .ok_or_else(|| WesternError::InvalidInput("syzygy midpoint out of range".into()))?;
        let f_mid = signed_elongation(engine, mid, target)?;
        if (f_lo <= 0.0 && f_mid >= 0.0) || (f_lo >= 0.0 && f_mid <= 0.0) {
            hi = mid;
        } else {
            lo = mid;
            f_lo = f_mid;
        }
    }
    Ok(hi)
}

fn nearest_node_distance(
    engine: &AstroEngine,
    dt: DateTime<Utc>,
    body_lon: f64,
) -> Result<f64, WesternError> {
    let north = engine.get_planet_position(dt, 11, 0)?;
    let south = (north + 180.0).rem_euclid(360.0);
    Ok(separation(body_lon, north).min(separation(body_lon, south)))
}

/// What the Sun-Moon syzygy at `exact` was: the eclipse type from the shadow geometry of
/// [`eon_astro::find_eclipses`], or `None` when there was no eclipse. Outside the years that
/// function covers, `by_node` (the node-distance estimate) stands.
fn eclipse_kind(exact: DateTime<Utc>, solar: bool, by_node: EclipseKind) -> Option<EclipseKind> {
    let Ok(eclipses) =
        eon_astro::find_eclipses(exact - Duration::days(2), exact + Duration::days(2))
    else {
        return Some(by_node);
    };
    let found = eclipses
        .iter()
        .find(|e| e.eclipse_type.is_solar() == solar)?;
    Some(match found.eclipse_type {
        EclipseType::SolarTotal | EclipseType::SolarAnnular | EclipseType::SolarHybrid => {
            EclipseKind::SolarCentral
        }
        EclipseType::SolarPartial => EclipseKind::SolarPartial,
        EclipseType::LunarTotal | EclipseType::LunarPartial => EclipseKind::LunarUmbral,
        EclipseType::LunarPenumbral => EclipseKind::LunarPenumbral,
    })
}

/// Searches backwards from `birth_time` (up to 220 days) for the most recent prenatal
/// solar eclipse (New Moon) and lunar eclipse (Full Moon). Which syzygies were eclipses, and
/// of what kind, follows [`eon_astro::find_eclipses`].
pub fn find_prenatal_eclipses(birth_time: DateTime<Utc>) -> Result<PrenatalEclipses, WesternError> {
    let engine = AstroEngine::new();
    let mut solar = None;
    let mut lunar = None;

    // Step backward in 1-day increments; Moon travels ~12.2°/day relative to Sun.
    let mut t_hi = birth_time;
    for _ in 0..220 {
        let t_lo = t_hi - Duration::days(1);
        if solar.is_none() {
            let e_hi = signed_elongation(&engine, t_hi, 0.0)?;
            let e_lo = signed_elongation(&engine, t_lo, 0.0)?;
            if e_lo <= 0.0 && e_hi >= 0.0 {
                let exact = refine_syzygy(&engine, t_lo, t_hi, 0.0)?;
                let sun_lon = engine.get_planet_position(exact, 0, 0)?;
                let nd = nearest_node_distance(&engine, exact, sun_lon)?;
                if nd <= 18.5 {
                    let by_node = if nd <= 9.5 {
                        EclipseKind::SolarCentral
                    } else {
                        EclipseKind::SolarPartial
                    };
                    solar = eclipse_kind(exact, true, by_node).map(|kind| EclipseEvent {
                        kind,
                        time: exact,
                        longitude: sun_lon,
                        node_distance_deg: nd,
                    });
                }
            }
        }
        if lunar.is_none() {
            let e_hi = signed_elongation(&engine, t_hi, 180.0)?;
            let e_lo = signed_elongation(&engine, t_lo, 180.0)?;
            if e_lo <= 0.0 && e_hi >= 0.0 {
                let exact = refine_syzygy(&engine, t_lo, t_hi, 180.0)?;
                let moon_lon = engine.get_planet_position(exact, 1, 0)?;
                let nd = nearest_node_distance(&engine, exact, moon_lon)?;
                if nd <= 18.5 {
                    let by_node = if nd <= 6.0 {
                        EclipseKind::LunarUmbral
                    } else {
                        EclipseKind::LunarPenumbral
                    };
                    // Penumbral eclipses reach a little beyond the 12.5° estimate.
                    lunar = eclipse_kind(exact, false, by_node).map(|kind| EclipseEvent {
                        kind,
                        time: exact,
                        longitude: moon_lon,
                        node_distance_deg: nd,
                    });
                }
            }
        }
        if solar.is_some() && lunar.is_some() {
            break;
        }
        t_hi = t_lo;
    }

    Ok(PrenatalEclipses { solar, lunar })
}
