//! Names of gates and channels, the center of each gate and the energy type of each channel.

use crate::{
    channel_circuit_group, get_channel_centers, Circuit, CircuitGroup, HdCenter, CHANNELS,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChannelType {
    Generated,
    ManifestingGenerated,
    Manifested,
    Projected,
}

impl ChannelType {
    pub fn name_en(&self) -> &'static str {
        match self {
            ChannelType::Generated => "Generated",
            ChannelType::ManifestingGenerated => "Manifesting Generated",
            ChannelType::Manifested => "Manifested",
            ChannelType::Projected => "Projected",
        }
    }
}

/// `None` when `gate` is not 1..=64.
pub fn gate_name(gate: u8) -> Option<&'static str> {
    GATE_NAMES.get(usize::from(gate).checked_sub(1)?).copied()
}

/// `None` when `(g1, g2)` is not one of the 36 channels. Gate order does not matter.
pub fn channel_name(g1: u8, g2: u8) -> Option<&'static str> {
    let pair = if g1 < g2 { (g1, g2) } else { (g2, g1) };
    let i = CHANNELS.iter().position(|&c| c == pair)?;
    Some(CHANNEL_NAMES[i])
}

/// Center that holds `gate`.
pub fn gate_center(gate: u8) -> Option<HdCenter> {
    let &(a, b) = CHANNELS.iter().find(|&&(a, b)| a == gate || b == gate)?;
    let (ca, cb) = get_channel_centers(a, b)?;
    Some(if a == gate { ca } else { cb })
}

/// Generated (Sacral), Manifesting Generated (Sacral to Throat), Manifested (a motor to the
/// Throat), otherwise Projected.
pub fn channel_type(g1: u8, g2: u8) -> Option<ChannelType> {
    let (a, b) = get_channel_centers(g1, g2)?;
    let has = |c: HdCenter| a == c || b == c;
    let motor = has(HdCenter::Heart) || has(HdCenter::SolarPlexus) || has(HdCenter::Root);
    Some(if has(HdCenter::Sacral) && has(HdCenter::Throat) {
        ChannelType::ManifestingGenerated
    } else if has(HdCenter::Sacral) {
        ChannelType::Generated
    } else if has(HdCenter::Throat) && motor {
        ChannelType::Manifested
    } else {
        ChannelType::Projected
    })
}

/// Name and center of an active gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateInfo {
    pub gate: u8,
    pub name: String,
    pub center: HdCenter,
}

/// Name, centers, energy type and circuit of a defined channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelInfo {
    pub channel: (u8, u8),
    pub name: String,
    pub centers: (HdCenter, HdCenter),
    pub channel_type: ChannelType,
    pub circuit: Circuit,
    pub group: CircuitGroup,
}

pub fn gate_info(gate: u8) -> Option<GateInfo> {
    Some(GateInfo {
        gate,
        name: gate_name(gate)?.to_string(),
        center: gate_center(gate)?,
    })
}

/// `channel` is returned with the lower gate first.
pub fn channel_info(g1: u8, g2: u8) -> Option<ChannelInfo> {
    let channel = if g1 < g2 { (g1, g2) } else { (g2, g1) };
    let group = channel_circuit_group(g1, g2)?;
    Some(ChannelInfo {
        channel,
        name: channel_name(g1, g2)?.to_string(),
        centers: get_channel_centers(g1, g2)?,
        channel_type: channel_type(g1, g2)?,
        circuit: group.circuit(),
        group,
    })
}

/// Gate names, indexed `gate - 1`.
#[rustfmt::skip]
pub(crate) const GATE_NAMES: [&str; 64] = [
    /*  1 */ "Self-Expression",
    /*  2 */ "The Direction of the Self",
    /*  3 */ "Ordering",
    /*  4 */ "Formulization",
    /*  5 */ "Fixed Patterns",
    /*  6 */ "Friction",
    /*  7 */ "The Role of the Self in Interaction",
    /*  8 */ "Contribution",
    /*  9 */ "Focus",
    /* 10 */ "The Behavior of the Self",
    /* 11 */ "Ideas",
    /* 12 */ "Caution",
    /* 13 */ "The Listener",
    /* 14 */ "Power Skills",
    /* 15 */ "Extremes",
    /* 16 */ "Skills",
    /* 17 */ "Opinion",
    /* 18 */ "Correction",
    /* 19 */ "Wanting",
    /* 20 */ "The Now",
    /* 21 */ "The Hunter/Huntress",
    /* 22 */ "Openness",
    /* 23 */ "Assimilation",
    /* 24 */ "Rationalization",
    /* 25 */ "The Spirit of the Self",
    /* 26 */ "The Egoist",
    /* 27 */ "Caring",
    /* 28 */ "The Game Player",
    /* 29 */ "Perseverance",
    /* 30 */ "Feelings",
    /* 31 */ "Influence",
    /* 32 */ "Continuity",
    /* 33 */ "Privacy",
    /* 34 */ "Power",
    /* 35 */ "Change",
    /* 36 */ "Crisis",
    /* 37 */ "Friendship",
    /* 38 */ "The Fighter",
    /* 39 */ "Provocation",
    /* 40 */ "Aloneness",
    /* 41 */ "Contraction",
    /* 42 */ "Growth",
    /* 43 */ "Insight",
    /* 44 */ "Alertness",
    /* 45 */ "The Gatherer",
    /* 46 */ "The Determination of the Self",
    /* 47 */ "Realization",
    /* 48 */ "Depth",
    /* 49 */ "Principles",
    /* 50 */ "Values",
    /* 51 */ "Shock",
    /* 52 */ "Stillness",
    /* 53 */ "Beginnings",
    /* 54 */ "Drive",
    /* 55 */ "Spirit",
    /* 56 */ "Stimulation",
    /* 57 */ "Intuitive Clarity",
    /* 58 */ "Vitality",
    /* 59 */ "Sexuality",
    /* 60 */ "Acceptance",
    /* 61 */ "Mystery",
    /* 62 */ "Details",
    /* 63 */ "Doubt",
    /* 64 */ "Confusion",
];

/// Channel names in the order of `CHANNELS`.
#[rustfmt::skip]
pub(crate) const CHANNEL_NAMES: [&str; 36] = [
    /*  1-8  */ "Inspiration",
    /*  2-14 */ "The Beat",
    /*  3-60 */ "Mutation",
    /*  4-63 */ "Logic",
    /*  5-15 */ "Rhythm",
    /*  6-59 */ "Mating",
    /*  7-31 */ "The Alpha",
    /*  9-52 */ "Concentration",
    /* 10-20 */ "Awakening",
    /* 10-34 */ "Exploration",
    /* 10-57 */ "Perfected Form",
    /* 11-56 */ "Curiosity",
    /* 12-22 */ "Openness",
    /* 13-33 */ "The Prodigal",
    /* 16-48 */ "The Wavelength",
    /* 17-62 */ "Acceptance",
    /* 18-58 */ "Judgment",
    /* 19-49 */ "Synthesis",
    /* 20-34 */ "Charisma",
    /* 20-57 */ "The Brainwave",
    /* 21-45 */ "Money",
    /* 23-43 */ "Structuring",
    /* 24-61 */ "Awareness",
    /* 25-51 */ "Initiation",
    /* 26-44 */ "Surrender",
    /* 27-50 */ "Preservation",
    /* 28-38 */ "Struggle",
    /* 29-46 */ "Discovery",
    /* 30-41 */ "Recognition",
    /* 32-54 */ "Transformation",
    /* 34-57 */ "Power",
    /* 35-36 */ "Transitoriness",
    /* 37-40 */ "Community",
    /* 39-55 */ "Emoting",
    /* 42-53 */ "Maturation",
    /* 47-64 */ "Abstraction",
];
