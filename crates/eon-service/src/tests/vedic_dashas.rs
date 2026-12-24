use crate::dto::*;
use crate::error::ServiceError;
use crate::facade;
use chrono::{TimeZone, Utc};

fn input(dashas: &[&str]) -> VedicAnalysisInput {
    let birth = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.9780);
    let now = Utc.with_ymd_and_hms(2026, 3, 1, 0, 0, 0).unwrap();
    let mut input = VedicAnalysisInput::new(birth, Some(false), Some(now));
    input.dashas = dashas.iter().map(|id| id.to_string()).collect();
    input
}

fn json(input: VedicAnalysisInput) -> serde_json::Value {
    serde_json::to_value(facade::analyze_vedic(input).expect("Vedic failed")).unwrap()
}

#[test]
fn extra_dashas_are_absent_unless_requested() {
    let value = json(input(&[]));
    assert!(value.get("dashas").is_none());
    let applicability = value["conditionalDashaApplicability"].as_array().unwrap();
    assert_eq!(applicability.len(), 8);
    assert_eq!(applicability[0]["system"], "shodashottari");
    assert_eq!(applicability[7]["system"], "shattrimsha");
    assert_eq!(
        value["tajikaReport"]["patyayiniDasha"]
            .as_array()
            .unwrap()
            .len(),
        8
    );
}

#[test]
fn all_dashas_fill_every_field_and_are_deterministic() {
    let value = json(input(&["all"]));
    let dashas = &value["dashas"];
    assert_eq!(dashas["conditional"].as_array().unwrap().len(), 8);
    for field in [
        "sthira",
        "drig",
        "sudasa",
        "narayana",
        "shoola",
        "sudarshana",
    ] {
        assert!(!dashas[field].is_null(), "{field}");
    }
    assert_eq!(dashas["sudarshana"]["completedAge"], 35);
    assert_eq!(dashas["sudarshana"]["months"].as_array().unwrap().len(), 12);
    assert!(dashas["drig"][0]["subPeriods"].is_array());
    assert_eq!(value, json(input(&["all"])));
}

#[test]
fn applicable_selects_the_systems_whose_condition_holds() {
    let result = facade::analyze_vedic(input(&["applicable"])).unwrap();
    let applying: Vec<_> = result
        .conditional_dasha_applicability
        .iter()
        .filter(|a| a.applies)
        .map(|a| a.system)
        .collect();
    let dashas = result.dashas.expect("requested");
    assert_eq!(
        dashas
            .conditional
            .iter()
            .map(|c| c.system)
            .collect::<Vec<_>>(),
        applying
    );
    assert!(dashas.conditional.iter().all(|c| c.applies));
    assert!(dashas.sthira.is_none() && dashas.sudarshana.is_none());
}

#[test]
fn dasha_levels_bound_the_depth() {
    let mut one = input(&["shattrimsha", "sudasa", "sudarshana"]);
    one.dasha_levels = Some(1);
    let dashas = facade::analyze_vedic(one).unwrap().dashas.unwrap();
    assert!(dashas.conditional[0].periods[0].sub_periods.is_empty());
    assert!(dashas.sudasa.unwrap().periods[0].sub_periods.is_empty());
    assert!(dashas.sudarshana.unwrap().months.is_empty());

    let mut three = input(&["shattrimsha", "sudarshana"]);
    three.dasha_levels = Some(3);
    let dashas = facade::analyze_vedic(three).unwrap().dashas.unwrap();
    let first = &dashas.conditional[0].periods[0];
    assert!(!first.sub_periods[0].sub_periods.is_empty());
    assert_eq!(dashas.sudarshana.unwrap().months[0].sub_periods.len(), 12);
}

#[test]
fn year_type_reaches_the_extra_dashas() {
    let mut savana = input(&["narayana", "shoola"]);
    savana.year_type = Some("Savana".to_string());
    let savana = facade::analyze_vedic(savana).unwrap().dashas.unwrap();
    let gregorian = facade::analyze_vedic(input(&["narayana", "shoola"]))
        .unwrap()
        .dashas
        .unwrap();
    assert!(savana.shoola.unwrap()[0].end_time < gregorian.shoola.unwrap()[0].end_time);
}

#[test]
fn bad_dasha_options_are_invalid_input() {
    let rejected = |input: VedicAnalysisInput, named: &str| match facade::analyze_vedic(input) {
        Err(ServiceError::InvalidInput(message)) => {
            assert!(message.contains(named), "{message}")
        }
        other => panic!("expected InvalidInput for {named}, got {other:?}"),
    };
    rejected(input(&["yogini"]), "yogini");
    let mut levels = input(&["drig"]);
    levels.dasha_levels = Some(4);
    rejected(levels, "dasha_levels");
    let mut years = input(&["drig"]);
    years.drig_years = Some("solar".to_string());
    rejected(years, "drig_years");
    let mut sign = input(&["sthira"]);
    sign.brahma_sign = Some(13);
    rejected(sign, "brahma_sign");
}

#[test]
fn gender_is_passed_to_the_yoga_engine_in_both_reports() {
    let mut with_gender = input(&[]);
    with_gender.gender = Some(eon_core::Gender::Female);
    let result = facade::analyze_vedic(with_gender).unwrap();
    let natal = result.chart.analysis_report.expect("natal report");
    let ids = |yogas: &[eon_vedic::yogas::YogaResult]| {
        yogas.iter().map(|y| y.id.clone()).collect::<Vec<_>>()
    };
    assert_eq!(ids(&natal.yogas), ids(&result.report.yogas));
}
