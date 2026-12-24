//! The tropical and sidereal zodiacs of a chart.
//!
//! A sidereal longitude is the apparent tropical longitude minus the ayanamsa
//! of the same instant. Both include nutation, so it cancels. Aspects, and
//! every pattern except the sign Stellium, are computed from tropical
//! longitudes and do not depend on the zodiac.

use crate::{
    available_ruler, calculate_arabian_parts, calculate_composite, calculate_essential_dignities,
    calculate_house_rulerships, calculate_mutual_receptions, calculate_synastry, calculate_western,
    detect_aspect_patterns, element_modality_distribution, house_of, CompositeResult,
    SynastryResult, WesternError, WesternResult,
};
use chrono::{DateTime, TimeDelta, Utc};
use eon_astro::{AstroEngine, AstroError, Ayanamsa};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Zodiac {
    #[default]
    Tropical,
    Sidereal(Ayanamsa),
}

/// House system (Swiss letter) and zodiac a chart is cast in.
#[derive(Debug, Clone, Copy)]
pub struct ChartFrame {
    pub house_system: char,
    pub zodiac: Zodiac,
}

impl ChartFrame {
    pub(crate) fn tropical(house_system: char) -> Self {
        Self {
            house_system,
            zodiac: Zodiac::Tropical,
        }
    }
}

/// The ayanamsa applied to a sidereal chart.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct SiderealInfo {
    pub ayanamsa: Ayanamsa,
    /// Degrees subtracted from the tropical longitudes.
    pub value_deg: f64,
}

/// Degrees to subtract from a tropical longitude at `t`.
pub(crate) fn zodiac_offset(t: DateTime<Utc>, zodiac: Zodiac) -> Result<f64, AstroError> {
    match zodiac {
        Zodiac::Tropical => Ok(0.0),
        Zodiac::Sidereal(a) => AstroEngine::new().try_get_ayanamsa_ut_for_mode(t, a.mode_id()),
    }
}

/// `(longitude, speed)` of a body in the zodiac, for the longitude scans.
pub(crate) fn position_in(
    t: DateTime<Utc>,
    planet_id: i32,
    zodiac: Zodiac,
) -> Result<(f64, f64), AstroError> {
    let (longitude, speed) = AstroEngine::new().get_planet_full(t, planet_id, 256)?;
    if zodiac == Zodiac::Tropical {
        return Ok((longitude, speed));
    }
    let half_day = TimeDelta::hours(12);
    let change = zodiac_offset(t + half_day, zodiac)? - zodiac_offset(t - half_day, zodiac)?;
    let rate = (change + 180.0).rem_euclid(360.0) - 180.0;
    Ok((
        (longitude - zodiac_offset(t, zodiac)?).rem_euclid(360.0),
        speed - rate,
    ))
}

/// Re-expresses a tropical chart in a sidereal zodiac.
fn to_sidereal(chart: &mut WesternResult, info: SiderealInfo, house_system: char) {
    let shift = |longitude: f64| {
        let shifted = (longitude - info.value_deg).rem_euclid(360.0);
        if shifted >= 360.0 {
            0.0
        } else {
            shifted
        }
    };
    let sign_of = |longitude: f64| (longitude / 30.0).floor() as usize % 12;

    chart.ascendant = shift(chart.ascendant);
    chart.midheaven = shift(chart.midheaven);

    let asc_sign = sign_of(chart.ascendant);
    for (i, house) in chart.houses.iter_mut().enumerate() {
        // Whole Sign cusps are the signs of the sidereal Ascendant; every
        // other system moves with the zodiac.
        house.cusp_longitude = if house_system == 'W' {
            ((asc_sign + i) % 12) as f64 * 30.0
        } else {
            shift(house.cusp_longitude)
        };
        house.sign_index = sign_of(house.cusp_longitude);
        house.degree_in_sign = house.cusp_longitude % 30.0;
    }

    let mut cusps = [0.0; 12];
    for (cusp, house) in cusps.iter_mut().zip(&chart.houses) {
        *cusp = house.cusp_longitude;
    }
    for planet in &mut chart.planets {
        planet.longitude = shift(planet.longitude);
        planet.sign_index = sign_of(planet.longitude);
        planet.degree_in_sign = planet.longitude % 30.0;
        if house_system == 'W' {
            planet.house_number = house_of(planet.longitude, &cusps);
        }
    }

    let (elements, modalities, dominant_element, dominant_modality) =
        element_modality_distribution(&chart.planets, chart.ascendant, chart.midheaven);
    chart.elements = elements;
    chart.modalities = modalities;
    chart.dominant_element = dominant_element;
    chart.dominant_modality = dominant_modality;
    chart.chart_ruler = available_ruler(asc_sign, &chart.planets).to_string();
    chart.dignities = calculate_essential_dignities(&chart.planets);
    chart.house_rulerships = calculate_house_rulerships(&chart.houses, &chart.planets);
    chart.arabian_parts = calculate_arabian_parts(
        chart.ascendant,
        &chart.planets,
        &chart.houses,
        chart.is_day_birth,
    );
    chart.aspect_patterns = detect_aspect_patterns(&chart.planets, &chart.aspects);
    chart.mutual_receptions = calculate_mutual_receptions(&chart.planets);
    // Antiscia and midpoint contacts are geometry on the tropical longitudes;
    // only the reported midpoints move with the zodiac.
    for midpoint in &mut chart.midpoints {
        midpoint.midpoint_longitude = shift(midpoint.midpoint_longitude);
    }
    chart.sidereal = Some(info);
}

/// The chart of `datetime` in a house system and zodiac.
pub fn calculate_western_in(
    datetime: DateTime<Utc>,
    latitude: f64,
    longitude: f64,
    frame: ChartFrame,
) -> Result<WesternResult, WesternError> {
    let mut chart = calculate_western(datetime, latitude, longitude, frame.house_system)?;
    if let Zodiac::Sidereal(ayanamsa) = frame.zodiac {
        let value_deg = zodiac_offset(datetime, frame.zodiac)?;
        to_sidereal(
            &mut chart,
            SiderealInfo {
                ayanamsa,
                value_deg,
            },
            frame.house_system,
        );
    }
    Ok(chart)
}

/// Birth instant, latitude and longitude of one person.
pub type BirthPoint = (DateTime<Utc>, f64, f64);

/// Synastry of two charts cast in the same frame, each with the ayanamsa of
/// its own instant.
pub fn calculate_synastry_in(
    a: BirthPoint,
    b: BirthPoint,
    person_a_name: &str,
    person_b_name: &str,
    frame: ChartFrame,
) -> Result<SynastryResult, WesternError> {
    let chart_a = calculate_western_in(a.0, a.1, a.2, frame)?;
    let chart_b = calculate_western_in(b.0, b.1, b.2, frame)?;
    Ok(calculate_synastry(
        &chart_a,
        &chart_b,
        person_a_name,
        person_b_name,
    ))
}

/// Composite of two charts cast in the same frame.
pub fn calculate_composite_in(
    a: BirthPoint,
    b: BirthPoint,
    frame: ChartFrame,
) -> Result<CompositeResult, WesternError> {
    let chart_a = calculate_western_in(a.0, a.1, a.2, frame)?;
    let chart_b = calculate_western_in(b.0, b.1, b.2, frame)?;
    calculate_composite(&chart_a, &chart_b)
}

/// The zodiac of a composite chart. Midpoints of two sidereal charts are the
/// tropical midpoints minus the mean of the two ayanamsas.
pub(crate) fn composite_zodiac(
    a: &WesternResult,
    b: &WesternResult,
) -> Result<Option<SiderealInfo>, WesternError> {
    match (a.sidereal, b.sidereal) {
        (None, None) => Ok(None),
        (Some(x), Some(y)) if x.ayanamsa == y.ayanamsa => Ok(Some(SiderealInfo {
            ayanamsa: x.ayanamsa,
            value_deg: x.value_deg + (y.value_deg - x.value_deg) / 2.0,
        })),
        _ => Err(WesternError::InvalidInput(
            "both charts of a composite must use the same zodiac".to_string(),
        )),
    }
}
