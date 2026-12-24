//! The interpretation handbook speaks only for engines that produced a result.

use crate::dto::*;
use crate::facade;
use crate::lexicon::build_handbook;
use chrono::{TimeZone, Utc};
use eon_saju::analysis::structure::StructureType;

fn birth() -> AnalysisInput {
    AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.978)
}

fn analyze(input: AnalysisInput) -> SynthesizedOmniAnalysis {
    let at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    facade::analyze_all_synthesized_at(input, true, None, at).expect("combined analysis")
}

/// Every sentence the handbook writes itself; the symbol decoders name their own engine.
fn prose(handbook: &InterpretationHandbook) -> String {
    let mut parts = vec![handbook.core_essence_summary.clone()];
    for guideline in &handbook.synthesis_guidelines {
        parts.push(guideline.combined_insight.clone());
        parts.push(guideline.strategic_action.clone());
    }
    parts.extend(handbook.tactical_dos.iter().cloned());
    parts.extend(handbook.tactical_donts.iter().cloned());
    parts.join("\n")
}

#[test]
fn engines_that_did_not_run_are_not_cited() {
    // Without a birth time only Saju and Numerology produce a result.
    let omni = analyze(birth().with_unknown_time(true));
    assert!(omni.vedic.is_none() && omni.western.is_none());
    assert!(omni.qimen.is_none());

    let text = prose(&omni.handbook);
    for absent in ["Vedic", "Western", "QiMen"] {
        assert!(!text.contains(absent), "{absent} is cited in:\n{text}");
    }
    assert!(
        text.contains("BaZi") && text.contains("numerolog"),
        "{text}"
    );
}

#[test]
fn every_engine_that_ran_is_cited() {
    let text = prose(&analyze(birth()).handbook);
    for present in ["BaZi", "Vedic", "Western", "QiMen", "numerolog"] {
        assert!(text.contains(present), "{present} is missing in:\n{text}");
    }
}

#[test]
fn a_vedic_wealth_yoga_is_claimed_only_when_one_was_found() {
    let mut omni = analyze(birth());
    // A wealth structure selects the wealth guideline by itself.
    omni.saju.report.structure.structure = StructureType::PianCai;
    let vedic = omni.vedic.as_mut().expect("Vedic result");
    vedic.report.yogas.clear();

    let handbook = build_handbook(&omni.saju, omni.vedic.as_ref(), None, None, None, None);
    let insight = &handbook.synthesis_guidelines[0].combined_insight;
    assert!(
        !insight.contains("Dhana") && !insight.contains("Raja"),
        "{insight}"
    );
}

#[test]
fn tian_fu_the_minor_star_is_not_read_as_tian_fu_the_major_star() {
    use crate::lexicon::zwds::interpret_major_star;
    use eon_zwds::ZwdsStar;

    let name = |star: ZwdsStar| format!("{star:?}");
    assert!(interpret_major_star(&name(ZwdsStar::TianFu)).is_some());
    assert!(interpret_major_star(&name(ZwdsStar::TianFu2)).is_none());
}
