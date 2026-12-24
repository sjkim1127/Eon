//! Comprehensive Saju Report Generator
//!
//! Aggregates various analysis results into a single structured report.

use crate::analysis::{
    major_luck::MajorLuckAnalysis,
    minor_luck::MinorLuckAnalysis,
    pattern_judgement::PatternJudgement,
    relationships::RelationshipAnalysis,
    spirit_markers::SpiritMarkerAnalysis,
    strength::StrengthAnalysis,
    structure::StructureAnalysis,
    supplementary_pillars::SupplementaryPillars,
    tiaohou::{Tiaohou, TiaohouStem},
    void::VoidAnalysis,
    yongshin::YongshinAnalysis,
};
use crate::core::pillars::FourPillars;
use crate::core::ten_gods::TenGodAnalysis;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuReport {
    pub pillars: FourPillars,
    pub strength: StrengthAnalysis,
    pub yongshin: YongshinAnalysis,
    pub spirit_markers: SpiritMarkerAnalysis,
    pub structure: StructureAnalysis,
    pub major_luck: Option<MajorLuckAnalysis>,
    pub ten_gods: TenGodAnalysis,
    pub voids: VoidAnalysis,
    pub relationships: RelationshipAnalysis,
    pub supplementary_pillars: SupplementaryPillars,
    /// 調候 of 窮通寶鑑 for the day stem and month branch
    pub tiaohou: Tiaohou,
    /// 子平真詮 judgement of the month pattern; a different school from `structure`
    pub pattern_judgement: PatternJudgement,
    /// 小運; set by [`SajuReport::with_minor_luck`]
    #[serde(default)]
    pub minor_luck: Option<MinorLuckAnalysis>,
}

impl SajuReport {
    pub fn new(pillars: FourPillars) -> Self {
        let config = crate::core::config::AnalysisConfig::default();
        let relationships = RelationshipAnalysis::from_pillars(&pillars);
        let saryeong = pillars.saryeong().ok();
        let commanding = saryeong.as_ref().map(|s| s.commanding_stem);

        let strength = StrengthAnalysis::from_pillars_with_context(
            &pillars,
            true,
            &config,
            &relationships,
            saryeong.as_ref(),
        );
        let structure =
            StructureAnalysis::from_pillars_with_context(&pillars, &config, &strength, commanding);
        let yongshin = YongshinAnalysis::from_pillars_with_context(
            &pillars,
            &config,
            &strength,
            &structure,
            saryeong.as_ref(),
        );
        let spirit_markers =
            SpiritMarkerAnalysis::from_pillars_with_context(&pillars, &yongshin, &relationships);
        let ten_gods = pillars.ten_gods();
        let voids = pillars.void_analysis();
        let mut supplementary_pillars = SupplementaryPillars::calculate(&pillars);

        // Pass shinsal markers explicitly for interpretations and SSOT consistency
        supplementary_pillars.analyze_interpretations(&spirit_markers.aux_shinsals);
        let tiaohou = Tiaohou::from_pillars(&pillars);
        let pattern_judgement = PatternJudgement::from_pillars(&pillars);

        Self {
            pillars,
            strength,
            yongshin,
            spirit_markers,
            structure,
            major_luck: None,
            ten_gods,
            voids,
            relationships,
            supplementary_pillars,
            tiaohou,
            pattern_judgement,
            minor_luck: None,
        }
    }

    pub fn with_major_luck(mut self, major_luck: MajorLuckAnalysis) -> Self {
        self.major_luck = Some(major_luck);
        self
    }

    /// Attaches 小運; `None` leaves the report without it.
    pub fn with_minor_luck(mut self, minor_luck: impl Into<Option<MinorLuckAnalysis>>) -> Self {
        self.minor_luck = minor_luck.into();
        self
    }

    /// Generate a markdown formatted report
    pub fn to_markdown(&self) -> String {
        let mut md = String::new();

        md.push_str("# Eon Saju Comprehensive Report\n\n");

        md.push_str("## 1. Natal Chart (Four Pillars)\n");
        md.push_str("```\n");
        md.push_str(&self.pillars.to_string());
        md.push('\n');
        md.push_str(&self.pillars.hangul());
        md.push_str("\n```\n\n");

        md.push_str("### 1.1 Auxiliary Pillars\n");
        md.push_str(&format!(
            "- **Taewon (Pregnancy)**: {} ({})\n",
            self.supplementary_pillars.taewon.hanja(),
            self.supplementary_pillars.taewon.hangul()
        ));
        md.push_str(&format!(
            "- **Taixi (胎息)**: {} ({})\n",
            self.supplementary_pillars.taixi.hanja(),
            self.supplementary_pillars.taixi.hangul()
        ));
        match (
            &self.supplementary_pillars.myeonggung,
            &self.supplementary_pillars.shingung,
        ) {
            (Some(mg), Some(sg)) => {
                md.push_str(&format!(
                    "- **Myeonggung (Destiny)**: {} ({})\n",
                    mg.hanja(),
                    mg.hangul()
                ));
                md.push_str(&format!(
                    "- **Shingung (Body)**: {} ({})\n",
                    sg.hanja(),
                    sg.hangul()
                ));
            }
            _ => md.push_str("- **Myeonggung / Shingung**: not evaluated (birth time unknown)\n"),
        }

        if !self.supplementary_pillars.interpretations.is_empty() {
            md.push_str("\n#### Interpretations\n");
            for interp in &self.supplementary_pillars.interpretations {
                let badge = match interp.level {
                    crate::analysis::supplementary_pillars::InterpretationLevel::Auspicious => {
                        "[+]"
                    }
                    crate::analysis::supplementary_pillars::InterpretationLevel::Caution => "[!]",
                    crate::analysis::supplementary_pillars::InterpretationLevel::Danger => "[x]",
                    crate::analysis::supplementary_pillars::InterpretationLevel::Neutral => "[-]",
                };
                md.push_str(&format!(
                    "- {} **{}**: {}\n",
                    badge, interp.pillar_name, interp.description
                ));
            }
        }
        md.push('\n');

        md.push_str("## 2. Basic Analysis\n");
        md.push_str(&format!(
            "- **Day Master**: {} ({})\n",
            self.pillars.day_master().hanja(),
            self.pillars.day_master().hangul()
        ));
        md.push_str(&format!(
            "- **Strength**: {} (Score: {:.1})\n",
            self.strength.strength_type.hangul(),
            self.strength.strength_score
        ));
        md.push_str(&format!(
            "- **Yongshin (Useful God)**: {:?}\n",
            self.strength.recommend_yongshin()
        ));

        md.push_str("\n### Tiaohou (調候, 窮通寶鑑)\n");
        for (label, stems) in [
            ("Primary", &self.tiaohou.primary),
            ("Support", &self.tiaohou.support),
        ] {
            let listed: Vec<String> = stems.iter().map(tiaohou_stem_line).collect();
            let listed = if listed.is_empty() {
                "none".to_string()
            } else {
                listed.join("; ")
            };
            md.push_str(&format!("- **{label}**: {listed}\n"));
        }

        md.push_str("\n### 4-Deuk Analysis\n");
        md.push_str(&format!(
            "- **Deuk-Ryeong**: {}\n",
            if self.strength.deuk_ryeong.acquired {
                "Yes"
            } else {
                "No"
            }
        ));
        md.push_str(&format!(
            "- **Deuk-Ji**: {}\n",
            if self.strength.deuk_ji.acquired {
                "Yes"
            } else {
                "No"
            }
        ));
        md.push_str(&format!(
            "- **Deuk-Si**: {}\n",
            match self.strength.deuk_si {
                Some(si) if si.acquired => "Yes",
                Some(_) => "No",
                None => "Not evaluated (birth time unknown)",
            }
        ));
        md.push_str(&format!(
            "- **Deuk-Se**: {}\n",
            if self.strength.deuk_se.acquired {
                "Yes"
            } else {
                "No"
            }
        ));

        md.push_str("\n## 3. Structure Analysis (Gyeokguk)\n");
        md.push_str(&format!(
            "- **Structure**: {} ({})\n",
            self.structure.structure.hangul(),
            self.structure.structure.hanja()
        ));
        md.push_str(&format!("- **Summary**: {}\n", self.structure.summary));
        md.push_str(&format!(
            "- **Description**: {}\n",
            self.structure.description
        ));
        if !self.structure.reasons.is_empty() {
            md.push_str(&format!(
                "- **Reasons**: {}\n",
                self.structure.reasons.join(", ")
            ));
        }

        md.push_str("\n### Pattern (子平真詮, 成敗救應)\n");
        md.push_str(&format!("- {}\n", self.pattern_judgement.summary()));
        if !self.pattern_judgement.hour_known {
            md.push_str("- Judged on six characters (birth time unknown)\n");
        }

        md.push_str("\n## 4. Spirit Markers (Shensha)\n");
        if self.spirit_markers.mapped_markers.is_empty() {
            md.push_str("- None detected.\n");
        } else {
            for m in &self.spirit_markers.mapped_markers {
                let badge = match m.level {
                    crate::analysis::supplementary_pillars::InterpretationLevel::Auspicious => {
                        "[+]"
                    }
                    crate::analysis::supplementary_pillars::InterpretationLevel::Caution => "[!]",
                    crate::analysis::supplementary_pillars::InterpretationLevel::Danger => "[x]",
                    crate::analysis::supplementary_pillars::InterpretationLevel::Neutral => "[-]",
                };
                md.push_str(&format!(
                    "### {} {} ({})\n",
                    badge,
                    m.marker.hangul(),
                    m.position.hangul()
                ));
                md.push_str(&format!("- **Summary**: {}\n", m.summary));
                md.push_str(&format!("- **Description**: {}\n", m.description));
                if !m.reasons.is_empty() {
                    md.push_str(&format!("- **Reasons**: {}\n", m.reasons.join(", ")));
                }
                md.push('\n');
            }
        }

        md.push_str("## 5. Relationships (Relationships Analysis)\n");
        for implied in &self.relationships.implied_branches {
            md.push_str(&format!("- {implied}\n"));
        }
        for repeated in &self.relationships.repetitions {
            md.push_str(&format!("- {repeated}\n"));
        }
        if self.relationships.mapped_relationships.is_empty()
            && self.relationships.implied_branches.is_empty()
            && self.relationships.repetitions.is_empty()
        {
            md.push_str("- No significant relationships detected.\n");
        } else {
            for rel in &self.relationships.mapped_relationships {
                let badge = match rel.level {
                    crate::analysis::supplementary_pillars::InterpretationLevel::Auspicious => {
                        "[+]"
                    }
                    crate::analysis::supplementary_pillars::InterpretationLevel::Caution => "[!]",
                    crate::analysis::supplementary_pillars::InterpretationLevel::Danger => "[x]",
                    crate::analysis::supplementary_pillars::InterpretationLevel::Neutral => "[-]",
                };
                md.push_str(&format!(
                    "### {} {} ({})\n",
                    badge,
                    rel.name,
                    rel.positions.join(", ")
                ));
                md.push_str(&format!("- **Summary**: {}\n", rel.summary));
                md.push_str(&format!("- **Description**: {}\n", rel.description));
                if !rel.reasons.is_empty() {
                    md.push_str(&format!("- **Reasons**: {}\n", rel.reasons.join(", ")));
                }
                if let Some(elem) = rel.transformed_element {
                    md.push_str(&format!("- **Change**: Transformed to {}\n", elem.hangul()));
                }
                md.push('\n');
            }
        }
        md.push('\n');

        if let Some(major) = &self.major_luck {
            md.push_str("## 6. Major Luck Cycles (Daeyun)\n");
            md.push_str(&format!("- **Direction**: {}\n", major.direction));
            md.push_str(&format!("- **Start Age**: {}\n", major.start_age));
            md.push_str("\n| Order | Age | GanZi | Start Date |\n");
            md.push_str("|---|---|---|---|\n");
            for (i, cycle) in major.cycles.iter().enumerate() {
                md.push_str(&format!(
                    "| {} | {} | {} | {} |\n",
                    i + 1,
                    cycle.start_age,
                    cycle.ganzi.hangul(),
                    cycle.start_date.format("%Y-%m-%d")
                ));
            }
            md.push('\n');
        }

        if let Some(minor) = &self.minor_luck {
            md.push_str("## 7. Minor Luck (小運)\n");
            md.push_str(&format!("- **Method**: {:?}\n", minor.method));
            md.push_str(&format!("- **Direction**: {}\n", minor.direction));
            md.push_str("\n| Ages | Pillars in age order |\n");
            md.push_str("|---|---|\n");
            for decade in minor.cycles.chunks(10) {
                let pillars: Vec<String> = decade.iter().map(|c| c.ganzi.hanja()).collect();
                if let (Some(first), Some(last)) = (decade.first(), decade.last()) {
                    md.push_str(&format!(
                        "| {}-{} | {} |\n",
                        first.age,
                        last.age,
                        pillars.join(" ")
                    ));
                }
            }
            md.push('\n');
        }

        md
    }
}

/// `壬 (shows: none; hidden: Hour)`.
fn tiaohou_stem_line(entry: &TiaohouStem) -> String {
    let positions = |list: &[crate::analysis::spirit_markers::PillarPosition]| {
        if list.is_empty() {
            "none".to_string()
        } else {
            list.iter()
                .map(|p| p.hangul())
                .collect::<Vec<_>>()
                .join(", ")
        }
    };
    format!(
        "{} (shows: {}; hidden: {})",
        entry.stem.hanja(),
        positions(&entry.visible),
        positions(&entry.hidden)
    )
}
