#[cfg(test)]
mod almanac;
#[cfg(test)]
mod calendar_tests;
pub mod contract;
#[cfg(test)]
mod evaluation_instant;
#[cfg(test)]
mod exposure;
#[cfg(test)]
mod handbook_tests;
#[cfg(test)]
mod kp_horary;
#[cfg(test)]
mod liuren;
#[cfg(test)]
mod panchanga;
#[cfg(test)]
mod qimen_scopes;
#[cfg(test)]
mod report_gaps;
#[cfg(test)]
mod sun_moon;
#[cfg(test)]
mod unknown_time_tests;
#[cfg(test)]
mod vedic_dashas;
#[cfg(test)]
mod western_natal;
#[cfg(test)]
mod western_search;

#[cfg(test)]
mod tests {
    use crate::dto::*;
    use crate::facade;
    use crate::fixtures::v1::get_v1_fixtures;
    use chrono::{TimeZone, Utc};

    #[test]
    fn test_unified_analysis_parity() {
        let (_birth, saju_input, transit_input) = setup_test_inputs();

        // 1. Saju
        let saju_res = facade::analyze_saju(saju_input.clone()).expect("Saju analysis failed");

        // Verify precise Saju calculation outputs (TST + DST consideration)
        assert_eq!(format!("{:?}", saju_res.report.pillars.year.stem), "Yi");
        assert_eq!(format!("{:?}", saju_res.report.pillars.year.branch), "Hai");
        assert_eq!(format!("{:?}", saju_res.report.pillars.day.stem), "Ren");
        assert_eq!(format!("{:?}", saju_res.report.strength.day_master), "Ren");

        assert!(
            saju_res.meta.corrected_time.contains(":"),
            "Corrected time should be present"
        );

        // 2. Transit
        let transit_res = facade::analyze_transit(transit_input).expect("Transit analysis failed");
        assert_eq!(transit_res.meta.analysis_timezone, "Asia/Seoul");
        assert!(
            !transit_res.monthly_lucks.is_empty(),
            "Should have multiple monthly lucks"
        );
    }

    #[test]
    fn test_vedic_analysis_parity() {
        let (birth, _, _) = setup_test_inputs();
        let vedic_input = VedicAnalysisInput {
            base: birth.clone(),
            precision: BirthTimePrecision::Exact,
            current: CurrentContext {
                now_utc: Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap(),
                analysis_timezone: "Asia/Seoul".to_string(),
            },
            target_year: None,
            transit_time: None,
            year_type: None,
            ayanamsa: None,
            dashas: Vec::new(),
            dasha_levels: None,
            drig_years: None,
            brahma_sign: None,
            gender: None,
        };

        let vedic_res = facade::analyze_vedic(vedic_input).expect("Vedic analysis failed");

        // Verify precise Vedic calculation outputs (Standard Time -> UTC directly, without TST)
        assert_eq!(vedic_res.chart.ascendant.rasi, 10); // Capricorn
        assert_eq!(vedic_res.chart.ascendant.nakshatra, 21); // Uttarashadha

        if let Some(moon) = vedic_res
            .chart
            .planets
            .iter()
            .find(|p| p.planet == eon_vedic::planets::VedicPlanet::Moon)
        {
            assert_eq!(moon.rasi, 10);
            assert_eq!(moon.nakshatra, 22); // Shravana
        } else {
            panic!("Moon not found in Vedic chart");
        }

        assert_eq!(vedic_res.meta.precision, BirthTimePrecision::Exact);
        assert!(
            !vedic_res.chart.planets.is_empty(),
            "Chart planets should not be empty"
        );
        assert!(
            !vedic_res.gochara.transits.is_empty(),
            "Gochara transits should not be empty"
        );
    }

    #[test]
    fn test_oracle_regression() {
        let fixtures = get_v1_fixtures();
        for f in fixtures {
            println!("Testing fixture: {}", f.id);

            // 1. Saju Verification
            let saju_input = SajuAnalysisInput {
                base: f.input.clone(),
                is_male: f.is_male,
                use_night_rat_hour: false, // Default for oracle
                use_equation_of_time: false,
                precision: BirthTimePrecision::Exact,
                minor_luck_method: Default::default(),
            };
            let saju_res = facade::analyze_saju(saju_input)
                .unwrap_or_else(|_| panic!("Saju failed for {}", f.id));

            // 2. Vedic Verification
            let vedic_input = VedicAnalysisInput {
                base: f.input.clone(),
                precision: BirthTimePrecision::Exact,
                current: CurrentContext {
                    now_utc: Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap(),
                    analysis_timezone: f.input.timezone.clone(),
                },
                target_year: None,
                transit_time: None,
                year_type: None,
                ayanamsa: None,
                dashas: Vec::new(),
                dasha_levels: None,
                drig_years: None,
                brahma_sign: None,
                gender: None,
            };
            let vedic_res = facade::analyze_vedic(vedic_input)
                .unwrap_or_else(|_| panic!("Vedic failed for {}", f.id));

            if f.id == "lunar-edge-case" {
                println!("SAJU: {:#?}", saju_res.report.pillars);
                println!("VEDIC ASC: {:?}", vedic_res.chart.ascendant);
                let moon = vedic_res
                    .chart
                    .planets
                    .iter()
                    .find(|p| p.planet == eon_vedic::planets::VedicPlanet::Moon)
                    .unwrap();
                println!("VEDIC MOON: {:?}", moon);
            } else {
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.year.stem),
                    f.expected_saju.year_stem,
                    "Year Stem mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.year.branch),
                    f.expected_saju.year_branch,
                    "Year Branch mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.month.stem),
                    f.expected_saju.month_stem,
                    "Month Stem mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.month.branch),
                    f.expected_saju.month_branch,
                    "Month Branch mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.day.stem),
                    f.expected_saju.day_stem,
                    "Day Stem mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.day.branch),
                    f.expected_saju.day_branch,
                    "Day Branch mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.hour.unwrap().stem),
                    f.expected_saju.hour_stem,
                    "Hour Stem mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.pillars.hour.unwrap().branch),
                    f.expected_saju.hour_branch,
                    "Hour Branch mismatch for {}",
                    f.id
                );
                assert_eq!(
                    format!("{:?}", saju_res.report.strength.day_master),
                    f.expected_saju.day_master,
                    "Day Master mismatch for {}",
                    f.id
                );

                assert_eq!(
                    vedic_res.chart.ascendant.rasi, f.expected_vedic.ascendant_rasi,
                    "Ascendant Rasi mismatch for {}",
                    f.id
                );
                let moon = vedic_res
                    .chart
                    .planets
                    .iter()
                    .find(|p| p.planet == eon_vedic::planets::VedicPlanet::Moon)
                    .unwrap();
                assert_eq!(
                    moon.rasi, f.expected_vedic.moon_rasi,
                    "Moon Rasi mismatch for {}",
                    f.id
                );
                assert_eq!(
                    moon.nakshatra, f.expected_vedic.moon_nakshatra,
                    "Moon Nakshatra mismatch for {}",
                    f.id
                );
            }
        }
    }

    fn setup_test_inputs() -> (AnalysisInput, SajuAnalysisInput, TransitAnalysisInput) {
        let birth = AnalysisInput::new(1995, 11, 27, 11, 30, "Asia/Seoul", 37.5665, 126.9780);

        let saju_input = SajuAnalysisInput {
            base: birth.clone(),
            is_male: true,
            use_night_rat_hour: false,
            use_equation_of_time: false,
            precision: BirthTimePrecision::Exact,
            minor_luck_method: Default::default(),
        };

        let now_utc = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let transit_input = TransitAnalysisInput {
            base: saju_input.clone(),
            current: CurrentContext {
                now_utc,
                analysis_timezone: "Asia/Seoul".to_string(),
            },
        };

        (birth, saju_input, transit_input)
    }
}
