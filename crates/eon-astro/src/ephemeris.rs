//! Ephemeris calculations backed by `xalen-ephem` (Apache-2.0).
//!
//! Semantics follow Swiss Ephemeris conventions: apparent geocentric ecliptic
//! coordinates of date, Universal Time input, Swiss body / house /
//! sidereal-mode numbering.
//!
//! Validity windows are enforced rather than extrapolated:
//! - Pluto uses the Meeus series, valid 1885-2099 (`xalen-ephem` errors
//!   outside it).
//! - Chiron uses osculating elements tabulated for 1950-2050 (checked here;
//!   measured within ~1' of JPL Horizons inside the window, >1° outside).
//! - Pholus, Ceres, Pallas, Juno and Vesta are unavailable: `xalen-ephem`
//!   0.7.0's single-epoch elements for them are tens of degrees off JPL.

use crate::AstroError;
use xalen_ephem::compat;
use xalen_time::{DeltaTModel, JdUT1, JulianDay};

const DELTA_T_MODEL: DeltaTModel = DeltaTModel::StephensonMorrisonHohenkerk2016;

const SE_CHIRON: i32 = 15;

/// TT Julian Days spanned by `xalen-ephem`'s Chiron element table
/// (1950-01-01 to 2050-01-01, mirroring its private `is_chiron_epoch_valid`).
const CHIRON_VALID_JD_TT: std::ops::RangeInclusive<f64> = 2_433_282.5..=2_469_807.5;

fn is_chiron_epoch_valid(jd_tt: f64) -> bool {
    CHIRON_VALID_JD_TT.contains(&jd_tt)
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
pub(crate) fn ayanamsa(jd_ut: f64, method_id: i32, _t0: f64, _ayan_t0: f64) -> f64 {
    compat::swe_get_ayanamsa_ut_ex(jd_ut, method_id).unwrap_or(0.0)
}
