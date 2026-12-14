use crate::core::config::AyanamsaSystem;
use chrono::{DateTime, Utc};
use eon_astro::AstroEngine;

/// Swiss Ephemeris `SE_SIDM_*` number of a sidereal system.
fn sidereal_mode(method: AyanamsaSystem) -> i32 {
    match method {
        AyanamsaSystem::Lahiri => 1,       // SE_SIDM_LAHIRI
        AyanamsaSystem::FaganBradley => 0, // SE_SIDM_FAGAN_BRADLEY
        AyanamsaSystem::Raman => 3,        // SE_SIDM_RAMAN
        AyanamsaSystem::Krishnamurti => 5, // SE_SIDM_KRISHNAMURTI
    }
}

/// Calculate Ayanamsa (precession correction) for a sidereal system.
///
/// Returns `0.0` if the engine fails; [`try_get_ayanamsa`] reports the error.
pub fn get_ayanamsa(astro: &AstroEngine, time: DateTime<Utc>, method: AyanamsaSystem) -> f64 {
    // The engine evaluates the mode statelessly, so concurrent callers with
    // different systems cannot interfere.
    astro.get_ayanamsa_ut_for_mode(time, sidereal_mode(method), 0.0, 0.0)
}

/// Calculate Ayanamsa for a sidereal system, or the engine's error.
pub fn try_get_ayanamsa(
    astro: &AstroEngine,
    time: DateTime<Utc>,
    method: AyanamsaSystem,
) -> Result<f64, eon_astro::AstroError> {
    astro.try_get_ayanamsa_ut_for_mode(time, sidereal_mode(method))
}

/// Helper for default Lahiri Ayanamsa
pub fn get_lahiri_ayanamsa(astro: &AstroEngine, time: DateTime<Utc>) -> f64 {
    get_ayanamsa(astro, time, AyanamsaSystem::Lahiri)
}
