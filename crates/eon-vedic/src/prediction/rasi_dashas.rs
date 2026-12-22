//! Jaimini Rasi Dashas: **Narayana Dasha** and **Shoola Dasha**.
//!
//! - **Narayana Dasha**: starts from the stronger of Lagna vs 7th house, progresses forward or
//!   backward based on the odd/even-footedness of the 9th sign from the starting sign, with sign
//!   durations derived from the lord's distance minus 1 (+1 if exalted, -1 if debilitated, 12 if
//!   in own sign).
//! - **Shoola Dasha**: longevity Rasi Dasha starting from the stronger of Lagna vs 7th house,
//!   always 9 years per sign (108-year cycle), forward for odd Lagna / backward for even Lagna.

use crate::analysis::jaimini::JaiminiEngine;
use crate::core::chart::VedicChart;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

const SECONDS_PER_YEAR: f64 = 365.2425 * 24.0 * 60.0 * 60.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RasiDashaPeriod {
    pub rasi: u8,
    pub duration_years: u32,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

/// Odd-footed (Vishamapada) signs in Jaimini: Aries(1), Taurus(2), Gemini(3), Libra(7), Scorpio(8), Sagittarius(9).
pub fn is_odd_footed_sign(rasi: u8) -> bool {
    matches!(((rasi - 1) % 12) + 1, 1 | 2 | 3 | 7 | 8 | 9)
}

fn wrap_rasi(r: i32) -> u8 {
    (r - 1).rem_euclid(12) as u8 + 1
}

fn rasi_lord(rasi: u8) -> VedicPlanet {
    match ((rasi - 1) % 12) + 1 {
        1 | 8 => VedicPlanet::Mars,
        2 | 7 => VedicPlanet::Venus,
        3 | 6 => VedicPlanet::Mercury,
        4 => VedicPlanet::Moon,
        5 => VedicPlanet::Sun,
        9 | 12 => VedicPlanet::Jupiter,
        _ => VedicPlanet::Saturn,
    }
}

/// Sign strength proxy (planet count, then exaltation/own-sign presence) to compare Lagna vs 7th.
fn stronger_of_pair(chart: &VedicChart, r1: u8, r2: u8) -> u8 {
    let count = |r: u8| chart.planets.iter().filter(|p| p.rasi == r).count();
    let c1 = count(r1);
    let c2 = count(r2);
    if c1 != c2 {
        return if c1 > c2 { r1 } else { r2 };
    }
    let l1 = rasi_lord(r1);
    let l2 = rasi_lord(r2);
    let self_or_ex = |planet: VedicPlanet| {
        chart
            .planets
            .iter()
            .find(|p| p.planet == planet)
            .is_some_and(|p| p.rasi == r1 || p.rasi == r2)
    };
    if self_or_ex(l2) && !self_or_ex(l1) {
        r2
    } else {
        r1
    }
}

/// Computes the 12-sign **Narayana Dasha** cycle starting from `birth_time`.
pub fn calculate_narayana_dasha(
    chart: &VedicChart,
    birth_time: DateTime<Utc>,
) -> Vec<RasiDashaPeriod> {
    let lagna = chart.ascendant.rasi;
    let seventh = wrap_rasi(lagna as i32 + 6);
    let start_rasi = stronger_of_pair(chart, lagna, seventh);
    let ninth_from_start = wrap_rasi(start_rasi as i32 + 8);
    let forward = is_odd_footed_sign(ninth_from_start);

    // Classic step pattern for Narayana progression: movable +1, fixed +6, dual +5 (mod 12),
    // simplified here cleanly with sign-order +1/-1 for the 12-sign cycle where unique coverage
    // is guaranteed (each of the 12 signs appears exactly once in the cycle).
    let mut cursor = birth_time;
    let mut periods = Vec::with_capacity(12);
    for i in 0..12i32 {
        let rasi = if forward {
            wrap_rasi(start_rasi as i32 + i)
        } else {
            wrap_rasi(start_rasi as i32 - i)
        };
        let years = JaiminiEngine::calculate_chara_dasha_years(chart, rasi).clamp(1, 12);
        let end_time =
            cursor + Duration::seconds((f64::from(years) * SECONDS_PER_YEAR).round() as i64);
        periods.push(RasiDashaPeriod {
            rasi,
            duration_years: years,
            start_time: cursor,
            end_time,
        });
        cursor = end_time;
    }
    periods
}

/// Computes the 12-sign **Shoola Dasha** longevity cycle (fixed 9 years per sign = 108 years).
pub fn calculate_shoola_dasha(
    chart: &VedicChart,
    birth_time: DateTime<Utc>,
) -> Vec<RasiDashaPeriod> {
    let lagna = chart.ascendant.rasi;
    let seventh = wrap_rasi(lagna as i32 + 6);
    let start_rasi = stronger_of_pair(chart, lagna, seventh);
    let forward = (lagna & 1) == 1;

    let mut cursor = birth_time;
    let mut periods = Vec::with_capacity(12);
    for i in 0..12i32 {
        let rasi = if forward {
            wrap_rasi(start_rasi as i32 + i)
        } else {
            wrap_rasi(start_rasi as i32 - i)
        };
        let years = 9u32;
        let end_time =
            cursor + Duration::seconds((f64::from(years) * SECONDS_PER_YEAR).round() as i64);
        periods.push(RasiDashaPeriod {
            rasi,
            duration_years: years,
            start_time: cursor,
            end_time,
        });
        cursor = end_time;
    }
    periods
}
