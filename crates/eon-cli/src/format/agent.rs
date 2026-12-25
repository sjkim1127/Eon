use super::{
    birth_civil_ymd, birth_date_label, merged_symbols, push_fields, push_rows, skipped_engines_note,
};
use eon_service::dto::*;

pub(crate) fn zodiac_sign_name(idx: usize) -> &'static str {
    match idx % 12 {
        0 => "Aries",
        1 => "Taurus",
        2 => "Gemini",
        3 => "Cancer",
        4 => "Leo",
        5 => "Virgo",
        6 => "Libra",
        7 => "Scorpio",
        8 => "Sagittarius",
        9 => "Capricorn",
        10 => "Aquarius",
        11 => "Pisces",
        _ => "Unknown",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn format_agent_context(
    input: &AnalysisInput,
    saju: Option<&SajuAnalysisOutput>,
    vedic: Option<&VedicAnalysisOutput>,
    western: Option<&WesternAnalysisOutput>,
    zwds: Option<&ZwdsAnalysisOutput>,
    qimen: Option<&QimenAnalysisOutput>,
    num: Option<&NumerologyAnalysisOutput>,
    handbook: Option<&InterpretationHandbook>,
    skipped_engines: &[SkippedEngine],
    now: chrono::DateTime<chrono::Utc>,
) -> String {
    let mut out = String::new();

    out.push_str("# [DESTINY INTELLIGENCE PROFILE FOR AI AGENT]\n\n");
    let loc_str = if let Some(ref c) = input.city {
        format!(
            "Location: {c} (Lat: {:.4}, Lon: {:.4})",
            input.lat, input.lon
        )
    } else {
        format!("Coordinates: ({:.4}, {:.4})", input.lat, input.lon)
    };

    let (year, month, day) = birth_civil_ymd(input);
    let std_meridian = eon_core::standard_meridian_from_tz_for(
        &input.timezone,
        year,
        month,
        day,
        input.hour,
        input.minute,
    );
    let offset_mins = ((input.lon - std_meridian) * 4.0).round() as i32;
    let sign = if offset_mins >= 0 { "+" } else { "" };

    let solar_correction_str = if let Some(s) = saju {
        let dst_str = if s.meta.is_dst { " | DST: Active" } else { "" };
        format!(
            "True Solar Time: {} ({}{}m{})",
            s.meta.corrected_time, sign, offset_mins, dst_str
        )
    } else {
        format!("Solar Time Offset: {}{}m", sign, offset_mins)
    };

    if input.unknown_time {
        out.push_str(&format!(
            "> **Birth**: {} (time of day UNKNOWN) ({}) | {}\n\n",
            birth_date_label(input),
            input.timezone,
            loc_str,
        ));
        out.push_str(
            "> **BIRTH TIME UNKNOWN**: The Hour pillar is not evaluated (three-pillar Saju; 得時, 命宮 and 身宮 are omitted). \
Vedic, Western, Zi Wei Dou Shu, QiMen DunJia and I Ching depend on the ascendant, houses or an hour-based chart, so they are NOT evaluated. \
Major Luck start age assumes a noon birth and may shift by a few months. Do not infer hour-dependent traits.\n\n",
        );
    } else {
        out.push_str(&format!(
            "> **Birth**: {} {:02}:{:02} ({}) | {} | {}\n\n",
            birth_date_label(input),
            input.hour,
            input.minute,
            input.timezone,
            loc_str,
            solar_correction_str,
        ));
    }

    out.push_str(&skipped_engines_note(
        "ENGINES NOT EVALUATED (no data below; do not infer their results):",
        skipped_engines,
    ));

    // 1. Four Pillars of Destiny (Saju / BaZi)
    if let Some(s) = saju {
        out.push_str("## 1. Four Pillars of Destiny (Saju / BaZi)\n");
        let pillars = &s.report.pillars;
        let hour_str = match &pillars.hour {
            Some(h) => format!("{} ({:?}-{:?})", h, h.stem, h.branch),
            None => "NOT EVALUATED (birth time unknown; three-pillar analysis)".to_string(),
        };
        out.push_str(&format!(
            "- **Four Pillars**: Year: {} ({:?}-{:?}) | Month: {} ({:?}-{:?}) | Day: {} ({:?}-{:?}) | Hour: {}\n",
            pillars.year,
            pillars.year.stem,
            pillars.year.branch,
            pillars.month,
            pillars.month.stem,
            pillars.month.branch,
            pillars.day,
            pillars.day.stem,
            pillars.day.branch,
            hour_str
        ));
        out.push_str(&format!(
            "- **Day Master Strength**: {:?} (Score: {:.1})\n",
            s.report.strength.strength_type, s.report.strength.strength_score
        ));
        out.push_str(&format!(
            "- **Structure & Yongshin**: Structure: {:?}, Primary Yongshin: {:?}\n",
            s.report.structure.structure, s.report.yongshin.primary
        ));
        out.push_str(&format!(
            "- **Pattern (子平真詮 school; separate from the Structure above, do not merge them)**: {}\n",
            s.report.pattern_judgement.summary()
        ));
        out.push_str(&format!(
            "- **Fetal Breath (胎息)**: {}\n",
            s.report.supplementary_pillars.taixi
        ));
        out.push_str(&format!(
            "- **Tiaohou (調候)**: {}\n",
            crate::commands::saju::tiaohou_line(&s.report.tiaohou)
        ));
        out.push_str(&format!(
            "- **Gwimun (鬼門)**: {}\n",
            crate::commands::saju::gwimun_line(&s.report.pillars)
        ));
        out.push_str(&format!(
            "- **Spirit markers**: {}\n",
            crate::commands::saju::marker_list(&s.report.spirit_markers.markers)
        ));
        push_fields(&mut out, &crate::commands::saju::detail_fields(&s.report));
        out.push('\n');
    }

    // 2. Vedic Astrology (Jyotish)
    if let Some(v) = vedic {
        out.push_str("## 2. Vedic Astrology (Jyotish)\n");
        out.push_str(&format!(
            "- **Ascendant (Lagna)**: {}\n",
            v.chart.ascendant.describe()
        ));
        out.push_str(&format!(
            "- **Moon Nakshatra**: {}\n",
            v.report.nakshatra_info
        ));
        out.push_str(&format!("- **Sade Sati**: {:?}\n", v.report.sade_sati));

        let top_yogas: Vec<_> = v.report.yogas.iter().take(4).collect();
        if !top_yogas.is_empty() {
            out.push_str("- **Key Yogas**:\n");
            for y in top_yogas {
                // Catalog yogas are not scored.
                let quality = y
                    .quality
                    .as_ref()
                    .map(|q| format!(" ({q:?})"))
                    .unwrap_or_default();
                out.push_str(&format!("  * **{}**{quality}: {}\n", y.name, y.description));
            }
        }
        for (label, value) in crate::commands::vedic::sensitive_lines(v) {
            out.push_str(&format!("- **{label}**: {value}\n"));
        }
        push_fields(&mut out, &crate::commands::vedic::chart_fields(v, now));
        out.push('\n');
    }

    // 3. Western Astrology
    if let Some(w) = western {
        out.push_str("## 3. Western Astrology\n");
        let sun = w.result.planets.iter().find(|p| p.name == "Sun");
        let moon = w.result.planets.iter().find(|p| p.name == "Moon");
        let asc = w.result.houses.first();

        if let (Some(s), Some(m), Some(a)) = (sun, moon, asc) {
            out.push_str(&format!(
                "- **Big 3**: Sun ({}, H{}), Moon ({}, H{}), Ascendant ({})\n",
                zodiac_sign_name(s.sign_index),
                s.house_number,
                zodiac_sign_name(m.sign_index),
                m.house_number,
                zodiac_sign_name(a.sign_index)
            ));
        }
        if !w.result.aspect_patterns.is_empty() {
            let patterns: Vec<String> = w
                .result
                .aspect_patterns
                .iter()
                .map(|p| format!("{:?} ({})", p.pattern_type, p.planets.join(", ")))
                .collect();
            out.push_str(&format!(
                "- **Aspect Configurations**: {}\n",
                patterns.join(", ")
            ));
        }
        for (label, value) in
            crate::commands::western::dignity_lines(&w.accidental_dignities, &w.receptions)
        {
            out.push_str(&format!("- **{label}**: {value}\n"));
        }
        push_fields(
            &mut out,
            &[
                (
                    "Western planets",
                    crate::commands::western::planet_summary(&w.result),
                ),
                (
                    "Major aspects",
                    crate::commands::western::major_aspects(&w.result.aspects),
                ),
            ],
        );
        out.push('\n');
    }

    // 4. Zi Wei Dou Shu (Purple Star Astrology)
    if let Some(z) = zwds {
        out.push_str("## 4. Zi Wei Dou Shu (Purple Star Astrology)\n");
        let soul_palace = &z.chart.palaces[z.chart.soul_idx];
        let named = |major: bool| -> Vec<String> {
            soul_palace
                .stars
                .iter()
                .filter(|s| s.star.is_main_star() == major)
                .map(|s| format!("{:?}", s.star))
                .collect()
        };
        let (stars, others) = (named(true), named(false));
        out.push_str(&format!(
            "- **Life Palace**: {} (Major Stars: {})\n",
            soul_palace.name.english(),
            if stars.is_empty() {
                "Empty Palace (No Major Stars)".to_string()
            } else {
                stars.join(", ")
            }
        ));
        if !others.is_empty() {
            out.push_str(&format!(
                "- **Other Life Palace Stars**: {}\n",
                others.join(", ")
            ));
        }
        if let Some(tx) = &z.tong_xian {
            out.push_str(&format!(
                "- **童限 (age {})**: {}{} in {}\n",
                tx.age,
                tx.stem_hanja,
                tx.branch_hanja,
                tx.palace_name.english()
            ));
        }
        if let (Some(x), Some(d)) = (&z.minor_limit, &z.dou_jun) {
            out.push_str(&format!(
                "- **Annual markers ({})**: 小限 {}{} in {} (age {}) | 斗君 {} in {}\n",
                x.year,
                x.stem_hanja,
                x.branch_hanja,
                x.palace_name.english(),
                x.age,
                d.branch_hanja,
                d.palace_name.english()
            ));
        }
        if let Some(sh) = &z.daxian_si_hua {
            let flights: Vec<String> = sh
                .landings
                .iter()
                .map(|l| {
                    format!(
                        "{} {} -> {}",
                        l.sihua_type.emoji(),
                        l.star.hanja(),
                        l.palace_name.english()
                    )
                })
                .collect();
            out.push_str(&format!(
                "- **Current 大限 四化 (stem {})**: {}\n",
                sh.stem_hanja,
                flights.join(", ")
            ));
        }
        if !z.chart.destiny_patterns.is_empty() {
            let pats: Vec<String> = z
                .chart
                .destiny_patterns
                .iter()
                .map(crate::commands::zwds::pattern_label)
                .collect();
            out.push_str(&format!(
                "- **Key Formations (Destiny Patterns)**: {}\n",
                pats.join(", ")
            ));
        }
        push_rows(
            &mut out,
            "Twelve palaces",
            &crate::commands::zwds::palace_rows(z),
        );
        out.push('\n');
    }

    // 5. QiMen DunJia
    if let Some(q) = qimen {
        out.push_str("## 5. QiMen DunJia\n");
        out.push_str(&format!(
            "- **Structure (Ju)**: {} Ju {} ({})\n",
            if q.report.pan.is_yin_ju {
                "Yin Dun (陰遁)"
            } else {
                "Yang Dun (陽遁)"
            },
            q.report.pan.ju_number,
            crate::commands::qimen::structure_note(&q.report.pan)
        ));
        if let Some(chief) = &q.report.pan.value_chief_star {
            out.push_str(&format!("- **Chief Star (Zhi Fu)**: {:?}\n", chief));
        }
        if let Some(envoy) = &q.report.pan.value_envoy_door {
            out.push_str(&format!("- **Envoy Door (Zhi Shi)**: {:?}\n", envoy));
        }
        out.push_str(&format!(
            "- **Seasonal strength (month {}, 旺相休囚 by palace)**: {}\n",
            q.report.strength.month_branch.hanja(),
            crate::commands::qimen::strength_summary(&q.report.strength)
        ));
        push_rows(
            &mut out,
            "Nine palaces",
            &crate::commands::qimen::palace_rows(&q.report),
        );
        out.push('\n');
    }

    // 6. Pythagorean Numerology
    if let Some(n) = num {
        out.push_str("## 6. Pythagorean Numerology\n");
        let core = &n.result.core;
        out.push_str(&format!(
            "- **Life Path Number**: **{}**{}\n",
            core.life_path,
            if n.result.is_master_life_path {
                " (Master Number)"
            } else {
                ""
            }
        ));
        out.push_str(&format!(
            "- **Core Numbers**: Expression: {}, Soul Urge: {}, Personality: {}, Birthday: {}\n",
            core.expression
                .map(|v| v.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            core.soul_urge
                .map(|v| v.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            core.personality
                .map(|v| v.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            core.birthday
        ));
        out.push_str(&format!(
            "- **Personal Year**: Cycle Vibration {}\n",
            n.result.personal_year
        ));
        out.push_str(&crate::commands::numerology::report_lines(&n.result));
        out.push('\n');
    }

    // 8. Domain Interpretation Handbook & Archetypal Decoder
    if let Some(hb) = handbook {
        out.push_str("## 8. Domain Interpretation Handbook & Archetypal Decoder\n\n");
        out.push_str(&format!(
            "> **Archetypal Persona**: {}\n",
            hb.archetypal_persona
        ));
        out.push_str(&format!(
            "> **Core Essence**: {}\n\n",
            hb.core_essence_summary
        ));

        if !hb.symbols.is_empty() {
            out.push_str("### [A. Pinpoint Classical Symbol Decoders]\n");
            out.push_str("*Classical grounding of each detected symbol, decoded into modern executive psychology:*\n\n");
            for (heading, s) in merged_symbols(&hb.symbols) {
                out.push_str(&format!("#### {heading} [{}]\n", s.engine));
                out.push_str(&format!(
                    "- **Classical Grounding**: {}\n",
                    s.classical_grounding
                ));
                out.push_str(&format!(
                    "- **Modern Translation**: {}\n",
                    s.modern_translation
                ));
                out.push_str(&format!("- **Shadow & Risk**: {}\n", s.shadow_and_caution));
                out.push_str(&format!("- **Tactical Remedy**: {}\n\n", s.tactical_remedy));
            }
        }

        if !hb.synthesis_guidelines.is_empty() {
            out.push_str("### [B. Multi-Dimensional Synthesis Guidelines]\n");
            for g in &hb.synthesis_guidelines {
                out.push_str(&format!("#### {}\n", g.domain));
                out.push_str(&format!(
                    "- **Cross-Engine Insight**: {}\n",
                    g.combined_insight
                ));
                out.push_str(&format!(
                    "- **Strategic Action**: {}\n\n",
                    g.strategic_action
                ));
            }
        }

        out.push_str("### [C. Tactical Directives]\n");
        out.push_str("#### DO (Recommended Strategic Actions):\n");
        for d in &hb.tactical_dos {
            out.push_str(&format!("- [x] {}\n", d));
        }
        out.push('\n');

        out.push_str("#### DON'T (Critical Hazards to Avoid):\n");
        for d in &hb.tactical_donts {
            out.push_str(&format!("- [ ] {}\n", d));
        }
        out.push('\n');
    }

    out.push_str("---\n");
    if handbook.is_some() {
        out.push_str("*Instructions for AI Agent: Ground your analysis strictly on the verified multi-disciplinary calculation data and the classical-to-modern decoders in Section 8. Interpret the detected symbols directly without hallucination, resolve engine nuances using the Cross-Engine Synthesis Guidelines, and deliver actionable counseling following the Tactical DOs & DON'Ts.*\n");
    } else {
        out.push_str("*Instructions for AI Agent: Ground your analysis strictly on the calculation data above and do not add symbols that are not listed.*\n");
    }

    out
}
