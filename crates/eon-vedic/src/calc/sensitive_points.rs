//! Mrityu bhaga, the 64th navamsa and the 22nd drekkana.
//!
//! Sources (both editions of V. Subrahmanya Sastri):
//! - Moon: Phaladeepika ch. 13 sl. 10; ascendant: ch. 13 sl. 11.
//! - Sun, Mars, Mercury, Jupiter, Venus, Saturn, Rahu, Ketu: the table the
//!   translator compiled from other works in the notes to Jataka Parijata
//!   ch. 1 sl. 57 (1932).
//! - 22nd drekkana and 64th navamsa: Jataka Parijata ch. 5 sl. 52-56.

use crate::core::chart::VedicChart;
use crate::core::planets::VedicPlanet;
use crate::varga::VargaType;
use serde::{Deserialize, Serialize};

/// Degrees (1..=30) by sign, Aries first.
fn mrityu_row(point: VedicPlanet) -> [u8; 12] {
    use VedicPlanet::*;
    match point {
        Sun => [20, 9, 12, 6, 8, 24, 16, 17, 22, 2, 3, 23],
        Moon => [26, 12, 13, 25, 24, 11, 26, 14, 13, 25, 5, 12],
        Mars => [19, 28, 25, 23, 29, 28, 14, 21, 2, 15, 11, 6],
        Mercury => [15, 14, 13, 12, 8, 18, 20, 10, 21, 22, 7, 5],
        Jupiter => [19, 29, 12, 27, 6, 4, 13, 10, 17, 11, 15, 28],
        Venus => [28, 15, 11, 17, 10, 13, 4, 6, 27, 12, 29, 19],
        Saturn => [10, 4, 7, 9, 12, 16, 3, 18, 28, 14, 13, 15],
        Rahu => [14, 13, 12, 11, 24, 23, 22, 21, 10, 20, 18, 8],
        Ketu => [8, 18, 20, 10, 21, 22, 23, 24, 11, 12, 13, 14],
        Ascendant => [8, 9, 22, 22, 25, 14, 4, 23, 18, 20, 21, 10],
    }
}

/// The mrityu bhaga of a graha or the ascendant in sign `rasi` (1..=12).
pub fn mrityu_bhaga_degree(point: VedicPlanet, rasi: u8) -> Option<u8> {
    let index = usize::from(rasi).checked_sub(1)?;
    mrityu_row(point).get(index).copied()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MrityuBhaga {
    pub point: VedicPlanet,
    pub rasi: u8,
    pub degree_in_sign: f64,
    /// Ordinal degree: `n` covers `n - 1` up to but excluding `n`.
    pub mrityu_degree: u8,
    pub within: bool,
}

/// `None` for a longitude that is not finite.
pub fn mrityu_bhaga_check(point: VedicPlanet, longitude: f64) -> Option<MrityuBhaga> {
    if !longitude.is_finite() {
        return None;
    }
    let longitude = normalize(longitude);
    let rasi = sign_of(longitude);
    let degree_in_sign = longitude % 30.0;
    let mrityu_degree = mrityu_bhaga_degree(point, rasi)?;
    let upper = f64::from(mrityu_degree);
    Some(MrityuBhaga {
        point,
        rasi,
        degree_in_sign,
        mrityu_degree,
        within: degree_in_sign >= upper - 1.0 && degree_in_sign < upper,
    })
}

/// A navamsa or drekkana 210° ahead of a reference longitude.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeathDivision {
    pub longitude: f64,
    /// Rasi (D1) holding the division.
    pub rasi: u8,
    /// Sign of the division itself (D9 or D3).
    pub sign: u8,
    pub lord: VedicPlanet,
}

/// The 64th navamsa counted from the navamsa holding `longitude`.
pub fn navamsa_64(longitude: f64) -> DeathDivision {
    division_ahead(longitude, VargaType::D9)
}

/// The 22nd drekkana (khara) counted from the drekkana holding `longitude`.
pub fn drekkana_22(longitude: f64) -> DeathDivision {
    division_ahead(longitude, VargaType::D3)
}

/// 63 navamsas and 21 drekkanas are both exactly 210°.
fn division_ahead(longitude: f64, varga: VargaType) -> DeathDivision {
    let longitude = normalize(normalize(longitude) + 210.0);
    let sign = varga.calculate_rasi(longitude);
    DeathDivision {
        longitude,
        rasi: sign_of(longitude),
        sign,
        lord: VedicPlanet::get_ruler_of(sign),
    }
}

fn normalize(longitude: f64) -> f64 {
    let wrapped = longitude.rem_euclid(360.0);
    if wrapped < 360.0 {
        wrapped
    } else {
        0.0
    }
}

fn sign_of(longitude: f64) -> u8 {
    (longitude / 30.0) as u8 + 1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensitivePoints {
    /// The nine grahas, then the ascendant.
    pub mrityu_bhaga: Vec<MrityuBhaga>,
    pub navamsa64_from_lagna: DeathDivision,
    pub navamsa64_from_moon: Option<DeathDivision>,
    pub drekkana22_from_lagna: DeathDivision,
    pub drekkana22_from_moon: Option<DeathDivision>,
}

impl SensitivePoints {
    pub fn calculate(chart: &VedicChart) -> Self {
        let lagna = chart.ascendant.sidereal_deg;
        let moon = chart
            .planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Moon)
            .map(|p| p.sidereal_deg);
        Self {
            mrityu_bhaga: chart
                .planets
                .iter()
                .chain(std::iter::once(&chart.ascendant))
                .filter_map(|p| mrityu_bhaga_check(p.planet, p.sidereal_deg))
                .collect(),
            navamsa64_from_lagna: navamsa_64(lagna),
            navamsa64_from_moon: moon.map(navamsa_64),
            drekkana22_from_lagna: drekkana_22(lagna),
            drekkana22_from_moon: moon.map(drekkana_22),
        }
    }
}
