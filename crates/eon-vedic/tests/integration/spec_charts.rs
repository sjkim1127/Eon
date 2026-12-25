//! Synthetic charts written in the notation of the rule vectors, e.g. `"Su Le10, Mo Cn15"`.
//!
//! Every varga is derived from the longitude, the tithi from the Sun and Moon.

use chrono::{DateTime, TimeZone, Utc};
use eon_vedic::calc::panchanga::Panchanga;
use eon_vedic::calc::varga::VargaType;
use eon_vedic::core::chart::{VedicChart, VedicPosition};
use eon_vedic::core::planets::VedicPlanet;

pub const SIGNS: [&str; 12] = [
    "Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi",
];

pub const GRAHAS: [(&str, VedicPlanet); 9] = [
    ("Su", VedicPlanet::Sun),
    ("Mo", VedicPlanet::Moon),
    ("Ma", VedicPlanet::Mars),
    ("Me", VedicPlanet::Mercury),
    ("Ju", VedicPlanet::Jupiter),
    ("Ve", VedicPlanet::Venus),
    ("Sa", VedicPlanet::Saturn),
    ("Ra", VedicPlanet::Rahu),
    ("Ke", VedicPlanet::Ketu),
];

/// The birth instant of every synthetic chart.
pub fn birth() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap()
}

/// Sign number (1 = Aries) of a two-letter sign name.
pub fn sign(name: &str) -> u8 {
    SIGNS.iter().position(|s| *s == name).expect("sign name") as u8 + 1
}

pub fn planet(name: &str) -> VedicPlanet {
    GRAHAS.iter().find(|g| g.0 == name).expect("graha name").1
}

/// Longitude of `"Le10"` (10 degrees of Leo) or `"Le"` (middle of Leo).
fn longitude(text: &str) -> f64 {
    let (name, degrees) = text.split_at(2);
    let degrees = if degrees.is_empty() {
        15.0
    } else {
        degrees.parse().expect("degrees")
    };
    f64::from(sign(name) - 1) * 30.0 + degrees
}

fn position(planet: VedicPlanet, longitude: f64, asc_rasi: u8) -> VedicPosition {
    let longitude = longitude.rem_euclid(360.0);
    let varga = |v: VargaType| v.calculate_rasi(longitude);
    let rasi = varga(VargaType::D1);
    let span = 360.0 / 27.0;
    VedicPosition {
        planet,
        tropical_deg: longitude,
        sidereal_deg: longitude,
        nakshatra: (longitude / span).floor() as u8 + 1,
        pada: ((longitude % span) / (span / 4.0)).floor() as u8 + 1,
        rasi,
        house_index: (rasi + 12 - asc_rasi) % 12 + 1,
        speed: 1.0,
        is_retrograde: false,
        is_combust: false,
        declination: 0.0,
        hora_rasi: varga(VargaType::D2),
        drekkana_rasi: varga(VargaType::D3),
        chaturthamsha_rasi: varga(VargaType::D4),
        panchamsa_rasi: varga(VargaType::D5),
        saptamsa_rasi: varga(VargaType::D7),
        ashtamsa_rasi: varga(VargaType::D8),
        navamsa_rasi: varga(VargaType::D9),
        dasamsa_rasi: varga(VargaType::D10),
        shashtamsa_rasi: varga(VargaType::D6),
        rudramsa_rasi: varga(VargaType::D11),
        dwadasamsa_rasi: varga(VargaType::D12),
        shodashamsa_rasi: varga(VargaType::D16),
        vimsamsa_rasi: varga(VargaType::D20),
        chaturvimshamsa_rasi: varga(VargaType::D24),
        saptavimsamsa_rasi: varga(VargaType::D27),
        trimsamsa_rasi: varga(VargaType::D30),
        khavedamsa_rasi: varga(VargaType::D40),
        akshavedamsa_rasi: varga(VargaType::D45),
        shashtyamsa_rasi: varga(VargaType::D60),
        navanavamsa_rasi: varga(VargaType::D81),
        ashtottaramsa_rasi: varga(VargaType::D108),
        dwadasdwadasamsa_rasi: varga(VargaType::D144),
    }
}

/// Chart from sidereal longitudes in the order Su, Mo, Ma, Me, Ju, Ve, Sa, Ra, Ke.
pub fn chart_at(ascendant: f64, grahas: [f64; 9], is_day_birth: bool) -> VedicChart {
    let ascendant = position(VedicPlanet::Ascendant, ascendant, 1);
    let asc_rasi = ascendant.rasi;
    let planets = GRAHAS
        .iter()
        .zip(grahas)
        .map(|((_, planet), longitude)| position(*planet, longitude, asc_rasi))
        .collect();
    let now = birth();
    let tithi = ((grahas[1] - grahas[0]).rem_euclid(360.0) / 12.0).floor() as u8 + 1;
    VedicChart {
        ascendant,
        planets,
        aspects: Vec::new(),
        sav: eon_vedic::analysis::ashtakavarga::Sarvashtakavarga { points: [0; 12] },
        bav: Vec::new(),
        house_cusps: Vec::new(),
        midheaven_deg: None,
        karakas: Vec::new(),
        arudha_padas: Vec::new(),
        special_lagnas: Vec::new(),
        bhava_strengths: Vec::new(),
        vimshopaka_scores: Vec::new(),
        avasthas: Vec::new(),
        shadbalas: Vec::new(),
        panchanga: Panchanga {
            tithi,
            is_day_birth,
            is_night_birth: !is_day_birth,
            current_time: now,
            sunrise: now,
            sunset: now,
            next_sunrise: now,
            ..Default::default()
        },
        analysis_report: None,
        ayanamsa: 24.0,
    }
}

/// Day-birth chart from a lagna (`"Ar"`) and all nine grahas (`"Su Le10, Mo Cn15, ..."`).
pub fn chart(lagna: &str, grahas: &str) -> VedicChart {
    chart_born(lagna, grahas, true)
}

pub fn chart_born(lagna: &str, grahas: &str, is_day_birth: bool) -> VedicChart {
    let mut longitudes = [f64::NAN; 9];
    for entry in grahas.split(',') {
        let (name, place) = entry.trim().split_once(' ').expect("graha and place");
        let index = GRAHAS.iter().position(|g| g.0 == name).expect("graha name");
        longitudes[index] = longitude(place);
    }
    assert!(
        longitudes.iter().all(|l| l.is_finite()),
        "all nine grahas are needed: {grahas}"
    );
    chart_at(longitude(lagna), longitudes, is_day_birth)
}

/// Shared charts of the rule vectors.
pub const CHART_A: &str =
    "Su Le10, Mo Cn15, Ma Sc5, Me Vi20, Ju Cn5, Ve Ta12, Sa Li25, Ra Aq8, Ke Le8";
pub const CHART_B: &str =
    "Su Le10, Mo Sg15, Ma Ta5, Me Vi20, Ju Ge5, Ve Cn12, Sa Cp25, Ra Ge8, Ke Sg8";
pub const CHART_D: &str =
    "Su Ar10, Mo Ta15, Ma Sc5, Me Ge20, Ju Cn5, Ve Le12, Sa Vi25, Ra Ta8, Ke Sc8";
