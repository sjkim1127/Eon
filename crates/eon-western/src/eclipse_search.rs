//! Eclipses over a date range and their contacts with natal points.

use crate::transit_search::NatalTarget;
use crate::zodiac::{zodiac_offset, Zodiac};
use crate::{AspectType, WesternError};
use chrono::{DateTime, Utc};
use eon_astro::{find_eclipses, AstroEngine, AstroError, Eclipse};
use serde::{Deserialize, Serialize};

/// Widest accepted natal contact orb in degrees.
const MAX_ORB: f64 = 10.0;

/// A natal point conjoined or opposed by an eclipse. The orb rule is a
/// convention of this crate, not a classical one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NatalContact {
    pub natal_point: String,
    /// `Conjunction` or `Opposition`.
    pub aspect: AspectType,
    pub orb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EclipseHit {
    #[serde(flatten)]
    pub eclipse: Eclipse,
    /// Longitude of the eclipsed body (Sun or Moon) in the query's zodiac.
    pub longitude: f64,
    pub sign_index: usize,
    pub degree_in_sign: f64,
    pub natal_contacts: Vec<NatalContact>,
}

fn astro(error: AstroError) -> WesternError {
    match error {
        AstroError::InvalidInput(message) => WesternError::InvalidInput(message),
        other => other.into(),
    }
}

/// Every solar and lunar eclipse whose greatest eclipse lies in
/// `[start, end)`. `natal` may be empty.
pub fn search_eclipses(
    natal: &[NatalTarget],
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    orb_deg: f64,
    zodiac: Zodiac,
) -> Result<Vec<EclipseHit>, WesternError> {
    if !(0.0..=MAX_ORB).contains(&orb_deg) {
        return Err(WesternError::InvalidInput(format!(
            "the eclipse orb must be between 0 and {MAX_ORB} degrees, got {orb_deg}"
        )));
    }
    let engine = AstroEngine::new();
    find_eclipses(start, end)
        .map_err(astro)?
        .into_iter()
        .map(|eclipse| {
            let body = if eclipse.eclipse_type.is_solar() {
                0
            } else {
                1
            };
            let tropical = engine.get_planet_position(eclipse.maximum, body, 0)?;
            let longitude = (tropical - zodiac_offset(eclipse.maximum, zodiac)?).rem_euclid(360.0);
            let natal_contacts = natal
                .iter()
                .filter_map(|point| {
                    let separation =
                        ((longitude - point.longitude + 540.0).rem_euclid(360.0) - 180.0).abs();
                    let (aspect, orb) = if separation <= orb_deg {
                        (AspectType::Conjunction, separation)
                    } else if 180.0 - separation <= orb_deg {
                        (AspectType::Opposition, 180.0 - separation)
                    } else {
                        return None;
                    };
                    Some(NatalContact {
                        natal_point: point.name.clone(),
                        aspect,
                        orb,
                    })
                })
                .collect();
            Ok(EclipseHit {
                eclipse,
                longitude,
                sign_index: (longitude / 30.0).floor() as usize % 12,
                degree_in_sign: longitude % 30.0,
                natal_contacts,
            })
        })
        .collect()
}
