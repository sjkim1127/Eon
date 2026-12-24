//! Sarvatobhadra chakra, the 9 x 9 grid described in the notes to
//! Phaladeepika ch. 26 sl. 48 (V. Subrahmanya Sastri, 1950), which quote the
//! Horaratna and Rajavijaya accounts.
//!
//! Vedha follows the motion of the planet: retrograde to the right, fast to
//! the left, mean to the front; the Sun and Moon always to the left, Rahu and
//! Ketu always to the right. The text gives no speed limit for "fast", so a
//! direct planet faster than its mean daily motion is fast here and any other
//! direct planet counts as mean. As in the worked examples, a side vedha runs
//! along the whole diagonal and the front vedha reaches only the opposite star.

use super::Nakshatra28;
use crate::core::chart::{VedicChart, VedicPosition};
use crate::core::planets::VedicPlanet;
use serde::{Deserialize, Serialize};

/// Rows from north to south, columns from west to east.
const GRID: [[&str; 9]; 9] = [
    [
        "ī",
        "Dhanishta",
        "Shatabhisha",
        "Purva Bhadrapada",
        "Uttara Bhadrapada",
        "Revati",
        "Ashwini",
        "Bharani",
        "a",
    ],
    [
        "Shravana", "ṝ", "ga", "sa", "da", "cha", "la", "u", "Krittika",
    ],
    [
        "Abhijit", "kha", "ai", "Aquarius", "Pisces", "Aries", "ḷ", "a", "Rohini",
    ],
    [
        "Uttara Ashadha",
        "ja",
        "Capricorn",
        "aḥ",
        "Rikta (Friday)",
        "o",
        "Taurus",
        "va",
        "Mrigashira",
    ],
    [
        "Purva Ashadha",
        "bha",
        "Sagittarius",
        "Jaya (Thursday)",
        "Purna (Saturday)",
        "Nanda (Sunday, Tuesday)",
        "Gemini",
        "ka",
        "Ardra",
    ],
    [
        "Mula",
        "ya",
        "Scorpio",
        "aṃ",
        "Bhadra (Monday, Wednesday)",
        "au",
        "Cancer",
        "ha",
        "Punarvasu",
    ],
    [
        "Jyeshtha", "na", "e", "Libra", "Virgo", "Leo", "ḹ", "ḍa", "Pushya",
    ],
    [
        "Anuradha", "ṛ", "ta", "ra", "pa", "ṭa", "ma", "ū", "Ashlesha",
    ],
    [
        "i",
        "Vishakha",
        "Swati",
        "Chitra",
        "Hasta",
        "Uttara Phalguni",
        "Purva Phalguni",
        "Magha",
        "ā",
    ],
];

/// A square of the chakra; `row` 0 is north and `col` 0 west.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SbcCell {
    pub row: u8,
    pub col: u8,
    /// `vowel`, `consonant`, `sign`, `tithi` or `nakshatra`.
    pub kind: String,
    pub label: String,
}

/// The kind of a square follows from the ring it lies in.
fn cell(row: usize, col: usize) -> SbcCell {
    let ring = row.min(8 - row).min(col).min(8 - col);
    let diagonal = row == col || row + col == 8;
    let kind = match (ring, diagonal) {
        (4, _) => "tithi",
        (_, true) => "vowel",
        (0, false) => "nakshatra",
        (1, false) => "consonant",
        (2, false) => "sign",
        _ => "tithi",
    };
    SbcCell {
        row: row as u8,
        col: col as u8,
        kind: kind.to_string(),
        label: GRID[row][col].to_string(),
    }
}

pub fn grid() -> Vec<Vec<SbcCell>> {
    (0..9)
        .map(|row| (0..9).map(|col| cell(row, col)).collect())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VedhaDirection {
    Left,
    Front,
    Right,
}

/// Square of a nakshatra on the outer ring. Every name of [`Nakshatra28`] is
/// in the grid.
fn square_of(star: Nakshatra28) -> (usize, usize) {
    (0..9)
        .flat_map(|row| (0..9).map(move |col| (row, col)))
        .find(|&(row, col)| GRID[row][col] == star.name())
        .unwrap_or((0, 0))
}

/// The squares a planet in `star` pierces in `direction`, nearest first.
/// Left and right are those of a planet facing into the chakra.
pub fn vedha_cells(star: Nakshatra28, direction: VedhaDirection) -> Vec<SbcCell> {
    let (row, col) = square_of(star);
    let inward: (i8, i8) = match (row, col) {
        (0, _) => (1, 0),
        (8, _) => (-1, 0),
        (_, 0) => (0, 1),
        _ => (0, -1),
    };
    let left = (-inward.1, inward.0);
    if direction == VedhaDirection::Front {
        let opposite = match inward {
            (1, _) => (8, col),
            (-1, _) => (0, col),
            (_, 1) => (row, 8),
            _ => (row, 0),
        };
        return vec![cell(opposite.0, opposite.1)];
    }
    let side = if direction == VedhaDirection::Left {
        1
    } else {
        -1
    };
    let step = (inward.0 + side * left.0, inward.1 + side * left.1);
    (1..9i8)
        .map(|n| (row as i8 + n * step.0, col as i8 + n * step.1))
        .take_while(|&(r, c)| (0..9).contains(&r) && (0..9).contains(&c))
        .map(|(r, c)| cell(r as usize, c as usize))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SbcMotion {
    Retrograde,
    Fast,
    Mean,
}

fn motion(position: &VedicPosition) -> SbcMotion {
    use VedicPlanet::*;
    // Mean daily motion in degrees, geocentric.
    let mean = match position.planet {
        Sun | Moon | Ascendant => return SbcMotion::Fast,
        Rahu | Ketu => return SbcMotion::Retrograde,
        Mars => 0.524_033,
        Mercury | Venus => 0.985_647,
        Jupiter => 0.083_091,
        Saturn => 0.033_460,
    };
    if position.speed < 0.0 {
        SbcMotion::Retrograde
    } else if position.speed > mean {
        SbcMotion::Fast
    } else {
        SbcMotion::Mean
    }
}

/// Letters counted as hit together with a hit one.
const PAIRS: [(&str, &str); 13] = [
    ("ba", "va"),
    ("śa", "sa"),
    ("ṣa", "kha"),
    ("ja", "ya"),
    ("ṅa", "ña"),
    ("a", "ā"),
    ("i", "ī"),
    ("u", "ū"),
    ("ṛ", "ṝ"),
    ("ḷ", "ḹ"),
    ("e", "ai"),
    ("o", "au"),
    ("aṃ", "aḥ"),
];

/// Extra letters and tithi hit by a planet's own position.
fn hit_by_position(position: &VedicPosition, star: Nakshatra28) -> Vec<&'static str> {
    let mut hit: Vec<&str> = match star.name() {
        "Ardra" => vec!["gha", "ṅa", "cha"],
        "Hasta" => vec!["ṣa", "ṇa", "ṭha"],
        "Purva Ashadha" => vec!["dha", "pha", "ḍha"],
        "Uttara Bhadrapada" => vec!["tha", "jha", "ña"],
        _ => Vec::new(),
    };
    // The first and last quarters meeting at a corner of the outer ring.
    let corner = matches!(
        (star.name(), position.pada),
        ("Bharani" | "Ashlesha" | "Vishakha" | "Shravana", 4)
            | ("Krittika" | "Magha" | "Anuradha" | "Dhanishta", 1)
    );
    if corner {
        hit.extend(["a", "ā", "i", "ī", "Purna (Saturday)"]);
    }
    hit
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SbcTransit {
    pub planet: VedicPlanet,
    pub nakshatra: Nakshatra28,
    pub row: u8,
    pub col: u8,
    pub motion: SbcMotion,
    pub active_vedha: VedhaDirection,
    pub left: Vec<SbcCell>,
    pub front: Vec<SbcCell>,
    pub right: Vec<SbcCell>,
    /// Hit besides the squares of the active vedha: paired letters, the letters
    /// of a central star and the vowels and tithi of a corner.
    pub also_hit: Vec<String>,
}

impl SbcTransit {
    fn new(position: &VedicPosition) -> Self {
        let nakshatra = Nakshatra28::from_longitude(position.sidereal_deg);
        let (row, col) = square_of(nakshatra);
        let motion = motion(position);
        let active_vedha = match motion {
            SbcMotion::Retrograde => VedhaDirection::Right,
            SbcMotion::Fast => VedhaDirection::Left,
            SbcMotion::Mean => VedhaDirection::Front,
        };
        let left = vedha_cells(nakshatra, VedhaDirection::Left);
        let front = vedha_cells(nakshatra, VedhaDirection::Front);
        let right = vedha_cells(nakshatra, VedhaDirection::Right);
        let active = match active_vedha {
            VedhaDirection::Left => &left,
            VedhaDirection::Front => &front,
            VedhaDirection::Right => &right,
        };
        let pierced = |label: &str| active.iter().any(|c| c.label == label);
        let mut also_hit: Vec<String> = Vec::new();
        let positional = hit_by_position(position, nakshatra);
        let paired = PAIRS.iter().flat_map(|&(x, y)| {
            [(x, y), (y, x)]
                .into_iter()
                .filter(|&(from, _)| pierced(from) || positional.contains(&from))
                .map(|(_, to)| to)
        });
        for label in positional.iter().copied().chain(paired) {
            if !pierced(label) && !also_hit.iter().any(|l| l == label) {
                also_hit.push(label.to_string());
            }
        }
        Self {
            planet: position.planet,
            nakshatra,
            row: row as u8,
            col: col as u8,
            motion,
            active_vedha,
            left,
            front,
            right,
            also_hit,
        }
    }
}

/// Stars counted from the janma nakshatra that the text reads for vedha.
const NATAL_STARS: [(&str, u8); 9] = [
    ("janma", 1),
    ("karma", 10),
    ("sanghatika", 16),
    ("samudayika", 18),
    ("adhana", 19),
    ("vinasha", 23),
    ("jati", 26),
    ("desha", 27),
    ("abhisheka", 28),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SbcNatalStar {
    pub name: String,
    pub count: u8,
    pub nakshatra: Nakshatra28,
    pub occupied_by: Vec<VedicPlanet>,
    /// Planets whose active vedha reaches the star.
    pub pierced_by: Vec<VedicPlanet>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SarvatobhadraChakra {
    pub transits: Vec<SbcTransit>,
    pub natal_stars: Vec<SbcNatalStar>,
}

impl SarvatobhadraChakra {
    /// The grahas of `transit`, read against the Moon of `natal`.
    pub fn calculate(natal: &VedicChart, transit: &VedicChart) -> Self {
        let moon = natal
            .planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Moon)
            .map_or(0.0, |p| p.sidereal_deg);
        let janma = Nakshatra28::from_longitude(moon);
        let transits: Vec<SbcTransit> = transit.planets.iter().map(SbcTransit::new).collect();
        let natal_stars = NATAL_STARS
            .iter()
            .map(|&(name, count)| {
                let nakshatra = janma.nth(count);
                let pierces = |t: &&SbcTransit| {
                    let active = match t.active_vedha {
                        VedhaDirection::Left => &t.left,
                        VedhaDirection::Front => &t.front,
                        VedhaDirection::Right => &t.right,
                    };
                    active.iter().any(|c| c.label == nakshatra.name())
                };
                SbcNatalStar {
                    name: name.to_string(),
                    count,
                    nakshatra,
                    occupied_by: transits
                        .iter()
                        .filter(|t| t.nakshatra == nakshatra)
                        .map(|t| t.planet)
                        .collect(),
                    pierced_by: transits.iter().filter(pierces).map(|t| t.planet).collect(),
                }
            })
            .collect();
        Self {
            transits,
            natal_stars,
        }
    }
}
