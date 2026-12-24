//! Sudarshana Chakra dasha (BPHS ch. 74): the year, month and pratyantar signs
//! counted from the Lagna, the Moon sign and the Sun sign.
//!
//! Only the signs and the natal grahas in them are reported, without judgement.

use crate::core::chart::VedicChart;
use crate::core::config::VedicYearType;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Pratyantars in one year: twelve months of twelve.
const UNITS_PER_YEAR: u32 = 144;

/// The signs (1..=12) reached from the Lagna, the Moon and the Sun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SudarshanaSigns {
    pub lagna: u8,
    pub moon: u8,
    pub sun: u8,
}

/// Natal grahas in each of the three signs of a period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SudarshanaGrahas {
    pub lagna: Vec<VedicPlanet>,
    pub moon: Vec<VedicPlanet>,
    pub sun: Vec<VedicPlanet>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SudarshanaPeriod {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub signs: SudarshanaSigns,
    pub grahas: SudarshanaGrahas,
    /// The twelve pratyantars of a month; empty for other periods.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_periods: Vec<SudarshanaPeriod>,
}

/// One dasha year and its twelve months.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SudarshanaYear {
    /// Dasha years completed before this one; 0 is the first year of life.
    pub completed_age: u32,
    /// House (1..=12) counted from each of the three references.
    pub house: u8,
    /// Whether the Lagna, Moon and Sun signs are all different.
    pub separate_signs: bool,
    pub period: SudarshanaPeriod,
    pub months: Vec<SudarshanaPeriod>,
}

/// Start of the `units`-th pratyantar after birth.
fn boundary(birth: DateTime<Utc>, units: u64, year_type: VedicYearType) -> DateTime<Utc> {
    let year_seconds = year_type.days() * 86_400.0;
    let seconds = units as f64 * year_seconds / f64::from(UNITS_PER_YEAR);
    birth + Duration::seconds(seconds as i64)
}

/// Number of whole dasha years completed at `instant`, or `None` before birth.
pub fn completed_dasha_years(
    birth: DateTime<Utc>,
    instant: DateTime<Utc>,
    year_type: VedicYearType,
) -> Option<u32> {
    if instant < birth {
        return None;
    }
    let elapsed = (instant - birth).num_seconds() as f64;
    let years = (elapsed / (year_type.days() * 86_400.0)) as u32;
    // Boundaries are whole seconds, so the next one may already have passed.
    let next = boundary(
        birth,
        u64::from(years + 1) * u64::from(UNITS_PER_YEAR),
        year_type,
    );
    Some(if instant >= next { years + 1 } else { years })
}

/// The Sudarshana year that follows `completed_age` completed dasha years.
pub fn sudarshana_year(
    chart: &VedicChart,
    birth: DateTime<Utc>,
    completed_age: u32,
    year_type: VedicYearType,
) -> SudarshanaYear {
    let sign_of = |planet: VedicPlanet| {
        chart
            .planets
            .iter()
            .find(|p| p.planet == planet)
            .map_or(chart.ascendant.rasi, |p| p.rasi)
    };
    let natal = SudarshanaSigns {
        lagna: chart.ascendant.rasi,
        moon: sign_of(VedicPlanet::Moon),
        sun: sign_of(VedicPlanet::Sun),
    };
    let grahas_in = |sign: u8| -> Vec<VedicPlanet> {
        VedicPlanet::GRAHAS
            .into_iter()
            .filter(|graha| {
                chart
                    .planets
                    .iter()
                    .any(|p| p.planet == *graha && p.rasi == sign)
            })
            .collect()
    };
    // A period of `length` pratyantars starting `from` pratyantars after birth.
    let period = |from: u64, length: u32, signs: SudarshanaSigns| SudarshanaPeriod {
        start: boundary(birth, from, year_type),
        end: boundary(birth, from + u64::from(length), year_type),
        signs,
        grahas: SudarshanaGrahas {
            lagna: grahas_in(signs.lagna),
            moon: grahas_in(signs.moon),
            sun: grahas_in(signs.sun),
        },
        sub_periods: Vec::new(),
    };
    let advance = |signs: SudarshanaSigns, by: u32| {
        let step = |sign: u8| ((u32::from(sign) - 1 + by % 12) % 12 + 1) as u8;
        SudarshanaSigns {
            lagna: step(signs.lagna),
            moon: step(signs.moon),
            sun: step(signs.sun),
        }
    };

    let year_start = u64::from(completed_age) * u64::from(UNITS_PER_YEAR);
    let year_signs = advance(natal, completed_age);
    let months = (0..12)
        .map(|month| {
            let start = year_start + u64::from(month * 12);
            let signs = advance(year_signs, month);
            let mut entry = period(start, 12, signs);
            entry.sub_periods = (0..12)
                .map(|p| period(start + u64::from(p), 1, advance(signs, p)))
                .collect();
            entry
        })
        .collect();

    SudarshanaYear {
        completed_age,
        house: (completed_age % 12 + 1) as u8,
        separate_signs: natal.lagna != natal.moon
            && natal.lagna != natal.sun
            && natal.moon != natal.sun,
        period: period(year_start, UNITS_PER_YEAR, year_signs),
        months,
    }
}
