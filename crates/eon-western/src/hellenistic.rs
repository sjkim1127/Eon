//! Hellenistic and modern analytical extensions for `eon-western`:
//! - Zodiacal Releasing (Vettius Valens, L1–L4, Loosing of the Bond)
//! - Almuten Figuris (Ibn Ezra / Lilly 5-Hylegic-point weighted ruler)
//! - Dodecatemoria (12th-parts and Paul of Alexandria 13th-parts)
//! - Declination aspects (Parallel / Contra-Parallel) and Out-of-Bounds (OOB)
//! - Planetary Hours (Chaldean order, sunrise-to-sunset division)
//! - Marc Edmund Jones Chart Shapes (Bundle, Bowl, Locomotive, Splash, Splay, Seesaw, Bucket)
//! - Dispositor Tree / Final Dispositor & mutual-reception cycles
//! - Lunar Phase (8 canonical phases + illumination fraction)
//! - Lunation / Station / Sign Ingress finders

use crate::dignities::{face_ruler, term_ruler, triplicity_rulers, TermSystem};
use crate::{
    get_sign_ruler, get_traditional_ruler, WesternError, WesternPlanetData, WesternResult,
};
use chrono::{DateTime, Datelike, Duration, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const VALENS_YEAR_DAYS: f64 = 360.0;
const OBLIQUITY_DEG: f64 = 23.439_291_1;
const CLASSICAL_SEVEN: [&str; 7] = [
    "Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
];
const CHALDEAN_ORDER: [&str; 7] = [
    "Saturn", "Jupiter", "Mars", "Sun", "Venus", "Mercury", "Moon",
];

// ─────────────────────── 1. Zodiacal Releasing ───────────────────────

/// Canonical Valens domicile years per zodiac sign (`0 = Aries .. 11 = Pisces`).
pub fn zr_sign_years(sign_index: usize) -> u32 {
    match sign_index % 12 {
        0 | 7 => 15,  // Aries, Scorpio (Mars)
        1 | 6 => 8,   // Taurus, Libra (Venus)
        2 | 5 => 20,  // Gemini, Virgo (Mercury)
        3 => 25,      // Cancer (Moon)
        4 => 19,      // Leo (Sun)
        8 | 11 => 12, // Sagittarius, Pisces (Jupiter)
        9 => 27,      // Capricorn (Saturn)
        10 => 30,     // Aquarius (Saturn)
        _ => unreachable!(),
    }
}

/// One period in a Zodiacal Releasing timeline (Levels 1–4).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ZrPeriod {
    /// Hierarchy level: 1 (years), 2 (months = 30 days), 3 (2.5 days), 4 (5 hours).
    pub level: u8,
    pub sign_index: usize,
    pub ruler: &'static str,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub duration_days: f64,
    /// True when the period jumps to the opposite (7th) sign (*Loosing of the Bond*).
    pub loosing_of_the_bond: bool,
    pub sub_periods: Vec<ZrPeriod>,
}

fn zr_level_unit_days(level: u8) -> f64 {
    match level {
        1 => VALENS_YEAR_DAYS,
        2 => VALENS_YEAR_DAYS / 12.0,    // 30 days
        3 => VALENS_YEAR_DAYS / 144.0,   // 2.5 days
        _ => VALENS_YEAR_DAYS / 1_728.0, // 5 hours
    }
}

fn zr_build_level(
    level: u8,
    max_level: u8,
    start_sign: usize,
    start_dt: DateTime<Utc>,
    limit_end: DateTime<Utc>,
    bond_origin_sign: usize,
) -> Vec<ZrPeriod> {
    let mut periods = Vec::new();
    let unit = zr_level_unit_days(level);
    let mut cursor = start_dt;
    let mut sign = start_sign % 12;
    let mut jumped = false;
    let mut count = 0usize;

    while cursor < limit_end && count < 60 {
        // Loosing of the Bond: after cycling 12 signs (returning to bond_origin_sign on sub-levels,
        // or starting the 13th period), jump to the opposite sign (sign + 6).
        let mut lb = false;
        if level >= 2 && count == 12 && !jumped {
            sign = (bond_origin_sign + 6) % 12;
            jumped = true;
            lb = true;
        }
        let duration_days = f64::from(zr_sign_years(sign)) * unit;
        let raw_end = cursor + Duration::seconds((duration_days * 86_400.0).round() as i64);
        let end_date = if raw_end > limit_end {
            limit_end
        } else {
            raw_end
        };
        let actual_days = (end_date - cursor).num_seconds() as f64 / 86_400.0;
        let sub_periods = if level < max_level && end_date > cursor {
            zr_build_level(level + 1, max_level, sign, cursor, end_date, sign)
        } else {
            Vec::new()
        };
        periods.push(ZrPeriod {
            level,
            sign_index: sign,
            ruler: get_traditional_ruler(sign),
            start_date: cursor,
            end_date,
            duration_days: actual_days,
            loosing_of_the_bond: lb,
            sub_periods,
        });
        cursor = end_date;
        sign = (sign + 1) % 12;
        count += 1;
    }
    periods
}

/// Computes Hellenistic Zodiacal Releasing starting from `lot_longitude` (typically Lot of Spirit
/// or Fortune) for `horizon_years` (Valens 360-day years) down to `max_level` (1..=4).
pub fn calculate_zodiacal_releasing(
    lot_longitude: f64,
    birth_dt: DateTime<Utc>,
    horizon_years: u32,
    max_level: u8,
) -> Result<Vec<ZrPeriod>, WesternError> {
    if !(1..=4).contains(&max_level) {
        return Err(WesternError::InvalidInput(format!(
            "ZR max_level must be in 1..=4, got {max_level}"
        )));
    }
    let start_sign = (lot_longitude.rem_euclid(360.0) / 30.0).floor() as usize;
    let limit_end = birth_dt
        + Duration::seconds((f64::from(horizon_years) * VALENS_YEAR_DAYS * 86_400.0) as i64);
    Ok(zr_build_level(
        1, max_level, start_sign, birth_dt, limit_end, start_sign,
    ))
}

// ─────────────────────── 2. Almuten Figuris ───────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AlmutenScore {
    pub planet: &'static str,
    pub essential_score: i32,
    pub house_score: i32,
    pub day_hour_score: i32,
    pub total_score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AlmutenFigurisResult {
    pub ruler: &'static str,
    pub scores: Vec<AlmutenScore>,
}

fn hylegic_house_score(house: usize) -> i32 {
    match house {
        1 => 12,
        10 => 11,
        7 => 10,
        4 => 9,
        11 => 8,
        5 => 7,
        2 => 6,
        9 => 5,
        8 => 4,
        3 => 3,
        12 => 2,
        6 => 1,
        _ => 0,
    }
}

fn score_dignities_at(
    lon: f64,
    is_day: bool,
    terms: TermSystem,
    acc: &mut BTreeMap<&'static str, i32>,
) {
    let norm = lon.rem_euclid(360.0);
    let sign = (norm / 30.0).floor() as usize;
    let deg = norm % 30.0;
    *acc.entry(get_traditional_ruler(sign)).or_default() += 5;
    if let Some(ex) = exaltation_ruler(sign) {
        *acc.entry(ex).or_default() += 4;
    }
    let (d_trip, n_trip, p_trip) = triplicity_rulers(sign);
    let active_trip = if is_day { d_trip } else { n_trip };
    *acc.entry(active_trip).or_default() += 3;
    let _ = p_trip;
    *acc.entry(term_ruler(sign, deg, terms)).or_default() += 2;
    *acc.entry(face_ruler(sign, deg)).or_default() += 1;
}

fn exaltation_ruler(sign_idx: usize) -> Option<&'static str> {
    match sign_idx % 12 {
        0 => Some("Sun"),
        1 => Some("Moon"),
        3 => Some("Jupiter"),
        5 => Some("Mercury"),
        6 => Some("Saturn"),
        9 => Some("Mars"),
        11 => Some("Venus"),
        _ => None,
    }
}

/// Computes the Ibn Ezra / William Lilly **Almuten Figuris** from the 5 Hylegic points
/// (Sun, Moon, Ascendant, Lot of Fortune, Prenatal Syzygy), plus accidental house joy and
/// optional day/hour ruler points (`+7` day lord, `+6` hour lord).
pub fn calculate_almuten_figuris(
    chart: &WesternResult,
    prenatal_syzygy_lon: f64,
    day_ruler: Option<&str>,
    hour_ruler: Option<&str>,
    terms: TermSystem,
) -> AlmutenFigurisResult {
    let mut ess: BTreeMap<&'static str, i32> =
        CLASSICAL_SEVEN.into_iter().map(|p| (p, 0)).collect();
    let sun_lon = chart
        .planets
        .iter()
        .find(|p| p.name == "Sun")
        .map_or(0.0, |p| p.longitude);
    let moon_lon = chart
        .planets
        .iter()
        .find(|p| p.name == "Moon")
        .map_or(0.0, |p| p.longitude);
    let fortune_lon = if chart.is_day_birth {
        (chart.ascendant + moon_lon - sun_lon).rem_euclid(360.0)
    } else {
        (chart.ascendant + sun_lon - moon_lon).rem_euclid(360.0)
    };

    for pt in [
        sun_lon,
        moon_lon,
        chart.ascendant,
        fortune_lon,
        prenatal_syzygy_lon,
    ] {
        score_dignities_at(pt, chart.is_day_birth, terms, &mut ess);
    }

    let mut scores: Vec<AlmutenScore> = CLASSICAL_SEVEN
        .into_iter()
        .map(|name| {
            let essential_score = ess.get(name).copied().unwrap_or(0);
            let house_score = chart
                .planets
                .iter()
                .find(|p| p.name == name)
                .map_or(0, |p| hylegic_house_score(p.house_number));
            let day_hour_score =
                i32::from(day_ruler == Some(name)) * 7 + i32::from(hour_ruler == Some(name)) * 6;
            AlmutenScore {
                planet: name,
                essential_score,
                house_score,
                day_hour_score,
                total_score: essential_score + house_score + day_hour_score,
            }
        })
        .collect();
    scores.sort_by(|a, b| b.total_score.cmp(&a.total_score));
    let ruler = scores[0].planet;
    AlmutenFigurisResult { ruler, scores }
}

// ─────────────────────── 3. Dodecatemoria ───────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DodecatemoriaPoint {
    pub name: String,
    pub natal_longitude: f64,
    /// Standard 12th-part longitude (`sign_start + deg_in_sign * 12 mod 360`).
    pub twelfth_part_longitude: f64,
    pub twelfth_part_sign: usize,
    /// Paul of Alexandria 13th-part longitude (`sign_start + deg_in_sign * 13 mod 360`).
    pub thirteenth_part_longitude: f64,
    pub thirteenth_part_sign: usize,
}

/// Computes classical Dodecatemoria (12th-parts and 13th-parts) for every planet in `chart`.
pub fn calculate_dodecatemoria(chart: &WesternResult) -> Vec<DodecatemoriaPoint> {
    chart
        .planets
        .iter()
        .map(|p| {
            let norm = p.longitude.rem_euclid(360.0);
            let sign_start = (norm / 30.0).floor() * 30.0;
            let deg = norm - sign_start;
            let d12 = (sign_start + deg * 12.0).rem_euclid(360.0);
            let d13 = (sign_start + deg * 13.0).rem_euclid(360.0);
            DodecatemoriaPoint {
                name: p.name.clone(),
                natal_longitude: norm,
                twelfth_part_longitude: d12,
                twelfth_part_sign: (d12 / 30.0).floor() as usize,
                thirteenth_part_longitude: d13,
                thirteenth_part_sign: (d13 / 30.0).floor() as usize,
            }
        })
        .collect()
}

// ─────────────────── 4. Declination & OOB ───────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeclinationAspectKind {
    Parallel,
    ContraParallel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanetDeclination {
    pub name: String,
    pub declination_deg: f64,
    /// True when `|declination_deg| > 23.4393°` (Out of Bounds).
    pub is_out_of_bounds: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclinationAspect {
    pub body_a: String,
    pub body_b: String,
    pub kind: DeclinationAspectKind,
    pub orb_deg: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclinationAnalysis {
    pub planets: Vec<PlanetDeclination>,
    pub aspects: Vec<DeclinationAspect>,
}

/// Computes equatorial declinations, Out-of-Bounds flags, and Parallel/Contra-Parallel
/// aspects within `orb_deg` (commonly `1.0°`).
pub fn calculate_declinations(
    engine: &AstroEngine,
    dt: DateTime<Utc>,
    orb_deg: f64,
) -> DeclinationAnalysis {
    const BODIES: [(i32, &str); 12] = [
        (0, "Sun"),
        (1, "Moon"),
        (2, "Mercury"),
        (3, "Venus"),
        (4, "Mars"),
        (5, "Jupiter"),
        (6, "Saturn"),
        (7, "Uranus"),
        (8, "Neptune"),
        (9, "Pluto"),
        (11, "True Node"),
        (15, "Chiron"),
    ];
    let mut planets = Vec::with_capacity(BODIES.len());
    for &(id, name) in &BODIES {
        if let Ok((_, dec)) = engine.get_planet_equatorial(dt, id) {
            planets.push(PlanetDeclination {
                name: name.to_string(),
                declination_deg: dec,
                is_out_of_bounds: dec.abs() > OBLIQUITY_DEG,
            });
        }
    }
    let mut aspects = Vec::new();
    for i in 0..planets.len() {
        for j in (i + 1)..planets.len() {
            let da = planets[i].declination_deg;
            let db = planets[j].declination_deg;
            let par_orb = (da - db).abs();
            let cpar_orb = (da + db).abs();
            if par_orb <= orb_deg {
                aspects.push(DeclinationAspect {
                    body_a: planets[i].name.clone(),
                    body_b: planets[j].name.clone(),
                    kind: DeclinationAspectKind::Parallel,
                    orb_deg: par_orb,
                });
            } else if cpar_orb <= orb_deg {
                aspects.push(DeclinationAspect {
                    body_a: planets[i].name.clone(),
                    body_b: planets[j].name.clone(),
                    kind: DeclinationAspectKind::ContraParallel,
                    orb_deg: cpar_orb,
                });
            }
        }
    }
    DeclinationAnalysis { planets, aspects }
}

// ─────────────────────── 5. Planetary Hours ───────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanetaryHourInfo {
    pub day_ruler: &'static str,
    pub hour_ruler: &'static str,
    pub is_day_hour: bool,
    /// 1..=12 within the day or night half.
    pub hour_number: u8,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

/// Computes the Chaldean planetary hour ruler at `dt` given the surrounding sunrise/sunset pair.
/// For a daytime instant pass `(sunrise, sunset, true)`; for night pass `(sunset, next_sunrise, false)`.
/// `weekday_sunday_zero` is `0 = Sun, 1 = Mon, ..., 6 = Sat` (of the planetary day that started at sunrise).
pub fn planetary_hour(
    dt: DateTime<Utc>,
    half_start: DateTime<Utc>,
    half_end: DateTime<Utc>,
    is_day: bool,
    weekday_sunday_zero: u8,
) -> Result<PlanetaryHourInfo, WesternError> {
    const DAY_RULERS: [&str; 7] = [
        "Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn",
    ];
    let total_secs = (half_end - half_start).num_seconds();
    if total_secs <= 0 || dt < half_start || dt > half_end {
        return Err(WesternError::InvalidInput(
            "dt must lie inside [half_start, half_end] with positive span".to_string(),
        ));
    }
    let day_ruler = DAY_RULERS[(weekday_sunday_zero % 7) as usize];
    let day_idx = CHALDEAN_ORDER
        .iter()
        .position(|&p| p == day_ruler)
        .unwrap_or(0);
    let elapsed_secs = (dt - half_start).num_seconds();
    let idx_in_half = ((elapsed_secs * 12) / total_secs).min(11) as usize;
    let offset = if is_day {
        idx_in_half
    } else {
        12 + idx_in_half
    };
    let hour_ruler = CHALDEAN_ORDER[(day_idx + offset) % 7];
    let h_start = half_start + Duration::seconds((total_secs * idx_in_half as i64) / 12);
    let h_end = half_start + Duration::seconds((total_secs * (idx_in_half as i64 + 1)) / 12);
    Ok(PlanetaryHourInfo {
        day_ruler,
        hour_ruler,
        is_day_hour: is_day,
        hour_number: (idx_in_half + 1) as u8,
        start: h_start,
        end: h_end,
    })
}

/// Convenience helper computing `day_ruler` for a UTC `DateTime` (Sunday=0 .. Saturday=6).
pub fn weekday_sunday_zero(dt: DateTime<Utc>) -> u8 {
    dt.weekday().num_days_from_sunday() as u8
}

// ─────────────────────── 6. Chart Shapes (Jones) ───────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChartShape {
    Bundle,
    Bowl,
    Bucket,
    Locomotive,
    Seesaw,
    Splay,
    Splash,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartShapeAnalysis {
    pub shape: ChartShape,
    /// Largest empty arc between consecutive occupied bodies in degrees.
    pub largest_gap_deg: f64,
    /// Total occupied span (`360° - largest_gap_deg`).
    pub occupied_span_deg: f64,
    /// Handle planet when `shape == ChartShape::Bucket`.
    pub handle_planet: Option<String>,
}

/// Classifies the 10 classical+modern planets (`Sun..Pluto`) into the 7 Marc Edmund Jones shapes.
pub fn detect_chart_shape(planets: &[WesternPlanetData]) -> Option<ChartShapeAnalysis> {
    let mut pts: Vec<(f64, &str)> = planets
        .iter()
        .filter(|p| (0..=9).contains(&p.id))
        .map(|p| (p.longitude.rem_euclid(360.0), p.name.as_str()))
        .collect();
    if pts.len() < 4 {
        return None;
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = pts.len();
    let mut gaps: Vec<(f64, usize)> = Vec::with_capacity(n);
    for i in 0..n {
        let next = (i + 1) % n;
        let g = (pts[next].0 - pts[i].0).rem_euclid(360.0);
        gaps.push((g, i));
    }
    gaps.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (largest_gap, largest_idx) = gaps[0];
    let second_gap = gaps[1].0;
    let occupied_span = 360.0 - largest_gap;

    // Check Bucket: one planet isolated between two gaps >= 60° each.
    let mut handle_planet = None;
    if second_gap >= 60.0 {
        let after_g0 = (largest_idx + 1) % n;
        let after_g1 = (gaps[1].1 + 1) % n;
        if after_g0 == gaps[1].1 {
            handle_planet = Some(pts[after_g0].1.to_string());
        } else if after_g1 == largest_idx {
            handle_planet = Some(pts[after_g1].1.to_string());
        }
    }

    let big_gaps_60 = gaps.iter().filter(|(g, _)| *g >= 60.0).count();
    let occupied_signs: BTreeSet<usize> = pts.iter().map(|(l, _)| (*l / 30.0) as usize).collect();

    let shape = if occupied_span <= 125.0 {
        ChartShape::Bundle
    } else if handle_planet.is_some() {
        ChartShape::Bucket
    } else if big_gaps_60 == 2 && second_gap >= 60.0 && largest_gap >= 60.0 {
        ChartShape::Seesaw
    } else if occupied_span <= 185.0 {
        ChartShape::Bowl
    } else if occupied_span <= 250.0 {
        ChartShape::Locomotive
    } else if occupied_signs.len() >= 8 {
        ChartShape::Splash
    } else {
        ChartShape::Splay
    };

    Some(ChartShapeAnalysis {
        shape,
        largest_gap_deg: largest_gap,
        occupied_span_deg: occupied_span,
        handle_planet,
    })
}

// ─────────────────────── 7. Dispositor Tree ───────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispositorAnalysis {
    pub traditional: bool,
    /// Map of `planet -> sign ruler`.
    pub edges: BTreeMap<String, String>,
    /// Planets that rule the sign they occupy (self-disposited).
    pub self_rulers: Vec<String>,
    /// Sole final dispositor if all planets resolve to one self-ruler.
    pub final_dispositor: Option<String>,
    /// Mutual reception or longer closed loops.
    pub loops: Vec<Vec<String>>,
}

/// Builds the sign-dispositor graph for Sun..Saturn (`traditional = true`) or Sun..Pluto (`false`).
pub fn analyze_dispositors(chart: &WesternResult, traditional: bool) -> DispositorAnalysis {
    let max_id = if traditional { 6 } else { 9 };
    let mut edges = BTreeMap::new();
    let mut self_rulers = Vec::new();
    for p in chart
        .planets
        .iter()
        .filter(|p| (0..=max_id).contains(&p.id))
    {
        let ruler = if traditional {
            get_traditional_ruler(p.sign_index)
        } else {
            get_sign_ruler(p.sign_index)
        };
        if ruler == p.name {
            self_rulers.push(p.name.clone());
        }
        edges.insert(p.name.clone(), ruler.to_string());
    }
    // Find unique cycles.
    let mut loops: Vec<Vec<String>> = Vec::new();
    let mut seen_sets: BTreeSet<BTreeSet<String>> = BTreeSet::new();
    for start in edges.keys() {
        let mut path: Vec<String> = Vec::new();
        let mut cur = start.clone();
        while let Some(next) = edges.get(&cur) {
            if let Some(pos) = path.iter().position(|x| x == &cur) {
                let cycle: Vec<String> = path[pos..].to_vec();
                if cycle.len() >= 2 {
                    let set: BTreeSet<String> = cycle.iter().cloned().collect();
                    if seen_sets.insert(set) {
                        loops.push(cycle);
                    }
                }
                break;
            }
            path.push(cur);
            cur = next.clone();
        }
    }
    let final_dispositor = if self_rulers.len() == 1 && loops.is_empty() {
        Some(self_rulers[0].clone())
    } else {
        None
    };
    DispositorAnalysis {
        traditional,
        edges,
        self_rulers,
        final_dispositor,
        loops,
    }
}

// ─────────────────────── 8. Lunar Phase ───────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LunarPhaseKind {
    NewMoon,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    FullMoon,
    WaningGibbous,
    LastQuarter,
    Balsamic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LunarPhaseInfo {
    /// Elongation `Moon - Sun` in `[0, 360)`.
    pub elongation_deg: f64,
    /// Approximate illuminated fraction in `[0.0, 1.0]`.
    pub illumination: f64,
    pub phase: LunarPhaseKind,
    pub is_waxing: bool,
}

/// Computes the exact 8-fold lunar phase from Sun and Moon ecliptic longitudes.
pub fn calculate_lunar_phase(sun_lon: f64, moon_lon: f64) -> LunarPhaseInfo {
    let elongation = (moon_lon - sun_lon).rem_euclid(360.0);
    let illumination = 0.5 * (1.0 - elongation.to_radians().cos());
    let phase = match (elongation / 45.0).floor() as u8 {
        0 => LunarPhaseKind::NewMoon,
        1 => LunarPhaseKind::WaxingCrescent,
        2 => LunarPhaseKind::FirstQuarter,
        3 => LunarPhaseKind::WaxingGibbous,
        4 => LunarPhaseKind::FullMoon,
        5 => LunarPhaseKind::WaningGibbous,
        6 => LunarPhaseKind::LastQuarter,
        _ => LunarPhaseKind::Balsamic,
    };
    LunarPhaseInfo {
        elongation_deg: elongation,
        illumination,
        phase,
        is_waxing: elongation < 180.0,
    }
}

// ─────────────── 9. Lunation, Station & Ingress Finders ───────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StationKind {
    Retrograde,
    Direct,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StationEvent {
    pub body_id: i32,
    pub time_utc: DateTime<Utc>,
    pub kind: StationKind,
    pub longitude: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IngressEvent {
    pub body_id: i32,
    pub time_utc: DateTime<Utc>,
    pub into_sign: usize,
    pub longitude: f64,
}

/// Finds the next retrograde/direct station for `body_id` (2..=9) within `max_days` of `start`.
pub fn find_next_station(
    engine: &AstroEngine,
    body_id: i32,
    start: DateTime<Utc>,
    max_days: i64,
) -> Result<Option<StationEvent>, WesternError> {
    let step = Duration::days(1);
    let mut prev_t = start;
    let (mut prev_lon, mut prev_spd) = engine.get_planet_full(prev_t, body_id, 256)?;
    for _ in 0..max_days {
        let cur_t = prev_t + step;
        let (cur_lon, cur_spd) = engine.get_planet_full(cur_t, body_id, 256)?;
        if prev_spd != 0.0 && prev_spd.signum() != cur_spd.signum() {
            // Bisect to within 60 seconds.
            let mut lo = prev_t;
            let mut hi = cur_t;
            let mut lo_spd = prev_spd;
            while (hi - lo).num_seconds() > 60 {
                let mid = lo + Duration::seconds((hi - lo).num_seconds() / 2);
                let (_, m_spd) = engine.get_planet_full(mid, body_id, 256)?;
                if m_spd.signum() == lo_spd.signum() {
                    lo = mid;
                    lo_spd = m_spd;
                } else {
                    hi = mid;
                }
            }
            let (lon, _) = engine.get_planet_full(hi, body_id, 256)?;
            let kind = if prev_spd > 0.0 {
                StationKind::Retrograde
            } else {
                StationKind::Direct
            };
            return Ok(Some(StationEvent {
                body_id,
                time_utc: hi,
                kind,
                longitude: lon,
            }));
        }
        prev_t = cur_t;
        let _ = prev_lon;
        prev_lon = cur_lon;
        prev_spd = cur_spd;
    }
    Ok(None)
}

/// Finds the next zodiac sign ingress for `body_id` within `max_days` of `start`.
pub fn find_next_ingress(
    engine: &AstroEngine,
    body_id: i32,
    start: DateTime<Utc>,
    max_days: i64,
) -> Result<Option<IngressEvent>, WesternError> {
    let step = if body_id == 1 {
        Duration::hours(2)
    } else {
        Duration::days(1)
    };
    let steps = if body_id == 1 {
        max_days * 12
    } else {
        max_days
    };
    let mut prev_t = start;
    let prev_lon = engine.get_planet_position(prev_t, body_id, 0)?;
    let mut prev_sign = (prev_lon.rem_euclid(360.0) / 30.0).floor() as usize;
    for _ in 0..steps {
        let cur_t = prev_t + step;
        let cur_lon = engine.get_planet_position(cur_t, body_id, 0)?;
        let cur_sign = (cur_lon.rem_euclid(360.0) / 30.0).floor() as usize;
        if cur_sign != prev_sign {
            let mut lo = prev_t;
            let mut hi = cur_t;
            while (hi - lo).num_seconds() > 60 {
                let mid = lo + Duration::seconds((hi - lo).num_seconds() / 2);
                let m_lon = engine.get_planet_position(mid, body_id, 0)?;
                let m_sign = (m_lon.rem_euclid(360.0) / 30.0).floor() as usize;
                if m_sign == prev_sign {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let lon = engine.get_planet_position(hi, body_id, 0)?;
            return Ok(Some(IngressEvent {
                body_id,
                time_utc: hi,
                into_sign: cur_sign,
                longitude: lon,
            }));
        }
        prev_t = cur_t;
        prev_sign = cur_sign;
    }
    Ok(None)
}

/// Finds the next New Moon or Full Moon (`target_elong_deg = 0.0` or `180.0`) after `start`.
pub fn find_next_lunation(
    engine: &AstroEngine,
    start: DateTime<Utc>,
    target_elong_deg: f64,
) -> Result<DateTime<Utc>, WesternError> {
    let wrap = |x: f64| {
        let mut d = (x + 180.0).rem_euclid(360.0) - 180.0;
        if d <= -180.0 {
            d += 360.0;
        }
        d
    };
    let elong = |t: DateTime<Utc>| -> Result<f64, WesternError> {
        let s = engine.get_planet_position(t, 0, 0)?;
        let m = engine.get_planet_position(t, 1, 0)?;
        Ok(wrap(m - s - target_elong_deg))
    };
    let mut prev_t = start;
    let mut prev_e = elong(prev_t)?;
    for _ in 0..(40 * 4) {
        let cur_t = prev_t + Duration::hours(6);
        let cur_e = elong(cur_t)?;
        if prev_e <= 0.0 && cur_e >= 0.0 && (cur_e - prev_e) < 180.0 {
            let mut lo = prev_t;
            let mut hi = cur_t;
            while (hi - lo).num_seconds() > 30 {
                let mid = lo + Duration::seconds((hi - lo).num_seconds() / 2);
                if elong(mid)? <= 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return Ok(hi);
        }
        prev_t = cur_t;
        prev_e = cur_e;
    }
    Err(WesternError::InvalidInput(
        "Lunation not found within 40 days".to_string(),
    ))
}
