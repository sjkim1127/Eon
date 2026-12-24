//! Kota (fort) chakra: the square fort of Narapatijayacharya (samachaturasra
//! kota, verses 19-24). The outer ground holds 12 stars, the rampart 8, the
//! court 4 and the central pillar 4. The text places the stars from the name
//! star of a fort (its illustration starts at Krittika); for a person the
//! count here starts at the janma nakshatra, the modern natal practice.

use super::Nakshatra28;
use crate::core::chart::VedicChart;
use crate::core::planets::VedicPlanet;
use serde::{Deserialize, Serialize};

/// From the inside out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KotaRing {
    /// Central pillar.
    Stambha,
    /// Inner court.
    Madhya,
    /// Rampart.
    Prakara,
    /// Outside the fort.
    Bahya,
}

/// The side of a quarter's road a star lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KotaSegment {
    /// Stars 1-3 of a quarter.
    Entry,
    /// Star 4.
    Pillar,
    /// Stars 5-7.
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KotaHeading {
    Inward,
    Outward,
    AtPillar,
}

impl KotaSegment {
    /// A retrograde planet travels the road the other way.
    pub fn heading(self, retrograde: bool) -> KotaHeading {
        match (self, retrograde) {
            (Self::Pillar, _) => KotaHeading::AtPillar,
            (Self::Entry, false) | (Self::Exit, true) => KotaHeading::Inward,
            _ => KotaHeading::Outward,
        }
    }
}

/// Ring and road segment of the `count`-th star (1..=28, wrapping) of the fort.
pub fn kota_position(count: u8) -> (KotaRing, KotaSegment) {
    use KotaRing::*;
    match (count.max(1) - 1) % 7 {
        0 => (Bahya, KotaSegment::Entry),
        1 => (Prakara, KotaSegment::Entry),
        2 => (Madhya, KotaSegment::Entry),
        3 => (Stambha, KotaSegment::Pillar),
        4 => (Prakara, KotaSegment::Exit),
        _ => (Bahya, KotaSegment::Exit),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KotaTransit {
    pub planet: VedicPlanet,
    pub nakshatra: Nakshatra28,
    /// Count from the janma nakshatra, 1..=28.
    pub count: u8,
    pub ring: KotaRing,
    pub segment: KotaSegment,
    pub is_retrograde: bool,
    pub heading: KotaHeading,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KotaChakra {
    pub janma_nakshatra: Nakshatra28,
    pub transits: Vec<KotaTransit>,
}

impl KotaChakra {
    /// The grahas of `transit` in the fort of `natal`'s Moon.
    pub fn calculate(natal: &VedicChart, transit: &VedicChart) -> Self {
        let moon = natal
            .planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Moon)
            .map_or(0.0, |p| p.sidereal_deg);
        let janma = Nakshatra28::from_longitude(moon);
        let transits = transit
            .planets
            .iter()
            .map(|p| {
                let nakshatra = Nakshatra28::from_longitude(p.sidereal_deg);
                let count = nakshatra.count_from(janma);
                let (ring, segment) = kota_position(count);
                // The nodes always move backwards; the true node's wobble is ignored.
                let is_retrograde =
                    matches!(p.planet, VedicPlanet::Rahu | VedicPlanet::Ketu) || p.speed < 0.0;
                KotaTransit {
                    planet: p.planet,
                    nakshatra,
                    count,
                    ring,
                    segment,
                    is_retrograde,
                    heading: segment.heading(is_retrograde),
                }
            })
            .collect();
        Self {
            janma_nakshatra: janma,
            transits,
        }
    }
}
