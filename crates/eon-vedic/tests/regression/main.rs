//! Regression tests: recorded charts and reports that must not change.
//! `.github/workflows/vedic-regression.yml` runs this binary.

#[path = "../common/mod.rs"]
mod common;

#[path = "../fixtures/mod.rs"]
mod fixtures;

mod basic_chart;
mod fixture_cases;
mod user_chart;
mod varga_nakshatra_report;
mod yogakaraka;
