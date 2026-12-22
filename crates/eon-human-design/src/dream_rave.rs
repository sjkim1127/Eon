use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum DreamCenter {
    LightField,
    DemonRealm,
    EarthPlane,
    Ocean,
    Chaos,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DreamRaveResult {
    #[serde(serialize_with = "crate::sorted_serde::set")]
    pub active_gates: HashSet<u8>,
    #[serde(serialize_with = "crate::sorted_serde::set")]
    pub defined_centers: HashSet<DreamCenter>,
    pub active_channels: Vec<(u8, u8)>,
}

pub fn calculate_dream_rave(
    personality: &std::collections::HashMap<String, crate::HdPlanetData>,
    design: &std::collections::HashMap<String, crate::HdPlanetData>,
) -> DreamRaveResult {
    let mut all_waking_gates = HashSet::new();
    for p in personality.values() {
        all_waking_gates.insert(p.gate);
    }
    for p in design.values() {
        all_waking_gates.insert(p.gate);
    }

    // The 15 canonical DreamRave gates divided into three 5-gate programming realms:
    // - Light Field (Personality):   1, 8, 20, 57, 62  (channels 1-8, 20-57; portal 62)
    // - Demon Realm (Design):        19, 28, 38, 42, 53 (channels 28-38, 42-53; portal 19)
    // - Earth Plane (Collective):    5, 12, 15, 27, 50  (channels 5-15, 27-50; portal 12)
    let dream_gates: HashSet<u8> = [
        1, 8, 20, 57, 62, // Light Field
        19, 28, 38, 42, 53, // Demon Realm
        5, 12, 15, 27, 50, // Earth Plane
    ]
    .iter()
    .cloned()
    .collect();

    let active_dream_gates: HashSet<u8> = all_waking_gates
        .intersection(&dream_gates)
        .cloned()
        .collect();

    let dream_channels = [
        (1, 8, DreamCenter::LightField),
        (20, 57, DreamCenter::LightField),
        (28, 38, DreamCenter::DemonRealm),
        (42, 53, DreamCenter::DemonRealm),
        (5, 15, DreamCenter::EarthPlane),
        (27, 50, DreamCenter::EarthPlane),
    ];

    let mut defined_centers = HashSet::new();
    let mut active_channels = Vec::new();

    for (g1, g2, center) in dream_channels {
        if active_dream_gates.contains(&g1) && active_dream_gates.contains(&g2) {
            active_channels.push((g1, g2));
            defined_centers.insert(center);
        }
    }

    DreamRaveResult {
        active_gates: active_dream_gates,
        defined_centers,
        active_channels,
    }
}
