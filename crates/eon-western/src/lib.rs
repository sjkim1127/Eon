//! eon-western: Western Astrology Engine
//!
//! Uses the eon-astro ephemeris (VSOP87 / ELP2000) to calculate 10 major planetary bodies, True Node, South Node,
//! Black Moon Lilith, Chiron, and House Cusps (Placidus, Koch, Whole Sign, Equal House, etc.),
//! major/minor aspects (applying/separating), Essential Dignities, House Rulership networks, Arabian Parts (Lot of Fortune/Spirit/Eros),
//! geometric aspect patterns (Grand Trine, T-Square, Yod, Grand Cross, Kite, Mystic
//! Rectangle, Stellium), Synastry, Composite, Secondary Progressions,
//! transits, solar/lunar returns, solar arc directions, annual profections (`timing`), and antiscia, mutual receptions
//! and midpoint contacts (`techniques`).
//!
//! Date-range searches cover exact transit hits, solar and lunar eclipses and the returns of Mercury, Venus, Mars,
//! Jupiter, Saturn and Chiron. Charts can be cast in the tropical or a sidereal zodiac ([`ChartFrame`]).

use chrono::{DateTime, Utc};
use eon_astro::{AstroEngine, AstroError};
use serde::{Deserialize, Serialize};

pub mod accidental;
pub mod acg;
pub mod classical;
pub mod dignities;
mod eclipse_search;
pub mod hellenistic;
pub mod horary;
mod patterns;
mod planet_return;
pub mod primary_directions;
pub mod techniques;
pub mod timing;
mod transit_search;
mod zodiac;

pub use accidental::{
    calculate_accidental_dignities, calculate_receptions, AccidentalCondition, AccidentalDignity,
    AccidentalTestimony, DignityReception, EssentialDignityKind, Orientation, Sect, SpeedClass,
};
pub use acg::{
    calculate_acg_map, find_acg_parans, gmst_degrees, horizon_longitudes, nearest_acg_lines,
    AcgBodyLines, AcgLineKind, AcgMap, AcgParan, AcgProximity, GeoPoint,
};
pub use classical::{
    calculate_davison, calculate_firdaria, calculate_harmonic, current_firdaria,
    find_fixed_star_conjunctions, find_prenatal_eclipses, precess_longitude_from_j2000,
    DavisonChart, EclipseEvent, EclipseKind, FirdariaPeriod, FirdariaSubPeriod, FixedStar,
    FixedStarConjunction, HarmonicChart, HarmonicPoint, PrenatalEclipses, FIXED_STARS,
};
pub use dignities::{
    calculate_extended_lots, calculate_full_essential_dignities, face_ruler, term_ruler,
    triplicity_rulers, FullEssentialDignity, TermSystem,
};
pub use eclipse_search::{search_eclipses, EclipseHit, NatalContact};
pub use hellenistic::{
    analyze_dispositors, calculate_almuten_figuris, calculate_declinations,
    calculate_dodecatemoria, calculate_lunar_phase, calculate_zodiacal_releasing,
    detect_chart_shape, find_next_ingress, find_next_lunation, find_next_station, planetary_hour,
    weekday_sunday_zero, zr_sign_years, AlmutenFigurisResult, AlmutenScore, ChartShape,
    ChartShapeAnalysis, DeclinationAnalysis, DeclinationAspect, DeclinationAspectKind,
    DispositorAnalysis, DodecatemoriaPoint, IngressEvent, LunarPhaseInfo, LunarPhaseKind,
    PlanetDeclination, PlanetaryHourInfo, StationEvent, StationKind, ZrPeriod,
};
pub use horary::{
    analyze_horary, calculate_solar_conditions, is_moon_void_of_course, HoraryAnalysis,
    HoraryStricture, PerfectionKind, PlanetSolarCondition, SolarCondition,
};
pub use planet_return::calculate_planet_return;
pub use primary_directions::{
    ascensional_difference, calculate_primary_directions, oblique_ascension, AngleSignificator,
    DirectionMode, PrimaryDirectionHit, PrimaryKey,
};
pub use techniques::{
    calculate_antiscia, calculate_midpoints, calculate_mutual_receptions, AntisciaContact,
    AntisciaKind, MidpointContact, MutualReception,
};
pub use timing::{
    calculate_lunar_return, calculate_lunar_return_in, calculate_profection,
    calculate_profection_in, calculate_solar_arc, calculate_solar_arc_in, calculate_solar_return,
    calculate_solar_return_in, calculate_transits, calculate_transits_in, DirectedPoint,
    ProfectionResult, ReturnKind, ReturnPass, ReturnResult, SolarArcResult, TransitPlanetData,
    TransitResult,
};
pub use transit_search::{
    natal_targets, search_transits, NatalTarget, TransitHit, TransitQuery, TransitSearchResult,
    TRANSIT_BODY_IDS,
};
pub use zodiac::{
    calculate_composite_in, calculate_synastry_in, calculate_western_in, BirthPoint, ChartFrame,
    SiderealInfo, Zodiac,
};

#[derive(Debug, thiserror::Error)]
pub enum WesternError {
    #[error("Astronomical calculation error: {0}")]
    Astro(#[from] AstroError),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WesternPlanetData {
    pub id: i32,
    pub name: String,
    pub longitude: f64,
    pub speed: f64,
    pub is_retrograde: bool,
    pub sign_index: usize,
    pub degree_in_sign: f64,
    pub house_number: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WesternHouseData {
    pub house_number: usize,
    pub cusp_longitude: f64,
    pub sign_index: usize,
    pub degree_in_sign: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AspectType {
    Conjunction,    // 0 deg (Major)
    Sextile,        // 60 deg (Major)
    Square,         // 90 deg (Major)
    Trine,          // 120 deg (Major)
    Opposition,     // 180 deg (Major)
    Semisextile,    // 30 deg (Minor)
    Quincunx,       // 150 deg / Inconjunct (Minor)
    Semisquare,     // 45 deg (Minor)
    Sesquiquadrate, // 135 deg (Minor)
    Quintile,       // 72 deg (Minor)
    Biquintile,     // 144 deg (Minor)
}

impl AspectType {
    pub fn angle(self) -> f64 {
        match self {
            AspectType::Conjunction => 0.0,
            AspectType::Semisextile => 30.0,
            AspectType::Semisquare => 45.0,
            AspectType::Sextile => 60.0,
            AspectType::Quintile => 72.0,
            AspectType::Square => 90.0,
            AspectType::Trine => 120.0,
            AspectType::Sesquiquadrate => 135.0,
            AspectType::Biquintile => 144.0,
            AspectType::Quincunx => 150.0,
            AspectType::Opposition => 180.0,
        }
    }

    pub fn standard_orb(self) -> f64 {
        match self {
            AspectType::Conjunction => 8.0,
            AspectType::Sextile => 6.0,
            AspectType::Square => 8.0,
            AspectType::Trine => 8.0,
            AspectType::Opposition => 8.0,
            AspectType::Semisextile => 2.0,
            AspectType::Semisquare => 2.5,
            AspectType::Quintile => 2.0,
            AspectType::Sesquiquadrate => 2.5,
            AspectType::Biquintile => 2.0,
            AspectType::Quincunx => 3.0,
        }
    }

    pub fn is_major(self) -> bool {
        matches!(
            self,
            AspectType::Conjunction
                | AspectType::Sextile
                | AspectType::Square
                | AspectType::Trine
                | AspectType::Opposition
        )
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AspectDynamics {
    Applying,   // Applying (strengthening energy)
    Separating, // Separating (waning energy)
    Exact,      // Exact alignment
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WesternAspectData {
    pub body_a_name: String,
    pub body_b_name: String,
    pub aspect_type: AspectType,
    pub angle_diff: f64,
    pub orb: f64,
    pub dynamics: AspectDynamics,
    pub is_major: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ElementDistribution {
    pub fire: f64,
    pub earth: f64,
    pub air: f64,
    pub water: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ModalityDistribution {
    pub cardinal: f64,
    pub fixed: f64,
    pub mutable: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EssentialDignityInfo {
    pub planet_name: String,
    pub score: i32,
    pub is_domicile: bool,
    pub is_exaltation: bool,
    pub is_detriment: bool,
    pub is_fall: bool,
    pub status_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HouseRulershipInfo {
    pub house_number: usize,
    pub cusp_sign_index: usize,
    pub ruler_planet: String,
    pub ruler_in_house: usize,
    pub interpretation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArabianPartData {
    pub name: String,
    pub name_kr: String,
    pub longitude: f64,
    pub sign_index: usize,
    pub degree_in_sign: f64,
    pub house_number: usize,
    pub formula: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AspectPatternType {
    GrandTrine,
    TSquare,
    GrandCross,
    Yod,
    Kite,
    MysticRectangle,
    Stellium,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AspectPatternData {
    pub pattern_type: AspectPatternType,
    pub name: String,
    pub name_kr: String,
    pub planets: Vec<String>,
    pub interpretation: String,
    /// Sign shared by a Stellium, 0 = Aries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_index: Option<u8>,
    /// House 1-12 shared by a Stellium.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub house_number: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WesternResult {
    pub planets: Vec<WesternPlanetData>,
    pub houses: Vec<WesternHouseData>,
    pub aspects: Vec<WesternAspectData>,
    pub elements: ElementDistribution,
    pub modalities: ModalityDistribution,
    pub ascendant: f64,
    pub midheaven: f64,
    pub chart_ruler: String,
    pub dominant_element: String,
    pub dominant_modality: String,
    pub dignities: Vec<EssentialDignityInfo>,
    pub house_rulerships: Vec<HouseRulershipInfo>,
    pub arabian_parts: Vec<ArabianPartData>,
    pub aspect_patterns: Vec<AspectPatternData>,
    pub is_day_birth: bool,
    /// Antiscia and contra-antiscia contacts (orb 1 degree)
    #[serde(default)]
    pub antiscia: Vec<AntisciaContact>,
    /// Pairs of classical planets placed in each other's domicile signs
    #[serde(default)]
    pub mutual_receptions: Vec<MutualReception>,
    /// Planets and angles sitting on a midpoint (90-degree dial, orb 1 degree), tightest first
    #[serde(default)]
    pub midpoints: Vec<MidpointContact>,
    /// Ayanamsa of a sidereal chart; absent for a tropical chart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidereal: Option<SiderealInfo>,
}

/// A planet of one person placed in a house of the other.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct HouseOverlay {
    pub planet: String,
    /// House 1-12 of the other person's chart.
    pub house_number: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct SynastryResult {
    pub person_a_name: String,
    pub person_b_name: String,
    pub inter_aspects: Vec<WesternAspectData>,
    pub harmony_score: f64,
    pub summary: String,
    /// Person A's planets in person B's houses.
    #[serde(default)]
    pub a_in_b_houses: Vec<HouseOverlay>,
    /// Person B's planets in person A's houses.
    #[serde(default)]
    pub b_in_a_houses: Vec<HouseOverlay>,
    /// Major aspects between one person's planets and the other's Ascendant
    /// and Midheaven; person A's point is always `body_a_name`. They do not
    /// enter `harmony_score`.
    #[serde(default)]
    pub angle_contacts: Vec<WesternAspectData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CompositeResult {
    pub composite_chart: WesternResult,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProgressionResult {
    pub birth_chart: WesternResult,
    pub progressed_chart: WesternResult,
    pub progressed_age_years: f64,
    pub active_transit_aspects: Vec<WesternAspectData>,
}

pub const SIGN_NAMES: [&str; 12] = [
    "Aries",
    "Taurus",
    "Gemini",
    "Cancer",
    "Leo",
    "Virgo",
    "Libra",
    "Scorpio",
    "Sagittarius",
    "Capricorn",
    "Aquarius",
    "Pisces",
];

pub const SIGN_NAMES_KR: [&str; 12] = [
    "Aries",
    "Taurus",
    "Gemini",
    "Cancer",
    "Leo",
    "Virgo",
    "Libra",
    "Scorpio",
    "Sagittarius",
    "Capricorn",
    "Aquarius",
    "Pisces",
];

pub fn get_sign_ruler(sign_idx: usize) -> &'static str {
    match sign_idx {
        0 => "Mars",     // Aries
        1 => "Venus",    // Taurus
        2 => "Mercury",  // Gemini
        3 => "Moon",     // Cancer
        4 => "Sun",      // Leo
        5 => "Mercury",  // Virgo
        6 => "Venus",    // Libra
        7 => "Pluto",    // Scorpio
        8 => "Jupiter",  // Sagittarius
        9 => "Saturn",   // Capricorn
        10 => "Uranus",  // Aquarius
        11 => "Neptune", // Pisces
        _ => "Mars",
    }
}

/// Modern ruler of a sign when that body is in `planets`, otherwise its
/// traditional ruler, so a cusp never points at a body the chart does not have
/// (a Scorpio cusp without Pluto falls back to Mars).
fn available_ruler(sign_idx: usize, planets: &[WesternPlanetData]) -> &'static str {
    let modern = get_sign_ruler(sign_idx);
    if planets.iter().any(|p| p.name == modern) {
        modern
    } else {
        get_traditional_ruler(sign_idx)
    }
}

/// Domicile ruler of a sign using the seven classical planets only (no Uranus, Neptune or Pluto).
pub fn get_traditional_ruler(sign_idx: usize) -> &'static str {
    match sign_idx % 12 {
        0 | 7 => "Mars",
        1 | 6 => "Venus",
        2 | 5 => "Mercury",
        3 => "Moon",
        4 => "Sun",
        8 | 11 => "Jupiter",
        _ => "Saturn", // Capricorn, Aquarius
    }
}

/// Determines whether target angle lies within [start, end) sector with 360-degree wrap-around.
pub fn is_angle_between(target: f64, start: f64, end: f64) -> bool {
    let t = (target - start + 360.0) % 360.0;
    let e = (end - start + 360.0) % 360.0;
    t < e
}

/// Derives the South Node from the North Node: the antipodal longitude,
/// wrapped into [0, 360), moving at the same longitudinal speed.
///
/// Adding a constant 180 degrees does not change the rate of change, so the
/// South Node moves direct exactly when the North Node does.
fn south_node_from_north(north_longitude: f64, north_speed: f64) -> (f64, f64) {
    ((north_longitude + 180.0).rem_euclid(360.0), north_speed)
}

fn aspect_dynamics(
    angle: f64,
    target: f64,
    signed_delta: f64,
    relative_speed: f64,
) -> AspectDynamics {
    let orb = (angle - target).abs();
    if orb < 0.01 {
        return AspectDynamics::Exact;
    }

    // signed_delta is the shortest directed separation in (-180, 180].
    // Its sign determines whether relative motion increases or decreases the
    // displayed (unsigned) separation.
    let angle_rate = if signed_delta >= 0.0 {
        relative_speed
    } else {
        -relative_speed
    };
    if (angle - target) * angle_rate < 0.0 {
        AspectDynamics::Applying
    } else {
        AspectDynamics::Separating
    }
}

/// Calculate classical Essential Dignities score
pub fn calculate_essential_dignities(planets: &[WesternPlanetData]) -> Vec<EssentialDignityInfo> {
    // Domicile / Exaltation / Detriment / Fall rules
    // Sun: Domicile Leo(4), Exaltation Aries(0), Detriment Aquarius(10), Fall Libra(6)
    // Moon: Domicile Cancer(3), Exaltation Taurus(1), Detriment Capricorn(9), Fall Scorpio(7)
    // Mercury: Domicile Gemini(2)/Virgo(5), Exaltation Virgo(5), Detriment Sag(8)/Pisces(11), Fall Pisces(11)
    // Venus: Domicile Taurus(1)/Libra(6), Exaltation Pisces(11), Detriment Scorpio(7)/Aries(0), Fall Virgo(5)
    // Mars: Domicile Aries(0)/Scorpio(7), Exaltation Capricorn(9), Detriment Libra(6)/Taurus(1), Fall Cancer(3)
    // Jupiter: Domicile Sag(8)/Pisces(11), Exaltation Cancer(3), Detriment Gemini(2)/Virgo(5), Fall Capricorn(9)
    // Saturn: Domicile Cap(9)/Aquarius(10), Exaltation Libra(6), Detriment Cancer(3)/Leo(4), Fall Aries(0)
    // Uranus: Domicile Aquarius(10), Exaltation Scorpio(7), Detriment Leo(4), Fall Taurus(1)
    // Neptune: Domicile Pisces(11), Exaltation Cancer(3), Detriment Virgo(5), Fall Capricorn(9)
    // Pluto: Domicile Scorpio(7), Exaltation Aries(0), Detriment Taurus(1), Fall Libra(6)

    let mut result = Vec::with_capacity(planets.len());

    for p in planets {
        if matches!(
            p.name.as_str(),
            "Chiron" | "True Node" | "South Node" | "Lilith"
        ) {
            continue;
        }

        let s = p.sign_index;
        let mut is_dom = false;
        let mut is_exalt = false;
        let mut is_det = false;
        let mut is_fall = false;

        match p.name.as_str() {
            "Sun" => {
                is_dom = s == 4;
                is_exalt = s == 0;
                is_det = s == 10;
                is_fall = s == 6;
            }
            "Moon" => {
                is_dom = s == 3;
                is_exalt = s == 1;
                is_det = s == 9;
                is_fall = s == 7;
            }
            "Mercury" => {
                is_dom = s == 2 || s == 5;
                is_exalt = s == 5;
                is_det = s == 8 || s == 11;
                is_fall = s == 11;
            }
            "Venus" => {
                is_dom = s == 1 || s == 6;
                is_exalt = s == 11;
                is_det = s == 7 || s == 0;
                is_fall = s == 5;
            }
            "Mars" => {
                is_dom = s == 0 || s == 7;
                is_exalt = s == 9;
                is_det = s == 6 || s == 1;
                is_fall = s == 3;
            }
            "Jupiter" => {
                is_dom = s == 8 || s == 11;
                is_exalt = s == 3;
                is_det = s == 2 || s == 5;
                is_fall = s == 9;
            }
            "Saturn" => {
                is_dom = s == 9 || s == 10;
                is_exalt = s == 6;
                is_det = s == 3 || s == 4;
                is_fall = s == 0;
            }
            "Uranus" => {
                is_dom = s == 10;
                is_exalt = s == 7;
                is_det = s == 4;
                is_fall = s == 1;
            }
            "Neptune" => {
                is_dom = s == 11;
                is_exalt = s == 3;
                is_det = s == 5;
                is_fall = s == 9;
            }
            "Pluto" => {
                is_dom = s == 7;
                is_exalt = s == 0;
                is_det = s == 1;
                is_fall = s == 6;
            }
            _ => {}
        }

        let mut score = 0;
        let mut summaries = Vec::new();

        if is_dom {
            score += 5;
            summaries.push("Domicile (+5)");
        }
        if is_exalt {
            score += 4;
            summaries.push("Exaltation (+4)");
        }
        if is_det {
            score -= 5;
            summaries.push("Detriment (-5)");
        }
        if is_fall {
            score -= 4;
            summaries.push("Fall (-4)");
        }

        if !is_dom && !is_exalt && !is_det && !is_fall {
            summaries.push("Peregrine (0)");
        }

        let status_summary = format!("Score {}pt ({})", score, summaries.join(", "));

        result.push(EssentialDignityInfo {
            planet_name: p.name.clone(),
            score,
            is_domicile: is_dom,
            is_exaltation: is_exalt,
            is_detriment: is_det,
            is_fall,
            status_summary,
        });
    }

    result
}

/// Calculate House Rulership Network
pub fn calculate_house_rulerships(
    houses: &[WesternHouseData],
    planets: &[WesternPlanetData],
) -> Vec<HouseRulershipInfo> {
    let mut result = Vec::with_capacity(houses.len());

    for h in houses {
        let ruler = available_ruler(h.sign_index, planets);
        let ruler_planet = planets.iter().find(|p| p.name == ruler);

        let ruler_in_house = ruler_planet.map(|p| p.house_number).unwrap_or(1);
        let sign_name = SIGN_NAMES[h.sign_index];

        let interpretation = format!(
            "House {} Cusp ({}) ruler {} is placed in House {}, channeling House {} themes into House {}.",
            h.house_number, sign_name, ruler, ruler_in_house, h.house_number, ruler_in_house
        );

        result.push(HouseRulershipInfo {
            house_number: h.house_number,
            cusp_sign_index: h.sign_index,
            ruler_planet: ruler.to_string(),
            ruler_in_house,
            interpretation,
        });
    }

    result
}

/// Calculate Arabian Parts (Lots)
pub fn calculate_arabian_parts(
    asc: f64,
    planets: &[WesternPlanetData],
    houses: &[WesternHouseData],
    is_day_birth: bool,
) -> Vec<ArabianPartData> {
    let sun_long = planets
        .iter()
        .find(|p| p.name == "Sun")
        .map(|p| p.longitude)
        .unwrap_or(0.0);
    let moon_long = planets
        .iter()
        .find(|p| p.name == "Moon")
        .map(|p| p.longitude)
        .unwrap_or(0.0);
    let venus_long = planets
        .iter()
        .find(|p| p.name == "Venus")
        .map(|p| p.longitude)
        .unwrap_or(0.0);

    // Part of Fortune: Day = ASC + Moon - Sun, Night = ASC + Sun - Moon
    let pof_long = if is_day_birth {
        (asc + moon_long - sun_long + 3600.0) % 360.0
    } else {
        (asc + sun_long - moon_long + 3600.0) % 360.0
    };

    // Part of Spirit: Day = ASC + Sun - Moon, Night = ASC + Moon - Sun
    let pos_long = if is_day_birth {
        (asc + sun_long - moon_long + 3600.0) % 360.0
    } else {
        (asc + moon_long - sun_long + 3600.0) % 360.0
    };

    // Part of Eros: Day = ASC + Venus - Part of Spirit, Night = ASC + Part of Spirit - Venus
    let eros_long = if is_day_birth {
        (asc + venus_long - pos_long + 3600.0) % 360.0
    } else {
        (asc + pos_long - venus_long + 3600.0) % 360.0
    };

    let calculate_part_info = |name: &str, name_kr: &str, long: f64, formula: &str| {
        let sign_index = (long / 30.0).floor() as usize;
        let degree_in_sign = long % 30.0;
        let mut house_number = 1;
        if houses.len() == 12 {
            for h in 0..12 {
                let start = houses[h].cusp_longitude;
                let end = houses[(h + 1) % 12].cusp_longitude;
                if is_angle_between(long, start, end) {
                    house_number = h + 1;
                    break;
                }
            }
        }
        ArabianPartData {
            name: name.to_string(),
            name_kr: name_kr.to_string(),
            longitude: long,
            sign_index,
            degree_in_sign,
            house_number,
            formula: formula.to_string(),
        }
    };

    vec![
        calculate_part_info(
            "Part of Fortune",
            "Part of Fortune (Lot of Fortune)",
            pof_long,
            if is_day_birth {
                "ASC + Moon - Sun (Day)"
            } else {
                "ASC + Sun - Moon (Night)"
            },
        ),
        calculate_part_info(
            "Part of Spirit",
            "Part of Spirit (Lot of Spirit)",
            pos_long,
            if is_day_birth {
                "ASC + Sun - Moon (Day)"
            } else {
                "ASC + Moon - Sun (Night)"
            },
        ),
        calculate_part_info(
            "Part of Eros",
            "Part of Eros (Lot of Eros)",
            eros_long,
            if is_day_birth {
                "ASC + Venus - Spirit (Day)"
            } else {
                "ASC + Spirit - Venus (Night)"
            },
        ),
    ]
}

/// The two ends of the nodal axis always oppose each other, which says nothing about a chart.
fn is_node_axis(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        ("True Node", "South Node") | ("South Node", "True Node")
    )
}

/// The South Node is the mirror image of the True Node, so no figure rests on it.
fn involves_south_node(aspect: &WesternAspectData) -> bool {
    aspect.body_a_name == "South Node" || aspect.body_b_name == "South Node"
}

fn has_aspect_between(
    aspects: &[WesternAspectData],
    aspect_type: AspectType,
    a: &str,
    b: &str,
) -> bool {
    aspects.iter().any(|asp| {
        asp.aspect_type == aspect_type
            && !involves_south_node(asp)
            && ((asp.body_a_name == a && asp.body_b_name == b)
                || (asp.body_a_name == b && asp.body_b_name == a))
    })
}

fn build_apex_pattern(kind: AspectPatternType, p1: &str, p2: &str, p3: &str) -> AspectPatternData {
    match kind {
        AspectPatternType::TSquare => AspectPatternData {
            pattern_type: AspectPatternType::TSquare,
            name: "T-Square".to_string(),
            name_kr: "T-Square (Dynamic Tension)".to_string(),
            planets: vec![p1.to_string(), p2.to_string(), p3.to_string()],
            interpretation: format!(
                "In opposition between {} and {}, Apex planet {} introduces square tension driving intense ambition and dynamic breakthrough.",
                p1, p2, p3
            ),
            sign_index: None,
            house_number: None,
        },
        AspectPatternType::Yod => AspectPatternData {
            pattern_type: AspectPatternType::Yod,
            name: "Yod".to_string(),
            name_kr: "Yod (Finger of Fate)".to_string(),
            planets: vec![p1.to_string(), p2.to_string(), p3.to_string()],
            interpretation: format!(
                "With {} and {} forming a 60-degree sextile base, Apex planet {} directs 150-degree quincunx adjustments toward a distinct destined calling.",
                p1, p2, p3
            ),
            sign_index: None,
            house_number: None,
        },
        _ => unreachable!(),
    }
}

fn push_apex_patterns(
    patterns: &mut Vec<AspectPatternData>,
    aspects: &[WesternAspectData],
    planets: &[WesternPlanetData],
    names: &[&str],
    adj: &[u64; 64],
    base_type: AspectType,
    kind: AspectPatternType,
) {
    let name_index = |s: &str| names.iter().position(|&n| n == s);
    for a in aspects {
        if a.aspect_type != base_type || involves_south_node(a) {
            continue;
        }
        let p1 = &a.body_a_name;
        let p2 = &a.body_b_name;
        let (Some(ia), Some(ib)) = (name_index(p1), name_index(p2)) else {
            continue;
        };
        let common = adj[ia] & adj[ib];
        if common == 0 {
            continue;
        }
        for (ic, p3_data) in planets.iter().enumerate() {
            if (common & (1u64 << ic)) == 0 {
                continue;
            }
            let p3 = &p3_data.name;
            if p3 == p1 || p3 == p2 {
                continue;
            }
            patterns.push(build_apex_pattern(kind, p1, p2, p3));
        }
    }
}

fn detect_aspect_patterns_slice(
    planets: &[WesternPlanetData],
    aspects: &[WesternAspectData],
) -> Vec<AspectPatternData> {
    let mut patterns = Vec::new();

    for i in 0..planets.len() {
        for j in (i + 1)..planets.len() {
            for k in (j + 1)..planets.len() {
                let p1 = &planets[i].name;
                let p2 = &planets[j].name;
                let p3 = &planets[k].name;
                if has_aspect_between(aspects, AspectType::Trine, p1, p2)
                    && has_aspect_between(aspects, AspectType::Trine, p2, p3)
                    && has_aspect_between(aspects, AspectType::Trine, p3, p1)
                {
                    patterns.push(AspectPatternData {
                        pattern_type: AspectPatternType::GrandTrine,
                        name: "Grand Trine".to_string(),
                        name_kr: "Grand Trine (Harmonious Flow)".to_string(),
                        planets: vec![p1.clone(), p2.clone(), p3.clone()],
                        interpretation: format!(
                            "{} - {} - {} form a 120-degree grand trine, promoting harmonious creative flow and natural talents.",
                            p1, p2, p3
                        ),
                        sign_index: None,
                        house_number: None,
                    });
                }
            }
        }
    }

    for (base_type, apex_type, kind) in [
        (
            AspectType::Opposition,
            AspectType::Square,
            AspectPatternType::TSquare,
        ),
        (
            AspectType::Sextile,
            AspectType::Quincunx,
            AspectPatternType::Yod,
        ),
    ] {
        for a in aspects {
            if a.aspect_type != base_type || involves_south_node(a) {
                continue;
            }
            let p1 = &a.body_a_name;
            let p2 = &a.body_b_name;
            for p3_data in planets {
                let p3 = &p3_data.name;
                if p3 == p1 || p3 == p2 {
                    continue;
                }
                if has_aspect_between(aspects, apex_type, p1, p3)
                    && has_aspect_between(aspects, apex_type, p2, p3)
                {
                    patterns.push(build_apex_pattern(kind, p1, p2, p3));
                }
            }
        }
    }

    patterns::push_extended_patterns(&mut patterns, planets, aspects);
    patterns
}

/// Geometric Aspect Pattern Detection Engine
pub fn detect_aspect_patterns(
    planets: &[WesternPlanetData],
    aspects: &[WesternAspectData],
) -> Vec<AspectPatternData> {
    const MAX_BODIES: usize = 64;
    let mut names = [""; MAX_BODIES];
    let mut name_len = 0usize;

    for p in planets {
        if name_len >= MAX_BODIES || names[..name_len].contains(&p.name.as_str()) {
            return detect_aspect_patterns_slice(planets, aspects);
        }
        names[name_len] = p.name.as_str();
        name_len += 1;
    }

    let mut trine = [0u64; MAX_BODIES];
    let mut square = [0u64; MAX_BODIES];
    let mut quincunx = [0u64; MAX_BODIES];

    fn intern_name<'a, const N: usize>(
        names: &mut [&'a str; N],
        name_len: &mut usize,
        s: &'a str,
    ) -> Option<usize> {
        if let Some(pos) = names[..*name_len].iter().position(|&n| n == s) {
            return Some(pos);
        }
        if *name_len >= N {
            return None;
        }
        let idx = *name_len;
        names[idx] = s;
        *name_len += 1;
        Some(idx)
    }

    for a in aspects {
        if involves_south_node(a) {
            continue;
        }
        let mask = match a.aspect_type {
            AspectType::Trine => &mut trine,
            AspectType::Square => &mut square,
            AspectType::Quincunx => &mut quincunx,
            _ => continue,
        };
        let (Some(ia), Some(ib)) = (
            intern_name(&mut names, &mut name_len, &a.body_a_name),
            intern_name(&mut names, &mut name_len, &a.body_b_name),
        ) else {
            return detect_aspect_patterns_slice(planets, aspects);
        };
        mask[ia] |= 1u64 << ib;
        mask[ib] |= 1u64 << ia;
    }

    let mut patterns = Vec::new();

    // 1. Grand Trine (3 planets forming 3 Trines with each other)
    for i in 0..planets.len() {
        let ti = trine[i];
        if ti == 0 {
            continue;
        }
        for j in (i + 1)..planets.len() {
            if (ti & (1u64 << j)) == 0 {
                continue;
            }
            let pair_trine = ti & trine[j];
            for k in (j + 1)..planets.len() {
                if (pair_trine & (1u64 << k)) != 0 {
                    let p1 = &planets[i].name;
                    let p2 = &planets[j].name;
                    let p3 = &planets[k].name;
                    patterns.push(AspectPatternData {
                        pattern_type: AspectPatternType::GrandTrine,
                        name: "Grand Trine".to_string(),
                        name_kr: "Grand Trine (Harmonious Flow)".to_string(),
                        planets: vec![p1.clone(), p2.clone(), p3.clone()],
                        interpretation: format!(
                            "{} - {} - {} form a 120-degree grand trine, promoting harmonious creative flow and natural talents.",
                            p1, p2, p3
                        ),
                        sign_index: None,
                        house_number: None,
                    });
                }
            }
        }
    }

    // 2. T-Square (2 planets in Opposition, both forming Square to a 3rd Apex planet)
    push_apex_patterns(
        &mut patterns,
        aspects,
        planets,
        &names[..name_len],
        &square,
        AspectType::Opposition,
        AspectPatternType::TSquare,
    );

    // 3. Yod (Finger of God: 2 planets in Sextile, both forming Quincunx to a 3rd Apex planet)
    push_apex_patterns(
        &mut patterns,
        aspects,
        planets,
        &names[..name_len],
        &quincunx,
        AspectType::Sextile,
        AspectPatternType::Yod,
    );

    patterns::push_extended_patterns(&mut patterns, planets, aspects);
    patterns
}

/// Bodies a natal chart asks the ephemeris for, in output order, by Swiss
/// Ephemeris number: Sun-Pluto, True Node, Lilith, Chiron, then Ceres,
/// Pallas, Juno and Vesta (listed for forward compatibility; currently
/// unavailable from eon-astro).
pub const NATAL_BODY_IDS: [i32; 17] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 15, 17, 18, 19, 20];

/// Id of the derived South Node (the point opposite the True Node).
pub const SOUTH_NODE_ID: i32 = -11;

/// Display name of a natal body id, as `WesternPlanetData::name` spells it.
pub fn natal_body_name(id: i32) -> Option<&'static str> {
    Some(match id {
        0 => "Sun",
        1 => "Moon",
        2 => "Mercury",
        3 => "Venus",
        4 => "Mars",
        5 => "Jupiter",
        6 => "Saturn",
        7 => "Uranus",
        8 => "Neptune",
        9 => "Pluto",
        11 => "True Node",
        12 => "Lilith",
        15 => "Chiron",
        17 => "Ceres",
        18 => "Pallas",
        19 => "Juno",
        20 => "Vesta",
        SOUTH_NODE_ID => "South Node",
        _ => return None,
    })
}

/// One body of a [`NatalGeometry`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NatalBody {
    /// Swiss Ephemeris number, or [`SOUTH_NODE_ID`].
    pub id: i32,
    /// Tropical ecliptic longitude, degrees in [0, 360).
    pub longitude: f64,
    /// Longitude speed in degrees/day, when speeds were requested.
    pub speed: Option<f64>,
    /// Zodiac sign, 0 = Aries.
    pub sign_index: u8,
    /// House 1-12.
    pub house_number: u8,
}

/// The geometric core of a natal chart: positions, houses and day/night
/// status, without aspects, dignities, patterns or any strings.
///
/// [`calculate_western`] is built on this, so the two always agree on
/// longitudes, signs, houses, cusps, angles and day/night status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NatalGeometry {
    /// Available bodies in [`NATAL_BODY_IDS`] order, then the South Node.
    pub bodies: Vec<NatalBody>,
    /// Optional bodies skipped because the ephemeris does not cover them at
    /// this instant (Chiron outside 1950-2050, and the asteroids, which are
    /// unavailable).
    pub unavailable: Vec<i32>,
    /// House cusps 1-12 in degrees (overridden for Whole Sign / Equal).
    pub cusps: [f64; 12],
    pub ascendant: f64,
    pub midheaven: f64,
    /// The Sun is above the horizon (houses 7-12).
    pub is_day_birth: bool,
}

impl NatalGeometry {
    /// The body with this id, if it is available.
    pub fn body(&self, id: i32) -> Option<&NatalBody> {
        self.bodies.iter().find(|b| b.id == id)
    }
}

fn house_of(longitude: f64, cusps: &[f64; 12]) -> usize {
    (0..12)
        .find(|&h| is_angle_between(longitude, cusps[h], cusps[(h + 1) % 12]))
        .map_or(1, |h| h + 1)
}

/// Natal positions, houses and day/night status for `datetime` (UTC) at a
/// geographic location.
///
/// `house_system` takes Swiss letters ('P' Placidus, 'K' Koch, 'W' Whole
/// Sign, 'E' Equal, ...). With `with_speed` false no speeds are computed,
/// which is about three times cheaper; longitudes, signs and houses are the
/// same either way. Chiron's availability edge differs by half a day between
/// the two modes, because a speed samples ±0.5 day.
pub fn calculate_natal_geometry(
    datetime: DateTime<Utc>,
    latitude: f64,
    longitude: f64,
    house_system: char,
    with_speed: bool,
) -> Result<NatalGeometry, WesternError> {
    let engine = AstroEngine::new();

    // 1. House cusps and ASC/MC.
    let (cusp_list, ascmc) =
        engine.get_houses(datetime, latitude, longitude, house_system as i32)?;
    let mut cusps: [f64; 12] = cusp_list
        .get(..12)
        .and_then(|c| c.try_into().ok())
        .ok_or(AstroError::HouseCalculationError)?;
    let asc = ascmc[0];
    let mc = ascmc[1];

    if house_system == 'W' {
        let asc_sign = (asc / 30.0).floor() as usize;
        for (i, cusp) in cusps.iter_mut().enumerate() {
            *cusp = ((asc_sign + i) % 12) as f64 * 30.0;
        }
    } else if house_system == 'E' {
        for (i, cusp) in cusps.iter_mut().enumerate() {
            *cusp = (asc + i as f64 * 30.0) % 360.0;
        }
    }

    // 2. Bodies.
    let flag = if with_speed { 4 | 256 } else { 4 }; // SEFLG_MOEPH [| SEFLG_SPEED]
    let mut bodies = Vec::with_capacity(NATAL_BODY_IDS.len() + 1);
    let mut unavailable = Vec::new();
    for id in NATAL_BODY_IDS {
        let (long, speed) = match engine.get_planet_full(datetime, id, flag) {
            Ok(position) => position,
            // Chiron is only tabulated for 1950-2050 and the minor asteroids
            // are unavailable. Skip them (and Pluto, should the ephemeris refuse
            // it) rather than turning an unavailable optional body into a fake
            // zero-degree planet, so charts outside those windows (back to 3100
            // BCE) still compute with the remaining bodies.
            Err(_) if id == 9 || id >= 15 => {
                unavailable.push(id);
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        bodies.push(NatalBody {
            id,
            longitude: long,
            speed: with_speed.then_some(speed),
            sign_index: (long / 30.0).floor() as u8,
            house_number: house_of(long, &cusps) as u8,
        });
    }

    // South Node (derived 180-degree opposition point, same speed as the node).
    let node = bodies.iter().find(|b| b.id == 11).copied();
    let (south_long, south_speed) = south_node_from_north(
        node.map_or(0.0, |n| n.longitude),
        node.and_then(|n| n.speed).unwrap_or(0.0),
    );
    bodies.push(NatalBody {
        id: SOUTH_NODE_ID,
        longitude: south_long,
        speed: with_speed.then_some(south_speed),
        sign_index: (south_long / 30.0).floor() as u8,
        house_number: house_of(south_long, &cusps) as u8,
    });

    let sun_house = bodies
        .iter()
        .find(|b| b.id == 0)
        .map_or(1, |b| b.house_number);

    Ok(NatalGeometry {
        bodies,
        unavailable,
        cusps,
        ascendant: asc,
        midheaven: mc,
        is_day_birth: (7..=12).contains(&sun_house),
    })
}

/// Weighted element and modality shares (percent) of a chart with the dominant one of each.
///
/// The luminaries weigh 3, personal planets and the two angles 2, outer planets 1.
fn element_modality_distribution(
    planets: &[WesternPlanetData],
    asc: f64,
    mc: f64,
) -> (ElementDistribution, ModalityDistribution, String, String) {
    let mut elements = ElementDistribution::default();
    let mut modalities = ModalityDistribution::default();

    let weight_mapping = |name: &str| -> f64 {
        match name {
            "Sun" | "Moon" => 3.0,
            "Mercury" | "Venus" | "Mars" | "ASC" | "MC" => 2.0,
            "Jupiter" | "Saturn" | "Uranus" | "Neptune" | "Pluto" => 1.0,
            _ => 0.0,
        }
    };

    for p in planets {
        let w = weight_mapping(&p.name);
        if w > 0.0 {
            match p.sign_index {
                0 | 4 | 8 => elements.fire += w,
                1 | 5 | 9 => elements.earth += w,
                2 | 6 | 10 => elements.air += w,
                3 | 7 | 11 => elements.water += w,
                _ => {}
            }
            match p.sign_index {
                0 | 3 | 6 | 9 => modalities.cardinal += w,
                1 | 4 | 7 | 10 => modalities.fixed += w,
                2 | 5 | 8 | 11 => modalities.mutable += w,
                _ => {}
            }
        }
    }

    let add_point =
        |long: f64, name: &str, el: &mut ElementDistribution, mo: &mut ModalityDistribution| {
            let w = weight_mapping(name);
            let s_idx = (long / 30.0).floor() as usize;
            match s_idx {
                0 | 4 | 8 => el.fire += w,
                1 | 5 | 9 => el.earth += w,
                2 | 6 | 10 => el.air += w,
                3 | 7 | 11 => el.water += w,
                _ => {}
            }
            match s_idx {
                0 | 3 | 6 | 9 => mo.cardinal += w,
                1 | 4 | 7 | 10 => mo.fixed += w,
                2 | 5 | 8 | 11 => mo.mutable += w,
                _ => {}
            }
        };
    add_point(asc, "ASC", &mut elements, &mut modalities);
    add_point(mc, "MC", &mut elements, &mut modalities);

    let el_total = elements.fire + elements.earth + elements.air + elements.water;
    if el_total > 0.0 {
        elements.fire = (elements.fire / el_total) * 100.0;
        elements.earth = (elements.earth / el_total) * 100.0;
        elements.air = (elements.air / el_total) * 100.0;
        elements.water = (elements.water / el_total) * 100.0;
    }

    let mo_total = modalities.cardinal + modalities.fixed + modalities.mutable;
    if mo_total > 0.0 {
        modalities.cardinal = (modalities.cardinal / mo_total) * 100.0;
        modalities.fixed = (modalities.fixed / mo_total) * 100.0;
        modalities.mutable = (modalities.mutable / mo_total) * 100.0;
    }

    let mut el_vec = [
        ("Fire", elements.fire),
        ("Earth", elements.earth),
        ("Air", elements.air),
        ("Water", elements.water),
    ];
    el_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let dominant_element = el_vec[0].0.to_string();

    let mut mo_vec = [
        ("Cardinal", modalities.cardinal),
        ("Fixed", modalities.fixed),
        ("Mutable", modalities.mutable),
    ];
    mo_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let dominant_modality = mo_vec[0].0.to_string();

    (elements, modalities, dominant_element, dominant_modality)
}

/// Major and minor aspects between `(name, longitude, speed)` bodies, within the
/// standard orbs.
fn chart_aspects(aspect_bodies: &[(&str, f64, f64)]) -> Vec<WesternAspectData> {
    const ASPECT_TYPES: [AspectType; 11] = [
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
        AspectType::Semisextile,
        AspectType::Quincunx,
        AspectType::Semisquare,
        AspectType::Sesquiquadrate,
        AspectType::Quintile,
        AspectType::Biquintile,
    ];

    let mut aspects = Vec::with_capacity(64);
    for i in 0..aspect_bodies.len() {
        for j in (i + 1)..aspect_bodies.len() {
            let (name_a, long_a, speed_a) = aspect_bodies[i];
            let (name_b, long_b, speed_b) = aspect_bodies[j];
            if is_node_axis(name_a, name_b) {
                continue;
            }

            let signed_delta = (long_a - long_b + 540.0).rem_euclid(360.0) - 180.0;
            let angle = signed_delta.abs();

            for &asp in &ASPECT_TYPES {
                let target = asp.angle();
                let orb = (angle - target).abs();
                if orb <= asp.standard_orb() {
                    // Calculate Applying / Separating dynamics
                    let rel_speed = speed_a - speed_b;
                    let dynamics = aspect_dynamics(angle, target, signed_delta, rel_speed);

                    aspects.push(WesternAspectData {
                        body_a_name: name_a.to_string(),
                        body_b_name: name_b.to_string(),
                        aspect_type: asp,
                        angle_diff: angle,
                        orb,
                        dynamics,
                        is_major: asp.is_major(),
                    });
                }
            }
        }
    }

    aspects
}

pub fn calculate_western(
    datetime: DateTime<Utc>,
    latitude: f64,
    longitude: f64,
    house_system_char: char, // 'P', 'K', 'W', 'E', etc.
) -> Result<WesternResult, WesternError> {
    let geometry =
        calculate_natal_geometry(datetime, latitude, longitude, house_system_char, true)?;
    let cusps = geometry.cusps;
    let asc = geometry.ascendant;
    let mc = geometry.midheaven;

    let planets: Vec<WesternPlanetData> = geometry
        .bodies
        .iter()
        .map(|b| {
            let speed = b.speed.unwrap_or(0.0);
            WesternPlanetData {
                id: b.id,
                name: natal_body_name(b.id).unwrap_or("?").to_string(),
                longitude: b.longitude,
                speed,
                is_retrograde: speed < 0.0,
                sign_index: usize::from(b.sign_index),
                degree_in_sign: b.longitude % 30.0,
                house_number: usize::from(b.house_number),
            }
        })
        .collect();

    // 3. Assemble 12 House data list
    let mut houses = Vec::with_capacity(12);
    for i in 0..12 {
        let cusp = cusps[i];
        let sign_index = (cusp / 30.0).floor() as usize;
        let degree_in_sign = cusp % 30.0;
        houses.push(WesternHouseData {
            house_number: i + 1,
            cusp_longitude: cusp,
            sign_index,
            degree_in_sign,
        });
    }

    // 4. Calculate Major/Minor Aspects and Applying/Separating dynamics
    let mut aspect_bodies = Vec::with_capacity(planets.len() + 2);
    for p in &planets {
        aspect_bodies.push((p.name.as_str(), p.longitude, p.speed));
    }
    aspect_bodies.push(("ASC", asc, 0.0));
    aspect_bodies.push(("MC", mc, 0.0));
    let aspects = chart_aspects(&aspect_bodies);

    // 5. Elemental and modality distribution scoring
    let (elements, modalities, dominant_element, dominant_modality) =
        element_modality_distribution(&planets, asc, mc);

    let asc_sign = (asc / 30.0).floor() as usize;
    let chart_ruler = available_ruler(asc_sign, &planets).to_string();

    let is_day_birth = geometry.is_day_birth;

    // 6. Calculate Dignities, House Rulerships, Arabian Parts, Aspect Patterns
    let dignities = calculate_essential_dignities(&planets);
    let house_rulerships = calculate_house_rulerships(&houses, &planets);
    let arabian_parts = calculate_arabian_parts(asc, &planets, &houses, is_day_birth);
    let aspect_patterns = detect_aspect_patterns(&planets, &aspects);
    let antiscia = calculate_antiscia(&planets, asc, mc);
    let mutual_receptions = calculate_mutual_receptions(&planets);
    let midpoints = calculate_midpoints(&planets, asc, mc);

    Ok(WesternResult {
        planets,
        houses,
        aspects,
        elements,
        modalities,
        ascendant: asc,
        midheaven: mc,
        chart_ruler,
        dominant_element,
        dominant_modality,
        dignities,
        house_rulerships,
        arabian_parts,
        aspect_patterns,
        is_day_birth,
        antiscia,
        mutual_receptions,
        midpoints,
        sidereal: None,
    })
}

/// Synastry (Cross-chart aspect compatibility analysis between two individuals)
pub fn calculate_synastry(
    chart_a: &WesternResult,
    chart_b: &WesternResult,
    person_a_name: &str,
    person_b_name: &str,
) -> SynastryResult {
    let mut inter_aspects = Vec::new();
    let aspect_types = vec![
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
    ];

    for pa in &chart_a.planets {
        for pb in &chart_b.planets {
            let signed_delta = (pa.longitude - pb.longitude + 540.0).rem_euclid(360.0) - 180.0;
            let angle = signed_delta.abs();

            for &asp in &aspect_types {
                let target = asp.angle();
                let orb = (angle - target).abs();
                if orb <= asp.standard_orb() {
                    inter_aspects.push(WesternAspectData {
                        body_a_name: format!("{}'s {}", person_a_name, pa.name),
                        body_b_name: format!("{}'s {}", person_b_name, pb.name),
                        aspect_type: asp,
                        angle_diff: angle,
                        orb,
                        dynamics: aspect_dynamics(angle, target, signed_delta, pa.speed - pb.speed),
                        is_major: asp.is_major(),
                    });
                }
            }
        }
    }

    let harmony_score = synastry_harmony(&inter_aspects);

    let summary = format!(
        "Synastry compatibility score between {} and {} is {:.1} / 100 with {} cross aspects.",
        person_a_name,
        person_b_name,
        harmony_score,
        inter_aspects.len()
    );

    SynastryResult {
        person_a_name: person_a_name.to_string(),
        person_b_name: person_b_name.to_string(),
        inter_aspects,
        harmony_score,
        summary,
        a_in_b_houses: house_overlay(chart_a, chart_b),
        b_in_a_houses: house_overlay(chart_b, chart_a),
        angle_contacts: angle_contacts(chart_a, chart_b, person_a_name, person_b_name),
    }
}

/// Each planet of `person` in the houses of `host`.
fn house_overlay(person: &WesternResult, host: &WesternResult) -> Vec<HouseOverlay> {
    let cusps: Vec<f64> = host.houses.iter().map(|h| h.cusp_longitude).collect();
    let Ok(cusps) = <[f64; 12]>::try_from(cusps) else {
        return Vec::new();
    };
    person
        .planets
        .iter()
        .map(|p| HouseOverlay {
            planet: p.name.clone(),
            house_number: house_of(p.longitude, &cusps) as u8,
        })
        .collect()
}

/// Major aspects of each person's planets to the other's ASC and MC.
fn angle_contacts(
    chart_a: &WesternResult,
    chart_b: &WesternResult,
    person_a_name: &str,
    person_b_name: &str,
) -> Vec<WesternAspectData> {
    let planets = |chart: &WesternResult| -> Vec<(String, f64, f64)> {
        chart
            .planets
            .iter()
            .map(|p| (p.name.clone(), p.longitude, p.speed))
            .collect()
    };
    let angles = |chart: &WesternResult| {
        vec![
            ("ASC".to_string(), chart.ascendant, 0.0),
            ("MC".to_string(), chart.midheaven, 0.0),
        ]
    };
    let mut contacts = Vec::new();
    for (side_a, side_b) in [
        (planets(chart_a), angles(chart_b)),
        (angles(chart_a), planets(chart_b)),
    ] {
        for (name_a, long_a, speed_a) in &side_a {
            for (name_b, long_b, speed_b) in &side_b {
                let signed_delta = (long_a - long_b + 540.0).rem_euclid(360.0) - 180.0;
                let angle = signed_delta.abs();
                for aspect in [
                    AspectType::Conjunction,
                    AspectType::Sextile,
                    AspectType::Square,
                    AspectType::Trine,
                    AspectType::Opposition,
                ] {
                    let orb = (angle - aspect.angle()).abs();
                    if orb <= aspect.standard_orb() {
                        contacts.push(WesternAspectData {
                            body_a_name: format!("{person_a_name}'s {name_a}"),
                            body_b_name: format!("{person_b_name}'s {name_b}"),
                            aspect_type: aspect,
                            angle_diff: angle,
                            orb,
                            dynamics: aspect_dynamics(
                                angle,
                                aspect.angle(),
                                signed_delta,
                                speed_a - speed_b,
                            ),
                            is_major: true,
                        });
                    }
                }
            }
        }
    }
    contacts
}

/// Importance of a body in a synastry: luminaries and personal planets weigh the most.
fn synastry_body_weight(name: &str) -> f64 {
    match name {
        "Sun" | "Moon" => 3.0,
        "Mercury" | "Venus" | "Mars" | "Ascendant" => 2.0,
        "Jupiter" | "Saturn" => 1.5,
        _ => 1.0,
    }
}

/// Bodies whose conjunction tends to bring friction rather than ease.
fn is_challenging_body(name: &str) -> bool {
    matches!(name, "Mars" | "Saturn" | "Pluto")
}

/// 0..=100 balance between supportive and tense inter-chart aspects.
///
/// Every aspect is weighted by how tight its orb is and by the importance of the two bodies, so
/// a few tight Sun/Moon/Venus contacts count more than many loose outer-planet ones. Trines and
/// sextiles are supportive, squares and oppositions tense; a conjunction is supportive unless it
/// involves Mars, Saturn or Pluto. With no aspects the score is a neutral 50.
fn synastry_harmony(inter_aspects: &[WesternAspectData]) -> f64 {
    // `body_a_name` is "<person>'s <body>": strip the owner to recover the body name.
    let body = |full: &str| -> String { full.rsplit("'s ").next().unwrap_or(full).to_string() };

    let (mut supportive, mut tense) = (0.0_f64, 0.0_f64);
    for asp in inter_aspects {
        let (a, b) = (body(&asp.body_a_name), body(&asp.body_b_name));
        let tightness = 1.0 - (asp.orb / asp.aspect_type.standard_orb()).clamp(0.0, 1.0);
        let weight = (0.25 + tightness) * synastry_body_weight(&a) * synastry_body_weight(&b);

        match asp.aspect_type {
            AspectType::Trine | AspectType::Sextile => supportive += weight,
            AspectType::Square | AspectType::Opposition => tense += weight,
            AspectType::Conjunction => {
                if is_challenging_body(&a) || is_challenging_body(&b) {
                    tense += weight;
                } else {
                    supportive += weight;
                }
            }
            _ => {}
        }
    }

    let total = supportive + tense;
    if total <= f64::EPSILON {
        return 50.0;
    }
    (50.0 + 50.0 * (supportive - tense) / total).clamp(0.0, 100.0)
}

/// Composite Chart (Generates midpoint composite chart between two natal charts)
///
/// Every point is the midpoint of the two natal points on the shorter arc. The house cusps and
/// the MC may instead take the opposite end of that midpoint axis: when corresponding cusps are
/// about 180 degrees apart, the shorter arc switches sides from one cusp to the next, which would
/// put the houses out of order. The composite ASC fixes the side for all of them.
pub fn calculate_composite(
    chart_a: &WesternResult,
    chart_b: &WesternResult,
) -> Result<CompositeResult, WesternError> {
    // 360-degree midpoint calculation
    let midpoint = |l1: f64, l2: f64| -> f64 {
        let diff = (l1 - l2).abs();
        if diff <= 180.0 {
            (l1 + l2) / 2.0
        } else {
            ((l1 + l2 + 360.0) / 2.0) % 360.0
        }
    };

    let comp_asc = midpoint(chart_a.ascendant, chart_b.ascendant);
    // The end of the midpoint axis of `l1` and `l2` that lies nearer to `expected`.
    let midpoint_near = |l1: f64, l2: f64, expected: f64| -> f64 {
        let mid = midpoint(l1, l2);
        if ((mid - expected + 540.0).rem_euclid(360.0) - 180.0).abs() > 90.0 {
            (mid + 180.0) % 360.0
        } else {
            mid
        }
    };
    // A point lies as far ahead of the composite ASC (or cusp 1) as it does on average in the
    // two natal charts. These averages grow from cusp to cusp, so the houses stay in order.
    let mean_ahead = |from_a: f64, to_a: f64, from_b: f64, to_b: f64| -> f64 {
        ((to_a - from_a).rem_euclid(360.0) + (to_b - from_b).rem_euclid(360.0)) / 2.0
    };
    let comp_mc = midpoint_near(
        chart_a.midheaven,
        chart_b.midheaven,
        comp_asc
            + mean_ahead(
                chart_a.ascendant,
                chart_a.midheaven,
                chart_b.ascendant,
                chart_b.midheaven,
            ),
    );

    let mut comp_planets = Vec::new();
    for pa in &chart_a.planets {
        if let Some(pb) = chart_b.planets.iter().find(|p| p.id == pa.id) {
            let mid_long = midpoint(pa.longitude, pb.longitude);
            let sign_index = (mid_long / 30.0).floor() as usize;
            let degree_in_sign = mid_long % 30.0;

            comp_planets.push(WesternPlanetData {
                id: pa.id,
                name: pa.name.clone(),
                longitude: mid_long,
                speed: (pa.speed + pb.speed) / 2.0,
                is_retrograde: (pa.speed + pb.speed) / 2.0 < 0.0,
                sign_index,
                degree_in_sign,
                house_number: 1, // Will be re-assigned below
            });
        }
    }

    // Cusp 1 is the ASC in most house systems and otherwise near it, on either side.
    let first_a = chart_a.houses[0].cusp_longitude;
    let first_b = chart_b.houses[0].cusp_longitude;
    let from_asc = |cusp: f64, asc: f64| (cusp - asc + 540.0).rem_euclid(360.0) - 180.0;
    let comp_first = midpoint_near(
        first_a,
        first_b,
        comp_asc
            + (from_asc(first_a, chart_a.ascendant) + from_asc(first_b, chart_b.ascendant)) / 2.0,
    );

    let mut comp_houses = Vec::new();
    for i in 0..12 {
        let cusp_a = chart_a.houses[i].cusp_longitude;
        let cusp_b = chart_b.houses[i].cusp_longitude;
        let mid_cusp = midpoint_near(
            cusp_a,
            cusp_b,
            comp_first + mean_ahead(first_a, cusp_a, first_b, cusp_b),
        );
        let sign_index = (mid_cusp / 30.0).floor() as usize;
        let degree_in_sign = mid_cusp % 30.0;

        comp_houses.push(WesternHouseData {
            house_number: i + 1,
            cusp_longitude: mid_cusp,
            sign_index,
            degree_in_sign,
        });
    }

    // Re-assign planet house numbers
    for p in &mut comp_planets {
        for h in 0..12 {
            let start = comp_houses[h].cusp_longitude;
            let end = comp_houses[(h + 1) % 12].cusp_longitude;
            if is_angle_between(p.longitude, start, end) {
                p.house_number = h + 1;
                break;
            }
        }
    }

    let aspect_types = vec![
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
    ];
    let mut comp_aspects = Vec::new();

    for i in 0..comp_planets.len() {
        for j in (i + 1)..comp_planets.len() {
            let p1 = &comp_planets[i];
            let p2 = &comp_planets[j];
            if is_node_axis(&p1.name, &p2.name) {
                continue;
            }
            let signed_delta = (p1.longitude - p2.longitude + 540.0).rem_euclid(360.0) - 180.0;
            let angle = signed_delta.abs();

            for &asp in &aspect_types {
                let target = asp.angle();
                let orb = (angle - target).abs();
                if orb <= asp.standard_orb() {
                    comp_aspects.push(WesternAspectData {
                        body_a_name: p1.name.clone(),
                        body_b_name: p2.name.clone(),
                        aspect_type: asp,
                        angle_diff: angle,
                        orb,
                        // From the mean speeds, as `is_retrograde` is.
                        dynamics: aspect_dynamics(angle, target, signed_delta, p1.speed - p2.speed),
                        is_major: asp.is_major(),
                    });
                }
            }
        }
    }

    // The composite Sun above the composite horizon, as in a natal chart.
    let is_day_birth = comp_planets
        .iter()
        .any(|p| p.id == 0 && (7..=12).contains(&p.house_number));
    let (elements, modalities, dominant_element, dominant_modality) =
        element_modality_distribution(&comp_planets, comp_asc, comp_mc);
    let dignities = calculate_essential_dignities(&comp_planets);
    let house_rulerships = calculate_house_rulerships(&comp_houses, &comp_planets);
    let arabian_parts =
        calculate_arabian_parts(comp_asc, &comp_planets, &comp_houses, is_day_birth);
    let aspect_patterns = detect_aspect_patterns(&comp_planets, &comp_aspects);

    let sidereal = zodiac::composite_zodiac(chart_a, chart_b)?;
    // Antiscia mirror across the tropical solstice axis, as in a sidereal natal chart.
    let offset = sidereal.map_or(0.0, |s| s.value_deg);
    let mut tropical_planets = comp_planets.clone();
    for p in &mut tropical_planets {
        p.longitude = (p.longitude + offset).rem_euclid(360.0);
    }
    let antiscia = calculate_antiscia(
        &tropical_planets,
        (comp_asc + offset).rem_euclid(360.0),
        (comp_mc + offset).rem_euclid(360.0),
    );
    let mutual_receptions = calculate_mutual_receptions(&comp_planets);
    let midpoints = calculate_midpoints(&comp_planets, comp_asc, comp_mc);

    let comp_result = WesternResult {
        planets: comp_planets,
        houses: comp_houses,
        aspects: comp_aspects,
        elements,
        modalities,
        ascendant: comp_asc,
        midheaven: comp_mc,
        chart_ruler: get_sign_ruler((comp_asc / 30.0).floor() as usize).to_string(),
        dominant_element,
        dominant_modality,
        dignities,
        house_rulerships,
        arabian_parts,
        aspect_patterns,
        is_day_birth,
        antiscia,
        mutual_receptions,
        midpoints,
        sidereal,
    };

    let summary = "Calculated 360-degree midpoint composite chart between both charts.".to_string();

    Ok(CompositeResult {
        composite_chart: comp_result,
        summary,
    })
}

/// Secondary Progressions (1 day = 1 year progression calculation)
pub fn calculate_secondary_progression(
    birth_time: DateTime<Utc>,
    lat: f64,
    lon: f64,
    target_time: DateTime<Utc>,
    house_sys: char,
) -> Result<ProgressionResult, WesternError> {
    calculate_secondary_progression_in(
        birth_time,
        lat,
        lon,
        target_time,
        ChartFrame::tropical(house_sys),
    )
}

/// [`calculate_secondary_progression`] in a house system and zodiac.
pub fn calculate_secondary_progression_in(
    birth_time: DateTime<Utc>,
    lat: f64,
    lon: f64,
    target_time: DateTime<Utc>,
    frame: ChartFrame,
) -> Result<ProgressionResult, WesternError> {
    let birth_chart = calculate_western_in(birth_time, lat, lon, frame)?;

    // 1 year = 1 day (365.2425 days per 1-day progression)
    let duration_days = (target_time - birth_time).num_seconds() as f64 / 86400.0;
    let progressed_years = duration_days / 365.2425;

    // Progressed time = birth_time + progressed_years * 1 day
    use chrono::Duration;
    let prog_seconds = (progressed_years * 86400.0) as i64;
    let prog_time = birth_time + Duration::seconds(prog_seconds);

    let progressed_chart = calculate_western_in(prog_time, lat, lon, frame)?;

    // Transit Aspects: Progressed Planets vs Natal Planets
    let mut active_transit_aspects = Vec::new();
    let aspect_types = vec![
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
    ];

    for pp in &progressed_chart.planets {
        for np in &birth_chart.planets {
            let signed_delta = (pp.longitude - np.longitude + 540.0).rem_euclid(360.0) - 180.0;
            let angle = signed_delta.abs();

            for &asp in &aspect_types {
                let target = asp.angle();
                let orb = (angle - target).abs();
                if orb <= asp.standard_orb() {
                    active_transit_aspects.push(WesternAspectData {
                        body_a_name: format!("Prog {}", pp.name),
                        body_b_name: format!("Natal {}", np.name),
                        aspect_type: asp,
                        angle_diff: angle,
                        orb,
                        dynamics: aspect_dynamics(angle, target, signed_delta, pp.speed - np.speed),
                        is_major: asp.is_major(),
                    });
                }
            }
        }
    }

    Ok(ProgressionResult {
        birth_chart,
        progressed_chart,
        progressed_age_years: progressed_years,
        active_transit_aspects,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pluto's series stops at 1885 and the ephemeris reaches back to 3100 BCE:
    /// such charts take Pluto from the DE441 table and drop only Chiron.
    #[test]
    fn charts_outside_the_series_window_keep_pluto_and_skip_chiron() {
        use chrono::TimeZone;
        for year in [1800, -500, -2999] {
            let t = Utc.with_ymd_and_hms(year, 11, 5, 12, 0, 0).unwrap();
            let chart = calculate_western(t, 30.0, 31.2, 'P').unwrap();
            let names: Vec<&str> = chart.planets.iter().map(|p| p.name.as_str()).collect();
            assert!(!names.contains(&"Chiron"), "{year}: {names:?}");
            for body in [
                "Sun",
                "Moon",
                "Mercury",
                "Venus",
                "Mars",
                "Jupiter",
                "Saturn",
                "Uranus",
                "Neptune",
                "Pluto",
                "True Node",
            ] {
                assert!(names.contains(&body), "{year}: missing {body}");
            }
            // A Scorpio cusp now has its modern ruler.
            assert_eq!(available_ruler(7, &chart.planets), "Pluto");
        }
        assert_eq!(available_ruler(7, &[]), "Mars");
    }

    // ---- South Node derivation (issue #70) ----

    /// Seoul, used by every South Node regression case below.
    const SN_LAT: f64 = 37.5665;
    const SN_LON: f64 = 126.9780;

    /// 2000-12-02 00:00 UTC: the true node moves direct (about +0.034 deg/day).
    fn direct_node_instant() -> DateTime<Utc> {
        "2000-12-02T00:00:00Z".parse().unwrap()
    }

    /// 2000-04-19 00:00 UTC: the true node moves retrograde (about -0.22 deg/day).
    fn retrograde_node_instant() -> DateTime<Utc> {
        "2000-04-19T00:00:00Z".parse().unwrap()
    }

    fn body<'a>(chart: &'a WesternResult, name: &str) -> &'a WesternPlanetData {
        chart
            .planets
            .iter()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("missing {name}"))
    }

    /// Shortest signed longitude difference `to - from`, in (-180, 180].
    fn wrapped_delta(from: f64, to: f64) -> f64 {
        (to - from + 540.0).rem_euclid(360.0) - 180.0
    }

    #[test]
    fn south_node_is_antipodal_and_wraps_at_zero() {
        let cases = [
            (0.0, 180.0),
            (90.0, 270.0),
            (179.5, 359.5),
            (180.0, 0.0),
            (180.25, 0.25),
            (359.9, 179.9),
        ];
        for (north, south) in cases {
            for speed in [-0.053, 0.021] {
                let (long, sn_speed) = south_node_from_north(north, speed);
                assert!((long - south).abs() < 1e-9, "{north} -> {long}");
                assert!((0.0..360.0).contains(&long), "{north} -> {long}");
                assert_eq!(sn_speed, speed);
            }
        }

        for t in [direct_node_instant(), retrograde_node_instant()] {
            let chart = calculate_western(t, SN_LAT, SN_LON, 'P').unwrap();
            let north = body(&chart, "True Node");
            let south = body(&chart, "South Node");
            assert!((0.0..360.0).contains(&south.longitude));
            assert!((wrapped_delta(north.longitude, south.longitude).abs() - 180.0).abs() < 1e-9);
            assert_eq!(south.sign_index, (south.longitude / 30.0).floor() as usize);
        }
    }

    #[test]
    fn south_node_speed_matches_north_node_and_finite_difference() {
        use chrono::Duration;
        let h = Duration::hours(1);
        let h_days = 1.0 / 24.0;
        for t in [direct_node_instant(), retrograde_node_instant()] {
            let chart = calculate_western(t, SN_LAT, SN_LON, 'P').unwrap();
            let north = body(&chart, "True Node");
            let south = body(&chart, "South Node");
            assert_eq!(south.speed, north.speed, "{t}");

            let before = calculate_western(t - h, SN_LAT, SN_LON, 'P').unwrap();
            let after = calculate_western(t + h, SN_LAT, SN_LON, 'P').unwrap();
            let fd_speed = wrapped_delta(
                body(&before, "South Node").longitude,
                body(&after, "South Node").longitude,
            ) / (2.0 * h_days);
            assert!(
                (fd_speed - south.speed).abs() < 2e-3,
                "{t}: finite difference {fd_speed} vs stored {}",
                south.speed
            );
            assert_eq!(fd_speed.signum(), south.speed.signum(), "{t}");
        }
    }

    #[test]
    fn south_node_retrograde_flag_follows_true_node_motion() {
        let engine = AstroEngine::new();
        for (t, expect_retrograde) in [
            (direct_node_instant(), false),
            (retrograde_node_instant(), true),
        ] {
            let (_, node_speed) = engine.get_planet_full(t, 11, 256).unwrap();
            assert_eq!(node_speed < 0.0, expect_retrograde, "{t}: {node_speed}");

            let chart = calculate_western(t, SN_LAT, SN_LON, 'P').unwrap();
            let north = body(&chart, "True Node");
            let south = body(&chart, "South Node");
            assert_eq!(north.is_retrograde, expect_retrograde, "{t}");
            assert_eq!(south.is_retrograde, expect_retrograde, "{t}");
            assert_eq!(south.is_retrograde, south.speed < 0.0, "{t}");
        }
    }

    /// On 2000-12-02 the direct-moving South Node (+0.034 deg/day) is
    /// overtaking Uranus (+0.030 deg/day) and closing on a semisextile. The
    /// old negated speed made the pair look like it was separating.
    #[test]
    fn south_node_aspect_dynamics_follow_the_real_separation() {
        use chrono::Duration;
        let t = direct_node_instant();
        let chart = calculate_western(t, SN_LAT, SN_LON, 'P').unwrap();
        let aspect = chart
            .aspects
            .iter()
            .find(|a| {
                a.aspect_type == AspectType::Semisextile
                    && [a.body_a_name.as_str(), a.body_b_name.as_str()]
                        .iter()
                        .all(|n| *n == "Uranus" || *n == "South Node")
            })
            .expect("Uranus semisextile South Node on 2000-12-02");
        assert_eq!(aspect.dynamics, AspectDynamics::Applying);

        // The orb really is shrinking.
        let orb_at = |at: DateTime<Utc>| {
            let c = calculate_western(at, SN_LAT, SN_LON, 'P').unwrap();
            let sep = wrapped_delta(
                body(&c, "Uranus").longitude,
                body(&c, "South Node").longitude,
            );
            (sep.abs() - AspectType::Semisextile.angle()).abs()
        };
        let h = Duration::hours(1);
        assert!(orb_at(t + h) < orb_at(t - h));

        // The legacy derivation (speed = -north speed) reported the opposite.
        let uranus = body(&chart, "Uranus");
        let south = body(&chart, "South Node");
        let (long_a, speed_a, long_b, speed_b) = if aspect.body_a_name == "Uranus" {
            (uranus.longitude, uranus.speed, south.longitude, south.speed)
        } else {
            (south.longitude, south.speed, uranus.longitude, uranus.speed)
        };
        let signed_delta = (long_a - long_b + 540.0).rem_euclid(360.0) - 180.0;
        let target = AspectType::Semisextile.angle();
        let legacy_relative = if aspect.body_a_name == "Uranus" {
            speed_a + speed_b
        } else {
            -speed_a - speed_b
        };
        assert_eq!(
            aspect_dynamics(aspect.angle_diff, target, signed_delta, legacy_relative),
            AspectDynamics::Separating
        );
        assert_eq!(
            aspect_dynamics(aspect.angle_diff, target, signed_delta, speed_a - speed_b),
            AspectDynamics::Applying
        );
    }

    /// Every South Node aspect to a planet (angles have no stored speed) must
    /// agree with the direction the orb actually moves, direct or retrograde.
    #[test]
    fn south_node_aspects_agree_with_finite_difference_orb_change() {
        use chrono::Duration;
        let h = Duration::hours(1);
        for t in [direct_node_instant(), retrograde_node_instant()] {
            let chart = calculate_western(t, SN_LAT, SN_LON, 'P').unwrap();
            let before = calculate_western(t - h, SN_LAT, SN_LON, 'P').unwrap();
            let after = calculate_western(t + h, SN_LAT, SN_LON, 'P').unwrap();
            let orb = |c: &WesternResult, a: &str, b: &str, target: f64| {
                let sep = wrapped_delta(body(c, b).longitude, body(c, a).longitude);
                (sep.abs() - target).abs()
            };
            let mut checked = 0;
            for aspect in &chart.aspects {
                let (a, b) = (aspect.body_a_name.as_str(), aspect.body_b_name.as_str());
                let other = match (a, b) {
                    ("South Node", other) | (other, "South Node") => other,
                    _ => continue,
                };
                if matches!(other, "ASC" | "MC" | "True Node")
                    || aspect.dynamics == AspectDynamics::Exact
                {
                    continue;
                }
                let target = aspect.aspect_type.angle();
                let shrinking = orb(&after, a, b, target) < orb(&before, a, b, target);
                let expected = if shrinking {
                    AspectDynamics::Applying
                } else {
                    AspectDynamics::Separating
                };
                assert_eq!(
                    aspect.dynamics, expected,
                    "{t}: {a} {:?} {b}",
                    aspect.aspect_type
                );
                checked += 1;
            }
            assert!(
                checked >= 3,
                "{t}: only {checked} South Node aspects checked"
            );
        }
    }

    /// The South Node mirrors the True Node: the axis is not an aspect of a
    /// chart, and no figure may rest on the mirror image.
    #[test]
    fn node_axis_is_neither_an_aspect_nor_part_of_a_pattern() {
        let axis = |a: &WesternAspectData| {
            let mut names = [a.body_a_name.as_str(), a.body_b_name.as_str()];
            names.sort_unstable();
            names == ["South Node", "True Node"]
        };
        let on_south_node = |chart: &WesternResult| {
            chart
                .aspect_patterns
                .iter()
                .filter(|p| p.planets.iter().any(|n| n == "South Node"))
                .map(|p| format!("{} {:?}", p.name, p.planets))
                .collect::<Vec<_>>()
        };
        // Mercury and Pluto squared the nodal axis on this day, which made
        // two T-Squares out of the node pair.
        let t = "1990-05-15T01:30:00Z".parse().unwrap();
        let natal = calculate_western(t, SN_LAT, SN_LON, 'P').unwrap();
        let other = calculate_western(direct_node_instant(), SN_LAT, SN_LON, 'P').unwrap();
        let composite = calculate_composite(&natal, &other).unwrap().composite_chart;

        for (label, chart) in [("natal", &natal), ("composite", &composite)] {
            assert!(!chart.aspects.iter().any(axis), "{label}");
            assert_eq!(on_south_node(chart), Vec::<String>::new(), "{label}");
        }
        // Contacts of other bodies with the South Node are still listed.
        assert!(natal
            .aspects
            .iter()
            .any(|a| a.body_a_name == "South Node" || a.body_b_name == "South Node"));
    }

    #[test]
    fn test_angle_between() {
        assert!(is_angle_between(15.0, 0.0, 30.0));
        assert!(is_angle_between(350.0, 340.0, 10.0));
        assert!(!is_angle_between(20.0, 30.0, 10.0));
    }

    #[test]
    fn aspect_dynamics_respects_wrapped_direction() {
        assert_eq!(
            aspect_dynamics(10.0, 0.0, 10.0, -1.0),
            AspectDynamics::Applying
        );
        assert_eq!(
            aspect_dynamics(10.0, 0.0, -10.0, 1.0),
            AspectDynamics::Applying
        );
        assert_eq!(
            aspect_dynamics(10.0, 0.0, -10.0, -1.0),
            AspectDynamics::Separating
        );
        assert_eq!(
            aspect_dynamics(0.005, 0.0, 0.005, 1.0),
            AspectDynamics::Exact
        );
    }

    #[test]
    fn test_calculate_western_basic() {
        let utc_birth = "1990-05-15T10:00:00Z".parse::<DateTime<Utc>>().unwrap();
        let lat = 37.5665;
        let lon = 126.9780;

        let res = calculate_western(utc_birth, lat, lon, 'P');
        assert!(res.is_ok());
        let result = res.unwrap();

        assert_eq!(result.planets.len(), 14); // 10 planets + True Node + South Node + Lilith + Chiron (minor asteroids unavailable)
        assert_eq!(result.houses.len(), 12);
        assert_eq!(result.arabian_parts.len(), 3);
        assert_eq!(result.house_rulerships.len(), 12);

        assert!(result.ascendant >= 0.0 && result.ascendant < 360.0);
        assert!(result.midheaven >= 0.0 && result.midheaven < 360.0);
    }

    #[test]
    fn arabian_parts_use_day_night_formulas_across_zero() {
        let planet = |name: &str, longitude: f64| WesternPlanetData {
            id: 0,
            name: name.to_string(),
            longitude,
            speed: 0.0,
            is_retrograde: false,
            sign_index: (longitude / 30.0).floor() as usize,
            degree_in_sign: longitude % 30.0,
            house_number: 1,
        };
        let planets = vec![
            planet("Sun", 10.0),
            planet("Moon", 20.0),
            planet("Venus", 30.0),
        ];

        let day = calculate_arabian_parts(350.0, &planets, &[], true);
        assert_eq!(day[0].longitude, 0.0); // ASC + Moon - Sun
        assert_eq!(day[1].longitude, 340.0); // ASC + Sun - Moon
        assert_eq!(day[2].longitude, 40.0); // ASC + Venus - Spirit

        let night = calculate_arabian_parts(350.0, &planets, &[], false);
        assert_eq!(night[0].longitude, 340.0); // ASC + Sun - Moon
        assert_eq!(night[1].longitude, 0.0); // ASC + Moon - Sun
        assert_eq!(night[2].longitude, 320.0); // ASC + Spirit - Venus
    }
}

#[cfg(test)]
mod synastry_harmony_tests {
    use super::*;

    fn aspect(a: &str, b: &str, kind: AspectType, orb: f64) -> WesternAspectData {
        WesternAspectData {
            body_a_name: format!("A's {a}"),
            body_b_name: format!("B's {b}"),
            aspect_type: kind,
            angle_diff: kind.angle() + orb,
            orb,
            dynamics: AspectDynamics::Exact,
            is_major: kind.is_major(),
        }
    }

    #[test]
    fn no_aspects_is_neutral() {
        assert_eq!(synastry_harmony(&[]), 50.0);
    }

    #[test]
    fn supportive_and_tense_contacts_move_the_score_in_opposite_directions() {
        let easy = [aspect("Sun", "Moon", AspectType::Trine, 0.5)];
        let hard = [aspect("Sun", "Moon", AspectType::Square, 0.5)];
        assert!(synastry_harmony(&easy) > 50.0);
        assert!(synastry_harmony(&hard) < 50.0);
    }

    #[test]
    fn many_loose_contacts_do_not_saturate_the_score() {
        // The old +4/-3 per aspect rule hit the 0..100 clamp with a dozen aspects.
        let mut aspects: Vec<_> = (0..20)
            .map(|_| aspect("Uranus", "Neptune", AspectType::Trine, 7.5))
            .collect();
        aspects.push(aspect("Sun", "Saturn", AspectType::Square, 0.2));
        aspects.push(aspect("Moon", "Mars", AspectType::Opposition, 0.3));
        let score = synastry_harmony(&aspects);
        assert!(score > 0.0 && score < 100.0, "score {score}");
    }

    #[test]
    fn tight_personal_contacts_outweigh_loose_outer_ones() {
        let aspects = [
            aspect("Sun", "Moon", AspectType::Trine, 0.2),
            aspect("Pluto", "Neptune", AspectType::Square, 7.5),
        ];
        assert!(synastry_harmony(&aspects) > 70.0);
    }

    #[test]
    fn conjunction_with_a_challenging_planet_counts_as_tension() {
        let ok = [aspect("Venus", "Moon", AspectType::Conjunction, 1.0)];
        let rough = [aspect("Venus", "Saturn", AspectType::Conjunction, 1.0)];
        assert!(synastry_harmony(&ok) > 50.0);
        assert!(synastry_harmony(&rough) < 50.0);
    }
}
