#[cfg(test)]
mod tests {
    use crate::dto::*;
    use crate::facade;
    use chrono::{TimeZone, Utc};

    #[test]
    fn test_vedic_contract_snapshot() {
        let birth = AnalysisInput::new(1985, 11, 27, 14, 30, "Asia/Seoul", 37.5665, 126.9780);

        let now = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let vedic_input = VedicAnalysisInput::new(birth.clone(), Some(false), Some(now));

        let res = facade::analyze_vedic(vedic_input).expect("Vedic failed");

        // 1. Jaimini Completion Verification
        assert!(
            !res.report.all_karakas.is_empty(),
            "all_karakas must be populated"
        );
        assert!(
            !res.report.chara_dasha_timeline.is_empty(),
            "chara_dasha_timeline must be populated"
        );

        // 2. Gochara Explainability Verification
        for transit in &res.gochara.transits {
            assert!(
                !transit.summary.is_empty(),
                "Gochara summary must not be empty"
            );
            assert!(
                !transit.description.is_empty(),
                "Gochara description must not be empty"
            );
            assert!(
                !transit.reasons.is_empty(),
                "Gochara reasons must not be empty"
            );
        }

        // 3. Serialization Check (Verify camelCase)
        let json = serde_json::to_string(&res).expect("Serialization failed");
        assert!(
            json.contains("\"charaDashaTimeline\""),
            "Should follow camelCase"
        );
        assert!(json.contains("\"allKarakas\""), "Should follow camelCase");
        assert!(
            json.contains("\"isBeneficTransit\""),
            "Should follow camelCase"
        );
    }

    #[test]
    fn gochara_murti_uses_sign_entry_not_current_snapshot() {
        let birth = AnalysisInput::new(1985, 11, 27, 14, 30, "Asia/Seoul", 37.5665, 126.9780);
        let now = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let result = facade::analyze_vedic(VedicAnalysisInput::new(birth, Some(false), Some(now)))
            .expect("Vedic analysis failed");
        let natal_moon = result
            .chart
            .planets
            .iter()
            .find(|position| position.planet == eon_vedic::core::planets::VedicPlanet::Moon)
            .expect("natal Moon must exist");
        let current_moon_rasi = result
            .gochara
            .transits
            .iter()
            .find(|transit| transit.planet == eon_vedic::core::planets::VedicPlanet::Moon)
            .expect("transit Moon must exist")
            .current_rasi;
        let snapshot_murti = eon_vedic::analysis::gochara::GocharaEngine::calculate_murti(
            natal_moon.rasi,
            current_moon_rasi,
        );

        assert!(result
            .gochara
            .transits
            .iter()
            .filter(|transit| !matches!(
                transit.planet,
                eon_vedic::core::planets::VedicPlanet::Moon
            ))
            .any(|transit| transit.murti != snapshot_murti));
        assert!(result
            .gochara
            .transits
            .iter()
            .all(|transit| transit.murti_entry_time.is_some()));
        // The text fields must quote the same (sign-entry) Murti as the `murti` field.
        for transit in &result.gochara.transits {
            let form = format!("in {:?} form", transit.murti);
            assert!(
                transit.description.contains(&form),
                "{:?}: description {:?} disagrees with murti {:?}",
                transit.planet,
                transit.description,
                transit.murti
            );
            let status = transit
                .reasons
                .iter()
                .find(|r| r.starts_with("Murti Status: "))
                .expect("Murti Status reason");
            let expected = match transit.murti {
                eon_vedic::analysis::gochara::MurtiType::Gold => "Gold",
                eon_vedic::analysis::gochara::MurtiType::Silver => "Silver",
                eon_vedic::analysis::gochara::MurtiType::Copper => "Copper",
                eon_vedic::analysis::gochara::MurtiType::Iron => "Iron",
                eon_vedic::analysis::gochara::MurtiType::Unknown => "Stable",
            };
            assert!(status.contains(expected), "{status} vs {expected}");
        }
    }

    #[test]
    fn rejects_unknown_vedic_year_type() {
        let base = AnalysisInput::new(1985, 11, 27, 14, 30, "Asia/Seoul", 37.5665, 126.978);
        let now = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let mut input = VedicAnalysisInput::new(base, Some(false), Some(now));
        input.year_type = Some("Julian".to_string());
        assert!(matches!(
            facade::analyze_vedic(input),
            Err(crate::error::ServiceError::InvalidInput(_))
        ));
    }
}
