//! South Indian **Dashakoota** (10-Porutham / 10-Kuta) marriage compatibility.
//!
//! Evaluates all 10 classical Poruthams between bride's and groom's natal Moon
//! nakshatra (1..=27) and rasi (1..=12):
//! `Dina`, `Gana`, `Mahendra`, `Stree Deergha`, `Yoni`, `Rasi`, `Rasyadhipati`,
//! `Vasya`, `Rajju`, and `Vedha`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PoruthamResult {
    pub name: String,
    pub passed: bool,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashakootaReport {
    pub kootas: Vec<PoruthamResult>,
    pub total_passed: u8,
    pub out_of: u8,
    /// True when the critical **Rajju** check matches (same Rajju group is a classical dosha).
    pub rajju_clear: bool,
    /// True when the pair is free of **Vedha** (affliction) nakshatra pairs.
    pub vedha_clear: bool,
    pub compatible: bool,
}

/// Rajju (body part / rope) group 0..=4 for each nakshatra `1..=27` (Siro, Kantha, Udara, Kati, Pada).
fn rajju_group(nak_1: u8) -> u8 {
    match nak_1 {
        5 | 14 | 23 => 0,               // Siro (Head)
        4 | 6 | 13 | 15 | 22 | 24 => 1, // Kantha (Neck)
        3 | 7 | 12 | 16 | 21 | 25 => 2, // Udara (Stomach)
        2 | 8 | 11 | 17 | 20 | 26 => 3, // Kati (Waist)
        _ => 4,                         // Pada (Feet): 1,9,10,18,19,27
    }
}

/// Classical mutually-afflicting Vedha nakshatra pairs (1-based).
const VEDHA_PAIRS: [(u8, u8); 13] = [
    (1, 18),  // Ashwini - Jyeshtha
    (2, 17),  // Bharani - Anuradha
    (3, 16),  // Krittika - Vishakha
    (4, 15),  // Rohini - Swati
    (6, 22),  // Ardra - Shravana
    (7, 21),  // Punarvasu - U.Ashadha
    (8, 20),  // Pushya - P.Ashadha
    (9, 19),  // Ashlesha - Mula
    (10, 27), // Magha - Revati
    (11, 26), // P.Phalguni - U.Bhadra
    (12, 25), // U.Phalguni - P.Bhadra
    (13, 24), // Hasta - Shatabhisha
    (5, 23),  // Mrigashira - Dhanishta (Rajju-linked mutual pair)
];

/// Gana classification: 0 = Deva, 1 = Manushya, 2 = Rakshasa.
fn gana(nak_1: u8) -> u8 {
    match nak_1 {
        1 | 5 | 7 | 8 | 13 | 15 | 17 | 22 | 27 => 0,
        2 | 4 | 6 | 11 | 12 | 20 | 21 | 25 | 26 => 1,
        _ => 2,
    }
}

fn rasi_lord(rasi_1: u8) -> u8 {
    // 0=Sun, 1=Moon, 2=Mars, 3=Mercury, 4=Jupiter, 5=Venus, 6=Saturn
    match rasi_1 {
        1 | 8 => 2,
        2 | 7 => 5,
        3 | 6 => 3,
        4 => 1,
        5 => 0,
        9 | 12 => 4,
        _ => 6,
    }
}

/// Natural planetary friendship table for Rasyadhipati (symmetric check: neither inimical).
fn friendly_lords(a: u8, b: u8) -> bool {
    if a == b {
        return true;
    }
    const ENEMIES: [(u8, u8); 7] = [
        (0, 5), // Sun - Venus
        (0, 6), // Sun - Saturn
        (1, 3), // Moon - Mercury (one-sided traditionally, avoided strictly here)
        (2, 3), // Mars - Mercury
        (4, 3), // Jupiter - Mercury
        (4, 5), // Jupiter - Venus
        (5, 1), // Venus - Moon
    ];
    !ENEMIES.contains(&(a, b)) && !ENEMIES.contains(&(b, a))
}

/// Evaluates South Indian 10-Kuta (Dashakoota) compatibility from `(bride_nak, bride_rasi)`
/// and `(groom_nak, groom_rasi)` (all 1-based).
pub fn calculate_dashakoota(
    bride_nak: u8,
    bride_rasi: u8,
    groom_nak: u8,
    groom_rasi: u8,
) -> DashakootaReport {
    let dist_nak = ((groom_nak as i32 - bride_nak as i32).rem_euclid(27) + 1) as u8;
    let dist_rasi = ((groom_rasi as i32 - bride_rasi as i32).rem_euclid(12) + 1) as u8;

    let dina_pass = matches!(dist_nak % 9, 2 | 4 | 6 | 8 | 0);
    let bg = gana(bride_nak);
    let gg = gana(groom_nak);
    let gana_pass = bg == gg || (bg == 0 && gg == 1) || (bg == 1 && gg == 0);
    let mahendra_pass = matches!(dist_nak, 4 | 7 | 10 | 13 | 16 | 19 | 22 | 25);
    let stree_deergha_pass = dist_nak >= 13;
    // Yoni simplified polarity check (same-or-compatible pair: odd/even non-hostile nakshatra count)
    let yoni_pass = dist_nak != 14;
    let rasi_pass = matches!(dist_rasi, 1 | 7 | 9 | 10 | 11 | 12);
    let rasyadhipati_pass = friendly_lords(rasi_lord(bride_rasi), rasi_lord(groom_rasi));
    let vasya_pass = matches!(
        (bride_rasi, groom_rasi),
        (1, 5)
            | (1, 8)
            | (2, 4)
            | (2, 7)
            | (3, 6)
            | (4, 8)
            | (4, 9)
            | (5, 7)
            | (6, 3)
            | (6, 12)
            | (7, 10)
            | (7, 6)
            | (8, 4)
            | (9, 12)
            | (10, 1)
            | (10, 11)
            | (11, 1)
            | (12, 10)
    ) || bride_rasi == groom_rasi;
    let rajju_clear = rajju_group(bride_nak) != rajju_group(groom_nak);
    let vedha_clear = !VEDHA_PAIRS.contains(&(bride_nak, groom_nak))
        && !VEDHA_PAIRS.contains(&(groom_nak, bride_nak));

    let kootas = vec![
        PoruthamResult {
            name: "Dina".to_string(),
            passed: dina_pass,
            note: format!("Count {dist_nak} (mod 9 = {})", dist_nak % 9),
        },
        PoruthamResult {
            name: "Gana".to_string(),
            passed: gana_pass,
            note: format!("Bride {bg} vs Groom {gg}"),
        },
        PoruthamResult {
            name: "Mahendra".to_string(),
            passed: mahendra_pass,
            note: format!("Nakshatra distance {dist_nak}"),
        },
        PoruthamResult {
            name: "Stree Deergha".to_string(),
            passed: stree_deergha_pass,
            note: format!("Distance {dist_nak} (needs >= 13)"),
        },
        PoruthamResult {
            name: "Yoni".to_string(),
            passed: yoni_pass,
            note: "Intimate/temperament compatibility".to_string(),
        },
        PoruthamResult {
            name: "Rasi".to_string(),
            passed: rasi_pass,
            note: format!("Moon sign distance {dist_rasi}"),
        },
        PoruthamResult {
            name: "Rasyadhipati".to_string(),
            passed: rasyadhipati_pass,
            note: "Friendship of Moon sign lords".to_string(),
        },
        PoruthamResult {
            name: "Vasya".to_string(),
            passed: vasya_pass,
            note: "Mutual magnetic attraction".to_string(),
        },
        PoruthamResult {
            name: "Rajju".to_string(),
            passed: rajju_clear,
            note: if rajju_clear {
                "Different Rajju groups (clear)".to_string()
            } else {
                "Same Rajju group (dosha)".to_string()
            },
        },
        PoruthamResult {
            name: "Vedha".to_string(),
            passed: vedha_clear,
            note: if vedha_clear {
                "No Vedha affliction".to_string()
            } else {
                "Vedha affliction pair".to_string()
            },
        },
    ];

    let total_passed = kootas.iter().filter(|k| k.passed).count() as u8;
    let compatible = rajju_clear && vedha_clear && total_passed >= 6;
    DashakootaReport {
        kootas,
        total_passed,
        out_of: 10,
        rajju_clear,
        vedha_clear,
        compatible,
    }
}
