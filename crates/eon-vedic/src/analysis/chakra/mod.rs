//! Sarvatobhadra and Kota chakras: transits placed against a natal chart.
//! Both count the 28 nakshatras, Abhijit included.

pub mod kota;
pub mod sarvatobhadra;

use serde::{Deserialize, Serialize};

/// Abhijit runs from 6°40' to 10°53'20" of Capricorn.
const ABHIJIT_START: f64 = 276.0 + 40.0 / 60.0;
const ABHIJIT_END: f64 = 280.0 + 53.0 / 60.0 + 20.0 / 3600.0;
/// Zero-based position of Abhijit among the 28.
const ABHIJIT: usize = 21;

const NAMES: [&str; 28] = [
    "Ashwini",
    "Bharani",
    "Krittika",
    "Rohini",
    "Mrigashira",
    "Ardra",
    "Punarvasu",
    "Pushya",
    "Ashlesha",
    "Magha",
    "Purva Phalguni",
    "Uttara Phalguni",
    "Hasta",
    "Chitra",
    "Swati",
    "Vishakha",
    "Anuradha",
    "Jyeshtha",
    "Mula",
    "Purva Ashadha",
    "Uttara Ashadha",
    "Abhijit",
    "Shravana",
    "Dhanishta",
    "Shatabhisha",
    "Purva Bhadrapada",
    "Uttara Bhadrapada",
    "Revati",
];

/// One of the 28 nakshatras, serialized as its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Nakshatra28(u8);

impl Nakshatra28 {
    /// The nakshatra at a sidereal longitude; a non-finite value reads as 0°.
    pub fn from_longitude(longitude: f64) -> Self {
        let longitude = if longitude.is_finite() {
            longitude.rem_euclid(360.0)
        } else {
            0.0
        };
        if (ABHIJIT_START..ABHIJIT_END).contains(&longitude) {
            return Self(ABHIJIT as u8);
        }
        let of_27 = ((longitude * 27.0 / 360.0) as u8).min(26);
        // Past Uttara Ashadha, every star moves one place for Abhijit.
        Self(if longitude >= ABHIJIT_END {
            of_27 + 1
        } else {
            of_27
        })
    }

    pub fn from_name(name: &str) -> Option<Self> {
        NAMES.iter().position(|n| *n == name).map(|i| Self(i as u8))
    }

    pub fn name(self) -> &'static str {
        NAMES[usize::from(self.0)]
    }

    /// Place of this star counted from `from`, inclusive: 1..=28.
    pub fn count_from(self, from: Self) -> u8 {
        (self.0 + 28 - from.0) % 28 + 1
    }

    /// The `count`-th star (1-based) from this one.
    pub(crate) fn nth(self, count: u8) -> Self {
        Self((self.0 + (count.max(1) - 1) % 28) % 28)
    }
}

impl From<Nakshatra28> for String {
    fn from(star: Nakshatra28) -> Self {
        star.name().to_string()
    }
}

impl TryFrom<String> for Nakshatra28 {
    type Error = String;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::from_name(&name).ok_or_else(|| format!("unknown nakshatra: {name}"))
    }
}
