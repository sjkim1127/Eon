//! Krishnamurti Paddhati horary (prashna) by a number from 1 to 249.
//!
//! Each of the 27 nakshatras splits into nine subs in the proportion of the
//! Vimshottari years, starting with the star lord (243 subs). The six subs
//! that cross a sign boundary are cut there, giving 249 divisions numbered
//! from 0° Aries. The number's ascendant is the start of its division; the
//! other Placidus cusps are those of that ascendant at the place, and the
//! planets are those of the moment the question is judged (K.S. Krishnamurti's
//! method; the table is computed, not copied).

use crate::analysis::kp::KpAnalysis;
use crate::core::chart::VedicChartCalculator;
use crate::core::error::VedicError;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Highest horary number.
pub const DIVISION_COUNT: u16 = 249;
/// Placidus cusps are undefined beyond the polar circles.
pub const MAX_LATITUDE: f64 = 66.0;

const SIGN_ARCSEC: u32 = 30 * 3600;
/// Vimshottari order and years.
const LORDS: [(VedicPlanet, u32); 9] = [
    (VedicPlanet::Ketu, 7),
    (VedicPlanet::Venus, 20),
    (VedicPlanet::Sun, 6),
    (VedicPlanet::Moon, 10),
    (VedicPlanet::Mars, 7),
    (VedicPlanet::Rahu, 18),
    (VedicPlanet::Jupiter, 16),
    (VedicPlanet::Saturn, 19),
    (VedicPlanet::Mercury, 17),
];

/// One of the 249 divisions; `start` and `end` are sidereal degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KpDivision {
    pub number: u16,
    pub start: f64,
    pub end: f64,
    pub rasi: u8,
    pub sign_lord: VedicPlanet,
    pub star_lord: VedicPlanet,
    pub sub_lord: VedicPlanet,
}

/// All 249 divisions in zodiacal order.
pub fn divisions() -> Vec<KpDivision> {
    let mut all: Vec<KpDivision> = Vec::with_capacity(usize::from(DIVISION_COUNT));
    // Whole arcseconds: a sub spans its lord's years x 400".
    let mut start = 0u32;
    for nakshatra in 0..27 {
        let star = nakshatra % 9;
        for step in 0..9 {
            let (sub_lord, years) = LORDS[(star + step) % 9];
            let end = start + years * 400;
            while start < end {
                let sign = start / SIGN_ARCSEC;
                let cut = end.min((sign + 1) * SIGN_ARCSEC);
                let rasi = sign as u8 + 1;
                all.push(KpDivision {
                    number: all.len() as u16 + 1,
                    start: f64::from(start) / 3600.0,
                    end: f64::from(cut) / 3600.0,
                    rasi,
                    sign_lord: VedicPlanet::get_ruler_of(rasi),
                    star_lord: LORDS[star].0,
                    sub_lord,
                });
                start = cut;
            }
        }
    }
    all
}

pub fn division(number: u16) -> Result<KpDivision, VedicError> {
    number
        .checked_sub(1)
        .and_then(|i| divisions().into_iter().nth(usize::from(i)))
        .ok_or_else(|| {
            VedicError::InvalidParameters(format!(
                "KP horary number must be 1..={DIVISION_COUNT}, got {number}"
            ))
        })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KpHoraryChart {
    pub division: KpDivision,
    pub ayanamsa: f64,
    /// Cusps of the number's ascendant and the planets of the moment.
    pub analysis: KpAnalysis,
}

impl KpHoraryChart {
    /// Casts the chart of `number` judged at `moment` at a place, with the
    /// ayanamsa and node of `calculator` (KP uses the Krishnamurti ayanamsa).
    pub fn cast(
        calculator: &VedicChartCalculator,
        number: u16,
        moment: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
    ) -> Result<Self, VedicError> {
        let division = division(number)?;
        if !(-MAX_LATITUDE..=MAX_LATITUDE).contains(&latitude) {
            return Err(VedicError::InvalidParameters(format!(
                "KP horary needs a latitude within ±{MAX_LATITUDE}°, got {latitude}"
            )));
        }
        let chart = calculator.calculate_natal(moment, latitude, longitude)?;
        let target = (division.start + chart.ayanamsa).rem_euclid(360.0);
        let houses = |time: DateTime<Utc>| {
            calculator
                .engine()
                .get_houses(time, latitude, longitude, b'P' as i32)
        };

        // The ascendant rises through the whole zodiac once in a sidereal day,
        // so the moment it reaches the target is found by bisection.
        let (_, angles) = houses(moment)?;
        let first = angles[0];
        let wanted = (target - first).rem_euclid(360.0);
        let (mut low, mut high) = (0i64, 86_164_000i64);
        while high - low > 1 {
            let middle = (low + high) / 2;
            let (_, angles) = houses(moment + Duration::milliseconds(middle))?;
            if (angles[0] - first).rem_euclid(360.0) < wanted {
                low = middle;
            } else {
                high = middle;
            }
        }
        let (cusps, _) = houses(moment + Duration::milliseconds(high))?;
        let mut sidereal: Vec<f64> = cusps
            .iter()
            .map(|c| (c - chart.ayanamsa).rem_euclid(360.0))
            .collect();
        if let Some(ascendant) = sidereal.first_mut() {
            *ascendant = division.start;
        }
        Ok(Self {
            analysis: KpAnalysis::from_sidereal_cusps(&sidereal, &chart.planets),
            ayanamsa: chart.ayanamsa,
            division,
        })
    }
}
