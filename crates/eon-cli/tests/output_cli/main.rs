//! The readable outputs carry the computed data, not only its headline.

use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_eon"))
        .args(args)
        .args(["--birth", "1990-05-15 10:30", "--gender", "m"])
        .output()
        .expect("eon runs");
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

fn assert_has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "missing {part:?} in:\n{text}");
    }
}

#[test]
fn saju_text_lists_ten_gods_balance_relations_and_major_luck() {
    assert_has(
        &run(&["saju", "--format", "text"]),
        &[
            "Ten gods (十神): Year ",
            "Elements (五行): Wood ",
            "Ten god balance: ",
            "Void (空亡): ",
            "Relations: ",
            "Major luck (大運): ",
            "(ages, pillar, stem/branch god, start)",
        ],
    );
}

#[test]
fn vedic_text_lists_planets_and_vimshottari_dasha() {
    assert_has(
        &run(&["vedic", "--format", "text"]),
        &[
            "Planets: Sun ",
            "Vimshottari mahadashas: from 1990-05-15, each until: Sun ",
            "Current dasha: ",
        ],
    );
}

#[test]
fn western_text_lists_major_aspects() {
    assert_has(
        &run(&["western", "--format", "text"]),
        &["Major aspects: ", "orb "],
    );
}

#[test]
fn zwds_text_lists_the_twelve_palaces() {
    let text = run(&["zwds", "--format", "text"]);
    assert_has(&text, &["Twelve palaces:"]);
    let listed = text
        .lines()
        .skip_while(|line| *line != "Twelve palaces:")
        .skip(1)
        .take_while(|line| line.starts_with("- "))
        .count();
    assert_eq!(listed, 12, "{text}");
}

#[test]
fn analyze_readable_formats_carry_every_engine_detail() {
    for format in ["agent", "markdown"] {
        assert_has(
            &run(&["analyze", "--format", format, "--name", "John Smith"]),
            &[
                "**Ten gods (十神)**: ",
                "**Elements (五行)**: ",
                "**Spirit markers**: ",
                "**Major luck (大運)**: ",
                "**Planets**: Sun ",
                "**Vimshottari mahadashas**: ",
                "**Current dasha**: ",
                "**Western planets**: Sun ",
                "**Major aspects**: ",
                "**Twelve palaces**:",
                "**Nine palaces**:",
                "**Maturity Number**: ",
                "**Karmic debt**: ",
                "**Pinnacle cycles**: ",
            ],
        );
    }
}

#[test]
fn reports_do_not_repeat_identical_handbook_decoders() {
    for format in ["agent", "markdown"] {
        let text = run(&["analyze", "--format", format]);
        let remedies: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("- **Tactical Remedy**"))
            .collect();
        let unique: std::collections::BTreeSet<&str> = remedies.iter().copied().collect();
        assert!(!remedies.is_empty(), "{text}");
        assert_eq!(remedies.len(), unique.len(), "{format}: {remedies:#?}");
    }
}

#[test]
fn repeated_names_are_grouped() {
    let saju = run(&["saju", "--format", "text"]);
    assert_eq!(saju.matches("Wu-Gui Combination").count(), 1, "{saju}");
    assert_eq!(saju.matches("亡身煞").count(), 1, "{saju}");
    let western = run(&["western", "--format", "text"]);
    let aspects = western
        .lines()
        .find(|line| line.starts_with("Major aspects: "))
        .expect("aspect line");
    assert_eq!(aspects.matches("Opposition").count(), 1, "{aspects}");
}

#[test]
fn no_handbook_leaves_only_the_calculations() {
    for args in [
        &["analyze", "--format", "agent", "--no-handbook"][..],
        &["analyze", "--format", "markdown", "--no-handbook"][..],
        &["prompt", "--no-handbook"][..],
    ] {
        let text = run(args);
        assert_has(&text, &["**Ten gods (十神)**: ", "**Twelve palaces**:"]);
        for absent in ["Handbook", "Tactical", "Section 8"] {
            assert!(!text.contains(absent), "{args:?} has {absent:?}:\n{text}");
        }
    }
}

#[test]
fn no_handbook_is_refused_for_json() {
    let output = Command::new(env!("CARGO_BIN_EXE_eon"))
        .args(["analyze", "--format", "json", "--no-handbook"])
        .args(["--birth", "1990-05-15 10:30", "--gender", "m"])
        .output()
        .expect("eon runs");
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("JSON"), "{message}");
}
