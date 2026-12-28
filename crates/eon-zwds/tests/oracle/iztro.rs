//! Cross-check `eon-zwds` charts against `iztro` 2.7.1 (`tests/fixtures/iztro_oracle.json`).
//!
//! Regenerate the fixture outside this repo (no npm files in Eon):
//!   NODE_PATH=/path/to/iztro/node_modules node scripts/gen_zwds_oracle.mjs \
//!     > crates/eon-zwds/tests/fixtures/iztro_oracle.json
//!
//! Note on calendar boundaries: Eon's default lunar calendar uses KST (UTC+9), while `iztro`
//! uses CST (UTC+8). Whenever a New Moon falls in 15:00–16:00 UTC (23:xx CST vs 00:xx KST the
//! next day), the two calendars differ by 1 lunar day. We verify 100% pure ZWDS parity on every
//! case via `build_chart_from_lunar`, full solar→lunar→ZWDS parity on every case with the
//! Chinese calendar, and on every non-boundary date with the Korean one.

use eon_core::birth::{BirthInfo, Gender};
use eon_zwds::calendar::lunar_to_birth_info;
use eon_zwds::chart::{
    build_chart_from_lunar, build_chart_with_options, LeapMonthRule, LunarStandard, ZwdsOptions,
};
use eon_zwds::types::{FiveElementsClass, ZwdsChart};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OracleFixture {
    iztro_version: String,
    cases: Vec<OracleCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLunarDate {
    lunar_year: i32,
    lunar_month: u32,
    lunar_day: u32,
    is_leap: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OracleCase {
    id: String,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    is_male: bool,
    fix_leap: bool,
    raw_lunar_date: RawLunarDate,
    soul_branch: String,
    body_branch: String,
    five_elements_class: String,
    soul_master: String,
    body_master: String,
    palaces: Vec<OraclePalace>,
    major_positions: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct OraclePalace {
    stem: String,
    branch: String,
}

fn bureau_hanja(class: FiveElementsClass) -> &'static str {
    match class {
        FiveElementsClass::Water2 => "水二局",
        FiveElementsClass::Wood3 => "木三局",
        FiveElementsClass::Metal4 => "金四局",
        FiveElementsClass::Earth5 => "土五局",
        FiveElementsClass::Fire6 => "火六局",
    }
}

/// Normalize Traditional Chinese star names emitted by `iztro` (`zh-TW`) to Eon's `hanja()`.
fn normalize_star(s: &str) -> &str {
    match s {
        "祿存" => "禄存",
        other => other,
    }
}

fn assert_matches_iztro(chart: &ZwdsChart, c: &OracleCase) {
    assert_eq!(
        chart.palaces[chart.soul_idx].earthly_branch, c.soul_branch,
        "{}: soul palace branch mismatch",
        c.id
    );
    assert_eq!(
        chart.palaces[chart.body_idx].earthly_branch, c.body_branch,
        "{}: body palace branch mismatch",
        c.id
    );
    assert_eq!(
        bureau_hanja(chart.five_elements),
        c.five_elements_class,
        "{}: five elements bureau mismatch",
        c.id
    );
    assert_eq!(
        chart.soul_master.hanja(),
        normalize_star(&c.soul_master),
        "{}: soul master mismatch",
        c.id
    );
    assert_eq!(
        chart.body_master.hanja(),
        normalize_star(&c.body_master),
        "{}: body master mismatch",
        c.id
    );

    for (i, op) in c.palaces.iter().enumerate() {
        let ep = &chart.palaces[i];
        assert_eq!(
            ep.earthly_branch, op.branch,
            "{}: palace[{i}] branch mismatch",
            c.id
        );
        assert_eq!(
            ep.heavenly_stem, op.stem,
            "{}: palace[{i}] stem mismatch",
            c.id
        );
    }

    let mut eon_majors = BTreeMap::new();
    for p in &chart.palaces {
        for s in &p.stars {
            if s.star.is_main_star() {
                eon_majors.insert(s.star.hanja().to_string(), p.earthly_branch.clone());
            }
        }
    }
    assert_eq!(eon_majors.len(), 14, "{}: expected 14 major stars", c.id);
    for (star_name, expected_branch) in &c.major_positions {
        let got = eon_majors
            .get(normalize_star(star_name))
            .unwrap_or_else(|| panic!("{}: missing major star {star_name}", c.id));
        assert_eq!(
            got, expected_branch,
            "{}: major star {star_name} branch mismatch",
            c.id
        );
    }
}

fn birth_for(c: &OracleCase) -> BirthInfo {
    BirthInfo::solar(c.year, c.month, c.day, c.hour, 0)
        .with_gender(if c.is_male {
            Gender::Male
        } else {
            Gender::Female
        })
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone()
}

fn load_fixture() -> OracleFixture {
    let raw = include_str!("../fixtures/iztro_oracle.json");
    let fixture: OracleFixture = serde_json::from_str(raw).unwrap();
    assert!(!fixture.iztro_version.is_empty());
    assert!(fixture.cases.len() >= 15);
    fixture
}

#[test]
fn matches_iztro_oracle_on_every_lunar_date() {
    let fixture = load_fixture();
    for c in &fixture.cases {
        let birth = birth_for(c);
        let mut lunar = lunar_to_birth_info(
            c.raw_lunar_date.lunar_year,
            c.raw_lunar_date.lunar_month,
            c.raw_lunar_date.lunar_day,
            c.raw_lunar_date.is_leap,
            c.hour,
        );
        if c.fix_leap && lunar.is_leap_month && lunar.day >= 16 {
            lunar.month = (lunar.month % 12) + 1;
        }
        let chart = build_chart_from_lunar(&lunar, &birth)
            .unwrap_or_else(|e| panic!("{}: failed to build chart: {e}", c.id));
        assert_matches_iztro(&chart, c);
    }
}

/// The options that reproduce `iztro`'s school rules for one case.
fn options_for(c: &OracleCase, lunar_standard: LunarStandard) -> ZwdsOptions {
    ZwdsOptions {
        leap_month_rule: if c.fix_leap {
            LeapMonthRule::SplitAtDay15
        } else {
            LeapMonthRule::KeepMonthNumber
        },
        // iztro timeIndex 12 shifts late-Zi (23:00-23:59) to the next solar day.
        late_zi_day_shift: c.hour == 23,
        lunar_standard,
        ..ZwdsOptions::default()
    }
}

#[test]
fn matches_iztro_oracle_end_to_end_with_the_chinese_calendar() {
    let fixture = load_fixture();
    for c in &fixture.cases {
        let options = options_for(c, LunarStandard::Chinese);
        let chart = build_chart_with_options(&birth_for(c), options)
            .unwrap_or_else(|e| panic!("{}: failed to build chart: {e}", c.id));
        assert_eq!(
            (
                chart.birth_lunar.year,
                chart.birth_lunar.day,
                chart.birth_lunar.is_leap_month
            ),
            (
                c.raw_lunar_date.lunar_year,
                c.raw_lunar_date.lunar_day,
                c.raw_lunar_date.is_leap
            ),
            "{}: lunar date",
            c.id
        );
        assert_matches_iztro(&chart, c);
    }
}

#[test]
fn matches_iztro_oracle_end_to_end_from_solar_dates() {
    let fixture = load_fixture();
    // Dates whose preceding New Moon fell in 15:00–16:00 UTC (23:xx CST vs 00:xx KST):
    // - 2012-06-19 15:02 UTC -> affects 2012-06-21
    // - 2020-02-23 15:32 UTC -> affects 2020-03-08
    let kst_cst_split = ["ref-2012-06-21-f-shen-kst-cst", "ref-2020-03-08-m-mao"];

    for c in &fixture.cases {
        let birth = birth_for(c);
        let options = options_for(c, LunarStandard::Korean);
        let chart = build_chart_with_options(&birth, options)
            .unwrap_or_else(|e| panic!("{}: failed to build chart: {e}", c.id));

        if kst_cst_split.contains(&c.id.as_str()) {
            assert_eq!(
                chart.birth_lunar.day + 1,
                c.raw_lunar_date.lunar_day,
                "{}: expected documented KST/CST 1-day New Moon shift",
                c.id
            );
            continue;
        }
        assert_matches_iztro(&chart, c);
    }
}

#[path = "../vectors/brightness.rs"]
mod brightness;

#[path = "../vectors/iztro_full.rs"]
mod full;
