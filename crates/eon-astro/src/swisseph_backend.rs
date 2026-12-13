//! Swiss Ephemeris backend (`swisseph-rs`, Moshier analytical ephemeris).
//!
//! `swisseph-rs` is licensed AGPL-3.0-or-later. It is kept behind the
//! `swisseph` feature so the engine can be built without it.

use crate::AstroError;
use std::sync::LazyLock;
use swisseph::{Body, CalcFlags, Ephemeris, EphemerisConfig, HouseSystem};

static GLOBAL_EPH: LazyLock<Ephemeris> = LazyLock::new(|| {
    Ephemeris::new(EphemerisConfig::default()).expect("failed to initialize swisseph ephemeris")
});

fn planet_id_to_body(planet_id: i32) -> Result<Body, AstroError> {
    match planet_id {
        0 => Ok(Body::Sun),
        1 => Ok(Body::Moon),
        2 => Ok(Body::Mercury),
        3 => Ok(Body::Venus),
        4 => Ok(Body::Mars),
        5 => Ok(Body::Jupiter),
        6 => Ok(Body::Saturn),
        7 => Ok(Body::Uranus),
        8 => Ok(Body::Neptune),
        9 => Ok(Body::Pluto),
        10 => Ok(Body::MeanNode),
        11 => Ok(Body::TrueNode),
        12 => Ok(Body::MeanApogee), // Black Moon Lilith (mean apogee)
        13 => Ok(Body::OscuApogee),
        14 => Ok(Body::Earth),
        15 => Ok(Body::Chiron),
        16 => Ok(Body::Pholus),
        17 => Ok(Body::Ceres),
        18 => Ok(Body::Pallas),
        19 => Ok(Body::Juno),
        20 => Ok(Body::Vesta),
        _ => Err(AstroError::FfiError(format!(
            "Unsupported planet ID: {planet_id}"
        ))),
    }
}

/// Apparent geocentric position: `(longitude, speed)` in degrees and degrees/day.
pub(crate) fn planet_full(jd_ut: f64, planet_id: i32, flag: i32) -> Result<(f64, f64), AstroError> {
    let body = planet_id_to_body(planet_id)?;

    let mut flags = CalcFlags::MOSEPH;
    if flag & 256 != 0 {
        flags |= CalcFlags::SPEED;
    }
    if flag & 2048 != 0 {
        flags |= CalcFlags::EQUATORIAL;
    }
    if flag & 16 != 0 {
        flags |= CalcFlags::TRUEPOS;
    }
    if flag & 8 != 0 {
        flags |= CalcFlags::HELCTR;
    }
    if flag & 65536 != 0 {
        flags |= CalcFlags::SIDEREAL;
    }

    let res = GLOBAL_EPH
        .calc_ut(jd_ut, body, flags)
        .map_err(|e| AstroError::FfiError(e.to_string()))?;

    Ok((res.data[0], res.data[3])) // Longitude, Speed
}

/// Apparent geocentric `(right ascension, declination)` in degrees.
pub(crate) fn planet_equatorial(jd_ut: f64, planet_id: i32) -> Result<(f64, f64), AstroError> {
    let body = planet_id_to_body(planet_id)?;
    let res = GLOBAL_EPH
        .calc_ut(jd_ut, body, CalcFlags::EQUATORIAL | CalcFlags::MOSEPH)
        .map_err(|e| AstroError::FfiError(e.to_string()))?;
    Ok((res.data[0], res.data[1]))
}

/// House cusps 1..=12 and the Swiss `ascmc` angle array.
pub(crate) fn houses(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    house_system: u8,
) -> Result<(Vec<f64>, [f64; 10]), AstroError> {
    let Ok(hsys) = HouseSystem::try_from(house_system) else {
        return Err(AstroError::InvalidHouseSystem(house_system as i32));
    };

    let res = GLOBAL_EPH
        .houses_ex(jd_ut, CalcFlags::MOSEPH, latitude, longitude, hsys)
        .map_err(|_| AstroError::HouseCalculationError)?;

    let cusps_vec = res.cusps[1..=12].to_vec();
    let mut ascmc = [0.0; 10];
    ascmc[0] = res.ascmc.ascendant;
    ascmc[1] = res.ascmc.mc;
    ascmc[2] = res.ascmc.armc;
    ascmc[3] = res.ascmc.vertex;
    ascmc[4] = res.ascmc.equatorial_ascendant;
    ascmc[5] = res.ascmc.coascendant_koch;
    ascmc[6] = res.ascmc.coascendant_munkasey;
    ascmc[7] = res.ascmc.polar_ascendant;

    Ok((cusps_vec, ascmc))
}

/// Ayanamsa in degrees for a Swiss sidereal mode, evaluated statelessly.
pub(crate) fn ayanamsa(jd_ut: f64, method_id: i32, t0: f64, ayan_t0: f64) -> f64 {
    let mut config = GLOBAL_EPH.config().clone();
    config.set_sidereal_mode(method_id, t0, ayan_t0);

    let dt = swisseph::deltat::calc_deltat(jd_ut, &config);
    GLOBAL_EPH
        .get_ayanamsa_ex_with_config(jd_ut + dt, CalcFlags::empty(), &config)
        .unwrap_or(0.0)
}

/// Swiss Ephemeris Julian Day for a Gregorian calendar date (test oracle).
#[cfg(test)]
pub(crate) fn julday_gregorian(year: i32, month: i32, day: i32, hour: f64) -> f64 {
    swisseph::date::julday(year, month, day, hour, swisseph::CalendarType::Gregorian)
}
