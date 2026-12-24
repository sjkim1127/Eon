//! Line fixing: exaltation, detriment and juxtaposition of each activation.
//!
//! A line is fixed by one of its table planets when that planet is activated, on either side
//! (Personality or Design), in the line's own gate (any line, the line's own activation included)
//! or in a harmonic gate (the other end of a channel).

use crate::{db, HdPlanetData, CHANNELS};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FixingState {
    Exalted,
    Detriment,
    /// Both an exaltation planet and the detriment planet fix the line.
    Juxtaposed,
}

impl FixingState {
    pub fn name_en(&self) -> &'static str {
        match self {
            FixingState::Exalted => "Exalted",
            FixingState::Detriment => "Detriment",
            FixingState::Juxtaposed => "Juxtaposed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivationSide {
    Personality,
    Design,
}

/// An activation that fixes a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixingSource {
    pub side: ActivationSide,
    pub planet: String,
    pub gate: u8,
    pub line: u8,
}

/// Table planets of a line and, after [`apply_line_fixing`], what fixes it in this chart.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineFixation {
    #[serde(default)]
    pub exaltation_planets: Vec<String>,
    #[serde(default)]
    pub detriment_planet: Option<String>,
    /// `None` when nothing in the chart fixes the line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<FixingState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exalted_by: Vec<FixingSource>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub detriment_by: Vec<FixingSource>,
}

impl LineFixation {
    /// Table entry of `gate.line` with no state; `None` when the line has neither planet.
    pub fn from_table(gate: u8, line: u8) -> Option<Self> {
        let entry = db::get_line_fixation(gate, line);
        if entry.exaltation_planets.is_empty() && entry.detriment_planet.is_none() {
            return None;
        }
        Some(LineFixation {
            exaltation_planets: entry
                .exaltation_planets
                .iter()
                .map(|p| p.to_string())
                .collect(),
            detriment_planet: entry.detriment_planet.map(str::to_string),
            ..Default::default()
        })
    }
}

/// Order of activations in `exalted_by` / `detriment_by` (and in text output).
pub const BODY_ORDER: [&str; 14] = [
    "Sun", "Earth", "N.Node", "S.Node", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
    "Uranus", "Neptune", "Pluto", "Chiron",
];

/// Gates at the other end of the channels of `gate`, ascending.
pub fn harmonic_gates(gate: u8) -> impl Iterator<Item = u8> {
    CHANNELS.iter().filter_map(move |&(a, b)| {
        if a == gate {
            Some(b)
        } else if b == gate {
            Some(a)
        } else {
            None
        }
    })
}

/// Activation names of one side in [`BODY_ORDER`], unknown names last.
pub fn ordered_bodies(side: &HashMap<String, HdPlanetData>) -> Vec<&str> {
    let mut names: Vec<&str> = side.keys().map(String::as_str).collect();
    names.sort_by_key(|n| {
        let rank = BODY_ORDER
            .iter()
            .position(|b| b == n)
            .unwrap_or(BODY_ORDER.len());
        (rank, *n)
    });
    names
}

/// Rebuild `fixation` of every activation of both sides, including its state and fixers.
pub fn apply_line_fixing(
    personality: &mut HashMap<String, HdPlanetData>,
    design: &mut HashMap<String, HdPlanetData>,
) {
    let mut activators = Vec::new();
    for (side, map) in [
        (ActivationSide::Personality, &*personality),
        (ActivationSide::Design, &*design),
    ] {
        for name in ordered_bodies(map) {
            let p = &map[name];
            activators.push(FixingSource {
                side,
                planet: name.to_string(),
                gate: p.gate,
                line: p.line,
            });
        }
    }

    for p in personality.values_mut().chain(design.values_mut()) {
        let Some(mut fix) = LineFixation::from_table(p.gate, p.line) else {
            p.fixation = None;
            continue;
        };
        let gates: Vec<u8> = std::iter::once(p.gate)
            .chain(harmonic_gates(p.gate))
            .collect();
        let near = || activators.iter().filter(|a| gates.contains(&a.gate));
        fix.exalted_by = near()
            .filter(|a| fix.exaltation_planets.contains(&a.planet))
            .cloned()
            .collect();
        fix.detriment_by = near()
            .filter(|a| fix.detriment_planet.as_ref() == Some(&a.planet))
            .cloned()
            .collect();
        fix.state = match (fix.exalted_by.is_empty(), fix.detriment_by.is_empty()) {
            (false, false) => Some(FixingState::Juxtaposed),
            (false, true) => Some(FixingState::Exalted),
            (true, false) => Some(FixingState::Detriment),
            (true, true) => None,
        };
        p.fixation = Some(fix);
    }
}
