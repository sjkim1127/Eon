//! Full classical essential dignities (Domicile, Exaltation, Triplicity, Terms/Bounds,
//! Faces/Decans, Detriment, Fall) and extended Hermetic / Arabic Lots.

use crate::{is_angle_between, ArabianPartData, WesternHouseData, WesternPlanetData};
use serde::{Deserialize, Serialize};

/// Term (Bound) table convention.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum TermSystem {
    /// Traditional Egyptian terms (used by Dorotheus, Valens, Lilly).
    #[default]
    Egyptian,
    /// Ptolemaic terms (*Tetrabiblos* Ch. 1.21).
    Ptolemaic,
}

/// Complete traditional essential dignity assessment for a single classical planet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FullEssentialDignity {
    pub planet_name: String,
    pub sign_index: usize,
    pub score: i32,
    pub is_domicile: bool,
    pub is_exaltation: bool,
    pub is_triplicity: bool,
    pub is_triplicity_participating: bool,
    pub is_term: bool,
    pub is_face: bool,
    pub is_detriment: bool,
    pub is_fall: bool,
    /// True when the planet holds none of the five positive essential dignities.
    pub is_peregrine: bool,
    pub term_ruler: &'static str,
    pub face_ruler: &'static str,
    pub triplicity_ruler: &'static str,
    pub triplicity_participating: &'static str,
}

/// Dorothean triplicity rulers: `(day, night, participating)`.
pub fn triplicity_rulers(sign_idx: usize) -> (&'static str, &'static str, &'static str) {
    match sign_idx % 12 {
        // Fire: Aries, Leo, Sagittarius
        0 | 4 | 8 => ("Sun", "Jupiter", "Saturn"),
        // Earth: Taurus, Virgo, Capricorn
        1 | 5 | 9 => ("Venus", "Moon", "Mars"),
        // Air: Gemini, Libra, Aquarius
        2 | 6 | 10 => ("Saturn", "Mercury", "Jupiter"),
        // Water: Cancer, Scorpio, Pisces
        _ => ("Venus", "Mars", "Moon"),
    }
}

/// Chaldean-order face (decan) ruler for a zodiacal longitude.
pub fn face_ruler(sign_idx: usize, degree_in_sign: f64) -> &'static str {
    const CHALDEAN: [&str; 7] = [
        "Mars", "Sun", "Venus", "Mercury", "Moon", "Saturn", "Jupiter",
    ];
    let decan = (degree_in_sign.clamp(0.0, 29.999_999) / 10.0).floor() as usize;
    let abs_decan = (sign_idx % 12) * 3 + decan;
    CHALDEAN[abs_decan % 7]
}

/// Egyptian terms: each sign holds 5 `(upper_bound_deg, ruler)` entries summing to 30°.
const EGYPTIAN_TERMS: [[(u8, &str); 5]; 12] = [
    [
        (6, "Jupiter"),
        (12, "Venus"),
        (20, "Mercury"),
        (25, "Mars"),
        (30, "Saturn"),
    ], // Aries
    [
        (8, "Venus"),
        (14, "Mercury"),
        (22, "Jupiter"),
        (27, "Saturn"),
        (30, "Mars"),
    ], // Taurus
    [
        (6, "Mercury"),
        (12, "Jupiter"),
        (17, "Venus"),
        (24, "Mars"),
        (30, "Saturn"),
    ], // Gemini
    [
        (7, "Mars"),
        (13, "Venus"),
        (19, "Mercury"),
        (26, "Jupiter"),
        (30, "Saturn"),
    ], // Cancer
    [
        (6, "Jupiter"),
        (11, "Venus"),
        (18, "Saturn"),
        (24, "Mercury"),
        (30, "Mars"),
    ], // Leo
    [
        (7, "Mercury"),
        (17, "Venus"),
        (21, "Jupiter"),
        (28, "Mars"),
        (30, "Saturn"),
    ], // Virgo
    [
        (6, "Saturn"),
        (14, "Mercury"),
        (21, "Jupiter"),
        (28, "Venus"),
        (30, "Mars"),
    ], // Libra
    [
        (7, "Mars"),
        (11, "Venus"),
        (19, "Mercury"),
        (24, "Jupiter"),
        (30, "Saturn"),
    ], // Scorpio
    [
        (12, "Jupiter"),
        (17, "Venus"),
        (21, "Mercury"),
        (26, "Saturn"),
        (30, "Mars"),
    ], // Sagittarius
    [
        (7, "Mercury"),
        (14, "Jupiter"),
        (22, "Venus"),
        (26, "Saturn"),
        (30, "Mars"),
    ], // Capricorn
    [
        (7, "Mercury"),
        (13, "Venus"),
        (20, "Jupiter"),
        (25, "Mars"),
        (30, "Saturn"),
    ], // Aquarius
    [
        (12, "Venus"),
        (16, "Jupiter"),
        (19, "Mercury"),
        (28, "Mars"),
        (30, "Saturn"),
    ], // Pisces
];

/// Ptolemaic terms (*Tetrabiblos* Ch. 1.21 / Lilly).
const PTOLEMAIC_TERMS: [[(u8, &str); 5]; 12] = [
    [
        (6, "Jupiter"),
        (14, "Venus"),
        (21, "Mercury"),
        (26, "Mars"),
        (30, "Saturn"),
    ], // Aries
    [
        (8, "Venus"),
        (15, "Mercury"),
        (22, "Jupiter"),
        (26, "Saturn"),
        (30, "Mars"),
    ], // Taurus
    [
        (7, "Mercury"),
        (14, "Jupiter"),
        (21, "Venus"),
        (25, "Saturn"),
        (30, "Mars"),
    ], // Gemini
    [
        (6, "Mars"),
        (13, "Jupiter"),
        (20, "Mercury"),
        (27, "Venus"),
        (30, "Saturn"),
    ], // Cancer
    [
        (6, "Saturn"),
        (13, "Mercury"),
        (19, "Venus"),
        (25, "Jupiter"),
        (30, "Mars"),
    ], // Leo
    [
        (7, "Mercury"),
        (13, "Venus"),
        (18, "Jupiter"),
        (24, "Saturn"),
        (30, "Mars"),
    ], // Virgo
    [
        (6, "Saturn"),
        (11, "Venus"),
        (19, "Jupiter"),
        (24, "Mercury"),
        (30, "Mars"),
    ], // Libra
    [
        (6, "Mars"),
        (14, "Jupiter"),
        (21, "Venus"),
        (27, "Mercury"),
        (30, "Saturn"),
    ], // Scorpio
    [
        (8, "Jupiter"),
        (14, "Venus"),
        (19, "Mercury"),
        (25, "Saturn"),
        (30, "Mars"),
    ], // Sagittarius
    [
        (6, "Venus"),
        (12, "Mercury"),
        (19, "Jupiter"),
        (25, "Mars"),
        (30, "Saturn"),
    ], // Capricorn
    [
        (6, "Saturn"),
        (12, "Mercury"),
        (20, "Venus"),
        (25, "Jupiter"),
        (30, "Mars"),
    ], // Aquarius
    [
        (8, "Venus"),
        (14, "Jupiter"),
        (20, "Mercury"),
        (26, "Mars"),
        (30, "Saturn"),
    ], // Pisces
];

/// Term (bound) ruler for a sign and degree within that sign (`0..30`).
pub fn term_ruler(sign_idx: usize, degree_in_sign: f64, system: TermSystem) -> &'static str {
    let deg = degree_in_sign.clamp(0.0, 29.999_999);
    let table = match system {
        TermSystem::Egyptian => &EGYPTIAN_TERMS[sign_idx % 12],
        TermSystem::Ptolemaic => &PTOLEMAIC_TERMS[sign_idx % 12],
    };
    for &(upper, ruler) in table {
        if deg < upper as f64 {
            return ruler;
        }
    }
    table[4].1
}

/// Computes full traditional essential dignities for the 7 classical planets.
///
/// Scoring follows William Lilly (*Christian Astrology*): Domicile +5, Exaltation +4,
/// Triplicity +3 (sect ruler), Term +2, Face +1, Detriment −5, Fall −4.
pub fn calculate_full_essential_dignities(
    planets: &[WesternPlanetData],
    is_day_birth: bool,
    term_system: TermSystem,
) -> Vec<FullEssentialDignity> {
    const CLASSICAL: [&str; 7] = [
        "Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
    ];
    let mut out = Vec::new();
    for p in planets {
        if !CLASSICAL.contains(&p.name.as_str()) {
            continue;
        }
        let s = p.sign_index % 12;
        let deg = p.longitude.rem_euclid(30.0);
        let (is_dom, is_exalt, is_det, is_fall) = match p.name.as_str() {
            "Sun" => (s == 4, s == 0, s == 10, s == 6),
            "Moon" => (s == 3, s == 1, s == 9, s == 7),
            "Mercury" => (s == 2 || s == 5, s == 5, s == 8 || s == 11, s == 11),
            "Venus" => (s == 1 || s == 6, s == 11, s == 7 || s == 0, s == 5),
            "Mars" => (s == 0 || s == 7, s == 9, s == 6 || s == 1, s == 3),
            "Jupiter" => (s == 8 || s == 11, s == 3, s == 2 || s == 5, s == 9),
            "Saturn" => (s == 9 || s == 10, s == 6, s == 3 || s == 4, s == 0),
            _ => unreachable!(),
        };
        let (day_trip, night_trip, part_trip) = triplicity_rulers(s);
        let active_trip = if is_day_birth { day_trip } else { night_trip };
        let is_triplicity = active_trip == p.name;
        let is_triplicity_participating = part_trip == p.name;
        let t_ruler = term_ruler(s, deg, term_system);
        let f_ruler = face_ruler(s, deg);
        let is_term = t_ruler == p.name;
        let is_face = f_ruler == p.name;

        let mut score = 0i32;
        if is_dom {
            score += 5;
        }
        if is_exalt {
            score += 4;
        }
        if is_triplicity {
            score += 3;
        }
        if is_term {
            score += 2;
        }
        if is_face {
            score += 1;
        }
        if is_det {
            score -= 5;
        }
        if is_fall {
            score -= 4;
        }
        let is_peregrine = !(is_dom || is_exalt || is_triplicity || is_term || is_face);

        out.push(FullEssentialDignity {
            planet_name: p.name.clone(),
            sign_index: s,
            score,
            is_domicile: is_dom,
            is_exaltation: is_exalt,
            is_triplicity,
            is_triplicity_participating,
            is_term,
            is_face,
            is_detriment: is_det,
            is_fall,
            is_peregrine,
            term_ruler: t_ruler,
            face_ruler: f_ruler,
            triplicity_ruler: active_trip,
            triplicity_participating: part_trip,
        });
    }
    out
}

/// Computes the 7 Hermetic Lots plus 7 classical Arabic Lots (14 lots total).
///
/// Day/Night reversals follow Paulus Alexandrinus (*Introductory Matters*).
pub fn calculate_extended_lots(
    asc: f64,
    planets: &[WesternPlanetData],
    houses: &[WesternHouseData],
    is_day_birth: bool,
) -> Vec<ArabianPartData> {
    let lon = |name: &str| {
        planets
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.longitude)
            .unwrap_or(0.0)
    };
    let sun = lon("Sun");
    let moon = lon("Moon");
    let mercury = lon("Mercury");
    let venus = lon("Venus");
    let mars = lon("Mars");
    let jupiter = lon("Jupiter");
    let saturn = lon("Saturn");

    let lot = |a: f64, b: f64, day_order: bool| {
        if day_order {
            (asc + a - b).rem_euclid(360.0)
        } else {
            (asc + b - a).rem_euclid(360.0)
        }
    };

    let fortune = lot(moon, sun, is_day_birth);
    let spirit = lot(sun, moon, is_day_birth);
    let eros = lot(venus, spirit, is_day_birth);
    let necessity = lot(fortune, mercury, is_day_birth);
    let courage = lot(fortune, mars, is_day_birth);
    let victory = lot(jupiter, spirit, is_day_birth);
    let nemesis = lot(fortune, saturn, is_day_birth);

    let marriage_men = lot(venus, saturn, is_day_birth);
    let marriage_women = lot(saturn, venus, is_day_birth);
    let father = lot(saturn, sun, is_day_birth);
    let mother = lot(moon, venus, is_day_birth);
    let children = lot(saturn, jupiter, is_day_birth);
    let exaltation = (asc
        + if is_day_birth {
            19.0 - sun
        } else {
            33.0 - moon
        })
    .rem_euclid(360.0);
    let sickness = lot(mars, saturn, is_day_birth);

    let make = |name: &str, label: &str, long: f64, formula: &str| {
        let sign_index = (long / 30.0).floor() as usize;
        let degree_in_sign = long % 30.0;
        let mut house_number = 1;
        if houses.len() == 12 {
            for h in 0..12 {
                let start = houses[h].cusp_longitude;
                let end = houses[(h + 1) % 12].cusp_longitude;
                if is_angle_between(long, start, end) {
                    house_number = h + 1;
                    break;
                }
            }
        }
        ArabianPartData {
            name: name.to_string(),
            name_kr: label.to_string(),
            longitude: long,
            sign_index,
            degree_in_sign,
            house_number,
            formula: formula.to_string(),
        }
    };

    vec![
        make(
            "Lot of Fortune",
            "Lot of Fortune",
            fortune,
            if is_day_birth {
                "ASC + Moon - Sun"
            } else {
                "ASC + Sun - Moon"
            },
        ),
        make(
            "Lot of Spirit",
            "Lot of Spirit",
            spirit,
            if is_day_birth {
                "ASC + Sun - Moon"
            } else {
                "ASC + Moon - Sun"
            },
        ),
        make(
            "Lot of Eros",
            "Lot of Eros",
            eros,
            if is_day_birth {
                "ASC + Venus - Spirit"
            } else {
                "ASC + Spirit - Venus"
            },
        ),
        make(
            "Lot of Necessity",
            "Lot of Necessity",
            necessity,
            if is_day_birth {
                "ASC + Fortune - Mercury"
            } else {
                "ASC + Mercury - Fortune"
            },
        ),
        make(
            "Lot of Courage",
            "Lot of Courage",
            courage,
            if is_day_birth {
                "ASC + Fortune - Mars"
            } else {
                "ASC + Mars - Fortune"
            },
        ),
        make(
            "Lot of Victory",
            "Lot of Victory",
            victory,
            if is_day_birth {
                "ASC + Jupiter - Spirit"
            } else {
                "ASC + Spirit - Jupiter"
            },
        ),
        make(
            "Lot of Nemesis",
            "Lot of Nemesis",
            nemesis,
            if is_day_birth {
                "ASC + Fortune - Saturn"
            } else {
                "ASC + Saturn - Fortune"
            },
        ),
        make(
            "Lot of Marriage (Men)",
            "Lot of Marriage (Men)",
            marriage_men,
            if is_day_birth {
                "ASC + Venus - Saturn"
            } else {
                "ASC + Saturn - Venus"
            },
        ),
        make(
            "Lot of Marriage (Women)",
            "Lot of Marriage (Women)",
            marriage_women,
            if is_day_birth {
                "ASC + Saturn - Venus"
            } else {
                "ASC + Venus - Saturn"
            },
        ),
        make(
            "Lot of Father",
            "Lot of Father",
            father,
            if is_day_birth {
                "ASC + Saturn - Sun"
            } else {
                "ASC + Sun - Saturn"
            },
        ),
        make(
            "Lot of Mother",
            "Lot of Mother",
            mother,
            if is_day_birth {
                "ASC + Moon - Venus"
            } else {
                "ASC + Venus - Moon"
            },
        ),
        make(
            "Lot of Children",
            "Lot of Children",
            children,
            if is_day_birth {
                "ASC + Saturn - Jupiter"
            } else {
                "ASC + Jupiter - Saturn"
            },
        ),
        make(
            "Lot of Exaltation",
            "Lot of Exaltation",
            exaltation,
            if is_day_birth {
                "ASC + 19° Aries - Sun"
            } else {
                "ASC + 3° Taurus - Moon"
            },
        ),
        make(
            "Lot of Sickness",
            "Lot of Sickness",
            sickness,
            if is_day_birth {
                "ASC + Mars - Saturn"
            } else {
                "ASC + Saturn - Mars"
            },
        ),
    ]
}
