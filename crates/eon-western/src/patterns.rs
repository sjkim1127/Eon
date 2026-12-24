//! Grand Cross, Kite, Mystic Rectangle and Stellium detection.
//!
//! The figures are built from the chart's aspect list over planet indices; the
//! angles (`ASC`, `MC`) and the South Node take no part.

use crate::WesternPlanetData;
use crate::{AspectPatternData, AspectPatternType, AspectType, WesternAspectData, SIGN_NAMES};

/// Sun to Pluto: the bodies that can form a Stellium.
const STELLIUM_IDS: std::ops::RangeInclusive<i32> = 0..=9;
const STELLIUM_MIN: usize = 3;

fn bit(aspect: AspectType) -> u16 {
    1 << aspect as u16
}

/// Aspects between planets, by their position in the planet list.
struct Lookup {
    size: usize,
    bits: Vec<u16>,
}

impl Lookup {
    fn new(planets: &[&WesternPlanetData], aspects: &[WesternAspectData]) -> Self {
        let size = planets.len();
        let mut bits = vec![0; size * size];
        for aspect in aspects {
            for (i, a) in planets.iter().enumerate() {
                if a.name != aspect.body_a_name {
                    continue;
                }
                for (j, b) in planets.iter().enumerate() {
                    if b.name == aspect.body_b_name && i != j {
                        bits[i * size + j] |= bit(aspect.aspect_type);
                        bits[j * size + i] |= bit(aspect.aspect_type);
                    }
                }
            }
        }
        Self { size, bits }
    }

    fn has(&self, aspect: AspectType, a: usize, b: usize) -> bool {
        self.bits[a * self.size + b] & bit(aspect) != 0
    }

    fn opposed(&self, a: usize, b: usize) -> bool {
        self.has(AspectType::Opposition, a, b)
    }

    fn square(&self, a: usize, b: usize) -> bool {
        self.has(AspectType::Square, a, b)
    }

    fn trine(&self, a: usize, b: usize) -> bool {
        self.has(AspectType::Trine, a, b)
    }

    fn sextile(&self, a: usize, b: usize) -> bool {
        self.has(AspectType::Sextile, a, b)
    }
}

/// The three ways to split four planets (in list order) into two pairs. The
/// first planet of the first pair is the earliest of the four.
fn pairings(size: usize) -> impl Iterator<Item = [(usize, usize); 2]> {
    (0..size).flat_map(move |i| {
        (i + 1..size).flat_map(move |j| {
            (j + 1..size).flat_map(move |k| {
                (k + 1..size)
                    .flat_map(move |l| [[(i, j), (k, l)], [(i, k), (j, l)], [(i, l), (j, k)]])
            })
        })
    })
}

fn pattern(
    pattern_type: AspectPatternType,
    name: &str,
    planets: Vec<String>,
    interpretation: String,
) -> AspectPatternData {
    AspectPatternData {
        pattern_type,
        name: name.to_string(),
        name_kr: name.to_string(),
        planets,
        interpretation,
        sign_index: None,
        house_number: None,
    }
}

fn grand_crosses(names: &[&str], lookup: &Lookup, out: &mut Vec<AspectPatternData>) {
    let mut seen = Vec::new();
    for [(a, a2), (b, b2)] in pairings(names.len()) {
        let is_cross = lookup.opposed(a, a2)
            && lookup.opposed(b, b2)
            && [(a, b), (a, b2), (a2, b), (a2, b2)]
                .iter()
                .all(|&(x, y)| lookup.square(x, y));
        let set = sorted([a, a2, b, b2]);
        if !is_cross || seen.contains(&set) {
            continue;
        }
        seen.push(set);
        let [a, a2, b, b2] = [a, a2, b, b2].map(|i| names[i]);
        out.push(pattern(
            AspectPatternType::GrandCross,
            "Grand Cross",
            [a, a2, b, b2].map(str::to_string).to_vec(),
            format!(
                "{a} opposes {a2} and {b} opposes {b2}, and each body of one opposition squares both bodies of the other."
            ),
        ));
    }
}

fn kites(names: &[&str], lookup: &Lookup, out: &mut Vec<AspectPatternData>) {
    let size = names.len();
    for i in 0..size {
        for j in i + 1..size {
            for k in j + 1..size {
                if !(lookup.trine(i, j) && lookup.trine(i, k) && lookup.trine(j, k)) {
                    continue;
                }
                for (v, w1, w2) in [(i, j, k), (j, i, k), (k, i, j)] {
                    for t in 0..size {
                        if !(lookup.opposed(v, t) && lookup.sextile(t, w1) && lookup.sextile(t, w2))
                        {
                            continue;
                        }
                        let [v, w1, w2, t] = [v, w1, w2, t].map(|i| names[i]);
                        out.push(pattern(
                            AspectPatternType::Kite,
                            "Kite",
                            [v, w1, w2, t].map(str::to_string).to_vec(),
                            format!(
                                "{v}, {w1} and {w2} form a grand trine; {t} opposes {v} and makes sextiles to {w1} and {w2}."
                            ),
                        ));
                    }
                }
            }
        }
    }
}

fn mystic_rectangles(names: &[&str], lookup: &Lookup, out: &mut Vec<AspectPatternData>) {
    let mut seen = Vec::new();
    for [(a, a2), (x, y)] in pairings(names.len()) {
        if !(lookup.opposed(a, a2) && lookup.opposed(x, y)) {
            continue;
        }
        for (c, c2) in [(x, y), (y, x)] {
            let set = sorted([a, a2, c, c2]);
            if !(lookup.trine(a, c)
                && lookup.trine(a2, c2)
                && lookup.sextile(a, c2)
                && lookup.sextile(a2, c))
                || seen.contains(&set)
            {
                continue;
            }
            seen.push(set);
            let [a, a2, c, c2] = [a, a2, c, c2].map(|i| names[i]);
            out.push(pattern(
                AspectPatternType::MysticRectangle,
                "Mystic Rectangle",
                [a, a2, c, c2].map(str::to_string).to_vec(),
                format!(
                    "{a} opposes {a2} and {c} opposes {c2}, joined by trines ({a}-{c}, {a2}-{c2}) and sextiles ({a}-{c2}, {a2}-{c})."
                ),
            ));
        }
    }
}

fn sorted(mut set: [usize; 4]) -> [usize; 4] {
    set.sort_unstable();
    set
}

/// Three or more of Sun..Pluto in one sign or in one house. A sign group and a
/// house group with the same members are one entry.
fn stelliums(planets: &[WesternPlanetData], out: &mut Vec<AspectPatternData>) {
    let members = |key: &dyn Fn(&WesternPlanetData) -> usize, value: usize| -> Vec<String> {
        planets
            .iter()
            .filter(|p| STELLIUM_IDS.contains(&p.id) && key(p) == value)
            .map(|p| p.name.clone())
            .collect()
    };
    let start = out.len();
    for sign in 0..12u8 {
        let names = members(&|p| p.sign_index, usize::from(sign));
        if names.len() < STELLIUM_MIN {
            continue;
        }
        let text = format!(
            "{} share the sign {}.",
            names.join(", "),
            SIGN_NAMES[usize::from(sign)]
        );
        let mut entry = pattern(AspectPatternType::Stellium, "Stellium", names, text);
        entry.sign_index = Some(sign);
        out.push(entry);
    }
    for house in 1..=12u8 {
        let names = members(&|p| p.house_number, usize::from(house));
        if names.len() < STELLIUM_MIN {
            continue;
        }
        let text = format!("{} share house {house}.", names.join(", "));
        match out[start..].iter_mut().find(|e| e.planets == names) {
            Some(entry) => {
                entry.house_number = Some(house);
                entry.interpretation = format!(
                    "{} The same bodies share house {house}.",
                    entry.interpretation
                );
            }
            None => {
                let mut entry = pattern(AspectPatternType::Stellium, "Stellium", names, text);
                entry.house_number = Some(house);
                out.push(entry);
            }
        }
    }
}

/// Appends the Grand Crosses, Kites, Mystic Rectangles and Stelliums.
pub(crate) fn push_extended_patterns(
    patterns: &mut Vec<AspectPatternData>,
    planets: &[WesternPlanetData],
    aspects: &[WesternAspectData],
) {
    let bodies: Vec<&WesternPlanetData> =
        planets.iter().filter(|p| p.name != "South Node").collect();
    let names: Vec<&str> = bodies.iter().map(|p| p.name.as_str()).collect();
    let lookup = Lookup::new(&bodies, aspects);
    grand_crosses(&names, &lookup, patterns);
    kites(&names, &lookup, patterns);
    mystic_rectangles(&names, &lookup, patterns);
    stelliums(planets, patterns);
}

#[cfg(test)]
mod tests {
    //! Synthetic charts computed by hand from the rules and the standard orbs.

    use super::*;
    use crate::{chart_aspects, detect_aspect_patterns};
    use std::collections::BTreeSet;

    const ORDER: [&str; 10] = [
        "Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune",
        "Pluto",
    ];

    /// Bodies (in planet-list order) with a longitude and a house.
    fn chart(bodies: &[(&str, f64, usize)]) -> Vec<WesternPlanetData> {
        let mut planets: Vec<WesternPlanetData> = bodies
            .iter()
            .map(|&(name, longitude, house_number)| WesternPlanetData {
                id: ORDER.iter().position(|n| *n == name).unwrap() as i32,
                name: name.to_string(),
                longitude,
                speed: 0.0,
                is_retrograde: false,
                sign_index: (longitude / 30.0).floor() as usize,
                degree_in_sign: longitude % 30.0,
                house_number,
            })
            .collect();
        planets.sort_by_key(|p| p.id);
        planets
    }

    fn found(planets: &[WesternPlanetData]) -> BTreeSet<String> {
        let bodies: Vec<(&str, f64, f64)> = planets
            .iter()
            .map(|p| (p.name.as_str(), p.longitude, p.speed))
            .collect();
        let patterns = detect_aspect_patterns(planets, &chart_aspects(&bodies));
        let described: Vec<String> = patterns
            .iter()
            .map(|p| {
                let mut text = format!("{:?} {}", p.pattern_type, p.planets.join(","));
                if let Some(sign) = p.sign_index {
                    text.push_str(&format!(" sign={sign}"));
                }
                if let Some(house) = p.house_number {
                    text.push_str(&format!(" house={house}"));
                }
                text
            })
            .collect();
        let set: BTreeSet<String> = described.iter().cloned().collect();
        assert_eq!(set.len(), described.len(), "duplicates: {described:?}");
        set
    }

    fn set(expected: &[&str]) -> BTreeSet<String> {
        expected.iter().map(|s| (*s).to_string()).collect()
    }

    /// V1-V10: every body in its own house.
    fn spread(bodies: &[(&str, f64)]) -> Vec<WesternPlanetData> {
        let bodies: Vec<(&str, f64, usize)> = bodies
            .iter()
            .enumerate()
            .map(|(i, &(n, l))| (n, l, i + 1))
            .collect();
        chart(&bodies)
    }

    fn check(id: &str, bodies: &[(&str, f64)], expected: &[&str]) {
        assert_eq!(found(&spread(bodies)), set(expected), "{id}");
    }

    const CROSS: [&str; 5] = [
        "TSquare Sun,Moon,Mars",
        "TSquare Sun,Moon,Saturn",
        "TSquare Mars,Saturn,Sun",
        "TSquare Mars,Saturn,Moon",
        "GrandCross Sun,Moon,Mars,Saturn",
    ];

    #[test]
    fn v1_to_v3_grand_cross() {
        check(
            "V1",
            &[
                ("Sun", 10.0),
                ("Moon", 190.0),
                ("Mars", 100.0),
                ("Saturn", 280.0),
            ],
            &CROSS,
        );
        check(
            "V2",
            &[
                ("Sun", 5.0),
                ("Moon", 183.0),
                ("Mars", 97.0),
                ("Saturn", 271.0),
            ],
            &CROSS,
        );
        check(
            "V3",
            &[
                ("Sun", 10.0),
                ("Moon", 190.0),
                ("Mars", 100.0),
                ("Saturn", 288.5),
            ],
            &["TSquare Sun,Moon,Mars"],
        );
    }

    #[test]
    fn v4_to_v6_kite() {
        check(
            "V4",
            &[
                ("Sun", 0.0),
                ("Moon", 120.0),
                ("Mars", 240.0),
                ("Saturn", 180.0),
            ],
            &["GrandTrine Sun,Moon,Mars", "Kite Sun,Moon,Mars,Saturn"],
        );
        check(
            "V5",
            &[
                ("Sun", 15.0),
                ("Jupiter", 137.0),
                ("Neptune", 258.0),
                ("Venus", 199.0),
            ],
            &[
                "GrandTrine Sun,Jupiter,Neptune",
                "Kite Sun,Jupiter,Neptune,Venus",
            ],
        );
        check(
            "V6",
            &[
                ("Sun", 0.0),
                ("Moon", 120.0),
                ("Mars", 240.0),
                ("Saturn", 186.5),
            ],
            &["GrandTrine Sun,Moon,Mars"],
        );
    }

    #[test]
    fn v7_v8_mystic_rectangle() {
        check(
            "V7",
            &[
                ("Sun", 0.0),
                ("Moon", 60.0),
                ("Mars", 180.0),
                ("Saturn", 240.0),
            ],
            &["MysticRectangle Sun,Mars,Saturn,Moon"],
        );
        check(
            "V8",
            &[
                ("Sun", 10.0),
                ("Moon", 72.0),
                ("Mars", 188.0),
                ("Venus", 249.0),
            ],
            &["MysticRectangle Sun,Mars,Venus,Moon"],
        );
    }

    #[test]
    fn v9_v10_sign_stellium() {
        check(
            "V9",
            &[
                ("Sun", 65.0),
                ("Mercury", 72.0),
                ("Venus", 88.0),
                ("Moon", 200.0),
            ],
            &["Stellium Sun,Mercury,Venus sign=2"],
        );
        check(
            "V10",
            &[
                ("Sun", 59.9999),
                ("Mercury", 60.5),
                ("Venus", 89.99),
                ("Moon", 200.0),
            ],
            &[],
        );
    }

    #[test]
    fn v11_v12_house_stellium() {
        let v11 = chart(&[
            ("Sun", 65.0, 5),
            ("Mercury", 72.0, 5),
            ("Venus", 88.0, 5),
            ("Moon", 200.0, 9),
        ]);
        assert_eq!(
            found(&v11),
            set(&["Stellium Sun,Mercury,Venus sign=2 house=5"])
        );
        let v12 = chart(&[
            ("Sun", 65.0, 5),
            ("Mercury", 72.0, 6),
            ("Venus", 88.0, 6),
            ("Moon", 200.0, 6),
        ]);
        assert_eq!(
            found(&v12),
            set(&[
                "Stellium Sun,Mercury,Venus sign=2",
                "Stellium Moon,Mercury,Venus house=6",
            ])
        );
    }
}
