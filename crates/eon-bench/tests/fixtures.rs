//! Cross-platform fixture contract (issue #71).
//!
//! `fixtures_match_the_committed_corpus` recomputes every fixture record and
//! compares it with `fixtures/eon-fixtures.jsonl` (see `eon_bench::fixtures`
//! for the outcome classes). It writes a machine-readable report to
//! `target/tmp/eon-fixture-report.json`, which CI uploads per platform.
//!
//! Fixtures are never rewritten silently. To accept a deliberate change, add a
//! `## <entry-id>` section to `fixtures/CHANGELOG.md` explaining what changed
//! and whether it alters downstream replays, then run
//!
//! ```text
//! EON_BLESS_FIXTURES=<entry-id> cargo test --release -p eon-bench --test fixtures
//! ```

use eon_bench::fixtures::{self, Order};

#[test]
fn fixtures_match_the_committed_corpus() {
    let actual = fixtures::compute(Order::Forward, 1);

    if let Ok(entry) = std::env::var("EON_BLESS_FIXTURES") {
        let changelog = std::fs::read_to_string(fixtures::changelog_path()).unwrap_or_default();
        assert!(
            changelog.lines().any(|l| l.trim() == format!("## {entry}")),
            "add a `## {entry}` section to fixtures/CHANGELOG.md before blessing"
        );
        let text = fixtures::to_jsonl(&fixtures::header(&entry), &actual);
        std::fs::write(fixtures::fixture_path(), text).expect("write fixtures");
        eprintln!("wrote {} fixture records ({entry})", actual.len());
        return;
    }

    let text = std::fs::read_to_string(fixtures::fixture_path()).expect("read fixtures");
    let (header, expected) = fixtures::from_jsonl(&text).expect("parse fixtures");
    let changelog = std::fs::read_to_string(fixtures::changelog_path()).expect("read changelog");
    let entry = header["changelog_entry"].as_str().unwrap_or_default();
    assert!(
        changelog.lines().any(|l| l.trim() == format!("## {entry}")),
        "fixture header cites changelog entry {entry:?}, which fixtures/CHANGELOG.md lacks"
    );

    let (report, failed) = fixtures::compare(&header, &expected, &actual);
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("eon-fixture-report.json");
    std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap() + "\n")
        .expect("write report");
    eprintln!(
        "fixture report: {} -> {}",
        report["outcomes"],
        path.display()
    );
    for detail in report["details"].as_array().into_iter().flatten() {
        eprintln!("  {detail}");
    }
    assert!(
        !failed,
        "results differ from the committed fixtures; see {}",
        path.display()
    );
}

#[test]
fn results_do_not_depend_on_evaluation_order_or_threads() {
    let forward = fixtures::compute(Order::Forward, 1);
    let reverse = fixtures::compute(Order::Reverse, 3);
    assert_eq!(forward.len(), reverse.len());
    for (a, b) in forward.iter().zip(&reverse) {
        assert!(
            a.same_bits(b),
            "{} / {} #{} differs between runs",
            a.workload,
            a.set,
            a.index
        );
    }
}
