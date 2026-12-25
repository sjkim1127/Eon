//! Classical BPHS and Jaimini specification table tests.
//!
//! Constructs `VedicChart` directly from explicit sidereal longitudes (no ephemeris
//! dependency) to verify rule logic independently of planetary positions:
//! - Pancha Mahapurusha, Gajakesari, Budhaditya, and Kemadruma (formed vs cancelled)
//! - BPHS Ashtakavarga BAV totals and SAV grand total (337)
//! - Jaimini 7-planet Chara Karakas and Arudha Lagna (including 1st/7th exceptions)

use chrono::{TimeZone, Utc};
use eon_vedic::analysis::ashtakavarga::AshtakavargaEngine;
use eon_vedic::analysis::jaimini::{JaiminiEngine, JaiminiKarakaRole};
use eon_vedic::analysis::yogas::YogaEngine;
use eon_vedic::calc::panchanga::Panchanga;
use eon_vedic::core::chart::{VedicChart, VedicPosition};
use eon_vedic::planets::VedicPlanet;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Deserialize)]
struct BphsFixture {
    yoga_cases: Vec<YogaCase>,
    jaimini_cases: Vec<JaiminiCase>,
    ashtakavarga_expected_bav_totals: HashMap<String, u32>,
}

#[derive(Debug, Deserialize)]
struct YogaCase {
    id: String,
    source: String,
    asc_deg: f64,
    planets: HashMap<String, f64>,
    expect_yoga_names: Vec<String>,
    forbid_yoga_names: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct JaiminiCase {
    id: String,
    source: String,
    asc_deg: f64,
    planets: HashMap<String, f64>,
    expected_al_rasi: u8,
    expected_ak: String,
    expected_dk: String,
}

fn parse_planet(name: &str) -> VedicPlanet {
    match name {
        "Sun" => VedicPlanet::Sun,
        "Moon" => VedicPlanet::Moon,
        "Mars" => VedicPlanet::Mars,
        "Mercury" => VedicPlanet::Mercury,
        "Jupiter" => VedicPlanet::Jupiter,
        "Venus" => VedicPlanet::Venus,
        "Saturn" => VedicPlanet::Saturn,
        "Rahu" => VedicPlanet::Rahu,
        "Ketu" => VedicPlanet::Ketu,
        other => panic!("unknown planet name: {other}"),
    }
}

fn make_pos(planet: VedicPlanet, deg: f64, asc_rasi: u8) -> VedicPosition {
    let sid = deg.rem_euclid(360.0);
    let rasi = (sid / 30.0).floor() as u8 + 1;
    let house_index = ((rasi as i32 - asc_rasi as i32).rem_euclid(12) + 1) as u8;
    let nakshatra = (sid / (360.0 / 27.0)).floor() as u8 + 1;
    let pada = ((sid % (360.0 / 27.0)) / (360.0 / 108.0)).floor() as u8 + 1;
    VedicPosition {
        planet,
        tropical_deg: sid,
        sidereal_deg: sid,
        nakshatra,
        pada,
        rasi,
        house_index,
        speed: if matches!(planet, VedicPlanet::Rahu | VedicPlanet::Ketu) {
            -0.05
        } else {
            1.0
        },
        is_retrograde: matches!(planet, VedicPlanet::Rahu | VedicPlanet::Ketu),
        is_combust: false,
        declination: 0.0,
        hora_rasi: rasi,
        drekkana_rasi: rasi,
        chaturthamsha_rasi: rasi,
        panchamsa_rasi: rasi,
        saptamsa_rasi: rasi,
        ashtamsa_rasi: rasi,
        navamsa_rasi: rasi,
        dasamsa_rasi: rasi,
        shashtamsa_rasi: rasi,
        rudramsa_rasi: rasi,
        dwadasamsa_rasi: rasi,
        shodashamsa_rasi: rasi,
        vimsamsa_rasi: rasi,
        chaturvimshamsa_rasi: rasi,
        saptavimsamsa_rasi: rasi,
        trimsamsa_rasi: rasi,
        khavedamsa_rasi: rasi,
        akshavedamsa_rasi: rasi,
        shashtyamsa_rasi: rasi,
        navanavamsa_rasi: rasi,
        ashtottaramsa_rasi: rasi,
        dwadasdwadasamsa_rasi: rasi,
    }
}

fn build_chart(asc_deg: f64, planets: &HashMap<String, f64>) -> VedicChart {
    let asc = make_pos(VedicPlanet::Ascendant, asc_deg, 1);
    let asc_rasi = asc.rasi;
    let mut asc = asc;
    asc.house_index = 1;

    let order = [
        "Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu",
    ];
    let positions: Vec<VedicPosition> = order
        .iter()
        .map(|name| make_pos(parse_planet(name), planets[*name], asc_rasi))
        .collect();

    let dt = Utc.with_ymd_and_hms(2024, 4, 15, 12, 0, 0).unwrap();
    let panchanga = Panchanga {
        current_time: dt,
        sunrise: dt,
        sunset: dt,
        next_sunrise: dt,
        rahu_kalam: (dt, dt),
        yamaganda: (dt, dt),
        gulika: (dt, dt),
        ..Default::default()
    };

    VedicChart {
        ascendant: asc,
        planets: positions,
        aspects: Vec::new(),
        sav: eon_vedic::analysis::ashtakavarga::Sarvashtakavarga { points: [0; 12] },
        bav: Vec::new(),
        house_cusps: (0..12)
            .map(|i| (asc_deg + i as f64 * 30.0).rem_euclid(360.0))
            .collect(),
        midheaven_deg: None,
        karakas: Vec::new(),
        arudha_padas: Vec::new(),
        special_lagnas: Vec::new(),
        bhava_strengths: Vec::new(),
        vimshopaka_scores: Vec::new(),
        avasthas: Vec::new(),
        panchanga,
        analysis_report: None,
        ayanamsa: 24.0,
        shadbalas: Vec::new(),
    }
}

fn load_fixture() -> BphsFixture {
    let data = fs::read_to_string("tests/fixtures/bphs_cases.json").expect("read bphs_cases.json");
    serde_json::from_str(&data).expect("bphs_cases.json is valid JSON")
}

#[test]
fn bphs_yoga_specs_match_engine() {
    let fixture = load_fixture();
    let mut failures = Vec::new();

    for case in &fixture.yoga_cases {
        let chart = build_chart(case.asc_deg, &case.planets);
        let yogas = YogaEngine::check_yogas(&chart);
        let names: Vec<String> = yogas.iter().map(|y| y.name.clone()).collect();

        for expected in &case.expect_yoga_names {
            if !names
                .iter()
                .any(|n| n.to_lowercase().contains(&expected.to_lowercase()))
            {
                failures.push(format!(
                    "[{}] ({}) missing yoga '{expected}'; got {names:?}",
                    case.id, case.source
                ));
            }
        }
        for forbidden in &case.forbid_yoga_names {
            if names
                .iter()
                .any(|n| n.to_lowercase().contains(&forbidden.to_lowercase()))
            {
                failures.push(format!(
                    "[{}] ({}) unexpected forbidden yoga '{forbidden}'; got {names:?}",
                    case.id, case.source
                ));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "BPHS yoga spec failures:\n{}",
        failures.join("\n")
    );
}

#[test]
fn bphs_ashtakavarga_totals_match_canon() {
    let fixture = load_fixture();
    let sample = &fixture.yoga_cases[0];
    let chart = build_chart(sample.asc_deg, &sample.planets);

    let mut sum_sav = 0u32;
    for (name, planet) in [
        ("Sun", VedicPlanet::Sun),
        ("Moon", VedicPlanet::Moon),
        ("Mars", VedicPlanet::Mars),
        ("Mercury", VedicPlanet::Mercury),
        ("Jupiter", VedicPlanet::Jupiter),
        ("Venus", VedicPlanet::Venus),
        ("Saturn", VedicPlanet::Saturn),
    ] {
        let bav = AshtakavargaEngine::calculate_bav(planet, &chart);
        let total: u32 = bav.points.iter().map(|&v| v as u32).sum();
        let expected = fixture.ashtakavarga_expected_bav_totals[name];
        assert_eq!(total, expected, "BAV total mismatch for {name}");
        sum_sav += total;
    }

    let sav = AshtakavargaEngine::calculate_sav(&chart);
    let sav_total: u32 = sav.points.iter().map(|&v| v as u32).sum();
    let expected_sav = fixture.ashtakavarga_expected_bav_totals["SAV"];
    assert_eq!(sav_total, expected_sav, "SAV grand total must equal 337");
    assert_eq!(sum_sav, expected_sav);
}

#[test]
fn jaimini_arudha_and_chara_karakas_match_spec() {
    let fixture = load_fixture();
    let mut failures = Vec::new();

    for case in &fixture.jaimini_cases {
        let chart = build_chart(case.asc_deg, &case.planets);
        let arudhas = JaiminiEngine::calculate_arudha_padas(&chart);
        let al = arudhas.iter().find(|a| a.house == 1).expect("AL exists");
        if al.rasi != case.expected_al_rasi {
            failures.push(format!(
                "[{}] ({}) AL rasi mismatch: got {}, expected {}",
                case.id, case.source, al.rasi, case.expected_al_rasi
            ));
        }

        let karakas = JaiminiEngine::calculate_karakas(&chart, false);
        let ak = karakas
            .iter()
            .find(|k| matches!(k.role, JaiminiKarakaRole::Atmakaraka))
            .expect("AK exists");
        let dk = karakas
            .iter()
            .find(|k| matches!(k.role, JaiminiKarakaRole::Darakaraka))
            .expect("DK exists");
        if format!("{:?}", ak.planet) != case.expected_ak {
            failures.push(format!(
                "[{}] ({}) AK mismatch: got {:?}, expected {}",
                case.id, case.source, ak.planet, case.expected_ak
            ));
        }
        if format!("{:?}", dk.planet) != case.expected_dk {
            failures.push(format!(
                "[{}] ({}) DK mismatch: got {:?}, expected {}",
                case.id, case.source, dk.planet, case.expected_dk
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "Jaimini spec failures:\n{}",
        failures.join("\n")
    );
}
