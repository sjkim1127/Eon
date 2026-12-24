//! The month general (月將) from the Sun: the branch of its tropical sign, changing at each 中氣.

use chrono::{DateTime, Utc};
use eon_astro::{AstroEngine, AstroError};
use eon_saju::EarthlyBranch;

/// The month general for a tropical solar longitude in degrees.
///
/// Any finite angle is reduced to `[0, 360)`; a non-finite one reads as 0°.
pub fn month_general_from_longitude(degrees: f64) -> EarthlyBranch {
    let sign = (degrees.rem_euclid(360.0) / 30.0).floor() as i32;
    // 戌 for the sign that starts at 春分, then backwards.
    EarthlyBranch::from_index(10 - sign.rem_euclid(12))
}

/// The month general at an instant.
pub fn month_general_at(dt: DateTime<Utc>) -> Result<EarthlyBranch, AstroError> {
    AstroEngine::new()
        .get_sun_longitude(dt)
        .map(month_general_from_longitude)
}
