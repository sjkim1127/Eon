//! Global solar and lunar eclipses, from `xalen-ephem`'s Besselian (solar)
//! and shadow-cone (lunar) reductions.
//!
//! Local visibility and circumstances, central paths and Saros numbers are
//! not computed.

use chrono::{DateTime, Datelike, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use xalen_ephem::{
    find_lunar_eclipses, find_solar_eclipses, Almanac, LunarEclipseType, SolarEclipseType,
};

use crate::AstroError;

/// Earliest and latest year searched: the range of the NASA canons. Outside
/// the ephemeris the underlying search returns nothing instead of failing.
const YEARS: std::ops::RangeInclusive<i32> = -1999..=3000;
/// Longest range of one query, in days (100 years).
const MAX_RANGE_DAYS: i64 = 36_525;
/// The underlying searches select by New or Full Moon, up to a day or so from
/// greatest eclipse, so they are asked for a wider range.
const PADDING_DAYS: f64 = 2.0;
const UNIX_EPOCH_JD: f64 = 2_440_587.5;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EclipseType {
    SolarPartial,
    SolarAnnular,
    SolarTotal,
    SolarHybrid,
    LunarPenumbral,
    LunarPartial,
    LunarTotal,
}

impl EclipseType {
    pub fn is_solar(self) -> bool {
        matches!(
            self,
            EclipseType::SolarPartial
                | EclipseType::SolarAnnular
                | EclipseType::SolarTotal
                | EclipseType::SolarHybrid
        )
    }
}

/// Contact times of a lunar eclipse; a phase that is not reached has none.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct LunarContactTimes {
    pub p1: Option<DateTime<Utc>>,
    pub u1: Option<DateTime<Utc>>,
    pub u2: Option<DateTime<Utc>>,
    pub u3: Option<DateTime<Utc>>,
    pub u4: Option<DateTime<Utc>>,
    pub p4: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Eclipse {
    pub eclipse_type: EclipseType,
    /// Instant of greatest eclipse (UT).
    pub maximum: DateTime<Utc>,
    /// Least distance of the shadow axis from the Earth's centre in Earth
    /// radii (solar eclipses).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gamma: Option<f64>,
    /// Fraction of the Moon's diameter inside the umbra (lunar eclipses).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub umbral_magnitude: Option<f64>,
    /// Fraction of the Moon's diameter inside the penumbra (lunar eclipses).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub penumbral_magnitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contacts: Option<LunarContactTimes>,
}

fn julian_day(t: DateTime<Utc>) -> f64 {
    t.timestamp() as f64 / 86_400.0 + UNIX_EPOCH_JD
}

fn instant(jd: f64) -> Result<DateTime<Utc>, AstroError> {
    DateTime::from_timestamp(((jd - UNIX_EPOCH_JD) * 86_400.0).round() as i64, 0)
        .ok_or_else(|| AstroError::FfiError(format!("eclipse at unusable Julian day {jd}")))
}

/// Every solar and lunar eclipse whose greatest eclipse lies in
/// `[start, end)`, in time order.
///
/// The range is at most 100 years and lies within the years -1999 to 3000.
pub fn find_eclipses(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Vec<Eclipse>, AstroError> {
    if start >= end {
        return Err(AstroError::InvalidInput(
            "the eclipse range must start before it ends".to_string(),
        ));
    }
    if !YEARS.contains(&start.year()) || !YEARS.contains(&end.year()) {
        return Err(AstroError::InvalidInput(format!(
            "eclipses are available for the years {} to {}",
            YEARS.start(),
            YEARS.end()
        )));
    }
    if end - start > TimeDelta::days(MAX_RANGE_DAYS) {
        return Err(AstroError::InvalidInput(
            "an eclipse search covers at most 100 years".to_string(),
        ));
    }

    let almanac = Almanac::default_vedic();
    let (from, to) = (
        julian_day(start) - PADDING_DAYS,
        julian_day(end) + PADDING_DAYS,
    );
    let mut found = Vec::new();

    for e in find_solar_eclipses(&almanac, from, to) {
        found.push(Eclipse {
            eclipse_type: match e.eclipse_type {
                SolarEclipseType::Partial => EclipseType::SolarPartial,
                SolarEclipseType::Annular => EclipseType::SolarAnnular,
                SolarEclipseType::Total => EclipseType::SolarTotal,
                SolarEclipseType::Hybrid => EclipseType::SolarHybrid,
            },
            maximum: instant(e.jd_maximum)?,
            gamma: Some(e.gamma),
            umbral_magnitude: None,
            penumbral_magnitude: None,
            contacts: None,
        });
    }
    for e in find_lunar_eclipses(&almanac, from, to) {
        let c = e.contacts;
        let contact = |jd: Option<f64>| jd.map(instant).transpose();
        found.push(Eclipse {
            eclipse_type: match e.eclipse_type {
                LunarEclipseType::Penumbral => EclipseType::LunarPenumbral,
                LunarEclipseType::Partial => EclipseType::LunarPartial,
                LunarEclipseType::Total => EclipseType::LunarTotal,
            },
            maximum: instant(e.jd_maximum)?,
            gamma: None,
            umbral_magnitude: Some(e.umbral_magnitude),
            penumbral_magnitude: Some(e.penumbral_magnitude),
            contacts: Some(LunarContactTimes {
                p1: contact(c.penumbral_begin)?,
                u1: contact(c.partial_begin)?,
                u2: contact(c.total_begin)?,
                u3: contact(c.total_end)?,
                u4: contact(c.partial_end)?,
                p4: contact(c.penumbral_end)?,
            }),
        });
    }

    found.retain(|e| start <= e.maximum && e.maximum < end);
    found.sort_by_key(|e| e.maximum);
    Ok(found)
}
