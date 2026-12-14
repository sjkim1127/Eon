//! Versioned cross-platform result fixtures (issue #71).
//!
//! The fixture file (`fixtures/eon-fixtures.jsonl`) holds, for every workload
//! and every input of the `--quick` corpus, the canonical result produced by
//! the Eon version named in its header. A comparison sorts each input into one
//! of these outcomes:
//!
//! | outcome | meaning | fails? |
//! |---|---|---|
//! | `exact` | discrete text equal, every float bit-identical | no |
//! | `within_tolerance` | discrete equal, floats within [`DEGREE_TOLERANCE`] / [`SECOND_TOLERANCE`] | no |
//! | `boundary_flip` | discrete text differs, but the expected result had a value within [`BOUNDARY_BAND`] of a flip edge | no, reported |
//! | `float_drift` | discrete equal, a float beyond tolerance | yes |
//! | `discrete_mismatch` | discrete text differs away from any edge | yes |
//! | `missing` / `extra` | an input is in only one of the two sets | yes |
//!
//! Nothing here reads the clock, the network or an ephemeris file.

use std::fmt::Write as _;

use serde_json::{json, Value};

use crate::corpus::InputSet;
use crate::workloads::{Canonical, Context, Workload};

/// Version of the fixture file layout.
pub const FIXTURE_SCHEMA: u32 = 1;
/// Largest accepted difference for angular values (degrees, degrees/day).
/// 1e-9° is about 3.6 micro-arcseconds, far below any published ephemeris
/// accuracy, yet well above last-bit libm differences between platforms.
pub const DEGREE_TOLERANCE: f64 = 1e-9;
/// Largest accepted difference for derived instants (luck and dasha starts):
/// they are rounded to whole seconds, so a last-bit change can move them by one.
pub const SECOND_TOLERANCE: i64 = 1;
/// A discrete flip is classed as a boundary flip when the expected result had
/// a deciding value within this distance (in its own unit) of the flip edge.
pub const BOUNDARY_BAND: f64 = 1e-6;

/// Path of the committed fixture file.
pub fn fixture_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/eon-fixtures.jsonl")
}

/// Path of the fixture changelog that every fixture change must cite.
pub fn changelog_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/CHANGELOG.md")
}

/// One input's result.
#[derive(Debug, Clone)]
pub struct Record {
    pub workload: String,
    pub set: String,
    pub index: usize,
    pub result: Canonical,
}

impl Record {
    fn key(&self) -> (String, String, usize) {
        (self.workload.clone(), self.set.clone(), self.index)
    }

    /// True when both records hold the same answer bit for bit.
    pub fn same_bits(&self, other: &Record) -> bool {
        let (a, b) = (&self.result, &other.result);
        self.key() == other.key()
            && a.discrete == b.discrete
            && a.failed == b.failed
            && a.seconds == b.seconds
            && a.degrees.len() == b.degrees.len()
            && a.degrees
                .iter()
                .zip(&b.degrees)
                .all(|(x, y)| x.to_bits() == y.to_bits())
            && a.margin.map(f64::to_bits) == b.margin.map(f64::to_bits)
    }
}

/// Order in which inputs are evaluated (results are always returned in input order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Forward,
    Reverse,
}

/// Computes every fixture record: all workloads × all input sets of the quick
/// corpus. `threads` workers each take a contiguous slice of the evaluation order.
pub fn compute(order: Order, threads: usize) -> Vec<Record> {
    let mut out = Vec::new();
    for workload in Workload::ALL {
        for set in InputSet::ALL {
            let births = set.births(true);
            let mut indices: Vec<usize> = (0..births.len()).collect();
            if order == Order::Reverse {
                indices.reverse();
            }
            let chunk = indices.len().div_ceil(threads.max(1)).max(1);
            let mut results: Vec<Option<Canonical>> = vec![None; births.len()];
            let parts: Vec<Vec<(usize, Canonical)>> = std::thread::scope(|scope| {
                let handles: Vec<_> = indices
                    .chunks(chunk)
                    .map(|part| {
                        let births = &births;
                        scope.spawn(move || {
                            let ctx = Context::new();
                            part.iter()
                                .map(|&i| (i, workload.compute(&ctx, &births[i]).canonical()))
                                .collect()
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|h| h.join().expect("fixture worker panicked"))
                    .collect()
            });
            for (i, result) in parts.into_iter().flatten() {
                results[i] = Some(result);
            }
            out.extend(
                results
                    .into_iter()
                    .enumerate()
                    .map(|(index, result)| Record {
                        workload: workload.name().to_string(),
                        set: set.name().to_string(),
                        index,
                        result: result.expect("every input evaluated"),
                    }),
            );
        }
    }
    out
}

fn float_json(value: f64) -> Value {
    // JSON has no NaN/inf; keep them distinguishable from real numbers.
    if value.is_finite() {
        json!(value)
    } else {
        json!(value.to_string())
    }
}

fn float_from_json(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

/// Header written as the first line of the fixture file.
pub fn header(changelog_entry: &str) -> Value {
    json!({
        "schema": FIXTURE_SCHEMA,
        "kind": "eon-fixtures",
        "eon_version": env!("CARGO_PKG_VERSION"),
        "changelog_entry": changelog_entry,
        "corpus": "quick",
        "generated_on": {
            "target": env!("EON_BENCH_TARGET"),
            "rustc": env!("EON_BENCH_RUSTC"),
        },
        "tolerance": {
            "degrees": DEGREE_TOLERANCE,
            "seconds": SECOND_TOLERANCE,
            "boundary_band": BOUNDARY_BAND,
        },
    })
}

/// Serialises a header and records as JSON Lines.
pub fn to_jsonl(header: &Value, records: &[Record]) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "{header}");
    for r in records {
        let line = json!({
            "w": r.workload,
            "s": r.set,
            "i": r.index,
            "failed": r.result.failed,
            "discrete": r.result.discrete,
            "degrees": r.result.degrees.iter().map(|&v| float_json(v)).collect::<Vec<_>>(),
            "seconds": r.result.seconds,
            "margin": r.result.margin.map(float_json),
        });
        let _ = writeln!(text, "{line}");
    }
    text
}

/// Parses a fixture file into its header and records.
pub fn from_jsonl(text: &str) -> Result<(Value, Vec<Record>), String> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header: Value = serde_json::from_str(lines.next().ok_or("empty fixture file")?)
        .map_err(|e| format!("fixture header: {e}"))?;
    if header["schema"] != json!(FIXTURE_SCHEMA) {
        return Err(format!("unsupported fixture schema {}", header["schema"]));
    }
    let mut records = Vec::new();
    for (n, line) in lines.enumerate() {
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("fixture line {}: {e}", n + 2))?;
        let bad = || format!("fixture line {}: malformed record", n + 2);
        let degrees = v["degrees"]
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .map(|x| float_from_json(x).ok_or_else(bad))
            .collect::<Result<Vec<_>, _>>()?;
        let seconds = v["seconds"]
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .map(|x| x.as_i64().ok_or_else(bad))
            .collect::<Result<Vec<_>, _>>()?;
        records.push(Record {
            workload: v["w"].as_str().ok_or_else(bad)?.to_string(),
            set: v["s"].as_str().ok_or_else(bad)?.to_string(),
            index: v["i"].as_u64().ok_or_else(bad)? as usize,
            result: Canonical {
                discrete: v["discrete"].as_str().ok_or_else(bad)?.to_string(),
                float: String::new(),
                failed: v["failed"].as_bool().ok_or_else(bad)?,
                degrees,
                seconds,
                margin: if v["margin"].is_null() {
                    None
                } else {
                    Some(float_from_json(&v["margin"]).ok_or_else(bad)?)
                },
            },
        });
    }
    Ok((header, records))
}

/// Comparison of one input.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Exact,
    WithinTolerance { max_degrees: f64, max_seconds: i64 },
    BoundaryFlip { margin: f64 },
    FloatDrift { max_degrees: f64, max_seconds: i64 },
    DiscreteMismatch,
    Missing,
    Extra,
}

impl Outcome {
    pub fn name(&self) -> &'static str {
        match self {
            Outcome::Exact => "exact",
            Outcome::WithinTolerance { .. } => "within_tolerance",
            Outcome::BoundaryFlip { .. } => "boundary_flip",
            Outcome::FloatDrift { .. } => "float_drift",
            Outcome::DiscreteMismatch => "discrete_mismatch",
            Outcome::Missing => "missing",
            Outcome::Extra => "extra",
        }
    }

    pub fn is_failure(&self) -> bool {
        matches!(
            self,
            Outcome::FloatDrift { .. }
                | Outcome::DiscreteMismatch
                | Outcome::Missing
                | Outcome::Extra
        )
    }
}

fn differences(expected: &Canonical, actual: &Canonical) -> Option<(f64, i64)> {
    if expected.degrees.len() != actual.degrees.len()
        || expected.seconds.len() != actual.seconds.len()
    {
        return None;
    }
    let mut max_degrees = 0.0f64;
    for (a, b) in expected.degrees.iter().zip(&actual.degrees) {
        if a.to_bits() == b.to_bits() {
            continue;
        }
        let d = (a - b).abs();
        if !d.is_finite() {
            return None;
        }
        max_degrees = max_degrees.max(d);
    }
    let max_seconds = expected
        .seconds
        .iter()
        .zip(&actual.seconds)
        .map(|(a, b)| (a - b).abs())
        .max()
        .unwrap_or(0);
    Some((max_degrees, max_seconds))
}

/// Classifies one input.
pub fn classify(expected: &Canonical, actual: &Canonical) -> Outcome {
    if expected.discrete != actual.discrete || expected.failed != actual.failed {
        return match expected.margin {
            Some(m) if m < BOUNDARY_BAND => Outcome::BoundaryFlip { margin: m },
            _ => Outcome::DiscreteMismatch,
        };
    }
    match differences(expected, actual) {
        None => Outcome::FloatDrift {
            max_degrees: f64::INFINITY,
            max_seconds: i64::MAX,
        },
        Some((0.0, 0)) => Outcome::Exact,
        Some((max_degrees, max_seconds))
            if max_degrees <= DEGREE_TOLERANCE && max_seconds <= SECOND_TOLERANCE =>
        {
            Outcome::WithinTolerance {
                max_degrees,
                max_seconds,
            }
        }
        Some((max_degrees, max_seconds)) => Outcome::FloatDrift {
            max_degrees,
            max_seconds,
        },
    }
}

/// Compares two record sets and returns a machine-readable report plus
/// whether it contains failures.
pub fn compare(expected_header: &Value, expected: &[Record], actual: &[Record]) -> (Value, bool) {
    use std::collections::BTreeMap;
    let exp: BTreeMap<_, _> = expected.iter().map(|r| (r.key(), r)).collect();
    let act: BTreeMap<_, _> = actual.iter().map(|r| (r.key(), r)).collect();

    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut details = Vec::new();
    let mut max_degrees = 0.0f64;
    let mut max_seconds = 0i64;
    let mut failed = false;
    let keys: std::collections::BTreeSet<_> = exp.keys().chain(act.keys()).cloned().collect();
    for key in keys {
        let outcome = match (exp.get(&key), act.get(&key)) {
            (Some(e), Some(a)) => classify(&e.result, &a.result),
            (Some(_), None) => Outcome::Missing,
            (None, Some(_)) => Outcome::Extra,
            (None, None) => unreachable!(),
        };
        if let Outcome::WithinTolerance {
            max_degrees: d,
            max_seconds: s,
        } = outcome
        {
            max_degrees = max_degrees.max(d);
            max_seconds = max_seconds.max(s);
        }
        *counts.entry(outcome.name()).or_default() += 1;
        failed |= outcome.is_failure();
        if !matches!(outcome, Outcome::Exact | Outcome::WithinTolerance { .. }) {
            let mut detail = json!({
                "workload": key.0,
                "set": key.1,
                "index": key.2,
                "outcome": outcome.name(),
                "expected": exp.get(&key).map(|r| r.result.discrete.clone()),
                "actual": act.get(&key).map(|r| r.result.discrete.clone()),
            });
            match outcome {
                Outcome::BoundaryFlip { margin } => detail["margin"] = float_json(margin),
                Outcome::FloatDrift {
                    max_degrees,
                    max_seconds,
                } => {
                    detail["max_degrees"] = float_json(max_degrees);
                    detail["max_seconds"] = json!(max_seconds);
                }
                _ => {}
            }
            details.push(detail);
        }
    }
    let report = json!({
        "schema": FIXTURE_SCHEMA,
        "kind": "eon-fixture-report",
        "expected": {
            "eon_version": expected_header["eon_version"],
            "changelog_entry": expected_header["changelog_entry"],
            "generated_on": expected_header["generated_on"],
        },
        "actual": {
            "eon_version": env!("CARGO_PKG_VERSION"),
            "target": env!("EON_BENCH_TARGET"),
            "rustc": env!("EON_BENCH_RUSTC"),
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
        },
        "records": actual.len(),
        "outcomes": counts,
        "max_within_tolerance": { "degrees": max_degrees, "seconds": max_seconds },
        "passed": !failed,
        "details": details,
    });
    (report, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canon(discrete: &str, degrees: &[f64], seconds: &[i64], margin: Option<f64>) -> Canonical {
        Canonical {
            discrete: discrete.to_string(),
            float: String::new(),
            failed: false,
            degrees: degrees.to_vec(),
            seconds: seconds.to_vec(),
            margin,
        }
    }

    #[test]
    fn classification_covers_every_outcome() {
        let base = canon("a", &[10.0, 0.5], &[100], Some(0.2));
        assert_eq!(classify(&base, &base.clone()), Outcome::Exact);

        let nudged = canon("a", &[10.0 + 4e-10, 0.5], &[101], Some(0.2));
        assert!(matches!(
            classify(&base, &nudged),
            Outcome::WithinTolerance { .. }
        ));

        let drifted = canon("a", &[10.0 + 1e-6, 0.5], &[100], Some(0.2));
        assert!(matches!(
            classify(&base, &drifted),
            Outcome::FloatDrift { .. }
        ));
        let late = canon("a", &[10.0, 0.5], &[102], Some(0.2));
        assert!(classify(&base, &late).is_failure());

        let flipped = canon("b", &[10.0, 0.5], &[100], Some(0.2));
        assert_eq!(classify(&base, &flipped), Outcome::DiscreteMismatch);
        let edgy = canon("a", &[30.0 - 1e-8], &[], Some(1e-8));
        let edgy_flipped = canon("b", &[30.0 + 1e-8], &[], Some(1e-8));
        assert!(matches!(
            classify(&edgy, &edgy_flipped),
            Outcome::BoundaryFlip { .. }
        ));
        assert!(!classify(&edgy, &edgy_flipped).is_failure());

        let shorter = canon("a", &[10.0], &[100], Some(0.2));
        assert!(classify(&base, &shorter).is_failure());
    }

    #[test]
    fn jsonl_round_trips_bit_for_bit() {
        let records = vec![Record {
            workload: "w".into(),
            set: "s".into(),
            index: 3,
            result: canon(
                "x|y",
                &[0.1 + 0.2, -0.0, 1e-300, f64::NAN],
                &[-62_000_000_000, 7],
                None,
            ),
        }];
        let text = to_jsonl(&header("test"), &records);
        let (_, back) = from_jsonl(&text).expect("parses");
        assert_eq!(back.len(), 1);
        let (a, b) = (&records[0].result.degrees, &back[0].result.degrees);
        assert!(a
            .iter()
            .zip(b)
            .take(3)
            .all(|(x, y)| x.to_bits() == y.to_bits()));
        assert!(b[3].is_nan());
        assert_eq!(records[0].result.seconds, back[0].result.seconds);
        assert_eq!(back[0].result.margin, None);
    }

    #[test]
    fn jsonl_round_trips_many_values_exactly() {
        // serde_json's default float parser can be off by one ulp; the crate
        // enables `float_roundtrip` so fixture floats come back bit-exact.
        let mut x = 0x2545_f491_4f6c_dd1du64;
        let degrees: Vec<f64> = (0..20_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 11) as f64 / (1u64 << 53) as f64 * 720.0 - 360.0
            })
            .collect();
        let records = vec![Record {
            workload: "w".into(),
            set: "s".into(),
            index: 0,
            result: canon("x", &degrees, &[], None),
        }];
        let (_, back) = from_jsonl(&to_jsonl(&header("t"), &records)).expect("parses");
        let mismatches = degrees
            .iter()
            .zip(&back[0].result.degrees)
            .filter(|(a, b)| a.to_bits() != b.to_bits())
            .count();
        assert_eq!(mismatches, 0);
    }

    #[test]
    fn a_missing_or_extra_input_fails_the_comparison() {
        let r = |i| Record {
            workload: "w".into(),
            set: "s".into(),
            index: i,
            result: canon("a", &[], &[], None),
        };
        let (_, failed) = compare(&header("t"), &[r(0), r(1)], &[r(0)]);
        assert!(failed);
        let (_, failed) = compare(&header("t"), &[r(0)], &[r(0), r(1)]);
        assert!(failed);
        let (report, failed) = compare(&header("t"), &[r(0)], &[r(0)]);
        assert!(!failed);
        assert_eq!(report["outcomes"]["exact"], 1);
    }
}
