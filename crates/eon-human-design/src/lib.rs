pub mod circuitry;
pub mod connection;
pub mod db;
pub mod dream_rave;
pub mod fixing;
mod line_dignities;
pub mod names;
pub mod penta;
pub mod phs;
pub mod quarters;
mod sorted_serde;
pub mod transit;
use chrono::{DateTime, Utc};
use eon_astro::{AstroEngine, AstroError};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

pub use circuitry::{
    analyze_circuitry, channel_circuit, channel_circuit_group, ChannelCircuit, Circuit,
    CircuitGroup, CircuitryResult,
};
pub use fixing::{
    apply_line_fixing, harmonic_gates, ActivationSide, FixingSource, FixingState, LineFixation,
};
pub use names::{
    channel_info, channel_name, channel_type, gate_center, gate_info, gate_name, ChannelInfo,
    ChannelType, GateInfo,
};
pub use phs::{
    ArrowDirection, DigestionColor, DigestionVariable, EnvironmentColor, EnvironmentVariable,
    MotivationColor, MotivationVariable, PerspectiveColor, PerspectiveVariable, PhsVariablesResult,
    ToneCognition,
};
pub use quarters::ZodiacQuarter;
pub use transit::*;

#[derive(Debug, thiserror::Error)]
pub enum HdError {
    #[error("Astronomical calculation error: {0}")]
    Astro(#[from] AstroError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum HdCenter {
    Head,
    Ajna,
    Throat,
    SelfG,
    Heart,
    Sacral,
    Root,
    Spleen,
    SolarPlexus,
}

impl HdCenter {
    pub fn name_en(&self) -> &'static str {
        match self {
            HdCenter::Head => "Head",
            HdCenter::Ajna => "Ajna",
            HdCenter::Throat => "Throat",
            HdCenter::SelfG => "Self",
            HdCenter::Heart => "Heart",
            HdCenter::Sacral => "Sacral",
            HdCenter::Root => "Root",
            HdCenter::Spleen => "Spleen",
            HdCenter::SolarPlexus => "Solar Plexus",
        }
    }

    /// Korean label (this project's own wording).
    pub fn name_ko(&self) -> &'static str {
        match self {
            HdCenter::Head => "헤드 센터",
            HdCenter::Ajna => "아즈나 센터",
            HdCenter::Throat => "목 센터",
            HdCenter::SelfG => "G 센터",
            HdCenter::Heart => "심장(에고) 센터",
            HdCenter::Sacral => "천골 센터",
            HdCenter::Root => "루트 센터",
            HdCenter::Spleen => "비장 센터",
            HdCenter::SolarPlexus => "감정(태양신경총) 센터",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HdPlanetData {
    pub name: String,
    pub degree: f64,
    pub gate: u8,
    pub line: u8,
    pub color: u8,
    pub tone: u8,
    pub base: u8,
    /// Table planets of this line and, in a natal chart, what fixes it; `None` when the line has
    /// neither an exaltation nor a detriment planet. `from_degree` sets no state: that needs the
    /// whole chart ([`apply_line_fixing`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixation: Option<LineFixation>,
}

impl HdPlanetData {
    /// Build the activation of `name` at ecliptic longitude `degree`.
    pub fn from_degree(name: &str, degree: f64) -> Self {
        let (gate, line, color, tone, base) = degree_to_gate_line(degree);
        let fixation = LineFixation::from_table(gate, line);
        HdPlanetData {
            name: name.to_string(),
            degree,
            gate,
            line,
            color,
            tone,
            base,
            fixation,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HumanDesignResult {
    pub chart_type: String,
    pub profile: String,
    pub authority: String,
    pub defined_centers: Vec<HdCenter>,
    pub undefined_centers: Vec<HdCenter>,
    #[serde(serialize_with = "sorted_serde::map")]
    pub personality: HashMap<String, HdPlanetData>,
    #[serde(serialize_with = "sorted_serde::map")]
    pub design: HashMap<String, HdPlanetData>,
    pub active_gates: Vec<u8>,
    pub active_channels: Vec<(u8, u8)>,
    pub definition_type: String,
    pub strategy: String,
    pub not_self_theme: String,
    pub incarnation_cross: String,
    pub incarnation_cross_ko: String,
    pub quarter: ZodiacQuarter,
    pub dream_rave: crate::dream_rave::DreamRaveResult,
    pub phs_variables: crate::phs::PhsVariablesResult,
    /// Korean label of `authority`.
    #[serde(default)]
    pub authority_ko: String,
    /// Circuit classification of the defined channels.
    #[serde(default)]
    pub circuitry: circuitry::CircuitryResult,
    /// The feeling of living correctly, per type.
    #[serde(default)]
    pub signature: String,
    /// Name and center of each of `active_gates`, in the same order.
    #[serde(default)]
    pub gate_details: Vec<GateInfo>,
    /// Name, centers, energy type and circuit of each of `active_channels`, in the same order.
    #[serde(default)]
    pub channel_details: Vec<ChannelInfo>,
}

pub const GATE_SEQUENCE: [u8; 64] = [
    25, 17, 21, 51, 42, 3, // Aries
    27, 24, 2, 23, 8, 20, // Taurus
    16, 35, 45, 12, 15, 52, // Gemini
    39, 53, 62, 56, 31, 33, // Cancer
    7, 4, 29, 59, 40, 64, // Leo
    47, 6, 46, 18, 48, 57, // Virgo+Libra
    32, 50, 28, 44, 1, 43, // Libra+Scorpio
    14, 34, 9, 5, 26, 11, // Scorpio+Sag
    10, 58, 38, 54, 61, 60, // Cap
    41, 19, 13, 49, 30, 55, // Aquarius
    37, 63, 22, 36, // Pisces
];

pub const HD_START_DEGREE: f64 = 358.25;

pub const CHANNELS: [(u8, u8); 36] = [
    (1, 8),
    (2, 14),
    (3, 60),
    (4, 63),
    (5, 15),
    (6, 59),
    (7, 31),
    (9, 52),
    (10, 20),
    (10, 34),
    (10, 57),
    (11, 56),
    (12, 22),
    (13, 33),
    (16, 48),
    (17, 62),
    (18, 58),
    (19, 49),
    (20, 34),
    (20, 57),
    (21, 45),
    (23, 43),
    (24, 61),
    (25, 51),
    (26, 44),
    (27, 50),
    (28, 38),
    (29, 46),
    (30, 41),
    (32, 54),
    (34, 57),
    (35, 36),
    (37, 40),
    (39, 55),
    (42, 53),
    (47, 64),
];

pub fn get_channel_centers(g1: u8, g2: u8) -> Option<(HdCenter, HdCenter)> {
    let pair = if g1 < g2 { (g1, g2) } else { (g2, g1) };
    match pair {
        (1, 8) => Some((HdCenter::SelfG, HdCenter::Throat)),
        (2, 14) => Some((HdCenter::SelfG, HdCenter::Sacral)),
        (3, 60) => Some((HdCenter::Sacral, HdCenter::Root)),
        (4, 63) => Some((HdCenter::Ajna, HdCenter::Head)),
        (5, 15) => Some((HdCenter::Sacral, HdCenter::SelfG)),
        (6, 59) => Some((HdCenter::SolarPlexus, HdCenter::Sacral)),
        (7, 31) => Some((HdCenter::SelfG, HdCenter::Throat)),
        (9, 52) => Some((HdCenter::Sacral, HdCenter::Root)),
        (10, 20) => Some((HdCenter::SelfG, HdCenter::Throat)),
        (10, 34) => Some((HdCenter::SelfG, HdCenter::Sacral)),
        (10, 57) => Some((HdCenter::SelfG, HdCenter::Spleen)),
        (11, 56) => Some((HdCenter::Ajna, HdCenter::Throat)),
        (12, 22) => Some((HdCenter::Throat, HdCenter::SolarPlexus)),
        (13, 33) => Some((HdCenter::SelfG, HdCenter::Throat)),
        (16, 48) => Some((HdCenter::Throat, HdCenter::Spleen)),
        (17, 62) => Some((HdCenter::Ajna, HdCenter::Throat)),
        (18, 58) => Some((HdCenter::Spleen, HdCenter::Root)),
        (19, 49) => Some((HdCenter::Root, HdCenter::SolarPlexus)),
        (20, 34) => Some((HdCenter::Throat, HdCenter::Sacral)),
        (20, 57) => Some((HdCenter::Throat, HdCenter::Spleen)),
        (21, 45) => Some((HdCenter::Heart, HdCenter::Throat)),
        (23, 43) => Some((HdCenter::Throat, HdCenter::Ajna)),
        (24, 61) => Some((HdCenter::Ajna, HdCenter::Head)),
        (25, 51) => Some((HdCenter::SelfG, HdCenter::Heart)),
        (26, 44) => Some((HdCenter::Heart, HdCenter::Spleen)),
        (27, 50) => Some((HdCenter::Sacral, HdCenter::Spleen)),
        (28, 38) => Some((HdCenter::Spleen, HdCenter::Root)),
        (29, 46) => Some((HdCenter::Sacral, HdCenter::SelfG)),
        (30, 41) => Some((HdCenter::SolarPlexus, HdCenter::Root)),
        (32, 54) => Some((HdCenter::Spleen, HdCenter::Root)),
        (34, 57) => Some((HdCenter::Sacral, HdCenter::Spleen)),
        (35, 36) => Some((HdCenter::Throat, HdCenter::SolarPlexus)),
        (37, 40) => Some((HdCenter::SolarPlexus, HdCenter::Heart)),
        (39, 55) => Some((HdCenter::Root, HdCenter::SolarPlexus)),
        (42, 53) => Some((HdCenter::Sacral, HdCenter::Root)),
        (47, 64) => Some((HdCenter::Ajna, HdCenter::Head)),
        _ => None,
    }
}

pub fn degree_to_gate_line(degree: f64) -> (u8, u8, u8, u8, u8) {
    let gate_size = 360.0 / 64.0;
    let line_size = gate_size / 6.0;
    let color_size = line_size / 6.0;
    let tone_size = color_size / 6.0;
    let base_size = tone_size / 5.0;

    let adjusted = (degree - HD_START_DEGREE + 360.0) % 360.0;
    let gate_idx = (adjusted / gate_size).floor() as usize;
    let rem_gate = adjusted % gate_size;

    let line = (rem_gate / line_size).floor() as u8 + 1;
    let rem_line = rem_gate % line_size;

    let color = (rem_line / color_size).floor() as u8 + 1;
    let rem_color = rem_line % color_size;

    let tone = (rem_color / tone_size).floor() as u8 + 1;
    let rem_tone = rem_color % tone_size;

    let base = (rem_tone / base_size).floor() as u8 + 1;

    let gate = GATE_SEQUENCE[gate_idx % 64];
    (gate, line, color, tone, base)
}

pub fn get_planet_positions(
    engine: &AstroEngine,
    datetime: DateTime<Utc>,
) -> Result<HashMap<String, HdPlanetData>, AstroError> {
    let mut results = HashMap::new();

    // 1. Sun & Earth
    // Flag: SEFLG_SWIEPH = 2, but get_sun_longitude uses FFI internally or we can use swe_calc_ut.
    // Let's use get_sun_longitude or swe_calc_ut.
    let sun_deg = engine.get_sun_longitude(datetime)?;
    results.insert("Sun".to_string(), HdPlanetData::from_degree("Sun", sun_deg));
    let earth_deg = (sun_deg + 180.0) % 360.0;
    results.insert(
        "Earth".to_string(),
        HdPlanetData::from_degree("Earth", earth_deg),
    );

    // 2. Nodes (True Node)
    // Planet id: 11 is SE_TRUE_NODE
    let nn_deg = engine.get_planet_position(datetime, 11, 2)?; // SEFLG_SWIEPH = 2
    results.insert(
        "N.Node".to_string(),
        HdPlanetData::from_degree("N.Node", nn_deg),
    );
    let sn_deg = (nn_deg + 180.0) % 360.0;
    results.insert(
        "S.Node".to_string(),
        HdPlanetData::from_degree("S.Node", sn_deg),
    );

    // 3. Remaining Planets
    let planets = vec![
        ("Moon", 1),
        ("Mercury", 2),
        ("Venus", 3),
        ("Mars", 4),
        ("Jupiter", 5),
        ("Saturn", 6),
        ("Uranus", 7),
        ("Neptune", 8),
        ("Pluto", 9),
        ("Chiron", 15),
    ];

    for (name, planet_id) in planets {
        let pos = match engine.get_planet_position(datetime, planet_id, 2) {
            Ok(p) => p,
            Err(_) if planet_id == 15 => continue, // Skip Chiron if asteroid ephemeris is missing to avoid fake Gate 41 activation
            Err(e) => return Err(e),
        };
        results.insert(name.to_string(), HdPlanetData::from_degree(name, pos));
    }

    Ok(results)
}

pub fn get_defined_centers_and_channels(
    all_gates: &HashSet<u8>,
) -> (HashSet<HdCenter>, Vec<(u8, u8)>) {
    let mut defined_centers = HashSet::new();
    let mut active_channels = Vec::new();

    for &(g1, g2) in &CHANNELS {
        if all_gates.contains(&g1) && all_gates.contains(&g2) {
            if let Some((c1, c2)) = get_channel_centers(g1, g2) {
                defined_centers.insert(c1);
                defined_centers.insert(c2);
                active_channels.push((g1, g2));
            }
        }
    }

    (defined_centers, active_channels)
}

pub fn determine_defined_centers(active_channels: &[(u8, u8)]) -> HashSet<HdCenter> {
    let mut defined_centers = HashSet::new();
    for &(g1, g2) in active_channels {
        if let Some((c1, c2)) = get_channel_centers(g1, g2) {
            defined_centers.insert(c1);
            defined_centers.insert(c2);
        }
    }
    defined_centers
}

pub fn determine_type(defined_centers: &HashSet<HdCenter>, active_channels: &[(u8, u8)]) -> String {
    let has_sacral = defined_centers.contains(&HdCenter::Sacral);
    let has_throat = defined_centers.contains(&HdCenter::Throat);

    let motor_centers: HashSet<HdCenter> = [
        HdCenter::Sacral,
        HdCenter::Heart,
        HdCenter::SolarPlexus,
        HdCenter::Root,
    ]
    .iter()
    .cloned()
    .collect();

    let mut motor_to_throat = false;

    if has_throat {
        // Build graph of defined centers
        let mut adj = HashMap::new();
        for &center in &[
            HdCenter::Head,
            HdCenter::Ajna,
            HdCenter::Throat,
            HdCenter::SelfG,
            HdCenter::Heart,
            HdCenter::Sacral,
            HdCenter::Root,
            HdCenter::Spleen,
            HdCenter::SolarPlexus,
        ] {
            adj.insert(center, HashSet::new());
        }

        for &(g1, g2) in active_channels {
            if let Some((c1, c2)) = get_channel_centers(g1, g2) {
                adj.entry(c1).or_insert_with(HashSet::new).insert(c2);
                adj.entry(c2).or_insert_with(HashSet::new).insert(c1);
            }
        }

        // BFS to find if a motor center connects to Throat
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(HdCenter::Throat);

        while let Some(current) = queue.pop_front() {
            if !visited.contains(&current) {
                visited.insert(current);
                if motor_centers.contains(&current) {
                    motor_to_throat = true;
                    break;
                }
                if let Some(neighbors) = adj.get(&current) {
                    for &neigh in neighbors {
                        if !visited.contains(&neigh) {
                            queue.push_back(neigh);
                        }
                    }
                }
            }
        }
    }

    if defined_centers.is_empty() {
        "Reflector".to_string()
    } else if has_sacral && motor_to_throat {
        "Manifesting Generator".to_string()
    } else if has_sacral {
        "Generator".to_string()
    } else if motor_to_throat {
        "Manifestor".to_string()
    } else {
        "Projector".to_string()
    }
}

/// Inner authority. A Reflector (no defined center) uses the Lunar authority (28-day cycle).
///
/// The Mental/Outer authority of Projectors with only Head, Ajna and/or Throat defined is not
/// split further: the environmental and sounding-board variants are not derivable from the chart.
pub fn determine_authority(defined_centers: &HashSet<HdCenter>) -> String {
    if defined_centers.is_empty() {
        return "Lunar".to_string();
    }

    let priority = vec![
        (HdCenter::SolarPlexus, "Emotional"),
        (HdCenter::Sacral, "Sacral"),
        (HdCenter::Spleen, "Splenic"),
        (HdCenter::Heart, "Ego"),
        (HdCenter::SelfG, "Self-Projected"),
    ];

    for (center, authority) in priority {
        if defined_centers.contains(&center) {
            return authority.to_string();
        }
    }

    if defined_centers.contains(&HdCenter::Throat)
        || defined_centers.contains(&HdCenter::Ajna)
        || defined_centers.contains(&HdCenter::Head)
    {
        "Mental/Outer".to_string()
    } else {
        "None/Outer".to_string()
    }
}

/// Korean label of an authority string returned by [`determine_authority`].
pub fn authority_name_ko(authority: &str) -> &'static str {
    match authority {
        "Emotional" => "감정 권위",
        "Sacral" => "천골 권위",
        "Splenic" => "비장 권위",
        "Ego" => "에고 권위",
        "Self-Projected" => "자기 투사 권위",
        "Mental/Outer" => "정신/외부 권위",
        "Lunar" => "달 주기 권위",
        _ => "외부 권위",
    }
}

pub fn determine_strategy(chart_type: &str) -> String {
    match chart_type {
        "Manifestor" => "To Inform",
        "Generator" => "To Respond",
        "Manifesting Generator" => "To Respond",
        "Projector" => "To Wait for the Invitation",
        "Reflector" => "To Wait a Lunar Cycle",
        _ => "Unknown",
    }
    .to_string()
}

pub fn determine_not_self_theme(chart_type: &str) -> String {
    match chart_type {
        "Manifestor" => "Anger",
        "Generator" => "Frustration",
        "Manifesting Generator" => "Frustration / Anger",
        "Projector" => "Bitterness",
        "Reflector" => "Disappointment",
        _ => "Unknown",
    }
    .to_string()
}

/// The feeling of living correctly, per type.
pub fn determine_signature(chart_type: &str) -> String {
    match chart_type {
        "Manifestor" => "Peace",
        "Generator" | "Manifesting Generator" => "Satisfaction",
        "Projector" => "Success",
        "Reflector" => "Surprise",
        _ => "Unknown",
    }
    .to_string()
}

pub fn determine_definition_type(
    defined_centers: &HashSet<HdCenter>,
    active_channels: &[(u8, u8)],
) -> String {
    if defined_centers.is_empty() {
        return "No Definition".to_string();
    }

    let mut adj = HashMap::new();
    for &center in defined_centers {
        adj.insert(center, HashSet::new());
    }

    for &(g1, g2) in active_channels {
        if let Some((c1, c2)) = get_channel_centers(g1, g2) {
            if defined_centers.contains(&c1) && defined_centers.contains(&c2) {
                adj.entry(c1).or_insert_with(HashSet::new).insert(c2);
                adj.entry(c2).or_insert_with(HashSet::new).insert(c1);
            }
        }
    }

    let mut visited = HashSet::new();
    let mut components = 0;

    for &center in defined_centers {
        if !visited.contains(&center) {
            components += 1;
            let mut queue = VecDeque::new();
            queue.push_back(center);

            while let Some(current) = queue.pop_front() {
                if !visited.contains(&current) {
                    visited.insert(current);
                    if let Some(neighbors) = adj.get(&current) {
                        for &neigh in neighbors {
                            if !visited.contains(&neigh) {
                                queue.push_back(neigh);
                            }
                        }
                    }
                }
            }
        }
    }

    match components {
        1 => "Single Definition".to_string(),
        2 => "Split Definition".to_string(),
        3 => "Triple Split Definition".to_string(),
        4 => "Quadruple Split Definition".to_string(),
        _ => format!("{} Splits", components),
    }
}

pub fn determine_incarnation_cross(sun_gate: u8, profile: &str) -> (String, String) {
    let parts: Vec<&str> = profile.split('/').collect();
    if parts.len() == 2 {
        let p_line: u8 = parts[0].parse().unwrap_or(1);
        let angle = match p_line {
            1..=4 => "Right Angle",
            5 | 6 => "Left Angle",
            _ => "Right Angle",
        };
        let final_angle = if p_line == 4 && parts[1] == "1" {
            "Juxtaposition"
        } else {
            angle
        };
        let cross_name = db::get_incarnation_cross_name(sun_gate, final_angle);
        let cross_name_ko = db::get_incarnation_cross_name_ko(sun_gate, final_angle);
        (cross_name, cross_name_ko)
    } else {
        let msg = format!("Unknown Cross of Gate {}", sun_gate);
        (msg.clone(), msg)
    }
}

// (determine_incarnation_quarter was replaced by ZodiacQuarter::from_gate)

pub fn calculate_human_design(
    engine: &AstroEngine,
    birth_time: DateTime<Utc>,
) -> Result<HumanDesignResult, HdError> {
    // 1. Personality Positions
    let mut personality = get_planet_positions(engine, birth_time)?;

    // 2. Design Date Calculation
    // Design time is when the Sun was exactly 88 degrees prior to its birth position.
    let p_sun = personality.get("Sun").unwrap();
    let target_design_deg = (p_sun.degree - 88.0 + 360.0) % 360.0;

    // Use AstroEngine's find_time_for_longitude starting approx 88 days before birth
    use chrono::Duration;
    let approx_design_time = birth_time - Duration::days(88);
    let design_time = engine.find_time_for_longitude(approx_design_time, target_design_deg)?;

    // Calculate Design Positions
    let mut design = get_planet_positions(engine, design_time)?;
    apply_line_fixing(&mut personality, &mut design);

    // 3. Collect active gates
    let mut all_gates = HashSet::new();
    for p in personality.values() {
        all_gates.insert(p.gate);
    }
    for p in design.values() {
        all_gates.insert(p.gate);
    }

    // 4. Calculate centers and channels
    let (defined_set, active_channels) = get_defined_centers_and_channels(&all_gates);

    let mut defined_centers: Vec<HdCenter> = defined_set.iter().cloned().collect();
    defined_centers.sort_by_key(|c| *c as u8);

    let mut undefined_centers: Vec<HdCenter> = [
        HdCenter::Head,
        HdCenter::Ajna,
        HdCenter::Throat,
        HdCenter::SelfG,
        HdCenter::Heart,
        HdCenter::Sacral,
        HdCenter::Root,
        HdCenter::Spleen,
        HdCenter::SolarPlexus,
    ]
    .iter()
    .filter(|c| !defined_set.contains(c))
    .cloned()
    .collect();
    undefined_centers.sort_by_key(|c| *c as u8);

    // 5. Profile
    let p_sun = personality.get("Sun").unwrap();
    let p_sun_line = p_sun.line;
    let p_sun_gate = p_sun.gate;
    let d_sun_line = design.get("Sun").unwrap().line;
    let profile = format!("{}/{}", p_sun_line, d_sun_line);

    // 6. Type and Authority
    let chart_type = determine_type(&defined_set, &active_channels);
    let authority = determine_authority(&defined_set);
    let authority_ko = authority_name_ko(&authority).to_string();
    let circuitry = analyze_circuitry(&active_channels);
    let strategy = determine_strategy(&chart_type);
    let not_self_theme = determine_not_self_theme(&chart_type);
    let definition_type = determine_definition_type(&defined_set, &active_channels);
    let signature = determine_signature(&chart_type);
    let (incarnation_cross, incarnation_cross_ko) =
        determine_incarnation_cross(p_sun_gate, &profile);
    let quarter = ZodiacQuarter::from_gate(p_sun_gate);

    let active_gates: Vec<u8> = all_gates.into_iter().collect();
    let mut active_gates = active_gates;
    active_gates.sort();

    let dream_rave_res = dream_rave::calculate_dream_rave(&personality, &design);
    let phs_variables = phs::calculate_phs(
        design.get("Sun").unwrap(),
        design.get("N.Node").unwrap(),
        personality.get("Sun").unwrap(),
        personality.get("N.Node").unwrap(),
    );

    let gate_details: Vec<GateInfo> = active_gates.iter().filter_map(|&g| gate_info(g)).collect();
    let channel_details: Vec<ChannelInfo> = active_channels
        .iter()
        .filter_map(|&(a, b)| channel_info(a, b))
        .collect();

    Ok(HumanDesignResult {
        chart_type,
        profile,
        authority,
        defined_centers,
        undefined_centers,
        personality,
        design,
        active_gates,
        active_channels,
        definition_type,
        strategy,
        not_self_theme: not_self_theme.to_string(),
        incarnation_cross,
        incarnation_cross_ko,
        quarter,
        dream_rave: dream_rave_res,
        phs_variables,
        authority_ko,
        circuitry,
        signature,
        gate_details,
        channel_details,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_degree_to_gate_line() {
        // Gate 25 starts at 358.25. Line 1 spans 358.25 to 359.1875.
        let (gate, line, _, _, _) = degree_to_gate_line(358.5);
        assert_eq!(gate, 25);
        assert_eq!(line, 1);

        let (gate, line, _, _, _) = degree_to_gate_line(359.25);
        assert_eq!(gate, 25);
        assert_eq!(line, 2);
    }

    #[test]
    fn test_calculate_human_design_basic() {
        let engine = AstroEngine::new();
        // May 15, 1990 at 10:00 AM UTC
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 10, 0, 0).unwrap();
        let result = calculate_human_design(&engine, birth).unwrap();

        assert!(!result.profile.is_empty());
        assert!(!result.chart_type.is_empty());
        assert!(!result.authority.is_empty());
        assert!(!result.personality.is_empty());
        assert!(!result.design.is_empty());
    }

    // ---------------------------------------------------------------------------------------
    // Regression tests against independently written reference tables.
    // The tables below are deliberately NOT derived from the crate's own constants so that a
    // wrong edit to the gate wheel, the channel map or the type rules is caught.
    // ---------------------------------------------------------------------------------------

    /// Rave Mandala: gate order starting at 2deg00' Aquarius (302 degrees), 5.625 degrees each.
    const REF_WHEEL: [u8; 64] = [
        41, 19, 13, 49, 30, 55, 37, 63, 22, 36, 25, 17, 21, 51, 42, 3, 27, 24, 2, 23, 8, 20, 16,
        35, 45, 12, 15, 52, 39, 53, 62, 56, 31, 33, 7, 4, 29, 59, 40, 64, 47, 6, 46, 18, 48, 57,
        32, 50, 28, 44, 1, 43, 14, 34, 9, 5, 26, 11, 10, 58, 38, 54, 61, 60,
    ];

    const REF_CENTERS: [(HdCenter, &[u8]); 9] = [
        (HdCenter::Head, &[64, 61, 63]),
        (HdCenter::Ajna, &[47, 24, 4, 17, 43, 11]),
        (
            HdCenter::Throat,
            &[62, 23, 56, 35, 12, 45, 33, 8, 31, 20, 16],
        ),
        (HdCenter::SelfG, &[1, 13, 25, 46, 2, 15, 10, 7]),
        (HdCenter::Heart, &[21, 40, 26, 51]),
        (HdCenter::Spleen, &[48, 57, 44, 50, 32, 28, 18]),
        (HdCenter::SolarPlexus, &[36, 22, 37, 6, 49, 55, 30]),
        (HdCenter::Sacral, &[5, 14, 29, 59, 9, 3, 42, 27, 34]),
        (HdCenter::Root, &[53, 60, 52, 19, 39, 41, 58, 38, 54]),
    ];

    const REF_CHANNELS: [(u8, u8); 36] = [
        (1, 8),
        (2, 14),
        (3, 60),
        (4, 63),
        (5, 15),
        (6, 59),
        (7, 31),
        (9, 52),
        (10, 20),
        (10, 34),
        (10, 57),
        (11, 56),
        (12, 22),
        (13, 33),
        (16, 48),
        (17, 62),
        (18, 58),
        (19, 49),
        (20, 34),
        (20, 57),
        (21, 45),
        (23, 43),
        (24, 61),
        (25, 51),
        (26, 44),
        (27, 50),
        (28, 38),
        (29, 46),
        (30, 41),
        (32, 54),
        (34, 57),
        (35, 36),
        (37, 40),
        (39, 55),
        (42, 53),
        (47, 64),
    ];

    fn ref_center(gate: u8) -> HdCenter {
        REF_CENTERS
            .iter()
            .find(|(_, gates)| gates.contains(&gate))
            .map(|(c, _)| *c)
            .expect("every gate belongs to a center")
    }

    #[test]
    fn gate_wheel_matches_reference_for_every_gate_and_line() {
        for (i, &gate) in REF_WHEEL.iter().enumerate() {
            let start = (302.0 + 5.625 * i as f64) % 360.0;
            for line in 0..6u8 {
                let deg = (start + 0.9375 * f64::from(line) + 0.01) % 360.0;
                let (g, l, ..) = degree_to_gate_line(deg);
                assert_eq!((g, l), (gate, line + 1), "longitude {deg}");
            }
            // The very end of the gate still belongs to line 6 of the same gate.
            let (g, l, ..) = degree_to_gate_line((start + 5.624) % 360.0);
            assert_eq!((g, l), (gate, 6), "end of gate {gate}");
        }
    }

    #[test]
    fn channel_map_has_exactly_the_36_channels_with_correct_centers() {
        for &(a, b) in &REF_CHANNELS {
            let (c1, c2) = get_channel_centers(a, b).unwrap_or_else(|| panic!("{a}-{b} missing"));
            let mut got = [c1, c2];
            let mut want = [ref_center(a), ref_center(b)];
            got.sort();
            want.sort();
            assert_eq!(got, want, "centers of channel {a}-{b}");
            // Order of the two gates must not matter.
            assert_eq!(get_channel_centers(b, a), get_channel_centers(a, b));
        }
        let mut extra = 0;
        for a in 1..=64u8 {
            for b in (a + 1)..=64u8 {
                if get_channel_centers(a, b).is_some() && !REF_CHANNELS.contains(&(a, b)) {
                    extra += 1;
                }
            }
        }
        assert_eq!(extra, 0, "no channel outside the 36 standard ones");
        assert_eq!(CHANNELS.len(), 36);
    }

    fn analyse(gates: &[u8]) -> (String, String, String, HashSet<HdCenter>) {
        let all: HashSet<u8> = gates.iter().copied().collect();
        let (centers, channels) = get_defined_centers_and_channels(&all);
        (
            determine_type(&centers, &channels),
            determine_authority(&centers),
            determine_definition_type(&centers, &channels),
            centers,
        )
    }

    #[test]
    fn type_authority_and_definition_follow_the_standard_rules() {
        // (activated gates, type, authority, definition)
        let cases: [(&[u8], &str, &str, &str); 10] = [
            (&[], "Reflector", "Lunar", "No Definition"),
            // Sacral-G only: a Generator; the Sacral is the authority.
            (&[5, 15], "Generator", "Sacral", "Single Definition"),
            // Sacral-Throat (20-34): Sacral motor reaches the Throat -> Manifesting Generator.
            (
                &[20, 34],
                "Manifesting Generator",
                "Sacral",
                "Single Definition",
            ),
            // Solar Plexus-Throat (35-36), Sacral undefined: motor to Throat -> Manifestor.
            (&[35, 36], "Manifestor", "Emotional", "Single Definition"),
            // Heart-Throat (21-45): Manifestor with ego authority.
            (&[21, 45], "Manifestor", "Ego", "Single Definition"),
            // Head-Ajna only: no motor, no Sacral -> Projector.
            (&[64, 47], "Projector", "Mental/Outer", "Single Definition"),
            // Spleen-Throat (16-48) has no motor -> Projector with splenic authority.
            (&[16, 48], "Projector", "Splenic", "Single Definition"),
            // G-Throat (7-31): Projector with self-projected authority.
            (&[7, 31], "Projector", "Self-Projected", "Single Definition"),
            // Solar Plexus outranks Sacral (6-59 connects both).
            (&[6, 59], "Generator", "Emotional", "Single Definition"),
            // Two disconnected groups -> split definition.
            (
                &[64, 47, 16, 48],
                "Projector",
                "Splenic",
                "Split Definition",
            ),
        ];
        for (gates, ty, auth, def) in cases {
            let (t, a, d, _) = analyse(gates);
            assert_eq!(
                (t.as_str(), a.as_str(), d.as_str()),
                (ty, auth, def),
                "gates {gates:?}"
            );
        }
    }

    #[test]
    fn motor_must_reach_the_throat_through_defined_channels() {
        // Root-Sacral (9-52) and Throat-Spleen (16-48) are not connected to each other.
        let (t, ..) = analyse(&[9, 52, 16, 48]);
        assert_eq!(t, "Generator");
        // Adding Spleen-Sacral (27-50) links the Sacral motor to the Throat.
        let (t, ..) = analyse(&[9, 52, 16, 48, 27, 50]);
        assert_eq!(t, "Manifesting Generator");
    }

    #[test]
    fn strategy_and_not_self_theme_cover_every_type() {
        for ty in [
            "Manifestor",
            "Generator",
            "Manifesting Generator",
            "Projector",
            "Reflector",
        ] {
            assert_ne!(determine_strategy(ty), "Unknown", "{ty}");
            assert_ne!(determine_not_self_theme(ty), "Unknown", "{ty}");
            assert_ne!(determine_signature(ty), "Unknown", "{ty}");
        }
    }

    /// Golden chart cross-checked against an independent implementation on swisseph
    /// (1990-05-15 01:30 UTC): personality Sun 23.6, design Sun 30.2, profile 6/2.
    /// Chiron activates gate 39 on both sides (personality 39.4, design 39.2),
    /// matching the gates JPL Horizons' Chiron longitudes map to.
    #[test]
    fn golden_chart_1990_05_15() {
        let engine = AstroEngine::new();
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
        let r = calculate_human_design(&engine, birth).unwrap();

        assert_eq!(r.chart_type, "Projector");
        assert_eq!(r.profile, "6/2");
        assert_eq!(r.authority, "Emotional");
        assert_eq!(r.definition_type, "Split Definition");

        let p_sun = &r.personality["Sun"];
        let d_sun = &r.design["Sun"];
        assert_eq!((p_sun.gate, p_sun.line), (23, 6));
        assert_eq!((d_sun.gate, d_sun.line), (30, 2));

        let mut gates: Vec<u8> = r.active_gates.to_vec();
        gates.sort_unstable();
        assert_eq!(
            gates,
            vec![1, 7, 13, 15, 19, 21, 22, 23, 24, 29, 30, 32, 33, 38, 39, 41, 43, 52, 54, 58, 61]
        );

        let p_chiron = &r.personality["Chiron"];
        let d_chiron = &r.design["Chiron"];
        assert_eq!((p_chiron.gate, p_chiron.line), (39, 4));
        assert_eq!((d_chiron.gate, d_chiron.line), (39, 2));
        let mut channels = r.active_channels.clone();
        channels.sort_unstable();
        assert_eq!(
            channels,
            vec![(13, 33), (23, 43), (24, 61), (30, 41), (32, 54)]
        );
    }

    #[test]
    fn design_time_is_88_degrees_of_solar_arc_before_birth() {
        let engine = AstroEngine::new();
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
        let r = calculate_human_design(&engine, birth).unwrap();
        let p = r.personality["Sun"].degree;
        let d = r.design["Sun"].degree;
        let arc = (p - d + 360.0) % 360.0;
        assert!((arc - 88.0).abs() < 1e-3, "solar arc was {arc}");
    }

    #[test]
    fn golden_chart_circuitry() {
        let engine = AstroEngine::new();
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
        let r = calculate_human_design(&engine, birth).unwrap();
        let c = &r.circuitry;

        // Channels 13-33, 23-43, 24-61, 30-41, 32-54.
        assert_eq!(c.channels.len(), r.active_channels.len());
        let group_of = |ch: (u8, u8)| c.channels.iter().find(|x| x.channel == ch).unwrap().group;
        assert_eq!(group_of((13, 33)), CircuitGroup::Sensing);
        assert_eq!(group_of((30, 41)), CircuitGroup::Sensing);
        assert_eq!(group_of((23, 43)), CircuitGroup::Knowing);
        assert_eq!(group_of((24, 61)), CircuitGroup::Knowing);
        assert_eq!(group_of((32, 54)), CircuitGroup::Ego);
        assert_eq!(c.circuit_counts[&Circuit::Collective], 2);
        assert_eq!(c.circuit_counts[&Circuit::Individual], 2);
        assert_eq!(c.circuit_counts[&Circuit::Tribal], 1);
        assert_eq!(c.dominant_circuit, None);
        assert_eq!(r.authority_ko, "감정 권위");
    }

    /// 2000-02-23 16:00 UTC has no defined center at all: a Reflector.
    #[test]
    fn reflector_chart_gets_lunar_authority() {
        let engine = AstroEngine::new();
        let birth = Utc.with_ymd_and_hms(2000, 2, 23, 16, 0, 0).unwrap();
        let r = calculate_human_design(&engine, birth).unwrap();
        assert_eq!(r.chart_type, "Reflector");
        assert!(r.defined_centers.is_empty());
        assert_eq!(r.authority, "Lunar");
        assert_eq!(r.authority_ko, authority_name_ko("Lunar"));
        assert!(r.circuitry.channels.is_empty());
        assert_eq!(r.circuitry.dominant_circuit, None);
    }

    #[test]
    fn non_reflector_authorities_are_unchanged() {
        for (gates, auth) in [
            (&[35u8, 36][..], "Emotional"),
            (&[5, 15], "Sacral"),
            (&[16, 48], "Splenic"),
            (&[21, 45], "Ego"),
            (&[7, 31], "Self-Projected"),
            (&[64, 47], "Mental/Outer"),
        ] {
            assert_eq!(analyse(gates).1, auth, "gates {gates:?}");
            assert_ne!(authority_name_ko(auth), "");
        }
    }

    #[test]
    fn line_fixation_is_surfaced_from_the_table() {
        let engine = AstroEngine::new();
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
        let r = calculate_human_design(&engine, birth).unwrap();
        for p in r.personality.values().chain(r.design.values()) {
            let want = db::get_line_fixation(p.gate, p.line);
            match &p.fixation {
                Some(f) => {
                    assert_eq!(f.exaltation_planets, want.exaltation_planets);
                    assert_eq!(f.detriment_planet.as_deref(), want.detriment_planet);
                }
                None => {
                    assert!(want.exaltation_planets.is_empty() && want.detriment_planet.is_none())
                }
            }
        }
    }

    #[test]
    fn old_json_without_new_fields_still_deserializes() {
        let engine = AstroEngine::new();
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
        let r = calculate_human_design(&engine, birth).unwrap();
        let mut v = serde_json::to_value(&r).unwrap();
        let o = v.as_object_mut().unwrap();
        o.remove("circuitry");
        o.remove("authority_ko");
        o.remove("signature");
        o.remove("gate_details");
        o.remove("channel_details");
        let back: HumanDesignResult = serde_json::from_value(v).unwrap();
        assert!(back.circuitry.channels.is_empty());
        assert!(back.signature.is_empty());
        assert!(back.gate_details.is_empty() && back.channel_details.is_empty());
        assert_eq!(back.authority, r.authority);
    }
}
