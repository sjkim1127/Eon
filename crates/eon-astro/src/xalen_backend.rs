//! VSOP87 / ELP2000 analytical backend (`xalen-ephem`, Apache-2.0).
//!
//! Mirrors the semantics of the Swiss Ephemeris backend: apparent geocentric
//! ecliptic coordinates of date, Universal Time input, Swiss body / house /
//! sidereal-mode numbering.
//!
//! Known limits of the analytical models (see `xalen-ephem` docs):
//! - Pluto uses the Meeus series, valid only for 1885-2099; outside that
//!   range the call fails instead of returning an extrapolated value.
//! - Ceres, Pallas, Juno, Vesta and Pholus use Keplerian J2000 elements:
//!   arcminute-level for the main belt, up to ~1-2° for Pholus.

use crate::AstroError;
use xalen_ephem::asteroids::{asteroid_position, Asteroid};
use xalen_ephem::compat;
use xalen_time::{DeltaTModel, JdUT1, JulianDay};

const DELTA_T_MODEL: DeltaTModel = DeltaTModel::StephensonMorrisonHohenkerk2016;

/// Swiss flag bits that select a frame/center this backend does not implement.
/// `SEFLG_SWIEPH` (2) and `SEFLG_MOSEPH` (4) only choose an ephemeris source
/// and are accepted.
const UNSUPPORTED_FLAGS: i32 = 8 /* HELCTR */ | 16 /* TRUEPOS */ | 2048 /* EQUATORIAL */ | 65536 /* SIDEREAL */;

/// House systems `compat::swe_houses_ex` understands (Swiss letters).
const SUPPORTED_HOUSE_SYSTEMS: &[u8] = b"PKORCAEWMBTXVUSGiILQFY";

fn ffi(e: impl std::fmt::Display) -> AstroError {
    AstroError::FfiError(e.to_string())
}

fn asteroid_for(planet_id: i32) -> Option<Asteroid> {
    match planet_id {
        16 => Some(Asteroid::Pholus),
        17 => Some(Asteroid::Ceres),
        18 => Some(Asteroid::Pallas),
        19 => Some(Asteroid::Juno),
        20 => Some(Asteroid::Vesta),
        _ => None,
    }
}

/// Geocentric ecliptic longitude and latitude (degrees) of an asteroid.
fn asteroid_lon_lat(asteroid: Asteroid, jd_ut: f64) -> Result<(f64, f64), AstroError> {
    let jd_tt = JdUT1(jd_ut).to_tt(&DELTA_T_MODEL);
    let pos = asteroid_position(asteroid, jd_tt).map_err(ffi)?;
    Ok((
        pos.longitude.to_degrees().rem_euclid(360.0),
        pos.latitude.to_degrees(),
    ))
}

/// Apparent geocentric `(longitude, latitude, longitude speed)` in degrees.
fn ecliptic(jd_ut: f64, planet_id: i32, with_speed: bool) -> Result<[f64; 3], AstroError> {
    if let Some(asteroid) = asteroid_for(planet_id) {
        let (lon, lat) = asteroid_lon_lat(asteroid, jd_ut)?;
        let speed = if with_speed {
            // Central difference over ±0.5 day, as the planetary path does.
            let (before, _) = asteroid_lon_lat(asteroid, jd_ut - 0.5)?;
            let (after, _) = asteroid_lon_lat(asteroid, jd_ut + 0.5)?;
            let mut d = after - before;
            if d > 180.0 {
                d -= 360.0;
            } else if d < -180.0 {
                d += 360.0;
            }
            d
        } else {
            0.0
        };
        return Ok([lon, lat, speed]);
    }

    if !(0..=15).contains(&planet_id) {
        return Err(AstroError::FfiError(format!(
            "Unsupported planet ID: {planet_id}"
        )));
    }

    let iflag = if with_speed { compat::SEFLG_SPEED } else { 0 };
    let xx = compat::swe_calc_ut(jd_ut, planet_id, iflag).map_err(ffi)?;
    Ok([xx[0], xx[1], xx[3]])
}

/// Apparent geocentric position: `(longitude, speed)` in degrees and degrees/day.
pub(crate) fn planet_full(jd_ut: f64, planet_id: i32, flag: i32) -> Result<(f64, f64), AstroError> {
    if flag & UNSUPPORTED_FLAGS != 0 {
        return Err(AstroError::FfiError(format!(
            "flag {flag:#x} is not supported by the xalen backend"
        )));
    }
    let [lon, _, speed] = ecliptic(jd_ut, planet_id, flag & 256 != 0)?;
    Ok((lon, speed))
}

/// Apparent geocentric `(right ascension, declination)` in degrees, using the
/// true obliquity of date (IAU 2006 mean obliquity + IAU 2000B nutation).
pub(crate) fn planet_equatorial(jd_ut: f64, planet_id: i32) -> Result<(f64, f64), AstroError> {
    let [lon, lat, _] = ecliptic(jd_ut, planet_id, false)?;

    let jd_tt = JdUT1(jd_ut).to_tt(&DELTA_T_MODEL).as_f64();
    let t = (jd_tt - 2_451_545.0) / 36_525.0;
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
/// `t0` / `ayan_t0` (Swiss user-defined mode 255) are not supported; like the
/// Swiss backend, an unknown mode yields `0.0`.
pub(crate) fn ayanamsa(jd_ut: f64, method_id: i32, _t0: f64, _ayan_t0: f64) -> f64 {
    compat::swe_get_ayanamsa_ut_ex(jd_ut, method_id).unwrap_or(0.0)
}
