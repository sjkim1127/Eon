use chrono::{TimeZone, Utc};
use eon_human_design::dream_rave::{calculate_dream_rave, DreamCenter};
use eon_human_design::penta::calculate_penta;
use eon_human_design::{calculate_human_design, HdPlanetData};
use std::collections::HashMap;

fn chart_at(y: i32, m: u32, d: u32, h: u32, min: u32) -> eon_human_design::HumanDesignResult {
    let dt = Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap();
    let engine = eon_astro::AstroEngine::new();
    calculate_human_design(&engine, dt).unwrap()
}

fn gate_map(gates: &[u8]) -> HashMap<String, HdPlanetData> {
    gates
        .iter()
        .enumerate()
        .map(|(i, &gate)| {
            (
                format!("P{i}"),
                HdPlanetData {
                    name: format!("P{i}"),
                    degree: 0.0,
                    gate,
                    line: 1,
                    color: 1,
                    tone: 1,
                    base: 1,
                    fixation: None,
                },
            )
        })
        .collect()
}

#[test]
fn dream_rave_detects_all_15_canonical_gates_and_6_channels() {
    let all_15 = [
        1, 8, 20, 57, 62, // Light Field
        19, 28, 38, 42, 53, // Demon Realm
        5, 12, 15, 27, 50, // Earth Plane
    ];
    let res = calculate_dream_rave(&gate_map(&all_15), &HashMap::new());
    assert_eq!(res.active_gates.len(), 15);
    assert_eq!(res.active_channels.len(), 6);
    for ch in [(1, 8), (20, 57), (28, 38), (42, 53), (5, 15), (27, 50)] {
        assert!(res.active_channels.contains(&ch), "missing {ch:?}");
    }
    assert!(res.defined_centers.contains(&DreamCenter::LightField));
    assert!(res.defined_centers.contains(&DreamCenter::DemonRealm));
    assert!(res.defined_centers.contains(&DreamCenter::EarthPlane));

    // Non-DreamRave gates (including old bogus 60, 58, 2) must not activate.
    let bogus = calculate_dream_rave(&gate_map(&[60, 58, 2, 64]), &HashMap::new());
    assert!(bogus.active_gates.is_empty());
    assert!(bogus.active_channels.is_empty());
    assert!(bogus.defined_centers.is_empty());
}

#[test]
fn dream_rave_maps_each_channel_to_its_realm() {
    let light = calculate_dream_rave(&gate_map(&[1]), &gate_map(&[8]));
    assert_eq!(light.active_channels, vec![(1, 8)]);
    assert_eq!(
        light.defined_centers.into_iter().collect::<Vec<_>>(),
        vec![DreamCenter::LightField]
    );

    let demon = calculate_dream_rave(&gate_map(&[28]), &gate_map(&[38]));
    assert_eq!(demon.active_channels, vec![(28, 38)]);
    assert_eq!(
        demon.defined_centers.into_iter().collect::<Vec<_>>(),
        vec![DreamCenter::DemonRealm]
    );

    let earth = calculate_dream_rave(&gate_map(&[5]), &gate_map(&[15]));
    assert_eq!(earth.active_channels, vec![(5, 15)]);
    assert_eq!(
        earth.defined_centers.into_iter().collect::<Vec<_>>(),
        vec![DreamCenter::EarthPlane]
    );
}

#[test]
fn penta_and_connection_chart_are_deterministic() {
    let c1 = chart_at(1990, 5, 15, 1, 30);
    let c2 = chart_at(1992, 8, 20, 14, 0);
    let c3 = chart_at(1988, 12, 3, 6, 45);

    let p1 = calculate_penta(&[c1.clone(), c2.clone(), c3.clone()]);
    let p2 = calculate_penta(&[c1.clone(), c2.clone(), c3.clone()]);
    assert_eq!(p1, p2);
    assert_eq!(p1.participants, 3);
    assert_eq!(p1.channels.len(), 6);

    let conn = eon_human_design::connection::calculate_connection_chart(&c1, &c2);
    assert_eq!(
        conn,
        eon_human_design::connection::calculate_connection_chart(&c1, &c2)
    );
    let _ = conn.electromagnetic_channels.len()
        + conn.dominance_channels.len()
        + conn.compromise_channels.len()
        + conn.companionship_channels.len();
}

/// Birth 1880-05-15 10:30 in Seoul (local mean time +08:27:52, so 02:02:08 UT),
/// before the Pluto series window on both sides. Design instant from
/// astronomy-engine 2.1.19 (1880-02-15 20:19:53 UT), Pluto longitudes from JPL
/// Horizons, gates and lines read off the wheel by hand.
#[test]
fn pluto_is_activated_before_1885() {
    let birth = Utc.with_ymd_and_hms(1880, 5, 15, 2, 2, 8).unwrap();
    let chart = calculate_human_design(&eon_astro::AstroEngine::new(), birth).unwrap();
    for (side, longitude, gate, line) in [
        (&chart.personality, 56.83024, 8, 3),
        (&chart.design, 55.46211, 8, 2),
    ] {
        let pluto = &side["Pluto"];
        assert_eq!((pluto.gate, pluto.line), (gate, line), "{pluto:?}");
        assert!(
            (pluto.degree - longitude).abs() < 30.0 / 3600.0,
            "{pluto:?}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Line fixing, signature and names. Expected values come from the reference vectors: the line
// table of gbevin/GatesOfHumanity, states cross-checked with it and SharpAstrology 1.2.0, and
// chart activations from a JPL DE440s position oracle. None of them comes from Eon output.
// ---------------------------------------------------------------------------------------------

mod line_fixing {
    use chrono::{TimeZone, Utc};
    use eon_human_design::db::get_line_fixation;
    use eon_human_design::{
        apply_line_fixing, calculate_human_design, determine_not_self_theme, determine_signature,
        harmonic_gates, ActivationSide, FixingSource, FixingState, HdPlanetData, HumanDesignResult,
    };
    use std::collections::HashMap;

    type Side = HashMap<String, HdPlanetData>;

    fn table(gate: u8, line: u8) -> (Vec<&'static str>, Option<&'static str>) {
        let e = get_line_fixation(gate, line);
        assert_eq!((e.gate, e.line), (gate, line));
        (e.exaltation_planets.to_vec(), e.detriment_planet)
    }

    #[test]
    fn table_lookups() {
        assert_eq!(table(1, 1), (vec!["Moon"], Some("Uranus")));
        assert_eq!(table(11, 4), (vec!["Moon", "Venus"], Some("Sun")));
        assert_eq!(table(25, 4), (vec!["Venus", "Jupiter"], None));
        assert_eq!(table(54, 4), (vec![], None));
        assert_eq!(table(32, 3), (vec!["Mercury"], Some("Jupiter")));
        assert_eq!(table(63, 6), (vec!["Jupiter"], Some("Pluto")));
        assert_eq!(table(55, 5), (vec!["Uranus"], Some("Sun")));
        assert_eq!(table(54, 2), (vec!["Saturn"], Some("Mars")));
        for (g, l) in [(0, 1), (65, 1), (1, 7), (1, 0)] {
            assert_eq!(table(g, l), (vec![], None), "{g}.{l}");
        }
    }

    #[test]
    fn table_totals_and_canonical_serialization() {
        let (mut ex, mut det) = (0, 0);
        let mut text = String::new();
        for gate in 1..=64u8 {
            for line in 1..=6u8 {
                let (e, d) = table(gate, line);
                ex += e.len();
                det += usize::from(d.is_some());
                text.push_str(&format!(
                    "{gate}\t{line}\t{}\t{}\n",
                    e.join(","),
                    d.unwrap_or("")
                ));
            }
        }
        assert_eq!((ex, det), (383, 377));
        assert_eq!(text.len(), 6551);
        let fnv = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        assert_eq!(fnv, 0x3e5a_9064_c84d_5ceb);
    }

    #[test]
    fn published_table_rows() {
        for (gate, line, planet) in [
            (49, 2, "Pluto"),
            (21, 2, "Neptune"),
            (21, 5, "Pluto"),
            (25, 3, "Pluto"),
            (51, 6, "Pluto"),
        ] {
            assert_eq!(table(gate, line).1, Some(planet), "{gate}.{line}");
        }
        for (gate, line, planet) in [
            (21, 3, "Neptune"),
            (21, 6, "Pluto"),
            (36, 3, "Pluto"),
            (36, 4, "Pluto"),
            (36, 5, "Pluto"),
            (51, 1, "Pluto"),
        ] {
            assert!(table(gate, line).0.contains(&planet), "{gate}.{line}");
        }
    }

    #[test]
    fn harmonic_gates_of_a_gate() {
        for (gate, want) in [
            (1, &[8][..]),
            (10, &[20, 34, 57]),
            (20, &[10, 34, 57]),
            (34, &[10, 20, 57]),
            (39, &[55]),
            (57, &[10, 20, 34]),
        ] {
            assert_eq!(
                harmonic_gates(gate).collect::<Vec<_>>(),
                want,
                "gate {gate}"
            );
        }
    }

    fn activation(name: &str, gate_line: &str) -> (String, HdPlanetData) {
        let (g, l) = gate_line.split_once('.').expect("gate.line");
        let data = HdPlanetData {
            name: name.to_string(),
            degree: 0.0,
            gate: g.parse().unwrap(),
            line: l.parse().unwrap(),
            color: 1,
            tone: 1,
            base: 1,
            fixation: None,
        };
        (name.to_string(), data)
    }

    fn side_name(side: ActivationSide) -> &'static str {
        match side {
            ActivationSide::Personality => "P",
            ActivationSide::Design => "D",
        }
    }

    fn state_letter(state: FixingState) -> &'static str {
        match state {
            FixingState::Exalted => "E",
            FixingState::Detriment => "D",
            FixingState::Juxtaposed => "J",
        }
    }

    /// Every activation with a state, as "P Pluto 43.2 E", sorted.
    fn states(personality: &Side, design: &Side) -> Vec<String> {
        let mut out = Vec::new();
        for (side, map) in [("P", personality), ("D", design)] {
            for (name, p) in map {
                if let Some(state) = p.fixation.as_ref().and_then(|f| f.state) {
                    out.push(format!(
                        "{side} {name} {}.{} {}",
                        p.gate,
                        p.line,
                        state_letter(state)
                    ));
                }
            }
        }
        out.sort();
        out
    }

    fn sorted(list: &str) -> Vec<String> {
        let mut out: Vec<String> = list
            .split("; ")
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        out.sort();
        out
    }

    #[test]
    fn synthetic_cases() {
        let cases = [
            ("S1", "P Pluto 43.2", "P Pluto 43.2 E"),
            ("S2", "P Venus 39.5; D Sun 55.2", "D Sun 55.2 E"),
            (
                "S3",
                "P Sun 16.3; P Moon 16.4; P Mars 16.1",
                "P Sun 16.3 J; P Moon 16.4 D",
            ),
            (
                "S4",
                "P Sun 16.3; P Venus 16.4; P Mars 16.1",
                "P Sun 16.3 D; P Venus 16.4 D",
            ),
            (
                "S5",
                "P Mars 34.2; D Sun 10.1; D Moon 57.3; D Venus 20.4",
                "P Mars 34.2 J; D Sun 10.1 J",
            ),
            ("S6", "P Saturn 11.4; D Venus 56.2", "P Saturn 11.4 E"),
            (
                "S7",
                "P Moon 11.4; D Sun 56.6",
                "P Moon 11.4 J; D Sun 56.6 E",
            ),
            ("S8", "P Sun 54.4", ""),
            ("S9", "P Venus 40.1; D Sun 55.2", ""),
            ("S10", "P Chiron 39.5; D Sun 55.2", ""),
            ("S11", "P Venus 39.5; D Chiron 55.2", "D Chiron 55.2 E"),
            ("S12", "P N.Node 39.5; D Sun 55.2", ""),
            ("S13", "P Venus 39.5; D N.Node 55.2", "D N.Node 55.2 E"),
        ];
        for (id, input, expected) in cases {
            let (mut personality, mut design) = (Side::new(), Side::new());
            for item in input.split("; ") {
                let parts: Vec<&str> = item.split(' ').collect();
                let (name, data) = activation(parts[1], parts[2]);
                let side = if parts[0] == "P" {
                    &mut personality
                } else {
                    &mut design
                };
                side.insert(name, data);
            }
            apply_line_fixing(&mut personality, &mut design);
            assert_eq!(states(&personality, &design), sorted(expected), "{id}");
        }
    }

    /// Fixers are listed Personality first, then Design, each side in body order.
    #[test]
    fn fixers_are_ordered_by_side_then_body() {
        let mut personality: Side = [
            activation("Pluto", "43.2"),
            activation("Chiron", "43.1"),
            activation("Sun", "23.1"),
        ]
        .into_iter()
        .collect();
        let mut design: Side = [activation("Pluto", "23.3")].into_iter().collect();
        apply_line_fixing(&mut personality, &mut design);
        let fix = personality["Pluto"].fixation.clone().expect("fixation");
        let source = |side, gate, line| FixingSource {
            side,
            planet: "Pluto".to_string(),
            gate,
            line,
        };
        assert_eq!(
            fix.exalted_by,
            vec![
                source(ActivationSide::Personality, 43, 2),
                source(ActivationSide::Design, 23, 3)
            ]
        );
    }

    const STANDARD_BODIES: [&str; 13] = [
        "Sun", "Earth", "N.Node", "S.Node", "Moon", "Mercury", "Venus", "Mars", "Jupiter",
        "Saturn", "Uranus", "Neptune", "Pluto",
    ];

    struct Chart {
        birth: (i32, u32, u32, u32, u32),
        /// Gate.line of the standard bodies, in `STANDARD_BODIES` order.
        personality: &'static str,
        design: &'static str,
        /// "side body gate.line state: exalted-by | detriment-by" per fixed line.
        fixed: &'static [&'static str],
    }

    fn fixer_text(fixers: &[FixingSource]) -> String {
        fixers
            .iter()
            .map(|f| format!("{} {} {}.{}", side_name(f.side), f.planet, f.gate, f.line))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn check(chart: &Chart) -> HumanDesignResult {
        let (y, m, d, h, min) = chart.birth;
        let birth = Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap();
        let r = calculate_human_design(&eon_astro::AstroEngine::new(), birth).unwrap();

        let mut got = Vec::new();
        for (side, map, want) in [
            ("P", &r.personality, chart.personality),
            ("D", &r.design, chart.design),
        ] {
            let want: Vec<&str> = want.split(' ').collect();
            for (body, gate_line) in STANDARD_BODIES.iter().zip(want) {
                let p = &map[*body];
                assert_eq!(format!("{}.{}", p.gate, p.line), gate_line, "{side} {body}");
                let Some(fix) = &p.fixation else { continue };
                match fix.state {
                    Some(state) => got.push(format!(
                        "{side} {body} {gate_line} {}: {} | {}",
                        state_letter(state),
                        fixer_text(&fix.exalted_by),
                        fixer_text(&fix.detriment_by)
                    )),
                    None => assert!(fix.exalted_by.is_empty() && fix.detriment_by.is_empty()),
                }
            }
        }
        let mut want: Vec<String> = chart.fixed.iter().map(|s| s.to_string()).collect();
        got.sort();
        want.sort();
        assert_eq!(got, want);
        r
    }

    fn assert_signature(r: &HumanDesignResult, signature: &str, not_self: &str) {
        assert_eq!(r.signature, signature);
        assert_eq!(r.not_self_theme, not_self);
    }

    #[test]
    fn chart_c1_1990_05_15() {
        let r = check(&Chart {
            birth: (1990, 5, 15, 1, 30),
            personality: "23.6 43.6 19.3 33.3 61.2 24.1 21.4 22.2 52.6 61.5 58.6 38.6 1.4",
            design: "30.2 29.2 13.4 7.4 32.5 41.3 61.2 38.3 15.3 54.6 58.5 38.5 1.5",
            fixed: &[
                "P Earth 43.6 E: P Sun 23.6 | ",
                "P Moon 61.2 E: P Moon 61.2 | ",
                "P Saturn 61.5 E: P Saturn 61.5 | ",
                "D Sun 30.2 E: D Sun 30.2 | ",
                "D Moon 32.5 E: D Moon 32.5 | ",
                "D Venus 61.2 E: P Moon 61.2 | ",
                "D Saturn 54.6 E: D Saturn 54.6 | ",
            ],
        });
        assert_signature(&r, "Success", "Bitterness");
        for p in [&r.personality["Chiron"], &r.design["Chiron"]] {
            assert_eq!(p.fixation.as_ref().and_then(|f| f.state), None);
        }
        assert_eq!(r.gate_details.len(), r.active_gates.len());
        assert!(r
            .gate_details
            .iter()
            .map(|g| g.gate)
            .eq(r.active_gates.iter().copied()));
        assert_eq!(r.channel_details.len(), r.active_channels.len());
        assert!(r
            .channel_details
            .iter()
            .map(|c| c.channel)
            .eq(r.active_channels.iter().copied()));
    }

    #[test]
    fn chart_c2_2000_02_23() {
        let r = check(&Chart {
            birth: (2000, 2, 23, 16, 0),
            personality: "55.5 59.5 31.2 41.2 32.5 63.6 41.6 17.6 3.6 24.5 13.5 41.4 5.2",
            design: "9.1 16.1 31.4 41.4 29.1 1.4 32.2 41.1 42.6 24.5 13.1 41.1 9.5",
            fixed: &[
                "P Sun 55.5 D:  | P Sun 55.5",
                "P S.Node 41.2 D:  | D Mars 41.1",
                "P Moon 32.5 E: P Moon 32.5 | ",
                "P Neptune 41.4 D:  | P Venus 41.6",
                "P Pluto 5.2 D:  | P Pluto 5.2",
                "D Sun 9.1 E: D Pluto 9.5 | ",
                "D Earth 16.1 E: D Earth 16.1 | ",
                "D S.Node 41.4 D:  | P Venus 41.6",
                "D Venus 32.2 E: D Venus 32.2 | ",
                "D Mars 41.1 E: P Neptune 41.4, D Neptune 41.1 | ",
                "D Neptune 41.1 E: P Neptune 41.4, D Neptune 41.1 | ",
            ],
        });
        assert_signature(&r, "Surprise", "Disappointment");
    }

    #[test]
    fn chart_c3_1992_08_20() {
        let r = check(&Chart {
            birth: (1992, 8, 20, 14, 0),
            personality: "29.4 30.4 10.1 15.1 2.5 33.2 64.6 35.6 47.3 13.1 38.6 54.2 43.2",
            design: "8.6 14.6 10.3 15.3 38.6 2.5 23.5 21.2 59.6 13.6 54.3 54.4 43.3",
            fixed: &[
                "P Moon 2.5 J: D Mercury 2.5 | D Earth 14.6",
                "P Venus 64.6 D:  | P Venus 64.6",
                "P Mars 35.6 D:  | P Mars 35.6",
                "P Jupiter 47.3 E: P Jupiter 47.3 | ",
                "P Pluto 43.2 E: P Pluto 43.2, D Pluto 43.3 | ",
                "D Earth 14.6 D:  | D Earth 14.6",
                "D Mercury 2.5 J: D Mercury 2.5 | D Earth 14.6",
                "D Mars 21.2 E: D Mars 21.2 | ",
                "D Saturn 13.6 D:  | P Mercury 33.2",
                "D Pluto 43.3 E: P Pluto 43.2, D Pluto 43.3 | ",
            ],
        });
        assert_signature(&r, "Satisfaction", "Frustration / Anger");
    }

    #[test]
    fn chart_c4_1955_02_25() {
        let r = check(&Chart {
            birth: (1955, 2, 25, 3, 15),
            personality: "55.6 59.6 10.6 15.6 17.5 13.2 61.1 3.3 53.6 43.3 62.4 50.2 29.1",
            design: "9.3 16.3 58.2 52.2 41.1 43.6 1.3 30.3 56.4 1.2 56.2 50.1 29.3",
            fixed: &[
                "P Moon 17.5 E: P Uranus 62.4 | ",
                "P Venus 61.1 D:  | P Venus 61.1",
                "D Sun 9.3 D:  | D Sun 9.3",
                "D Saturn 1.2 E: D Venus 1.3 | ",
                "D Uranus 56.2 E: D Uranus 56.2 | ",
            ],
        });
        assert_signature(&r, "Satisfaction", "Frustration");
    }

    #[test]
    fn chart_c5_1988_12_03() {
        check(&Chart {
            birth: (1988, 12, 3, 6, 45),
            personality: "9.6 16.6 37.5 40.5 46.5 5.2 44.5 17.4 8.6 10.5 10.2 58.6 1.1",
            design: "64.3 63.3 63.3 64.3 39.4 18.5 56.2 21.2 20.6 11.4 11.5 58.4 44.3",
            fixed: &[
                "P Moon 46.5 E: P Moon 46.5 | ",
                "P Jupiter 8.6 D:  | P Pluto 1.1",
                "P Saturn 10.5 E: D Jupiter 20.6 | ",
                "P Neptune 58.6 D:  | D Mercury 18.5",
                "D Moon 39.4 E: D Moon 39.4 | ",
                "D Venus 56.2 E: D Uranus 11.5 | ",
                "D Mars 21.2 E: D Mars 21.2 | ",
                "D Saturn 11.4 E: D Venus 56.2 | ",
                "D Neptune 58.4 D:  | P Neptune 58.6, D Neptune 58.4",
            ],
        });
    }

    #[test]
    fn signature_per_type() {
        for (ty, signature, not_self) in [
            ("Manifestor", "Peace", "Anger"),
            ("Generator", "Satisfaction", "Frustration"),
            (
                "Manifesting Generator",
                "Satisfaction",
                "Frustration / Anger",
            ),
            ("Projector", "Success", "Bitterness"),
            ("Reflector", "Surprise", "Disappointment"),
            ("anything else", "Unknown", "Unknown"),
        ] {
            assert_eq!(determine_signature(ty), signature, "{ty}");
            assert_eq!(determine_not_self_theme(ty), not_self, "{ty}");
        }
    }
}

mod names {
    use eon_human_design::{
        channel_info, channel_name, channel_type, gate_center, gate_info, gate_name, ChannelType,
        HdCenter, CHANNELS,
    };

    #[test]
    fn gate_names_and_centers() {
        for (gate, name, center) in [
            (1, "Self-Expression", HdCenter::SelfG),
            (7, "The Role of the Self in Interaction", HdCenter::SelfG),
            (10, "The Behavior of the Self", HdCenter::SelfG),
            (21, "The Hunter/Huntress", HdCenter::Heart),
            (34, "Power", HdCenter::Sacral),
            (45, "The Gatherer", HdCenter::Throat),
            (57, "Intuitive Clarity", HdCenter::Spleen),
            (64, "Confusion", HdCenter::Head),
        ] {
            let info = gate_info(gate).expect("gate");
            assert_eq!((info.name.as_str(), info.center), (name, center), "{gate}");
        }
        for gate in [0, 65] {
            assert_eq!(gate_name(gate), None);
            assert_eq!(gate_center(gate), None);
            assert_eq!(gate_info(gate), None);
        }
        assert!((1..=64).all(|g| gate_info(g).is_some()));
    }

    #[test]
    fn channel_names_and_types() {
        use ChannelType::{Generated, Manifested, ManifestingGenerated, Projected};
        for (a, b, name, kind) in [
            (20, 34, "Charisma", ManifestingGenerated),
            (59, 6, "Mating", Generated),
            (12, 22, "Openness", Manifested),
            (35, 36, "Transitoriness", Manifested),
            (21, 45, "Money", Manifested),
            (2, 14, "The Beat", Generated),
            (20, 57, "The Brainwave", Projected),
            (1, 8, "Inspiration", Projected),
        ] {
            let info = channel_info(a, b).expect("channel");
            assert_eq!(info.channel, (a.min(b), a.max(b)));
            assert_eq!((info.name.as_str(), info.channel_type), (name, kind));
        }
        assert_eq!(channel_info(1, 2), None);
        assert_eq!(channel_name(1, 2), None);
        assert_eq!(channel_type(1, 2), None);
    }

    #[test]
    fn energy_type_counts() {
        let count = |kind| {
            CHANNELS
                .iter()
                .filter(|&&(a, b)| channel_type(a, b) == Some(kind))
                .count()
        };
        assert_eq!(count(ChannelType::Projected), 22);
        assert_eq!(count(ChannelType::Generated), 10);
        assert_eq!(count(ChannelType::Manifested), 3);
        assert_eq!(count(ChannelType::ManifestingGenerated), 1);
    }

    #[test]
    fn korean_center_names() {
        for (center, name) in [
            (HdCenter::Head, "헤드 센터"),
            (HdCenter::Ajna, "아즈나 센터"),
            (HdCenter::Throat, "목 센터"),
            (HdCenter::SelfG, "G 센터"),
            (HdCenter::Heart, "심장(에고) 센터"),
            (HdCenter::Sacral, "천골 센터"),
            (HdCenter::Root, "루트 센터"),
            (HdCenter::Spleen, "비장 센터"),
            (HdCenter::SolarPlexus, "감정(태양신경총) 센터"),
        ] {
            assert_eq!(center.name_ko(), name);
        }
    }
}

/// A chart with only 35-36 is a Manifestor.
#[test]
fn manifestor_signature_from_gates() {
    let gates = std::collections::HashSet::from([35, 36]);
    let (centers, channels) = eon_human_design::get_defined_centers_and_channels(&gates);
    let chart_type = eon_human_design::determine_type(&centers, &channels);
    assert_eq!(eon_human_design::determine_signature(&chart_type), "Peace");
    assert_eq!(
        eon_human_design::determine_not_self_theme(&chart_type),
        "Anger"
    );
}
