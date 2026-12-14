//! Ephemeris calculations backed by `xalen-ephem` (Apache-2.0).
//!
//! Semantics follow Swiss Ephemeris conventions: apparent geocentric ecliptic
//! coordinates of date, Universal Time input, Swiss body / house /
//! sidereal-mode numbering.
//!
//! Validity windows are enforced rather than extrapolated:
//! - The Sun, Moon, planets Mercury-Neptune and the lunar nodes come from
//!   `xalen-ephem`'s VSOP87 / Meeus-ELP provider, whose nominal window is
//!   J2000 ± 4000 years (2001 BCE-5999 CE). Before that window, down to
//!   [`EXTENDED_START_JD_TT`] (about 3100 BCE), the same theory is evaluated
//!   through [`ExtendedVsop87`]. Measured against JPL Horizons DE441 at
//!   2500, 3000 and 3101 BCE, the planets stay within 0.07° (Saturn worst)
//!   and the Moon within 0.16° (see the `ancient_positions_match_jpl` test).
//!   Earlier epochs are rejected.
//! - Pluto uses the Meeus series, valid 1885-2099 (`xalen-ephem` errors
//!   outside it).
//! - Chiron uses osculating elements tabulated for 1950-2050 (checked here;
//!   measured within ~1' of JPL Horizons inside the window, >1° outside).
//! - Pholus, Ceres, Pallas, Juno and Vesta are unavailable: `xalen-ephem`
//!   0.7.0's single-epoch elements for them are tens of degrees off JPL.

use crate::AstroError;
use std::sync::Arc;
use xalen_coords::EclipticPosition;
use xalen_ephem::{compat, Almanac, Body, EphemerisError, EphemerisProvider, Vsop87Provider};
use xalen_time::{DeltaTModel, JdTT, JdUT1, JulianDay, J2000_JD};

const DELTA_T_MODEL: DeltaTModel = DeltaTModel::StephensonMorrisonHohenkerk2016;

const SE_CHIRON: i32 = 15;

/// TT Julian Days spanned by `xalen-ephem`'s Chiron element table
/// (1950-01-01 to 2050-01-01, mirroring its private `is_chiron_epoch_valid`).
const CHIRON_VALID_JD_TT: std::ops::RangeInclusive<f64> = 2_433_282.5..=2_469_807.5;

fn is_chiron_epoch_valid(jd_tt: f64) -> bool {
    CHIRON_VALID_JD_TT.contains(&jd_tt)
}

/// Start of `xalen-ephem`'s VSOP87 provider window (TT), J2000 − 4000 Julian years.
const VSOP87_START_JD_TT: f64 = J2000_JD - 4000.0 * 365.25;

/// End of `xalen-ephem`'s VSOP87 provider window (TT), J2000 + 4000 Julian years.
const VSOP87_END_JD_TT: f64 = J2000_JD + 4000.0 * 365.25;

/// Earliest epoch served (TT), J2000 − 5100 Julian years, about 3100 BCE.
/// This covers births in 3000 BCE plus a century of margin for searches that
/// look backwards (solar terms of the previous year, dasha balances).
pub(crate) const EXTENDED_START_JD_TT: f64 = J2000_JD - 5100.0 * 365.25;

/// The VSOP87 provider with its window extended back to [`EXTENDED_START_JD_TT`].
///
/// `xalen-ephem` gates its provider by a coverage window but evaluates the
/// series anywhere, so this wrapper only widens the window and delegates
/// every computation. It is consulted only for epochs before
/// [`VSOP87_START_JD_TT`]; inside the nominal window the regular `compat`
/// path runs unchanged.
struct ExtendedVsop87(Vsop87Provider);

impl EphemerisProvider for ExtendedVsop87 {
    fn heliocentric_ecliptic(
        &self,
        body: Body,
        jd_tt: JdTT,
    ) -> Result<EclipticPosition, EphemerisError> {
        self.0.heliocentric_ecliptic(body, jd_tt)
    }

    fn geocentric_ecliptic(
        &self,
        body: Body,
        jd_tt: JdTT,
    ) -> Result<EclipticPosition, EphemerisError> {
        self.0.geocentric_ecliptic(body, jd_tt)
    }

    fn coverage(&self) -> (f64, f64) {
        (EXTENDED_START_JD_TT, self.0.coverage().1)
    }

    fn accuracy_arcsec(&self) -> f64 {
        // Worst planet measured against JPL DE441 at 2500-3101 BCE:
        // Saturn, 0.066° (about 240").
        300.0
    }

    fn name(&self) -> &str {
        "VSOP87 (extended to 3100 BCE)"
    }
}

/// Bodies the extended window serves (Swiss numbering → `xalen` body).
fn extended_body(planet_id: i32) -> Option<Body> {
    Some(match planet_id {
        0 => Body::Sun,
        1 => Body::Moon,
        2 => Body::Mercury,
        3 => Body::Venus,
        4 => Body::Mars,
        5 => Body::Jupiter,
        6 => Body::Saturn,
        7 => Body::Uranus,
        8 => Body::Neptune,
        10 => Body::MeanNode,
        11 => Body::TrueNode,
        12 => Body::MeanApogee,
        13 => Body::OsculatingApogee,
        _ => return None,
    })
}

/// Apparent geocentric position before the nominal VSOP87 window.
fn extended_ecliptic(jd_ut: f64, planet_id: i32, with_speed: bool) -> Result<[f64; 3], AstroError> {
    let body = extended_body(planet_id).ok_or_else(|| {
        ffi(format!(
            "planet {planet_id} is not available before 2001 BCE (JD {jd_ut})"
        ))
    })?;
    let almanac =
        Almanac::default_vedic().with_provider(Arc::new(ExtendedVsop87(Vsop87Provider::new())));
    let pos = almanac
        .geocentric_ecliptic(body, JdUT1(jd_ut))
        .map_err(ffi)?;
    let speed = if with_speed {
        almanac
            .geocentric_speed(body, JdUT1(jd_ut))
            .map_err(ffi)?
            .longitude
            .to_degrees()
    } else {
        0.0
    };
    Ok([
        pos.longitude.to_degrees().rem_euclid(360.0),
        pos.latitude.to_degrees(),
        speed,
    ])
}

/// Swiss flag bits that select a frame/center this engine does not implement.
/// `SEFLG_SWIEPH` (2) and `SEFLG_MOSEPH` (4) only choose an ephemeris source
/// and are accepted.
const UNSUPPORTED_FLAGS: i32 = 8 /* HELCTR */ | 16 /* TRUEPOS */ | 2048 /* EQUATORIAL */ | 65536 /* SIDEREAL */;

/// House systems `compat::swe_houses_ex` understands (Swiss letters).
const SUPPORTED_HOUSE_SYSTEMS: &[u8] = b"PKORCAEWMBTXVUSGiILQFY";

fn ffi(e: impl std::fmt::Display) -> AstroError {
    AstroError::FfiError(e.to_string())
}

fn jd_tt(jd_ut: f64) -> f64 {
    JdUT1(jd_ut).to_tt(&DELTA_T_MODEL).as_f64()
}

/// Apparent geocentric `(longitude, latitude, longitude speed)` in degrees.
fn ecliptic(jd_ut: f64, planet_id: i32, with_speed: bool) -> Result<[f64; 3], AstroError> {
    match planet_id {
        0..=15 => {}
        16 => return Err(ffi("ephemeris not available for Pholus")),
        17 => return Err(ffi("ephemeris not available for Ceres")),
        18 => return Err(ffi("ephemeris not available for Pallas")),
        19 => return Err(ffi("ephemeris not available for Juno")),
        20 => return Err(ffi("ephemeris not available for Vesta")),
        _ => return Err(ffi(format!("Unsupported planet ID: {planet_id}"))),
    }

    if planet_id == SE_CHIRON {
        // The speed is a ±0.5 day central difference, so both ends must be in range.
        let margin = if with_speed { 0.5 } else { 0.0 };
        if !is_chiron_epoch_valid(jd_tt(jd_ut - margin))
            || !is_chiron_epoch_valid(jd_tt(jd_ut + margin))
        {
            return Err(ffi(format!(
                "Chiron is only available for 1950-2050 (JD {jd_ut})"
            )));
        }
    }

    // The speed is a ±0.5 day central difference. The extended provider also
    // covers the nominal window, so take it whenever the early end falls before
    // that window and both ends stay on one path.
    let jd_tt_early = jd_tt(jd_ut - 0.5);
    let window_start = if jd_tt_early < VSOP87_START_JD_TT {
        if jd_tt_early < EXTENDED_START_JD_TT {
            return Err(ffi(format!(
                "ephemeris is only available from 3100 BCE (JD {jd_ut})"
            )));
        }
        EXTENDED_START_JD_TT
    } else {
        VSOP87_START_JD_TT
    };

    // Sun and Mercury-Neptune share per-epoch terms (bit-identical results).
    // Epochs within half a day of a window edge take the provider path, which
    // owns the exact coverage rules.
    if crate::frame::is_frame_body(planet_id) {
        let tt = jd_tt(jd_ut);
        if tt - 0.5 >= window_start && tt + 0.5 <= VSOP87_END_JD_TT {
            return Ok(crate::frame::apparent(tt, planet_id, with_speed));
        }
    }
    provider_ecliptic(jd_ut, jd_tt_early, planet_id, with_speed)
}

/// The `xalen-ephem` provider path for any body (after the range checks above).
fn provider_ecliptic(
    jd_ut: f64,
    jd_tt_early: f64,
    planet_id: i32,
    with_speed: bool,
) -> Result<[f64; 3], AstroError> {
    if jd_tt_early < VSOP87_START_JD_TT {
        return extended_ecliptic(jd_ut, planet_id, with_speed);
    }

    let iflag = if with_speed { compat::SEFLG_SPEED } else { 0 };
    let xx = compat::swe_calc_ut(jd_ut, planet_id, iflag).map_err(ffi)?;
    Ok([xx[0], xx[1], xx[3]])
}

/// Apparent geocentric position: `(longitude, speed)` in degrees and degrees/day.
pub(crate) fn planet_full(jd_ut: f64, planet_id: i32, flag: i32) -> Result<(f64, f64), AstroError> {
    if flag & UNSUPPORTED_FLAGS != 0 {
        return Err(AstroError::FfiError(format!(
            "flag {flag:#x} is not supported"
        )));
    }
    let [lon, _, speed] = ecliptic(jd_ut, planet_id, flag & 256 != 0)?;
    Ok((lon, speed))
}

/// Apparent geocentric `(right ascension, declination)` in degrees, using the
/// true obliquity of date (IAU 2006 mean obliquity + IAU 2000B nutation).
pub(crate) fn planet_equatorial(jd_ut: f64, planet_id: i32) -> Result<(f64, f64), AstroError> {
    let [lon, lat, _] = ecliptic(jd_ut, planet_id, false)?;

    let t = (jd_tt(jd_ut) - 2_451_545.0) / 36_525.0;
    let nutation = xalen_coords::nutation_2000b(t);
    let eps = xalen_coords::obliquity::true_obliquity(t, nutation.delta_epsilon);

    let (lambda, beta) = (lon.to_radians(), lat.to_radians());
    let ra = (lambda.sin() * eps.cos() - beta.tan() * eps.sin()).atan2(lambda.cos());
    let dec = (beta.sin() * eps.cos() + beta.cos() * eps.sin() * lambda.sin()).asin();

    Ok((ra.to_degrees().rem_euclid(360.0), dec.to_degrees()))
}

/// House cusps 1..=12 and the Swiss `ascmc` angle array.
pub(crate) fn houses(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    house_system: u8,
) -> Result<(Vec<f64>, [f64; 10]), AstroError> {
    if !SUPPORTED_HOUSE_SYSTEMS.contains(&house_system) {
        return Err(AstroError::InvalidHouseSystem(house_system as i32));
    }

    let res = compat::swe_houses_ex(jd_ut, latitude, longitude, house_system as char, false)
        .map_err(|_| AstroError::HouseCalculationError)?;

    let mut ascmc = [0.0; 10];
    ascmc[0] = res.ascendant;
    ascmc[1] = res.mc;
    ascmc[2] = res.armc;
    ascmc[3] = res.vertex;
    ascmc[4] = res.equatorial_ascendant;
    ascmc[5] = res.co_ascendant_koch;
    ascmc[6] = res.co_ascendant_munkasey;
    ascmc[7] = res.polar_ascendant_munkasey;

    Ok((res.cusps, ascmc))
}

/// Ayanamsa in degrees for a Swiss sidereal mode number.
///
/// `t0` / `ayan_t0` (Swiss user-defined mode 255) are not supported; an
/// unknown mode yields `0.0`, as the previous Swiss Ephemeris engine did.
/// [`try_ayanamsa`] reports those cases as errors instead.
pub(crate) fn ayanamsa(jd_ut: f64, method_id: i32, _t0: f64, _ayan_t0: f64) -> f64 {
    try_ayanamsa(jd_ut, method_id).unwrap_or(0.0)
}

/// Ayanamsa in degrees, or an error for an unsupported mode or a
/// non-finite result.
pub(crate) fn try_ayanamsa(jd_ut: f64, method_id: i32) -> Result<f64, AstroError> {
    if !jd_ut.is_finite() {
        return Err(ffi(format!("non-finite Julian day {jd_ut}")));
    }
    let deg = compat::swe_get_ayanamsa_ut_ex(jd_ut, method_id)
        .map_err(|e| ffi(format!("sidereal mode {method_id}: {e}")))?;
    if deg.is_finite() {
        Ok(deg)
    } else {
        Err(ffi(format!(
            "sidereal mode {method_id} gave {deg} at JD {jd_ut}"
        )))
    }
}

#[cfg(test)]
mod frame_tests {
    use super::*;

    /// The shared-frame path must reproduce the provider bit for bit.
    #[test]
    fn shared_frame_matches_the_provider_bit_for_bit() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let (lo, hi) = (EXTENDED_START_JD_TT + 2.0, VSOP87_END_JD_TT - 2.0);
        let mut checked = 0;
        for i in 0..1500 {
            // Spread over 3100 BCE-6000 CE, with extra weight on the modern era.
            let jd_ut = if i % 3 == 0 {
                lo + (hi - lo) * next()
            } else {
                2_415_020.5 + 73_000.0 * next()
            };
            for id in [0, 2, 3, 4, 5, 6, 7, 8] {
                for with_speed in [false, true] {
                    let fast = ecliptic(jd_ut, id, with_speed).unwrap();
                    let slow =
                        provider_ecliptic(jd_ut, jd_tt(jd_ut - 0.5), id, with_speed).unwrap();
                    assert_eq!(
                        fast.map(f64::to_bits),
                        slow.map(f64::to_bits),
                        "JD {jd_ut} id {id} speed {with_speed}: {fast:?} vs {slow:?}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 1500 * 16);
    }
}
