//! Behaviour of every engine when only the birth date is known.

use crate::dto::*;
use crate::error::ServiceError;
use crate::facade;

fn date_only() -> AnalysisInput {
    AnalysisInput::new(1990, 5, 15, 12, 0, "Asia/Seoul", 37.5665, 126.978).with_unknown_time(true)
}

#[test]
fn saju_runs_with_three_pillars_and_unknown_precision() {
    let input = SajuAnalysisInput::new(date_only(), true, false, None);
    assert_eq!(input.precision, BirthTimePrecision::UnknownTimeNoonProxy);

    let out = facade::analyze_saju(input).expect("three-pillar Saju must succeed");
    let p = &out.report.pillars;
    assert!(p.hour.is_none());
    assert!(out.report.strength.deuk_si.is_none());
    assert!(p.supplementary_pillars.myeonggung.is_none());
}

#[test]
fn time_dependent_engines_refuse_without_birth_time() {
    let base = date_only();
    assert!(matches!(
        facade::analyze_vedic(VedicAnalysisInput::new(base.clone(), None, None)),
        Err(ServiceError::BirthTimeRequired(_))
    ));
    assert!(matches!(
        facade::analyze_western(WesternAnalysisInput::new(base.clone(), "Placidus".into())),
        Err(ServiceError::BirthTimeRequired(_))
    ));
    assert!(matches!(
        facade::analyze_zwds(ZwdsAnalysisInput::new(base.clone(), true, None)),
        Err(ServiceError::BirthTimeRequired(_))
    ));
    assert!(matches!(
        facade::analyze_qimen(QimenAnalysisInput::new(base.clone(), true)),
        Err(ServiceError::BirthTimeRequired(_))
    ));
    assert!(matches!(
        facade::analyze_human_design(HumanDesignAnalysisInput::new(base.clone())),
        Err(ServiceError::BirthTimeRequired(_))
    ));
    assert!(matches!(
        facade::analyze_iching(SajuAnalysisInput::new(base, true, false, None)),
        Err(ServiceError::BirthTimeRequired(_))
    ));
}

#[test]
fn omni_analysis_reports_skipped_engines() {
    let omni = facade::analyze_all_synthesized(date_only(), true, Some("John Smith".into()))
        .expect("omni analysis must degrade gracefully");

    assert!(omni.vedic.is_none());
    assert!(omni.western.is_none());
    assert!(omni.zwds.is_none());
    assert!(omni.human_design.is_none());
    assert!(omni.qimen.is_none());
    assert!(
        omni.numerology.is_some(),
        "numerology does not need the birth time"
    );

    let skipped: Vec<&str> = omni
        .skipped_engines
        .iter()
        .map(|s| s.engine.as_str())
        .collect();
    for engine in [
        "Vedic astrology",
        "Western astrology",
        "Zi Wei Dou Shu",
        "Human Design",
        "QiMen DunJia",
    ] {
        assert!(
            skipped.contains(&engine),
            "{engine} should be reported as skipped"
        );
    }
}

#[test]
fn known_time_is_unaffected() {
    let known = AnalysisInput::new(1990, 5, 15, 12, 0, "Asia/Seoul", 37.5665, 126.978);
    let omni = facade::analyze_all_synthesized(known, true, None).unwrap();
    assert!(omni.vedic.is_some());
    assert!(omni.skipped_engines.is_empty());
    assert!(omni.saju.report.pillars.hour.is_some());
}

#[test]
fn every_engine_without_a_result_is_reported_once() {
    // Numerology needs a positive year, so a BCE birth fails it whatever the birth time.
    let bce = AnalysisInput::new(-500, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.978);

    for unknown_time in [false, true] {
        let input = bce.clone().with_unknown_time(unknown_time);
        let omni = facade::analyze_all_synthesized(input, true, None).unwrap();

        let missing: Vec<&str> = [
            ("Vedic astrology", omni.vedic.is_none()),
            ("Western astrology", omni.western.is_none()),
            ("Zi Wei Dou Shu", omni.zwds.is_none()),
            ("Human Design", omni.human_design.is_none()),
            ("QiMen DunJia", omni.qimen.is_none()),
            ("Numerology", omni.numerology.is_none()),
        ]
        .into_iter()
        .filter_map(|(engine, missing)| missing.then_some(engine))
        .collect();
        assert!(missing.contains(&"Numerology"));

        let skipped: Vec<&str> = omni
            .skipped_engines
            .iter()
            .map(|s| s.engine.as_str())
            .collect();
        assert_eq!(skipped, missing, "unknown_time = {unknown_time}");

        // The reason is the engine's own, not the birth-time text.
        let numerology = omni.skipped_engines.last().unwrap();
        assert!(
            numerology.reason.contains("Birth year must be positive"),
            "{}",
            numerology.reason
        );
    }
}
