//! Date-range searches and planetary returns of the Western engine.

use crate::dto::{
    WesternAnalysisInput, WesternEclipseOutput, WesternReturnOutput, WesternSearchFilter,
    WesternTransitSearchOutput,
};
use crate::error::ServiceError;
use crate::services::western::{prepare_instant, prepare_natal, western_err, Natal};
use chrono::{DateTime, Utc};
use eon_western::{AspectType, NatalTarget, ReturnKind, TransitQuery};

/// Default orb of an eclipse contact with a natal point, in degrees.
const ECLIPSE_ORB: f64 = 3.0;

/// Transiting bodies by name and Swiss id.
const BODIES: [(&str, i32); 11] = [
    ("Sun", 0),
    ("Moon", 1),
    ("Mercury", 2),
    ("Venus", 3),
    ("Mars", 4),
    ("Jupiter", 5),
    ("Saturn", 6),
    ("Uranus", 7),
    ("Neptune", 8),
    ("Pluto", 9),
    ("Chiron", 15),
];
const DEFAULT_BODIES: [i32; 6] = [4, 5, 6, 7, 8, 9];
const MOON_ID: i32 = 1;

const POINTS: [&str; 15] = [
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
    "Lilith",
    "Chiron",
    "Ascendant",
    "Midheaven",
];

const ASPECTS: [AspectType; 11] = [
    AspectType::Conjunction,
    AspectType::Semisextile,
    AspectType::Semisquare,
    AspectType::Sextile,
    AspectType::Quintile,
    AspectType::Square,
    AspectType::Trine,
    AspectType::Sesquiquadrate,
    AspectType::Biquintile,
    AspectType::Quincunx,
    AspectType::Opposition,
];

const PLANET_RETURNS: [(&str, ReturnKind); 6] = [
    ("Mercury", ReturnKind::Mercury),
    ("Venus", ReturnKind::Venus),
    ("Mars", ReturnKind::Mars),
    ("Jupiter", ReturnKind::Jupiter),
    ("Saturn", ReturnKind::Saturn),
    ("Chiron", ReturnKind::Chiron),
];

/// Lower-case name without spaces, hyphens and underscores.
fn key(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, ' ' | '-' | '_'))
        .collect::<String>()
        .to_ascii_lowercase()
}

fn unknown(what: &str, name: &str, accepted: impl IntoIterator<Item = String>) -> ServiceError {
    let accepted: Vec<String> = accepted.into_iter().collect();
    ServiceError::InvalidInput(format!(
        "Unknown {what} '{name}'. Expected one of: {}",
        accepted.join(", ")
    ))
}

fn parse_bodies(names: &[String]) -> Result<Vec<i32>, ServiceError> {
    if names.is_empty() {
        return Ok(DEFAULT_BODIES.to_vec());
    }
    let mut ids = Vec::new();
    for name in names {
        let wanted = key(name);
        if wanted == "all" {
            ids.extend(BODIES.iter().map(|b| b.1).filter(|&id| id != MOON_ID));
        } else if let Some((_, id)) = BODIES.iter().find(|b| key(b.0) == wanted) {
            ids.push(*id);
        } else {
            let accepted = BODIES.iter().map(|b| b.0.to_string());
            return Err(unknown(
                "transiting body",
                name,
                accepted.chain(["all".to_string()]),
            ));
        }
    }
    Ok(ids)
}

fn parse_points(names: &[String]) -> Result<Vec<&'static str>, ServiceError> {
    names
        .iter()
        .map(|name| {
            let wanted = match key(name).as_str() {
                "asc" => "ascendant".to_string(),
                "mc" => "midheaven".to_string(),
                "node" => "truenode".to_string(),
                other => other.to_string(),
            };
            POINTS
                .into_iter()
                .find(|p| key(p) == wanted)
                .ok_or_else(|| unknown("natal point", name, POINTS.map(str::to_string)))
        })
        .collect()
}

fn parse_aspects(names: &[String]) -> Result<Vec<AspectType>, ServiceError> {
    if names.is_empty() {
        return Ok(ASPECTS.into_iter().filter(|a| a.is_major()).collect());
    }
    names
        .iter()
        .map(|name| {
            ASPECTS
                .into_iter()
                .find(|a| key(&format!("{a:?}")) == key(name))
                .ok_or_else(|| unknown("aspect", name, ASPECTS.map(|a| format!("{a:?}"))))
        })
        .collect()
}

/// The natal points named in `wanted` (all when empty), in chart order, and
/// the named points the chart does not have.
fn natal_points_of(
    input: &WesternAnalysisInput,
    natal: &Natal,
    wanted: &[&'static str],
) -> Result<(Vec<NatalTarget>, Vec<&'static str>), ServiceError> {
    let chart = eon_western::calculate_western_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        natal.frame,
    )
    .map_err(western_err)?;
    let mut targets = eon_western::natal_targets(&chart);
    if wanted.is_empty() {
        return Ok((targets, Vec::new()));
    }
    let missing = wanted
        .iter()
        .copied()
        .filter(|w| !targets.iter().any(|t| t.name == *w))
        .collect();
    targets.retain(|t| wanted.contains(&t.name.as_str()));
    Ok((targets, missing))
}

pub fn transit_search(
    input: WesternAnalysisInput,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    filter: WesternSearchFilter,
) -> Result<WesternTransitSearchOutput, ServiceError> {
    let bodies = parse_bodies(&filter.bodies)?;
    let points = parse_points(&filter.points)?;
    let aspects = parse_aspects(&filter.aspects)?;
    let natal = prepare_natal(&input)?;
    let (targets, missing) = natal_points_of(&input, &natal, &points)?;

    let mut result = eon_western::search_transits(
        &targets,
        &TransitQuery {
            start: from,
            end: to,
            bodies,
            aspects,
            zodiac: natal.frame.zodiac,
        },
    )
    .map_err(western_err)?;
    result.skipped.extend(
        missing
            .iter()
            .map(|p| format!("Natal {p}: not available for the birth date")),
    );

    Ok(WesternTransitSearchOutput {
        meta: natal.meta,
        result,
    })
}

/// Eclipses in `[from, to)`. With an unknown birth time and no named points,
/// no natal contacts are computed.
pub fn eclipses(
    input: WesternAnalysisInput,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    orb: Option<f64>,
    points: Vec<String>,
) -> Result<WesternEclipseOutput, ServiceError> {
    let points = parse_points(&points)?;
    let without_natal = input.base.unknown_time && points.is_empty();
    let natal = if without_natal {
        prepare_instant(&input)?
    } else {
        prepare_natal(&input)?
    };
    let targets = if without_natal {
        Vec::new()
    } else {
        let (targets, missing) = natal_points_of(&input, &natal, &points)?;
        if let Some(point) = missing.first() {
            return Err(ServiceError::InvalidInput(format!(
                "natal {point} is not available for the birth date"
            )));
        }
        targets
    };

    let result = eon_western::search_eclipses(
        &targets,
        from,
        to,
        orb.unwrap_or(ECLIPSE_ORB),
        natal.frame.zodiac,
    )
    .map_err(western_err)?;

    Ok(WesternEclipseOutput {
        meta: natal.meta,
        result,
    })
}

/// First return of `planet` at or after `after` (default: after birth).
pub fn planet_return(
    input: WesternAnalysisInput,
    planet: &str,
    after: Option<DateTime<Utc>>,
    relocation: Option<(f64, f64)>,
) -> Result<WesternReturnOutput, ServiceError> {
    let kind = PLANET_RETURNS
        .iter()
        .find(|p| key(p.0) == key(planet))
        .map(|p| p.1)
        .ok_or_else(|| {
            unknown(
                "return planet",
                planet,
                PLANET_RETURNS.map(|p| p.0.to_string()),
            )
        })?;
    let natal = prepare_natal(&input)?;
    let (lat, lon) = relocation.unwrap_or((input.base.lat, input.base.lon));
    let result = eon_western::calculate_planet_return(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        kind,
        after.unwrap_or(natal.birth_utc),
        lat,
        lon,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternReturnOutput {
        meta: natal.meta,
        result,
    })
}
