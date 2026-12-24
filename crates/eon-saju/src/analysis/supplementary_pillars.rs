use crate::core::branch::EarthlyBranch;
use crate::core::ganzi::GanZi;
use crate::core::pillars::FourPillars;
use crate::core::stem::HeavenlyStem;
use serde::{Deserialize, Serialize};

/// Supplementary Pillars (Taewon, Myeonggung, Singung) Analysis Result
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SupplementaryPillars {
    /// Taewon (胎元): Conception Pillar
    pub taewon: GanZi,
    /// 胎息: the 五合 partner of the day stem on the 六合 partner of the day branch
    pub taixi: GanZi,
    /// Myeonggung (命宮): Life Palace Pillar (`None` when the birth hour is unknown)
    pub myeonggung: Option<GanZi>,
    /// Singung (身宮): Body Palace Pillar (`None` when the birth hour is unknown)
    pub shingung: Option<GanZi>,
    /// Meta information
    pub meta: SupplementaryPillarsMeta,
    /// Interpretation summary
    pub interpretations: Vec<SupplementaryInterpretation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SupplementaryInterpretation {
    pub pillar_name: String,
    pub level: InterpretationLevel,
    pub summary: String,
    pub description: String,
    /// Spirit markers that form the basis of interpretation
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum InterpretationLevel {
    Auspicious,
    Caution,
    Danger,
    Neutral,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SupplementaryPillarsMeta {
    /// Calculation formula version
    pub formula_version: String,
    /// Formula name
    pub formula_name: String,
    /// Whether time-sensitive (Hour required for Myeonggung/Singung)
    pub hour_sensitive: bool,
}

impl SupplementaryPillars {
    /// Calculate supplementary pillars from FourPillars
    pub fn calculate(pillars: &FourPillars) -> Self {
        Self::calculate_partial(
            &pillars.year,
            &pillars.month,
            &pillars.day,
            pillars.hour.as_ref(),
        )
    }

    /// Calculate supplementary pillars directly from natal GanZi
    pub fn calculate_partial(
        year: &GanZi,
        month: &GanZi,
        day: &GanZi,
        hour: Option<&GanZi>,
    ) -> Self {
        let taewon = Self::calculate_taewon(month);
        let taixi = Self::calculate_taixi(day);
        let myeonggung = hour.map(|h| Self::calculate_myeonggung(year, month, h));
        let shingung = hour.map(|h| Self::calculate_shingung(year, month, h));

        Self {
            taewon,
            taixi,
            myeonggung,
            shingung,
            meta: SupplementaryPillarsMeta {
                formula_version: "2.1".to_string(),
                formula_name: "Traditional (Yin-centric)".to_string(),
                hour_sensitive: hour.is_some(),
            },
            interpretations: Vec::new(), // Will be populated in SajuReport or later
        }
    }

    /// Generate interpretations based on spirit markers
    pub fn analyze_interpretations(&mut self, aux_shinsals: &[(String, String, String)]) {
        let mut results = Vec::new();
        let pillars = [
            ("Taewon", "Taewon"),
            ("Myeonggung", "Myeonggung"),
            ("Singung", "Singung"),
        ];

        for (key, display_name) in pillars {
            let pillar_shinsals: Vec<_> = aux_shinsals
                .iter()
                .filter(|(p_name, _, _)| p_name == key)
                .collect();

            let has_noble = pillar_shinsals
                .iter()
                .any(|(_, _, name)| name == "Tianyi Noble");
            let has_wonjin = pillar_shinsals
                .iter()
                .any(|(_, _, name)| name == "Wonjin" || name == "Gwimun");
            let reasons: Vec<String> = pillar_shinsals
                .iter()
                .map(|(_, crit, name)| format!("{}({})", name, crit))
                .collect();

            if has_noble {
                results.push(SupplementaryInterpretation {
                    pillar_name: display_name.to_string(),
                    level: InterpretationLevel::Auspicious,
                    summary: "Auspicious Blessing".to_string(),
                    description:
                        "Auspicious energy is present, bringing timely support in critical moments."
                            .to_string(),
                    reasons,
                });
            } else if has_wonjin {
                results.push(SupplementaryInterpretation {
                    pillar_name: display_name.to_string(),
                    level: InterpretationLevel::Caution,
                    summary: "Caution Required".to_string(),
                    description:
                        "Complex or sensitive energy configurations require prudent consideration."
                            .to_string(),
                    reasons,
                });
            } else {
                results.push(SupplementaryInterpretation {
                    pillar_name: display_name.to_string(),
                    level: InterpretationLevel::Neutral,
                    summary: "• Balanced (平易)".to_string(),
                    description: "Energy flows smoothly, following standard developmental cycles."
                        .to_string(),
                    reasons,
                });
            }
        }
        self.interpretations = results;
    }

    /// Calculate Taewon (Conception Pillar)
    /// Formula: Month Stem + 1, Month Branch + 3
    fn calculate_taewon(month_ganzi: &GanZi) -> GanZi {
        let stem_idx = (month_ganzi.stem.index() as i32 + 1) % 10;
        let branch_idx = (month_ganzi.branch.index() as i32 + 3) % 12;

        GanZi::new(
            HeavenlyStem::from_index(stem_idx),
            EarthlyBranch::from_index(branch_idx),
        )
    }

    /// 胎息: stem 甲己, 乙庚, 丙辛, 丁壬, 戊癸 and branch 子丑, 寅亥, 卯戌, 辰酉, 巳申, 午未.
    fn calculate_taixi(day: &GanZi) -> GanZi {
        GanZi::new(
            HeavenlyStem::from_index(i32::from(day.stem.index()) + 5),
            EarthlyBranch::from_index(1 - i32::from(day.branch.index())),
        )
    }

    /// Calculate Myeonggung (Life Palace): count the birth month backward from 子 (寅 month on
    /// 子), set the birth hour there and count forward to 卯.
    fn calculate_myeonggung(year: &GanZi, month: &GanZi, hour: &GanZi) -> GanZi {
        let m_idx = month.branch.index() as i32;
        let h_idx = hour.branch.index() as i32;
        Self::palace_pillar(year, (5 - m_idx - h_idx).rem_euclid(12))
    }

    /// Calculate Singung (Body Palace): count the birth month forward from 子, set the birth hour
    /// there and count backward to 酉.
    fn calculate_shingung(year: &GanZi, month: &GanZi, hour: &GanZi) -> GanZi {
        let m_idx = month.branch.index() as i32;
        let h_idx = hour.branch.index() as i32;
        Self::palace_pillar(year, (m_idx + h_idx + 1).rem_euclid(12))
    }

    /// The palace branch with the stem its month takes in this year (五虎遁).
    fn palace_pillar(year: &GanZi, branch_idx: i32) -> GanZi {
        let yin_stem_idx = (year.stem.index() as i32 % 5) * 2 + 2;
        let stem_idx = (yin_stem_idx + (branch_idx - 2).rem_euclid(12)) % 10;

        GanZi::new(
            HeavenlyStem::from_index(stem_idx),
            EarthlyBranch::from_index(branch_idx),
        )
    }
}

impl Default for SupplementaryPillars {
    fn default() -> Self {
        Self {
            taewon: GanZi::new(HeavenlyStem::Jia, EarthlyBranch::Zi),
            taixi: GanZi::new(HeavenlyStem::Jia, EarthlyBranch::Zi),
            myeonggung: Some(GanZi::new(HeavenlyStem::Jia, EarthlyBranch::Zi)),
            shingung: Some(GanZi::new(HeavenlyStem::Jia, EarthlyBranch::Zi)),
            meta: SupplementaryPillarsMeta {
                formula_version: "0.0".to_string(),
                formula_name: "None".to_string(),
                hour_sensitive: false,
            },
            interpretations: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::branch::EarthlyBranch::{self as B};
    use crate::core::pillars::SajuInput;
    use crate::core::stem::HeavenlyStem::{self as S};
    use chrono::{TimeZone, Utc};

    fn create_mock_pillars(y: (S, B), m: (S, B), d: (S, B), h: (S, B)) -> FourPillars {
        let year_pillar = GanZi::new(y.0, y.1);
        let month_pillar = GanZi::new(m.0, m.1);
        let day_pillar = GanZi::new(d.0, d.1);
        let hour_pillar = GanZi::new(h.0, h.1);

        FourPillars {
            year: year_pillar,
            month: month_pillar,
            day: day_pillar,
            hour: Some(hour_pillar),
            birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
            gender: eon_core::Gender::Male,
            raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
            supplementary_pillars: SupplementaryPillars::calculate_partial(
                &year_pillar,
                &month_pillar,
                &day_pillar,
                Some(&hour_pillar),
            ),
        }
    }

    #[test]
    fn conception_pillar_advances_the_month_pillar() {
        let p = create_mock_pillars(
            (S::Jia, B::Shen),
            (S::Yi, B::Hai),
            (S::Geng, B::Xu),
            (S::Ding, B::Hai),
        );
        assert_eq!(p.supplementary_pillars.taewon, GanZi::new(S::Bing, B::Yin));
    }

    #[test]
    fn palaces_match_reference_charts() {
        // Vectors of the tyme4j test suite (MIT, `EightCharTest`):
        // year, month and hour pillars with the expected 命宮 and 身宮.
        type Pillar = (S, B);
        type Case = (Pillar, Pillar, Pillar, Option<Pillar>, Option<Pillar>);
        let cases: [Case; 6] = [
            (
                (S::Gui, B::Mao),
                (S::Xin, B::You),
                (S::Gui, B::You),
                Some((S::Gui, B::Hai)),
                Some((S::Ji, B::Wei)),
            ),
            (
                (S::Ji, B::Chou),
                (S::Wu, B::Chen),
                (S::Jia, B::Zi),
                Some((S::Ding, B::Chou)),
                None,
            ),
            (
                (S::Wu, B::Xu),
                (S::Geng, B::Shen),
                (S::Bing, B::Wu),
                Some((S::Yi, B::Mao)),
                None,
            ),
            (
                (S::Jia, B::Zi),
                (S::Ren, B::Shen),
                (S::Yi, B::Hai),
                Some((S::Jia, B::Xu)),
                None,
            ),
            (
                (S::Gui, B::Mao),
                (S::Yi, B::Chou),
                (S::Yi, B::Si),
                Some((S::Gui, B::Hai)),
                Some((S::Ji, B::Wei)),
            ),
            (
                (S::Xin, B::Hai),
                (S::Yi, B::Wei),
                (S::Jia, B::Chen),
                None,
                Some((S::Geng, B::Zi)),
            ),
        ];
        for (year, month, hour, life, body) in cases {
            let p = create_mock_pillars(year, month, (S::Jia, B::Zi), hour);
            let palaces = &p.supplementary_pillars;
            if let Some((stem, branch)) = life {
                assert_eq!(
                    palaces.myeonggung,
                    Some(GanZi::new(stem, branch)),
                    "命宮 of {year:?} {month:?} {hour:?}"
                );
            }
            if let Some((stem, branch)) = body {
                assert_eq!(
                    palaces.shingung,
                    Some(GanZi::new(stem, branch)),
                    "身宮 of {year:?} {month:?} {hour:?}"
                );
            }
        }
    }

    /// The counting rules hold for every month and hour, with no special cases.
    #[test]
    fn palaces_follow_the_counting_rules_for_every_month_and_hour() {
        const ZI: i32 = 0;
        const MAO: i32 = 3;
        const YOU: i32 = 9;
        for month in 0..12 {
            for hour in 0..12 {
                // 0 for the 寅 month, 11 for the 丑 month.
                let months_past_yin = (month - 2_i32).rem_euclid(12);
                // 命宮: months backward from 子, then hours forward up to 卯.
                let life = (ZI - months_past_yin + (MAO - hour)).rem_euclid(12);
                // 身宮: months forward from 子, then hours backward down to 酉.
                let body = (ZI + months_past_yin - (YOU - hour)).rem_euclid(12);

                let p = create_mock_pillars(
                    (S::Jia, B::Zi),
                    (S::Jia, B::from_index(month)),
                    (S::Jia, B::Zi),
                    (S::Jia, B::from_index(hour)),
                );
                let palaces = &p.supplementary_pillars;
                assert_eq!(
                    palaces.myeonggung.map(|g| g.branch),
                    Some(B::from_index(life)),
                    "命宮 for month {month}, hour {hour}"
                );
                assert_eq!(
                    palaces.shingung.map(|g| g.branch),
                    Some(B::from_index(body)),
                    "身宮 for month {month}, hour {hour}"
                );
            }
        }
    }
}
