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
//! - Pluto uses the Meeus series in 1885-2099 (`xalen-ephem` errors outside
//!   it) and, everywhere else in the window, a Chebyshev fit of JPL DE441
//!   (`pluto_long`), with the same light-time, precession, nutation and
//!   aberration reduction as the other planets.
//! - Chiron uses osculating elements tabulated for 1950-2050 (checked here;
//!   inside the window the longitude differs from Swiss Ephemeris and JPL
//!   Horizons by up to about 5' (measured quarterly 1951-2049), >1° outside).
//! - Pholus, Ceres, Pallas, Juno and Vesta are unavailable: `xalen-ephem`
//!   0.7.0's single-epoch elements for them are tens of degrees off JPL.

use crate::AstroError;
use xalen_ephem::{compat, Body, EphemerisError, EphemerisProvider, Vsop87Provider};
use xalen_time::{DeltaTModel, JdTT, JdUT1, JulianDay, J2000_JD};

const DELTA_T_MODEL: DeltaTModel = DeltaTModel::StephensonMorrisonHohenkerk2016;

const SE_PLUTO: i32 = 9;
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
pub(crate) const VSOP87_END_JD_TT: f64 = J2000_JD + 4000.0 * 365.25;

/// Earliest epoch served (TT), J2000 − 5100 Julian years, about 3100 BCE.
/// This covers births in 3000 BCE plus a century of margin for searches that
/// look backwards (solar terms of the previous year, dasha balances).
pub(crate) const EXTENDED_START_JD_TT: f64 = J2000_JD - 5100.0 * 365.25;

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

/// Swiss ephemeris numbering → `xalen` body for nominal-window provider queries.
fn provider_body(planet_id: i32) -> Option<Body> {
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
        9 => Body::Pluto,
        10 => Body::MeanNode,
        11 => Body::TrueNode,
        12 => Body::MeanApogee,
        13 => Body::OsculatingApogee,
        14 => Body::Earth,
        15 => Body::Chiron,
        _ => return None,
    })
}

/// Direct zero-allocation query against `Vsop87Provider`, preserving `Almanac`
/// coverage bounds.
fn query_provider(
    jd_tt_val: f64,
    body: Body,
    with_speed: bool,
    window_start: f64,
) -> Result<[f64; 3], AstroError> {
    if jd_tt_val < window_start || jd_tt_val > VSOP87_END_JD_TT {
        return Err(ffi(EphemerisError::BodyNotAvailable(body)));
    }
    let provider = Vsop87Provider::new();
    let pos = provider
        .geocentric_ecliptic(body, JdTT(jd_tt_val))
        .map_err(ffi)?;
    let speed = if with_speed {
        if jd_tt_val - 0.5 < window_start || jd_tt_val + 0.5 > VSOP87_END_JD_TT {
            return Err(ffi(EphemerisError::BodyNotAvailable(body)));
        }
        provider
            .geocentric_ecliptic_speed(body, JdTT(jd_tt_val))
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
const UNSUPPORTED_FLAGS: i32 = 8 /* HELCTR */
    | 16 /* TRUEPOS */
    | 32 /* J2000 */
    | 64 /* NONUT */
    | 512 /* NOGDEFL */
    | 1024 /* NOABERR */
    | 2048 /* EQUATORIAL */
    | 4096 /* XYZ */
    | 8192 /* RADIANS */
    | 16384 /* BARYCTR */
    | 32768 /* TOPOCTR */
    | 65536 /* SIDEREAL */;

/// House systems `compat::swe_houses_ex` understands (Swiss letters).
const SUPPORTED_HOUSE_SYSTEMS: &[u8] = b"PKORCAEWMBTXVUSGiILQFY";

fn ffi(e: impl std::fmt::Display) -> AstroError {
    AstroError::FfiError(e.to_string())
}

pub(crate) fn jd_tt(jd_ut: f64) -> f64 {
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

    if planet_id == SE_PLUTO {
        return pluto_ecliptic(jd_ut, jd_tt_early, window_start, with_speed);
    }

    // All 15 frame bodies (Sun, Moon, Mercury–Neptune, Pluto, lunar nodes and
    // apogees, and Chiron) share lazy per-epoch frames and SIMD/Chebyshev paths.
    // Boundary epochs near a window edge take the provider path, which owns
    // the exact coverage rules.
    if crate::frame::is_frame_body(planet_id) {
        let tt = jd_tt(jd_ut);
        let in_frame = match planet_id {
            15 => crate::frame::is_chiron_frame_epoch(tt),
            _ => tt - 0.5 >= window_start && tt + 0.5 <= VSOP87_END_JD_TT,
        };
        if in_frame {
            return crate::frame::apparent(tt, planet_id, with_speed);
        }
    }
    provider_ecliptic(jd_ut, jd_tt_early, planet_id, with_speed)
}

/// Pluto: the released Meeus series where it yields a position (unchanged
/// results), the DE441 table everywhere else in the planet window.
fn pluto_ecliptic(
    jd_ut: f64,
    jd_tt_early: f64,
    window_start: f64,
    with_speed: bool,
) -> Result<[f64; 3], AstroError> {
    let tt = jd_tt(jd_ut);
    if !crate::pluto_long::series_covers(tt) {
        let margin = if with_speed { 0.5 } else { 0.0 };
        if tt - margin < window_start || tt + margin > VSOP87_END_JD_TT {
            return Err(ffi(format!("Pluto is not available at JD {jd_ut}")));
        }
        return crate::frame::apparent(tt, SE_PLUTO, with_speed);
    }
    if crate::frame::is_pluto_frame_epoch(tt) {
        return crate::frame::apparent(tt, SE_PLUTO, with_speed);
    }
    // Edge slivers of the series window: position from the provider as before;
    // the speed, which the provider cannot give for some of these instants,
    // then comes from the same series.
    let [lon, lat, _] = provider_ecliptic(jd_ut, jd_tt_early, SE_PLUTO, false)?;
    let speed = if with_speed {
        match provider_ecliptic(jd_ut, jd_tt_early, SE_PLUTO, true) {
            Ok([_, _, speed]) => speed,
            Err(_) => crate::frame::apparent(tt, SE_PLUTO, true)?[2],
        }
    } else {
        0.0
    };
    Ok([lon, lat, speed])
}

/// The `xalen-ephem` provider path for any body (after the range checks above).
fn provider_ecliptic(
    jd_ut: f64,
    jd_tt_early: f64,
    planet_id: i32,
    with_speed: bool,
) -> Result<[f64; 3], AstroError> {
    let tt = jd_tt(jd_ut);
    if jd_tt_early < VSOP87_START_JD_TT {
        let body = extended_body(planet_id).ok_or_else(|| {
            ffi(format!(
                "planet {planet_id} is not available before 2001 BCE (JD {jd_ut})"
            ))
        })?;
        return query_provider(tt, body, with_speed, EXTENDED_START_JD_TT);
    }

    let body = provider_body(planet_id)
        .ok_or_else(|| ffi(format!("Unsupported planet ID: {planet_id}")))?;
    query_provider(tt, body, with_speed, VSOP87_START_JD_TT)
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

fn ecliptic_to_equatorial_deg(jd_ut: f64, lon: f64, lat: f64) -> (f64, f64) {
    let eps = crate::frame::true_obliquity(jd_tt(jd_ut));
    let (lambda, beta) = (lon.to_radians(), lat.to_radians());
    let ra = (lambda.sin() * eps.cos() - beta.tan() * eps.sin()).atan2(lambda.cos());
    let dec = (beta.sin() * eps.cos() + beta.cos() * eps.sin() * lambda.sin()).asin();
    (ra.to_degrees().rem_euclid(360.0), dec.to_degrees())
}

/// Apparent geocentric `(right ascension, declination)` in degrees, using the
/// true obliquity of date (IAU 2006 mean obliquity + IAU 2000B nutation).
pub(crate) fn planet_equatorial(jd_ut: f64, planet_id: i32) -> Result<(f64, f64), AstroError> {
    let [lon, lat, _] = ecliptic(jd_ut, planet_id, false)?;
    Ok(ecliptic_to_equatorial_deg(jd_ut, lon, lat))
}

/// Apparent geocentric `(longitude, speed, right ascension, declination)` in a
/// single ephemeris pass.
pub(crate) fn planet_full_and_equatorial(
    jd_ut: f64,
    planet_id: i32,
    flag: i32,
) -> Result<(f64, f64, f64, f64), AstroError> {
    if flag & UNSUPPORTED_FLAGS != 0 {
        return Err(AstroError::FfiError(format!(
            "flag {flag:#x} is not supported"
        )));
    }
    let [lon, lat, speed] = ecliptic(jd_ut, planet_id, flag & 256 != 0)?;
    let (ra, dec) = ecliptic_to_equatorial_deg(jd_ut, lon, lat);
    Ok((lon, speed, ra, dec))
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

    fn assert_close(jd_ut: f64, id: i32, with_speed: bool) {
        let fast = ecliptic(jd_ut, id, with_speed).unwrap();
        let slow = provider_ecliptic(jd_ut, jd_tt(jd_ut - 0.5), id, with_speed).unwrap();
        let dlon = ((fast[0] - slow[0] + 180.0).rem_euclid(360.0) - 180.0).abs();
        let dlat = (fast[1] - slow[1]).abs();
        let dspd = (fast[2] - slow[2]).abs();
        assert!(
            dlon < 1e-9 && dlat < 1e-9 && dspd < 1e-9,
            "JD {jd_ut} id {id} speed {with_speed}: fast={fast:?} vs slow={slow:?} (dlon={dlon:.3e}, dlat={dlat:.3e}, dspd={dspd:.3e})"
        );
    }

    /// The shared-frame path must match the upstream provider within `< 1e-9°`
    /// across Sun, Moon, Mercury–Neptune, lunar nodes and apogees
    /// (3100 BCE–6000 CE), Pluto (1886–2098), and Chiron (1951–2049).
    #[test]
    fn shared_frame_matches_the_provider_within_tolerance() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let (vsop_epochs, extra_epochs) = if cfg!(debug_assertions) {
            (60, 20)
        } else {
            (1500, 200)
        };
        let (lo, hi) = (EXTENDED_START_JD_TT + 2.0, VSOP87_END_JD_TT - 2.0);
        let mut checked = 0;
        let vsop_ids = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13];
        for i in 0..vsop_epochs {
            // Spread over 3100 BCE-6000 CE, with extra weight on the modern era.
            let jd_ut = if i % 3 == 0 {
                lo + (hi - lo) * next()
            } else {
                2_415_020.5 + 73_000.0 * next()
            };
            for id in vsop_ids {
                for with_speed in [false, true] {
                    assert_close(jd_ut, id, with_speed);
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, vsop_epochs * vsop_ids.len() * 2);

        // Pluto: cover both pre-1900 analytic fallback (1886-1899) and modern Chebyshev (1900-2098).
        for i in 0..extra_epochs {
            let jd_ut = if i % 4 == 0 {
                2_410_000.5 + (2_414_990.5 - 2_410_000.5) * next()
            } else {
                2_415_020.5 + (2_487_500.5 - 2_415_020.5) * next()
            };
            for with_speed in [false, true] {
                assert_close(jd_ut, 9, with_speed);
            }
        }
        for _ in 0..extra_epochs {
            let jd_ut = 2_433_650.5 + (2_469_440.5 - 2_433_650.5) * next();
            for with_speed in [false, true] {
                assert_close(jd_ut, 15, with_speed);
            }
        }
    }

    /// Position outputs (`lon`, `lat`) must be bit-identical regardless of
    /// whether `with_speed` is `false` or `true` (and regardless of call order),
    /// across all 15 frame bodies (modern, boundary, and ancient epochs).
    #[test]
    fn positions_with_and_without_speed_are_bit_identical() {
        let all_frame_ids = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15];
        for k in 0..24 {
            let jd_ut = 2_435_000.5 + k as f64 * 1234.56789;
            for id in all_frame_ids {
                let (a, b) = if k % 2 == 0 {
                    (
                        ecliptic(jd_ut, id, false).unwrap(),
                        ecliptic(jd_ut, id, true).unwrap(),
                    )
                } else {
                    let s = ecliptic(jd_ut, id, true).unwrap();
                    let p = ecliptic(jd_ut, id, false).unwrap();
                    (p, s)
                };
                assert_eq!(
                    [a[0].to_bits(), a[1].to_bits()],
                    [b[0].to_bits(), b[1].to_bits()],
                    "speed flag altered position bits at JD {jd_ut} id {id}: {a:?} vs {b:?}"
                );
            }
        }

        // Check modern-boundary (1899-12-03, 2101-01-30) and ancient epochs (with and without Chiron).
        let boundary_and_ancient = [1_000_000.5, 2_414_991.5, 2_488_463.5, 3_500_000.5];
        for (idx, &jd_ut) in boundary_and_ancient.iter().enumerate() {
            for id in [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13] {
                let (a, b) = if idx % 2 == 0 {
                    (
                        ecliptic(jd_ut, id, false).unwrap(),
                        ecliptic(jd_ut, id, true).unwrap(),
                    )
                } else {
                    let s = ecliptic(jd_ut, id, true).unwrap();
                    let p = ecliptic(jd_ut, id, false).unwrap();
                    (p, s)
                };
                assert_eq!(
                    [a[0].to_bits(), a[1].to_bits()],
                    [b[0].to_bits(), b[1].to_bits()],
                    "speed flag altered position bits at JD {jd_ut} id {id}: {a:?} vs {b:?}"
                );
            }
        }
    }
}
