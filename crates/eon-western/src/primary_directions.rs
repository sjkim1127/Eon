//! Classical Primary Directions (Placidus / semi-arc equatorial projection).
//!
//! Uses true equatorial coordinates `(RA, Dec)` from [`eon_astro::AstroEngine`],
//! Oblique Ascension / Descension (`OA = RA - AD`, `OD = RA + AD`), and selectable
//! arc-to-year keys:
//! - `Naibod`: `0.98564733°/year` (mean solar daily motion)
//! - `Ptolemy`: `1.0°/year`
//! - `Cardan`: `0.98630137°/year` (`360 / 365`)
//!
//! Direct directions move the promissor with diurnal rotation toward the significator
//! (`arc = promissor_OA - significator_OA` for the Ascendant, `promissor_RA - RAMC` for the MC);
//! Converse directions reverse the arc.

use crate::WesternError;
use chrono::{DateTime, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PrimaryKey {
    /// Mean solar motion (`0.98564733°` per year) — most widely used traditional key.
    #[default]
    Naibod,
    /// `1.0°` equatorial arc per year.
    Ptolemy,
    /// `360° / 365 ≈ 0.986301°` per year.
    Cardan,
}

impl PrimaryKey {
    pub fn deg_per_year(self) -> f64 {
        match self {
            PrimaryKey::Naibod => 0.985_647_33,
            PrimaryKey::Ptolemy => 1.0,
            PrimaryKey::Cardan => 360.0 / 365.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectionMode {
    Direct,
    Converse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AngleSignificator {
    Ascendant,
    Midheaven,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrimaryDirectionHit {
    pub promissor: String,
    pub significator: AngleSignificator,
    pub mode: DirectionMode,
    pub key: PrimaryKey,
    /// Equatorial arc of direction in degrees (`(0, max_years * deg_per_year]`).
    pub arc_deg: f64,
    /// Age in years when the direction perfects.
    pub age_years: f64,
}

fn norm360(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Ascensional difference `AD` in degrees at latitude `lat_deg` for declination `dec_deg`:
/// `sin(AD) = tan(lat) * tan(dec)`. Returns `None` if circumpolar (`|sin(AD)| > 1`).
pub fn ascensional_difference(lat_deg: f64, dec_deg: f64) -> Option<f64> {
    let sin_ad = lat_deg.to_radians().tan() * dec_deg.to_radians().tan();
    if !(-1.0..=1.0).contains(&sin_ad) {
        return None;
    }
    Some(sin_ad.asin().to_degrees())
}

/// Oblique Ascension (`OA = RA - AD`) for a point on the eastern horizon.
pub fn oblique_ascension(ra_deg: f64, dec_deg: f64, lat_deg: f64) -> Option<f64> {
    let ad = ascensional_difference(lat_deg, dec_deg)?;
    Some(norm360(ra_deg - ad))
}

/// Computes Direct and Converse primary directions of the classical planets (`Sun..Saturn`)
/// plus outer planets (`Uranus..Pluto`) onto the natal **Midheaven (MC)** and **Ascendant (ASC)**,
/// returning all hits that perfect within `max_years`, sorted chronologically by age.
pub fn calculate_primary_directions(
    engine: &AstroEngine,
    birth_utc: DateTime<Utc>,
    latitude_deg: f64,
    longitude_deg: f64,
    key: PrimaryKey,
    max_years: f64,
) -> Result<Vec<PrimaryDirectionHit>, WesternError> {
    if !latitude_deg.is_finite() || !(-66.0..=66.0).contains(&latitude_deg) {
        return Err(WesternError::InvalidInput(format!(
            "Primary Directions require latitude in [-66, 66], got {latitude_deg}"
        )));
    }
    if !max_years.is_finite() || max_years <= 0.0 {
        return Err(WesternError::InvalidInput(format!(
            "max_years must be positive, got {max_years}"
        )));
    }

    let gmst = crate::acg::gmst_degrees(birth_utc);
    let ramc = norm360(gmst + longitude_deg);
    let oa_asc = norm360(ramc + 90.0);
    let max_arc = max_years * key.deg_per_year();

    const BODIES: [(i32, &str); 10] = [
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
    ];

    let mut hits = Vec::new();
    for &(id, name) in &BODIES {
        let Ok((ra, dec)) = engine.get_planet_equatorial(birth_utc, id) else {
            continue;
        };

        // 1. Directions to MC (uses Right Ascension directly: OA = RA on the meridian).
        let mc_direct_arc = norm360(ra - ramc);
        let mc_converse_arc = norm360(ramc - ra);
        for (mode, arc) in [
            (DirectionMode::Direct, mc_direct_arc),
            (DirectionMode::Converse, mc_converse_arc),
        ] {
            if arc > 0.0 && arc <= max_arc {
                hits.push(PrimaryDirectionHit {
                    promissor: name.to_string(),
                    significator: AngleSignificator::Midheaven,
                    mode,
                    key,
                    arc_deg: arc,
                    age_years: arc / key.deg_per_year(),
                });
            }
        }

        // 2. Directions to ASC (uses Oblique Ascension at birth latitude).
        if let Some(oa_p) = oblique_ascension(ra, dec, latitude_deg) {
            let asc_direct_arc = norm360(oa_p - oa_asc);
            let asc_converse_arc = norm360(oa_asc - oa_p);
            for (mode, arc) in [
                (DirectionMode::Direct, asc_direct_arc),
                (DirectionMode::Converse, asc_converse_arc),
            ] {
                if arc > 0.0 && arc <= max_arc {
                    hits.push(PrimaryDirectionHit {
                        promissor: name.to_string(),
                        significator: AngleSignificator::Ascendant,
                        mode,
                        key,
                        arc_deg: arc,
                        age_years: arc / key.deg_per_year(),
                    });
                }
            }
        }
    }

    hits.sort_by(|a, b| a.age_years.total_cmp(&b.age_years));
    Ok(hits)
}
