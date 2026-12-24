use crate::dto::{AnalysisInput, VedicAnalysisInput, WesternAnalysisInput};
use crate::facade;
use chrono::{TimeZone, Utc};

fn birth(lat: f64) -> AnalysisInput {
    AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", lat, 126.978)
}

#[test]
fn the_poles_have_no_ascendant() {
    let now = Utc.with_ymd_and_hms(2024, 3, 15, 0, 0, 0).unwrap();
    for lat in [90.0, -90.0] {
        let western = WesternAnalysisInput::new(birth(lat), "Placidus".to_string());
        let message = facade::analyze_western(western).unwrap_err().to_string();
        assert!(message.contains("Ascendant"), "{message}");
        let vedic = VedicAnalysisInput::new(birth(lat), Some(false), Some(now));
        let message = facade::analyze_vedic(vedic).unwrap_err().to_string();
        assert!(message.contains("Ascendant"), "{message}");

        // The synthesis goes on without the two engines that need one.
        let omni = facade::analyze_all_synthesized_at(birth(lat), true, None, now).unwrap();
        assert!(omni.vedic.is_none() && omni.western.is_none());
        assert_eq!(omni.skipped_engines.len(), 2);
    }
}

#[test]
fn the_vedic_transit_time_drives_gochara_and_chakras() {
    let now = Utc.with_ymd_and_hms(2024, 3, 15, 0, 0, 0).unwrap();
    let then = Utc.with_ymd_and_hms(2001, 7, 1, 0, 0, 0).unwrap();
    let analyze = |evaluation, transit| {
        let mut input = VedicAnalysisInput::new(birth(37.5665), Some(false), Some(evaluation));
        input.transit_time = transit;
        facade::analyze_vedic(input).unwrap()
    };
    let json = |v: &crate::dto::VedicAnalysisOutput| {
        [
            serde_json::to_value(&v.sarvatobhadra).unwrap(),
            serde_json::to_value(&v.kota).unwrap(),
            serde_json::to_value(&v.gochara).unwrap(),
        ]
    };
    let dated = analyze(now, Some(then));
    assert_eq!(json(&dated), json(&analyze(then, None)));
    assert_ne!(json(&dated)[1], json(&analyze(now, None))[1]);
    // The annual chart keeps following the evaluation instant.
    assert_eq!(
        serde_json::to_value(&dated.annual_chart).unwrap(),
        serde_json::to_value(analyze(now, None).annual_chart).unwrap()
    );
}
