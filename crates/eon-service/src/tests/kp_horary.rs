use crate::dto::{AnalysisInput, KpHoraryInput, VedicAnalysisInput};
use crate::facade;
use chrono::{TimeZone, Utc};

fn input(number: u16) -> KpHoraryInput {
    let moment = Utc.with_ymd_and_hms(2024, 3, 15, 4, 30, 0).unwrap();
    KpHoraryInput::new(number, moment, "Asia/Seoul", 37.5665, 126.978)
}

#[test]
fn horary_chart_uses_the_krishnamurti_ayanamsa_by_default() {
    let res = facade::analyze_kp_horary(input(100)).unwrap();
    assert_eq!(res.chart.division.number, 100);
    assert_eq!(res.ayanamsa, "Krishnamurti");
    assert_eq!(res.local_time, "2024-03-15T13:30:00+09:00");
}

#[test]
fn horary_input_errors() {
    assert!(facade::analyze_kp_horary(input(0)).is_err());
    assert!(facade::analyze_kp_horary(input(250)).is_err());
    let mut bad = input(1);
    bad.timezone = "Nowhere/City".to_string();
    assert!(facade::analyze_kp_horary(bad).is_err());
    let mut bad = input(1);
    bad.lon = 200.0;
    assert!(facade::analyze_kp_horary(bad).is_err());
    let mut bad = input(1);
    bad.ayanamsa = Some("tropical".to_string());
    assert!(facade::analyze_kp_horary(bad).is_err());
}

#[test]
fn vedic_analysis_carries_sensitive_points_and_chakras() {
    let base = AnalysisInput::new(
        1990,
        5,
        15,
        10,
        30,
        "Asia/Seoul".to_string(),
        37.5665,
        126.978,
    );
    let now = Utc.with_ymd_and_hms(2026, 12, 24, 0, 0, 0).unwrap();
    let res = facade::analyze_vedic(VedicAnalysisInput::new(base, None, Some(now))).unwrap();
    assert_eq!(res.sensitive_points.mrityu_bhaga.len(), 10);
    assert_eq!(res.sarvatobhadra.transits.len(), 9);
    assert_eq!(res.kota.transits.len(), 9);
}
