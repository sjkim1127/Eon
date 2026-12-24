//! The sidereal zodiacs offered to callers, by Swiss Ephemeris mode number.

use serde::{Deserialize, Serialize};

/// An ayanamsa: the offset between the tropical and a sidereal zodiac. Its
/// value at an instant is
/// [`crate::AstroEngine::try_get_ayanamsa_ut_for_mode`] of [`Self::mode_id`],
/// which includes nutation.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Ayanamsa {
    FaganBradley,
    Lahiri,
    Raman,
    Krishnamurti,
}

impl Ayanamsa {
    /// Swiss Ephemeris sidereal mode number (`SE_SIDM_*`).
    pub fn mode_id(self) -> i32 {
        match self {
            Ayanamsa::FaganBradley => 0,
            Ayanamsa::Lahiri => 1,
            Ayanamsa::Raman => 3,
            Ayanamsa::Krishnamurti => 5,
        }
    }
}
