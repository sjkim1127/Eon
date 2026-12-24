//! Sign (rasi) dashas: Narayana, Shoola, Sthira, Drig and Sudasa.
//!
//! - **Narayana** (after P.V.R. Narasimha Rao, "Vedic Astrology: An Integrated Approach",
//!   chapter 18): starts from the stronger of Lagna and 7th house. A movable start takes the
//!   signs in turn, a fixed one every 6th sign and a dual one by trines, forward or backward by
//!   the footedness of the 9th sign from it. Saturn in the start makes it a plain forward
//!   sequence; otherwise Ketu there reverses it. One cycle is listed. A sign's years are the count to its lord
//!   (forward for odd-footed signs, backward for even-footed ones, 12 with the lord in the sign),
//!   plus 1 for an exalted and minus 1 for a debilitated lord.
//! - **Shoola** (the same book, chapter 23): longevity dasha from the stronger of Lagna and 7th
//!   house, 9 years per sign (108 years), always in zodiacal order.
//! - **Sthira** (BPHS 46.168-173): 7, 8 and 9 years for movable, fixed and dual signs, starting
//!   from the sign of the Brahma graha.
//! - **Drig** (BPHS 46.185-187): the 9th, 10th and 11th signs, each followed by the signs it
//!   aspects.
//! - **Sudasa**: from the Sree Lagna (after P.V.R. Narasimha Rao's lesson on the dasha).

use crate::analysis::jaimini::{JaiminiEngine, JaiminiKarakaRole};
use crate::analysis::sign_dasha::{co_lord, sign_dasha_years};
use crate::calc::upagrahas::shree_lagna_deg;
use crate::core::chart::{VedicChart, VedicPosition};
use crate::core::config::VedicYearType;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RasiDashaPeriod {
    pub rasi: u8,
    pub duration_years: u32,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    /// Years left at birth; set only on a first period that began before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance_years: Option<f64>,
    /// Antardashas; Narayana and Shoola periods have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_periods: Vec<RasiDashaSubPeriod>,
}

/// An antardasha of a sign dasha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RasiDashaSubPeriod {
    pub rasi: u8,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SthiraDasha {
    /// The Brahma graha of the chart.
    pub brahma: Option<VedicPlanet>,
    /// Whether any candidate met the Brahma conditions; otherwise the strongest
    /// candidate was taken.
    pub brahma_qualified: bool,
    /// Sign the dasha starts from.
    pub seed_rasi: u8,
    pub periods: Vec<RasiDashaPeriod>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SudasaDasha {
    /// Sidereal longitude of the Sree Lagna.
    pub sree_lagna_deg: f64,
    pub periods: Vec<RasiDashaPeriod>,
}

/// Years of the Drig dasha periods.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrigYears {
    /// 7, 8 and 9 years as in the Sthira dasha (BPHS 46.186).
    #[default]
    Sthira,
    /// The Chara dasha years of each sign.
    Chara,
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

/// The stronger of a sign and its 7th as the Narayana and Shoola dashas start
/// (the same book, section 15.5.2): more grahas; then more of Jupiter, Mercury
/// and the sign's lord occupying or aspecting it; then an exalted graha in it;
/// then a lord in a sign of the other oddity; then the lord further advanced in
/// its sign. `a` when all of these tie.
fn stronger_seed(chart: &VedicChart, a: u8, b: u8) -> u8 {
    let lord = |sign: u8| {
        match sign {
            8 => co_lord(chart, sign, VedicPlanet::Mars, VedicPlanet::Ketu),
            11 => co_lord(chart, sign, VedicPlanet::Saturn, VedicPlanet::Rahu),
            _ => None,
        }
        .map_or_else(|| rasi_lord(sign), |(planet, _)| planet)
    };
    let strength = |sign: u8| {
        let grahas = || {
            chart
                .planets
                .iter()
                .filter(move |p| p.rasi == sign && p.planet != VedicPlanet::Ascendant)
        };
        let lord = position(chart, lord(sign));
        let influences = [
            position(chart, VedicPlanet::Jupiter),
            position(chart, VedicPlanet::Mercury),
            lord,
        ]
        .into_iter()
        .flatten()
        .filter(|p| p.rasi == sign || JaiminiEngine::get_rashi_drishti(p.rasi).contains(&sign))
        .count();
        // Modality, the book's next rule, never separates a sign from its 7th.
        (
            grahas().count(),
            influences,
            grahas().any(|p| p.rasi == p.planet.exaltation_rasi()),
            lord.is_some_and(|p| p.rasi % 2 != sign % 2),
        )
    };
    // The nodes move backward, so their advance is measured from the sign's end.
    let advance = |sign: u8| {
        let planet = lord(sign);
        let degree = degree_in_sign(position(chart, planet));
        if matches!(planet, VedicPlanet::Rahu | VedicPlanet::Ketu) {
            30.0 - degree
        } else {
            degree
        }
    };
    let (of_a, of_b) = (strength(a), strength(b));
    if of_b > of_a || (of_b == of_a && advance(b) > advance(a)) {
        b
    } else {
        a
    }
}

/// The signs of one Narayana cycle from `start` (the same book, section 18.2.1).
fn narayana_signs(chart: &VedicChart, start: u8) -> [u8; 12] {
    let holds = |planet| position(chart, planet).is_some_and(|p| p.rasi == start);
    let footed = if is_odd_footed_sign(wrap_rasi(i32::from(start) + 8)) {
        1
    } else {
        -1
    };
    let (kind, direction) = if holds(VedicPlanet::Saturn) {
        (0, 1)
    } else if holds(VedicPlanet::Ketu) {
        (modality(start), -footed)
    } else {
        (modality(start), footed)
    };
    let offsets: [i32; 12] = match kind {
        0 => [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        1 => [0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2, 7],
        _ => [0, 4, 8, 9, 1, 5, 6, 10, 2, 3, 7, 11],
    };
    offsets.map(|offset| wrap_rasi(i32::from(start) + direction * offset))
}

/// Computes the 12-sign **Narayana Dasha** cycle starting from `birth_time`,
/// with Gregorian years.
pub fn calculate_narayana_dasha(
    chart: &VedicChart,
    birth_time: DateTime<Utc>,
) -> Vec<RasiDashaPeriod> {
    calculate_narayana_dasha_for_year_type(chart, birth_time, VedicYearType::Gregorian)
}

/// [`calculate_narayana_dasha`] with the given dasha year.
pub fn calculate_narayana_dasha_for_year_type(
    chart: &VedicChart,
    birth_time: DateTime<Utc>,
    year_type: VedicYearType,
) -> Vec<RasiDashaPeriod> {
    let lagna = chart.ascendant.rasi;
    let start_rasi = stronger_seed(chart, lagna, wrap_rasi(i32::from(lagna) + 6));
    let signs = narayana_signs(chart, start_rasi)
        .into_iter()
        .map(|rasi| (rasi, sign_dasha_years(chart, rasi, true)));
    timeline(birth_time, year_type, signs)
}

/// Computes the 12-sign **Shoola Dasha** longevity cycle (fixed 9 years per sign = 108 years),
/// with Gregorian years.
pub fn calculate_shoola_dasha(
    chart: &VedicChart,
    birth_time: DateTime<Utc>,
) -> Vec<RasiDashaPeriod> {
    calculate_shoola_dasha_for_year_type(chart, birth_time, VedicYearType::Gregorian)
}

/// [`calculate_shoola_dasha`] with the given dasha year.
pub fn calculate_shoola_dasha_for_year_type(
    chart: &VedicChart,
    birth_time: DateTime<Utc>,
    year_type: VedicYearType,
) -> Vec<RasiDashaPeriod> {
    let lagna = chart.ascendant.rasi;
    let start_rasi = stronger_seed(chart, lagna, wrap_rasi(i32::from(lagna) + 6));
    let signs = (0..12i32).map(|i| (wrap_rasi(i32::from(start_rasi) + i), 9));
    timeline(birth_time, year_type, signs)
}

/// Length of `years` dasha years in whole seconds.
fn seconds(years: f64, year_type: VedicYearType) -> i64 {
    (years * year_type.days() * 86_400.0).round() as i64
}

/// Consecutive periods of the given (sign, years) from birth, without antardashas.
fn timeline(
    birth: DateTime<Utc>,
    year_type: VedicYearType,
    signs: impl Iterator<Item = (u8, u32)>,
) -> Vec<RasiDashaPeriod> {
    let mut cursor = birth;
    signs
        .map(|(rasi, years)| {
            let start_time = cursor;
            cursor += Duration::seconds(seconds(f64::from(years), year_type));
            RasiDashaPeriod {
                rasi,
                duration_years: years,
                start_time,
                end_time: cursor,
                balance_years: None,
                sub_periods: Vec::new(),
            }
        })
        .collect()
}

/// Twelve equal antardashas of a period that started at `start` and lasts
/// `length` seconds. Those ending at or before `not_before` are dropped, and
/// the one running then starts there.
fn antardashas(
    start: DateTime<Utc>,
    length: i64,
    signs: [u8; 12],
    not_before: DateTime<Utc>,
) -> Vec<RasiDashaSubPeriod> {
    let boundary = |i: i64| start + Duration::seconds(length * i / 12);
    signs
        .into_iter()
        .zip(0i64..)
        .filter(|&(_, i)| boundary(i + 1) > not_before)
        .map(|(rasi, i)| RasiDashaSubPeriod {
            rasi,
            start_time: boundary(i).max(not_before),
            end_time: boundary(i + 1),
        })
        .collect()
}

/// 0 movable, 1 fixed, 2 dual.
fn modality(rasi: u8) -> u8 {
    (rasi - 1) % 3
}

/// Years of a sign in the Sthira dasha.
fn sthira_years(rasi: u8) -> u32 {
    7 + u32::from(modality(rasi))
}

fn position(chart: &VedicChart, planet: VedicPlanet) -> Option<&VedicPosition> {
    chart.planets.iter().find(|p| p.planet == planet)
}

fn degree_in_sign(position: Option<&VedicPosition>) -> f64 {
    position.map_or(0.0, |p| p.sidereal_deg.rem_euclid(30.0))
}

/// The stronger of two signs: more grahas; then more exalted grahas; then dual
/// over fixed over movable; then the sign whose lord is further advanced in its
/// own sign; else `a`.
pub fn stronger_sign(chart: &VedicChart, a: u8, b: u8) -> u8 {
    let strength = |sign: u8| {
        let grahas = || {
            chart
                .planets
                .iter()
                .filter(move |p| p.rasi == sign && p.planet != VedicPlanet::Ascendant)
        };
        (
            grahas().count(),
            grahas()
                .filter(|p| p.rasi == p.planet.exaltation_rasi())
                .count(),
            modality(sign),
        )
    };
    let lord_degree = |sign: u8| degree_in_sign(position(chart, rasi_lord(sign)));
    let (of_a, of_b) = (strength(a), strength(b));
    if of_b > of_a || (of_b == of_a && lord_degree(b) > lord_degree(a)) {
        b
    } else {
        a
    }
}

/// The signs of the twelve antardashas of a Sthira or Drig Mahadasha (BPHS,
/// "Antar Dashas of Rasis").
fn antardasha_signs(chart: &VedicChart, md: u8) -> [u8; 12] {
    let start = stronger_sign(chart, md, wrap_rasi(i32::from(md) + 6));
    let direction = if md % 2 == 1 { 1 } else { -1 };
    let offsets: [i32; 12] = match modality(md) {
        0 => [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        1 => [0, 5, 10, 3, 8, 1, 6, 11, 4, 9, 2, 7],
        _ => [0, 3, 6, 9, 4, 7, 10, 1, 8, 11, 2, 5],
    };
    offsets.map(|offset| wrap_rasi(i32::from(start) + direction * offset))
}

/// [`timeline`] with the Sthira and Drig antardashas.
fn timeline_with_antardashas(
    chart: &VedicChart,
    birth: DateTime<Utc>,
    year_type: VedicYearType,
    signs: impl Iterator<Item = (u8, u32)>,
) -> Vec<RasiDashaPeriod> {
    let mut periods = timeline(birth, year_type, signs);
    for period in &mut periods {
        period.sub_periods = antardashas(
            period.start_time,
            (period.end_time - period.start_time).num_seconds(),
            antardasha_signs(chart, period.rasi),
            period.start_time,
        );
    }
    periods
}

/// The Brahma graha and whether it met the conditions of BPHS 46.171-173.
///
/// Candidates are the lords of the 6th, 8th and 12th from the stronger of Lagna
/// and 7th. One qualifies when it stands in an odd sign among the six signs
/// ending at that stronger sign; the lord of the 8th from the Atmakaraka also
/// qualifies when it stands there. Of the qualified ones (of the candidates, if
/// none) the graha furthest advanced in its sign is taken.
pub fn brahma_graha(chart: &VedicChart) -> (VedicPlanet, bool) {
    let lagna = chart.ascendant.rasi;
    let stronger = stronger_sign(chart, lagna, wrap_rasi(i32::from(lagna) + 6));
    let from_stronger = |n: i32| rasi_lord(wrap_rasi(i32::from(stronger) + n));
    let mut candidates: Vec<VedicPlanet> = Vec::new();
    for lord in [from_stronger(5), from_stronger(7), from_stronger(11)] {
        if !candidates.contains(&lord) {
            candidates.push(lord);
        }
    }
    let sign_of = |planet: VedicPlanet| position(chart, planet).map(|p| p.rasi);
    let mut pool: Vec<VedicPlanet> = candidates
        .iter()
        .copied()
        .filter(|&planet| {
            sign_of(planet).is_some_and(|sign| sign % 2 == 1 && (stronger + 12 - sign) % 12 < 6)
        })
        .collect();
    let atmakaraka = JaiminiEngine::calculate_karakas(chart, false)
        .into_iter()
        .find(|k| matches!(k.role, JaiminiKarakaRole::Atmakaraka))
        .and_then(|k| sign_of(k.planet));
    if let Some(atmakaraka) = atmakaraka {
        let eighth = wrap_rasi(i32::from(atmakaraka) + 7);
        let lord = rasi_lord(eighth);
        if sign_of(lord) == Some(eighth) && !pool.contains(&lord) {
            pool.push(lord);
        }
    }
    let qualified = !pool.is_empty();
    if !qualified {
        pool = candidates;
    }
    let mut brahma = pool[0];
    for planet in pool {
        if degree_in_sign(position(chart, planet)) > degree_in_sign(position(chart, brahma)) {
            brahma = planet;
        }
    }
    (brahma, qualified)
}

/// The **Sthira Dasha** (BPHS 46.168-173): one cycle of twelve signs from the
/// sign of the Brahma graha, forward from an odd sign and backward from an even
/// one. `brahma_sign` (1..=12) replaces that starting sign.
pub fn calculate_sthira_dasha(
    chart: &VedicChart,
    birth: DateTime<Utc>,
    year_type: VedicYearType,
    brahma_sign: Option<u8>,
) -> SthiraDasha {
    let (brahma, brahma_qualified) = brahma_graha(chart);
    let seed_rasi = brahma_sign
        .map(|sign| wrap_rasi(i32::from(sign)))
        .or_else(|| position(chart, brahma).map(|p| p.rasi))
        .unwrap_or(chart.ascendant.rasi);
    let direction = if seed_rasi % 2 == 1 { 1 } else { -1 };
    let signs = (0..12).map(|i| {
        let rasi = wrap_rasi(i32::from(seed_rasi) + direction * i);
        (rasi, sthira_years(rasi))
    });
    SthiraDasha {
        brahma: Some(brahma),
        brahma_qualified,
        seed_rasi,
        periods: timeline_with_antardashas(chart, birth, year_type, signs),
    }
}

/// The **Drig Dasha** (BPHS 46.185-187): the 9th, 10th and 11th signs, each
/// followed by the three signs it aspects. Dual lagnas repeat some signs.
pub fn calculate_drig_dasha(
    chart: &VedicChart,
    birth: DateTime<Utc>,
    year_type: VedicYearType,
    years: DrigYears,
) -> Vec<RasiDashaPeriod> {
    let lagna = i32::from(chart.ascendant.rasi);
    let mut order = Vec::with_capacity(12);
    for house in [9, 10, 11] {
        let anchor = wrap_rasi(lagna + house - 1);
        // Forward from a fixed or odd dual sign, backward from the others.
        let forward = modality(anchor) == 1 || (modality(anchor) == 2 && anchor % 2 == 1);
        let mut aspected = JaiminiEngine::get_rashi_drishti(anchor);
        aspected.sort_by_key(|&sign| {
            if forward {
                (sign + 12 - anchor) % 12
            } else {
                (anchor + 12 - sign) % 12
            }
        });
        order.push(anchor);
        order.extend(aspected);
    }
    let signs = order.into_iter().map(|rasi| {
        let length = match years {
            DrigYears::Sthira => sthira_years(rasi),
            DrigYears::Chara => sign_dasha_years(chart, rasi, false),
        };
        (rasi, length)
    });
    timeline_with_antardashas(chart, birth, year_type, signs)
}

/// The signs of one Sudasa cycle from `start`: its kendras, then the panaphara
/// and apoklima houses, forward from an odd sign and backward from an even one.
/// Saturn in the sign makes it forward; otherwise Ketu there reverses it.
fn sudasa_signs(chart: &VedicChart, start: u8) -> [u8; 12] {
    let holds = |planet| position(chart, planet).is_some_and(|p| p.rasi == start);
    let parity = if start % 2 == 1 { 1 } else { -1 };
    let direction = if holds(VedicPlanet::Saturn) {
        1
    } else if holds(VedicPlanet::Ketu) {
        -parity
    } else {
        parity
    };
    [1, 4, 7, 10, 2, 5, 8, 11, 3, 6, 9, 12]
        .map(|house| wrap_rasi(i32::from(start) + direction * (house - 1)))
}

/// Sudasa periods for a Sree Lagna longitude.
fn sudasa_periods(
    chart: &VedicChart,
    sree_lagna: f64,
    birth: DateTime<Utc>,
    year_type: VedicYearType,
) -> Vec<RasiDashaPeriod> {
    let sign = wrap_rasi((sree_lagna / 30.0).floor() as i32 + 1);
    let left = (30.0 - sree_lagna.rem_euclid(30.0)) / 30.0;
    let mut end = birth;
    sudasa_signs(chart, sign)
        .into_iter()
        .enumerate()
        .map(|(i, rasi)| {
            let years = sign_dasha_years(chart, rasi, true);
            let length = seconds(f64::from(years), year_type);
            // The first period began before birth by the part already elapsed.
            let balance = (i == 0).then(|| f64::from(years) * left);
            let remaining = balance.map_or(length, |b| seconds(b, year_type));
            let start_time = end;
            end += Duration::seconds(remaining);
            RasiDashaPeriod {
                rasi,
                duration_years: years,
                start_time,
                end_time: end,
                balance_years: balance,
                sub_periods: antardashas(
                    end - Duration::seconds(length),
                    length,
                    sudasa_signs(chart, rasi),
                    start_time,
                ),
            }
        })
        .collect()
}

/// **Sudasa**: one cycle of twelve signs from the Sree Lagna, the first period
/// shortened by the part of the Sree Lagna's sign already passed.
pub fn calculate_sudasa(
    chart: &VedicChart,
    birth: DateTime<Utc>,
    year_type: VedicYearType,
) -> SudasaDasha {
    let moon = position(chart, VedicPlanet::Moon).map_or(0.0, |p| p.sidereal_deg);
    let sree_lagna_deg = shree_lagna_deg(chart.ascendant.sidereal_deg, moon);
    SudasaDasha {
        sree_lagna_deg,
        periods: sudasa_periods(chart, sree_lagna_deg, birth, year_type),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::sign_dasha::test_charts::{chart_a, chart_b, chart_d};

    fn birth() -> DateTime<Utc> {
        "2000-01-01T12:00:00Z".parse().unwrap()
    }

    fn listed(periods: &[RasiDashaPeriod]) -> Vec<(u8, u32)> {
        periods.iter().map(|p| (p.rasi, p.duration_years)).collect()
    }

    #[test]
    fn sudasa_follows_the_direction_rules_from_the_sree_lagna() {
        // Forward from an odd sign; Ketu and Saturn turn even signs forward.
        for (chart, sree_lagna, expected, balance) in [
            (
                chart_a(),
                190.0,
                "7:7,10:4,1:7,4:12,8:9,11:5,2:12,5:12,9:8,12:9,3:4,6:13",
                Some(7.0 * 20.0 / 30.0),
            ),
            (
                chart_d(),
                213.0,
                "8:12,11:10,2:3,5:5,9:8,12:9,3:12,6:3,10:4,1:7,4:3,7:10",
                Some(10.8),
            ),
            (
                chart_b(),
                280.0,
                "10:12,1:1,4:7,7:9,11:8,2:2,5:12,8:1,12:9,3:4,6:13,9:6",
                None,
            ),
            (
                chart_b(),
                117.0,
                "4:7,1:1,10:12,7:9,3:4,12:9,9:6,6:13,2:2,11:8,8:1,5:12",
                Some(0.7),
            ),
        ] {
            let periods = sudasa_periods(&chart, sree_lagna, birth(), VedicYearType::Gregorian);
            let expected: Vec<(u8, u32)> = expected
                .split(',')
                .map(|entry| {
                    let (sign, years) = entry.split_once(':').unwrap();
                    (sign.parse().unwrap(), years.parse().unwrap())
                })
                .collect();
            assert_eq!(listed(&periods), expected, "{sree_lagna}");
            if let Some(balance) = balance {
                let found = periods[0].balance_years.unwrap();
                assert!((found - balance).abs() < 1e-6, "{sree_lagna}: {found}");
            }
        }
    }

    /// Grahas in the order Su, Mo, Ma, Me, Ju, Ve, Sa, Ra, Ke, by sign.
    fn chart_of_signs(lagna: u8, signs: [u8; 9]) -> VedicChart {
        let mut chart = chart_a();
        chart.ascendant.rasi = lagna;
        for (position, sign) in chart.planets.iter_mut().zip(signs) {
            position.rasi = sign;
            position.sidereal_deg = f64::from(sign - 1) * 30.0 + 10.0;
        }
        chart
    }

    fn signs_of(periods: &[RasiDashaPeriod]) -> Vec<u8> {
        periods.iter().map(|p| p.rasi).collect()
    }

    /// P.V.R. Narasimha Rao, "Vedic Astrology: An Integrated Approach",
    /// Examples 63-65, the Saturn and Ketu exceptions and Table 40.
    #[test]
    fn narayana_progression_follows_the_modality_of_the_seed() {
        const SUN: usize = 0;
        const SATURN: usize = 6;
        const KETU: usize = 8;
        for (seed, occupant, expected) in [
            (8, SUN, [8, 3, 10, 5, 12, 7, 2, 9, 4, 11, 6, 1]),
            (12, SUN, [12, 4, 8, 9, 1, 5, 6, 10, 2, 3, 7, 11]),
            (10, SUN, [10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 12, 11]),
            (7, SUN, [7, 8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6]),
            (8, SATURN, [8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6, 7]),
            (12, SATURN, [12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            (7, KETU, [7, 6, 5, 4, 3, 2, 1, 12, 11, 10, 9, 8]),
            (8, KETU, [8, 1, 6, 11, 4, 9, 2, 7, 12, 5, 10, 3]),
            (12, KETU, [12, 8, 4, 3, 11, 7, 6, 2, 10, 9, 5, 1]),
        ] {
            // Every other graha stays off the seed and its 7th.
            let elsewhere = seed % 12 + 1;
            let mut signs = [elsewhere; 9];
            signs[occupant] = seed;
            let found = calculate_narayana_dasha(&chart_of_signs(seed, signs), birth());
            assert_eq!(signs_of(&found), expected, "seed {seed}, graha {occupant}");
        }
    }

    /// The same book, Example 66: Aquarius rising, the 7th house the stronger.
    #[test]
    fn narayana_reproduces_the_worked_example() {
        let chart = chart_of_signs(11, [4, 2, 5, 5, 8, 5, 2, 12, 6]);
        let found = calculate_narayana_dasha(&chart, birth());
        assert_eq!(
            listed(&found),
            [
                (5, 1),
                (10, 8),
                (3, 2),
                (8, 9),
                (1, 4),
                (6, 1),
                (11, 9),
                (4, 3),
                (9, 11),
                (2, 3),
                (7, 10),
                (12, 4),
            ]
        );
    }

    /// The same book, section 23.2: the order is zodiacal from any sign.
    #[test]
    fn shoola_dasas_always_run_in_zodiacal_order() {
        // Scorpio rising with the 7th house stronger.
        let chart = chart_of_signs(8, [2, 4, 4, 4, 4, 4, 4, 4, 4]);
        let found = calculate_shoola_dasha(&chart, birth());
        assert_eq!(signs_of(&found), [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1]);
    }

    /// The same book, section 15.5.2: with as many grahas in both, the sign
    /// that Jupiter, Mercury or its lord occupy or aspect is stronger, then the
    /// one whose lord is in a sign of the other oddity.
    #[test]
    fn narayana_and_shoola_compare_signs_by_aspect_and_oddity() {
        // Aries rising, both empty: Jupiter in Gemini aspects neither Aries nor
        // Libra, Mercury in Taurus aspects Libra, Mars in Gemini neither.
        let by_aspect = chart_of_signs(1, [3, 3, 3, 2, 3, 3, 3, 3, 9]);
        assert_eq!(calculate_shoola_dasha(&by_aspect, birth())[0].rasi, 7);
        // No aspects on either: Mars in odd Gemini, Venus in even Virgo.
        let by_oddity = chart_of_signs(1, [3, 3, 3, 3, 3, 6, 3, 3, 9]);
        assert_eq!(calculate_shoola_dasha(&by_oddity, birth())[0].rasi, 7);
    }

    #[test]
    fn rasi_antardashas_start_from_the_stronger_of_the_sign_and_its_seventh() {
        // MD Taurus: fixed and even. MD Aries: movable, Libra stronger.
        // MD Gemini: dual and odd.
        let chart = chart_a();
        assert_eq!(
            antardasha_signs(&chart, 2),
            [2, 9, 4, 11, 6, 1, 8, 3, 10, 5, 12, 7]
        );
        assert_eq!(
            antardasha_signs(&chart, 1),
            [7, 8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6]
        );
        assert_eq!(
            antardasha_signs(&chart, 3),
            [3, 6, 9, 12, 7, 10, 1, 4, 11, 2, 5, 8]
        );
    }
}
