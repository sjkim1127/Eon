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
