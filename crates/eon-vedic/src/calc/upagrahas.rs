//! Classical Vedic Upagrahas (11 sub-planets), Special Sphutas (sensitive points),
//! and Special Lagnas (Bhava, Hora, Ghati, Varnada, Indu, Shree) per BPHS Ch. 3 & 5.

use crate::core::error::VedicError;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Datelike, Duration, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};

fn norm360(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

fn rasi_1(deg: f64) -> u8 {
    (norm360(deg) / 30.0).floor() as u8 + 1
}

/// One calculated sensitive point or upagraha with sidereal longitude and 1-based rasi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicPoint {
    pub name: String,
    pub longitude: f64,
    pub rasi: u8,
}

impl VedicPoint {
    fn new(name: &str, longitude: f64) -> Self {
        let lon = norm360(longitude);
        Self {
            name: name.to_string(),
            longitude: lon,
            rasi: rasi_1(lon),
        }
    }
}

/// The 5 non-luminous (Aprakashya) Upagrahas derived from the Sun's sidereal longitude (BPHS Ch. 3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonLuminousUpagrahas {
    pub dhuma: VedicPoint,
    pub vyatipata: VedicPoint,
    pub parivesha: VedicPoint,
    pub indrachapa: VedicPoint,
    pub upaketu: VedicPoint,
}

/// Computes the 5 non-luminous Upagrahas:
/// - `Dhuma = Sun + 133°20′`
/// - `Vyatipata = 360° - Dhuma`
/// - `Parivesha = Vyatipata + 180°`
/// - `Indrachapa (Chapa) = 360° - Parivesha`
/// - `Upaketu = Indrachapa + 16°40′` (≡ `Sun - 30°`)
pub fn calculate_non_luminous_upagrahas(sun_sidereal_deg: f64) -> NonLuminousUpagrahas {
    let dhuma = norm360(sun_sidereal_deg + 133.0 + 20.0 / 60.0);
    let vyatipata = norm360(360.0 - dhuma);
    let parivesha = norm360(vyatipata + 180.0);
    let indrachapa = norm360(360.0 - parivesha);
    let upaketu = norm360(indrachapa + 16.0 + 40.0 / 60.0);
    NonLuminousUpagrahas {
        dhuma: VedicPoint::new("Dhuma", dhuma),
        vyatipata: VedicPoint::new("Vyatipata", vyatipata),
        parivesha: VedicPoint::new("Parivesha", parivesha),
        indrachapa: VedicPoint::new("Indrachapa", indrachapa),
        upaketu: VedicPoint::new("Upaketu", upaketu),
    }
}

/// The 6 time-based (Kala Vela) Upagrahas mapped to the rising Lagna of their 1/8th day/night slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeBasedUpagrahas {
    pub gulika: VedicPoint,
    pub mandi: VedicPoint,
    pub kala: VedicPoint,
    pub mrityu: VedicPoint,
    pub ardhaprahara: VedicPoint,
    pub yamaghantaka: VedicPoint,
}

fn lord_part_index(weekday_sun0: usize, is_day: bool, offset_from_sun: u8) -> u8 {
    // BPHS: 8 parts of day (1..=8); the 8th part is lordless (neutral).
    // Daytime starts with the weekday lord; nighttime starts with the 5th lord from weekday lord.
    let base = if is_day {
        weekday_sun0
    } else {
        (weekday_sun0 + 4) % 7
    };
    let target = (offset_from_sun as usize) % 7;
    // Steps from `base` around the 7-day sequence `[Sun..Sat]`:
    ((target + 7 - base) % 7) as u8 + 1
}

/// Computes the 6 time-based Upagrahas (`Gulika`, `Mandi`, `Kala`, `Mrityu`, `Ardhaprahara`,
/// `Yamaghantaka`) by casting the sidereal Lagna at the start (Gulika/others) or midpoint (Mandi)
/// of each planet's 1/8th segment between `half_start` and `half_end`.
pub fn calculate_time_based_upagrahas(
    astro: &AstroEngine,
    half_start: DateTime<Utc>,
    half_end: DateTime<Utc>,
    is_day: bool,
    lat: f64,
    lon: f64,
    ayanamsa_deg: f64,
) -> Result<TimeBasedUpagrahas, VedicError> {
    let total_secs = (half_end - half_start).num_seconds();
    if total_secs <= 0 {
        return Err(VedicError::CalculationError(
            "Invalid sunrise/sunset interval for upagrahas".to_string(),
        ));
    }
    let weekday = half_start.weekday().num_days_from_sunday() as usize;

    let lagna_at = |t: DateTime<Utc>| -> Result<f64, VedicError> {
        let (_, ascmc) = astro
            .get_houses(t, lat, lon, 'P' as i32)
            .map_err(|e| VedicError::CalculationError(e.to_string()))?;
        Ok(norm360(ascmc[0] - ayanamsa_deg))
    };

    // Start of part p (1..=8)
    let part_start = |p: u8| half_start + Duration::seconds((total_secs * (p as i64 - 1)) / 8);
    // Midpoint of part p (used for Mandi per classical South Indian convention)
    let part_mid = |p: u8| half_start + Duration::seconds((total_secs * (2 * p as i64 - 1)) / 16);

    let p_sat = lord_part_index(weekday, is_day, 6); // Saturn -> Gulika/Mandi
    let p_sun = lord_part_index(weekday, is_day, 0); // Sun -> Kala
    let p_mar = lord_part_index(weekday, is_day, 2); // Mars -> Mrityu
    let p_mer = lord_part_index(weekday, is_day, 3); // Mercury -> Ardhaprahara
    let p_jup = lord_part_index(weekday, is_day, 4); // Jupiter -> Yamaghantaka

    Ok(TimeBasedUpagrahas {
        gulika: VedicPoint::new("Gulika", lagna_at(part_start(p_sat))?),
        mandi: VedicPoint::new("Mandi", lagna_at(part_mid(p_sat))?),
        kala: VedicPoint::new("Kala", lagna_at(part_start(p_sun))?),
        mrityu: VedicPoint::new("Mrityu", lagna_at(part_start(p_mar))?),
        ardhaprahara: VedicPoint::new("Ardhaprahara", lagna_at(part_start(p_mer))?),
        yamaghantaka: VedicPoint::new("Yamaghantaka", lagna_at(part_start(p_jup))?),
    })
}

/// Special sensitive points (Sphutas) used in Parashari longevity, Prashna, and rectification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialSphutas {
    pub bhrigu_bindu: VedicPoint,
    pub trisphuta: VedicPoint,
    pub chatusphuta: VedicPoint,
    pub panchasphuta: VedicPoint,
    pub prana_sphuta: VedicPoint,
    pub deha_sphuta: VedicPoint,
    pub mrityu_sphuta: VedicPoint,
    pub kunda: VedicPoint,
}

/// Computes the 8 canonical Vedic Sphutas from sidereal longitudes (`deg`).
pub fn calculate_special_sphutas(
    lagna_deg: f64,
    sun_deg: f64,
    moon_deg: f64,
    rahu_deg: f64,
    gulika_deg: f64,
) -> SpecialSphutas {
    // Bhrigu Bindu: forward midpoint from Rahu to Moon along the 360° arc (shortest/directed Rahu->Moon).
    let arc_rm = norm360(moon_deg - rahu_deg);
    let bhrigu_bindu = norm360(rahu_deg + arc_rm * 0.5);

    let trisphuta = norm360(lagna_deg + moon_deg + gulika_deg);
    let chatusphuta = norm360(trisphuta + sun_deg);
    let panchasphuta = norm360(chatusphuta + rahu_deg);

    // BPHS Ch. 43: Prana = 5*Lagna + Gulika, Deha = 8*Moon + Gulika, Mrityu = 7*Gulika + Sun.
    let prana_sphuta = norm360(5.0 * lagna_deg + gulika_deg);
    let deha_sphuta = norm360(8.0 * moon_deg + gulika_deg);
    let mrityu_sphuta = norm360(7.0 * gulika_deg + sun_deg);

    // Kunda (Navamsa-of-Navamsa rectification point): 81 * Lagna mod 360.
    let kunda = norm360(81.0 * lagna_deg);

    SpecialSphutas {
        bhrigu_bindu: VedicPoint::new("Bhrigu Bindu", bhrigu_bindu),
        trisphuta: VedicPoint::new("Trisphuta", trisphuta),
        chatusphuta: VedicPoint::new("Chatusphuta", chatusphuta),
        panchasphuta: VedicPoint::new("Panchasphuta", panchasphuta),
        prana_sphuta: VedicPoint::new("Prana Sphuta", prana_sphuta),
        deha_sphuta: VedicPoint::new("Deha Sphuta", deha_sphuta),
        mrityu_sphuta: VedicPoint::new("Mrityu Sphuta", mrityu_sphuta),
        kunda: VedicPoint::new("Kunda", kunda),
    }
}

/// Classical Special Lagnas (BPHS Ch. 5 + Jaimini Varnada + Indu + Shree).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialLagnas {
    pub bhava_lagna: VedicPoint,
    pub hora_lagna: VedicPoint,
    pub ghati_lagna: VedicPoint,
    pub varnada_lagna: VedicPoint,
    pub indu_lagna: VedicPoint,
    pub shree_lagna: VedicPoint,
}

fn sign_lord(rasi_1_based: u8) -> VedicPlanet {
    match ((rasi_1_based - 1) % 12) + 1 {
        1 | 8 => VedicPlanet::Mars,
        2 | 7 => VedicPlanet::Venus,
        3 | 6 => VedicPlanet::Mercury,
        4 => VedicPlanet::Moon,
        5 => VedicPlanet::Sun,
        9 | 12 => VedicPlanet::Jupiter,
        10 | 11 => VedicPlanet::Saturn,
        _ => unreachable!(),
    }
}

/// Classical Indu Lagna ray weights (Kalas) for the 7 planets.
fn indu_kala(planet: VedicPlanet) -> u32 {
    match planet {
        VedicPlanet::Sun => 30,
        VedicPlanet::Moon => 16,
        VedicPlanet::Mars => 6,
        VedicPlanet::Mercury => 8,
        VedicPlanet::Jupiter => 10,
        VedicPlanet::Venus => 12,
        VedicPlanet::Saturn => 1,
        _ => 0,
    }
}

/// Shree (Sree) Lagna: the Lagna advanced by the fraction of the Moon's
/// nakshatra already traversed, taken of the whole circle.
pub fn shree_lagna_deg(lagna_deg: f64, moon_deg: f64) -> f64 {
    let nak_len = 360.0 / 27.0;
    let frac = (norm360(moon_deg) % nak_len) / nak_len;
    norm360(lagna_deg + frac * 360.0)
}

/// Computes `Bhava Lagna` (1 sign / 2h), `Hora Lagna` (1 sign / 1h), `Ghati Lagna` (1 sign / 24m),
/// `Varnada Lagna`, `Indu Lagna`, and `Shree Lagna`.
pub fn calculate_special_lagnas(
    birth_time: DateTime<Utc>,
    sunrise_time: DateTime<Utc>,
    sunrise_sun_deg: f64,
    lagna_deg: f64,
    moon_deg: f64,
) -> SpecialLagnas {
    let mins_since_rise = (birth_time - sunrise_time).num_seconds() as f64 / 60.0;
    // Ishtakaala in ghatis (1 ghati = 24 minutes).
    let ghatis = mins_since_rise.max(0.0) / 24.0;

    // Bhava Lagna: 1 sign (30°) per 5 ghatis (2 hours) = 6°/ghati.
    let bhava_lagna = norm360(sunrise_sun_deg + ghatis * 6.0);
    // Hora Lagna: 1 sign (30°) per 2.5 ghatis (1 hour) = 12°/ghati.
    let hora_lagna = norm360(sunrise_sun_deg + ghatis * 12.0);
    // Ghati Lagna: 1 sign (30°) per 1 ghati (24 minutes) = 30°/ghati.
    let ghati_lagna = norm360(sunrise_sun_deg + ghatis * 30.0);

    // Varnada Lagna (Jaimini): count Lagna and Hora Lagna forward from Aries if odd,
    // backward from Pisces if even, then combine by parity.
    let l_rasi = rasi_1(lagna_deg);
    let hl_rasi = rasi_1(hora_lagna);
    let count_l = if (l_rasi & 1) == 1 {
        l_rasi as i32
    } else {
        13 - l_rasi as i32
    };
    let count_hl = if (hl_rasi & 1) == 1 {
        hl_rasi as i32
    } else {
        13 - hl_rasi as i32
    };
    let same_parity = (l_rasi & 1) == (hl_rasi & 1);
    let vl_count = if same_parity {
        count_l + count_hl
    } else {
        (count_l - count_hl).abs().max(1)
    };
    let vl_rasi = if (l_rasi & 1) == 1 {
        ((vl_count - 1).rem_euclid(12) + 1) as u8
    } else {
        ((12 - (vl_count - 1).rem_euclid(12)) - 1).rem_euclid(12) as u8 + 1
    };
    let varnada_deg = (vl_rasi as f64 - 1.0) * 30.0 + (lagna_deg.rem_euclid(30.0));

    // Indu Lagna: sum Kalas of 9th lord from Lagna and 9th lord from Moon, mod 12, counted from Moon.
    let l9_rasi = ((l_rasi - 1 + 8) % 12) + 1;
    let m_rasi = rasi_1(moon_deg);
    let m9_rasi = ((m_rasi - 1 + 8) % 12) + 1;
    let total_kala = indu_kala(sign_lord(l9_rasi)) + indu_kala(sign_lord(m9_rasi));
    let rem = total_kala % 12;
    let step = if rem == 0 { 12 } else { rem };
    let indu_rasi = ((m_rasi as u32 - 1 + step - 1) % 12) + 1;
    let indu_deg = (indu_rasi as f64 - 1.0) * 30.0 + moon_deg.rem_euclid(30.0);

    let shree_lagna = shree_lagna_deg(lagna_deg, moon_deg);

    SpecialLagnas {
        bhava_lagna: VedicPoint::new("Bhava Lagna", bhava_lagna),
        hora_lagna: VedicPoint::new("Hora Lagna", hora_lagna),
        ghati_lagna: VedicPoint::new("Ghati Lagna", ghati_lagna),
        varnada_lagna: VedicPoint::new("Varnada Lagna", varnada_deg),
        indu_lagna: VedicPoint::new("Indu Lagna", indu_deg),
        shree_lagna: VedicPoint::new("Shree Lagna", shree_lagna),
    }
}
