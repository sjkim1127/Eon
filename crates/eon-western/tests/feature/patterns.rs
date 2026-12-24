//! Real charts (Skyfield with DE440s, cross-checked with celestine). Only
//! patterns made of Sun..Pluto are compared, and house Stelliums are ignored.

use crate::utc;
use eon_western::{calculate_western, AspectPatternData, AspectPatternType, SIGN_NAMES};
use std::collections::BTreeSet;

const PLANETS: [&str; 10] = [
    "Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune", "Pluto",
];

fn describe(p: &AspectPatternData) -> Option<String> {
    if !p.planets.iter().all(|n| PLANETS.contains(&n.as_str())) {
        return None;
    }
    let names = p.planets.join(",");
    if p.pattern_type == AspectPatternType::Stellium {
        let sign = p.sign_index?;
        return Some(format!(
            "Stellium {} {names}",
            SIGN_NAMES[usize::from(sign)]
        ));
    }
    Some(format!("{:?} {names}", p.pattern_type))
}

fn check(time: &str, expected: &[&str]) {
    let chart = calculate_western(utc(time), 0.0, 0.0, 'P').unwrap();
    let found: Vec<String> = chart.aspect_patterns.iter().filter_map(describe).collect();
    let set: BTreeSet<&str> = found.iter().map(String::as_str).collect();
    assert_eq!(set.len(), found.len(), "duplicates in {found:#?}");
    assert_eq!(set, expected.iter().copied().collect(), "{time}");
}

#[test]
fn r1_eclipse_grand_cross_of_1999() {
    check(
        "1999-08-11T11:03:00Z",
        &[
            "GrandCross Sun,Uranus,Mars,Saturn",
            "GrandCross Moon,Uranus,Mars,Saturn",
            "TSquare Sun,Uranus,Mars",
            "TSquare Sun,Uranus,Saturn",
            "TSquare Moon,Uranus,Mars",
            "TSquare Moon,Uranus,Saturn",
            "TSquare Mercury,Neptune,Jupiter",
            "TSquare Mars,Saturn,Sun",
            "TSquare Mars,Saturn,Moon",
            "TSquare Mars,Saturn,Uranus",
            "Stellium Leo Sun,Moon,Mercury",
        ],
    );
}

#[test]
fn k1_kite_of_2007() {
    check(
        "2007-03-10T12:00:00Z",
        &[
            "GrandTrine Venus,Jupiter,Saturn",
            "Kite Saturn,Venus,Jupiter,Neptune",
            "Stellium Sagittarius Moon,Jupiter,Pluto",
            "Stellium Aquarius Mercury,Mars,Neptune",
        ],
    );
}

#[test]
fn m1_mystic_rectangles_of_2026() {
    check(
        "2026-08-12T12:00:00Z",
        &[
            "GrandTrine Venus,Uranus,Pluto",
            "TSquare Venus,Neptune,Mars",
            "MysticRectangle Mercury,Pluto,Neptune,Venus",
            "MysticRectangle Venus,Neptune,Pluto,Jupiter",
            "Kite Pluto,Venus,Uranus,Mercury",
            "Kite Pluto,Venus,Uranus,Jupiter",
            "Kite Venus,Uranus,Pluto,Neptune",
            "Stellium Leo Sun,Moon,Mercury,Jupiter",
        ],
    );
}
