use super::{
    birth_civil_ymd, birth_date_label, merged_symbols, push_fields, push_rows, skipped_engines_note,
};
use eon_service::dto::*;

#[allow(clippy::too_many_arguments)]
pub fn format_markdown_report(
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
    let mut md = String::new();

    md.push_str("# Eon: 6-Engine Destiny Intelligence Report\n\n");
    let loc_str = if let Some(ref c) = input.city {
        format!(
            "**Location**: {c} (Lat: {:.4}, Lon: {:.4})",
            input.lat, input.lon
        )
    } else {
        format!("**Coordinates**: ({:.4}, {:.4})", input.lat, input.lon)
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

    let solar_str = if let Some(s) = saju {
        let dst_str = if s.meta.is_dst { ", DST: Active" } else { "" };
        format!(
            "**True Solar Time**: {} ({}{}m{})",
            s.meta.corrected_time, sign, offset_mins, dst_str
        )
    } else {
        format!("**Solar Time Offset**: {}{}m", sign, offset_mins)
    };

    if input.unknown_time {
        md.push_str(&format!(
            "**Birth**: {} (time of day unknown) | **Timezone**: {} | {}\n\n",
            birth_date_label(input),
            input.timezone,
            loc_str
        ));
        md.push_str(
            "> **Birth time unknown.** The Hour pillar is not evaluated (three-pillar Saju). \
Vedic, Western, Zi Wei Dou Shu, QiMen DunJia and I Ching depend on the ascendant, houses or an hour-based chart and are not evaluated. \
Major Luck start age assumes a noon birth.\n\n",
        );
    } else {
        md.push_str(&format!(
            "**Birth**: {} {:02}:{:02} | **Timezone**: {} | {} | {}\n\n",
            birth_date_label(input),
            input.hour,
            input.minute,
            input.timezone,
            loc_str,
            solar_str
        ));
    }

    md.push_str(&skipped_engines_note(
        "Engines not evaluated:",
        skipped_engines,
    ));

    if let Some(s) = saju {
        md.push_str("## 1. Four Pillars of Destiny (Saju / BaZi)\n");
        let p = &s.report.pillars;
        let hour_str = match &p.hour {
            Some(h) => format!("{} ({:?}-{:?})", h, h.stem, h.branch),
            None => "not evaluated (birth time unknown)".to_string(),
        };
        md.push_str(&format!(
            "- **Chart**: Year: {} ({:?}-{:?}) / Month: {} ({:?}-{:?}) / Day: {} ({:?}-{:?}) / Hour: {}\n",
            p.year,
            p.year.stem,
            p.year.branch,
            p.month,
            p.month.stem,
            p.month.branch,
            p.day,
            p.day.stem,
            p.day.branch,
            hour_str
        ));
        md.push_str(&format!(
            "- **Strength**: {:?} (Score: {:.1})\n",
            s.report.strength.strength_type, s.report.strength.strength_score
        ));
        md.push_str(&format!(
            "- **Structure**: {:?} | **Primary Yongshin**: {:?}\n",
            s.report.structure.structure, s.report.yongshin.primary
        ));
        md.push_str(&format!(
            "- **Gwimun (鬼門)**: {}\n",
            crate::commands::saju::gwimun_line(&s.report.pillars)
        ));
        md.push_str(&format!(
            "- **Spirit markers**: {}\n",
            crate::commands::saju::marker_list(&s.report.spirit_markers.markers)
        ));
        push_fields(&mut md, &crate::commands::saju::detail_fields(&s.report));
        md.push('\n');
    }

    if let Some(v) = vedic {
        md.push_str("## 2. Vedic Astrology (Jyotish)\n");
        md.push_str(&format!(
            "- **Ascendant (Lagna)**: {}\n",
            v.chart.ascendant.describe()
        ));
        md.push_str(&format!(
            "- **Moon Nakshatra**: {}\n",
            v.report.nakshatra_info
        ));
        md.push_str(&format!("- **Detected Yogas**: {}\n", v.report.yogas.len()));
        for (label, value) in crate::commands::vedic::sensitive_lines(v) {
            md.push_str(&format!("- **{label}**: {value}\n"));
        }
        push_fields(&mut md, &crate::commands::vedic::chart_fields(v, now));
        md.push('\n');
    }

    if let Some(w) = western {
        md.push_str("## 3. Western Astrology\n");
        md.push_str(&format!(
            "- **Planets**: {} | **Aspects**: {}\n",
            w.result.planets.len(),
            w.result.aspects.len()
        ));
        md.push_str(&format!(
            "- **Aspect Configurations**: {}\n",
            w.result.aspect_patterns.len()
        ));
        for (label, value) in
            crate::commands::western::dignity_lines(&w.accidental_dignities, &w.receptions)
        {
            md.push_str(&format!("- **{label}**: {value}\n"));
        }
        push_fields(
            &mut md,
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
        md.push('\n');
    }

    if let Some(z) = zwds {
        md.push_str("## 4. Zi Wei Dou Shu\n");
        let soul = &z.chart.palaces[z.chart.soul_idx];
        md.push_str(&format!("- **Soul Palace**: {}\n", soul.name.english()));
        md.push_str(&format!(
            "- **Stars in Soul Palace**: {}\n",
            soul.stars.len()
        ));
        push_rows(
            &mut md,
            "Twelve palaces",
            &crate::commands::zwds::palace_rows(z),
        );
        md.push('\n');
    }

    if let Some(q) = qimen {
        md.push_str("## 5. QiMen DunJia\n");
        md.push_str(&format!(
            "- **Chart**: {} Ju {} (9 Palaces Deployed; {})\n",
            if q.report.pan.is_yin_ju {
                "Yin Dun"
            } else {
                "Yang Dun"
            },
            q.report.pan.ju_number,
            crate::commands::qimen::structure_note(&q.report.pan)
        ));
        md.push_str(&format!(
            "- **Seasonal strength (month {}, 旺相休囚 by palace)**: {}\n",
            q.report.strength.month_branch.hanja(),
            crate::commands::qimen::strength_summary(&q.report.strength)
        ));
        push_rows(
            &mut md,
            "Nine palaces",
            &crate::commands::qimen::palace_rows(&q.report),
        );
        md.push('\n');
    }

    if let Some(n) = num {
        md.push_str("## 6. Pythagorean Numerology\n");
        md.push_str(&format!(
            "- **Life Path Number**: **{}**{}\n",
            n.result.core.life_path,
            if n.result.is_master_life_path {
                " (Master Number)"
            } else {
                ""
            }
        ));
        md.push_str(&format!(
            "- **Expression**: {} | **Soul Urge**: {} | **Personal Year**: {}\n",
            n.result
                .core
                .expression
                .map(|v| v.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            n.result
                .core
                .soul_urge
                .map(|v| v.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            n.result.personal_year
        ));
        md.push_str(&crate::commands::numerology::report_lines(&n.result));
        md.push('\n');
    }

    if let Some(hb) = handbook {
        md.push_str("## 8. Domain Interpretation Handbook & Archetypal Decoder\n");
        md.push_str(&format!("> **Persona**: {}\n\n", hb.archetypal_persona));
        md.push_str(&format!("{}\n\n", hb.core_essence_summary));

        if !hb.symbols.is_empty() {
            md.push_str("### Pinpoint Classical Symbol Decoders\n\n");
            for (heading, s) in merged_symbols(&hb.symbols) {
                md.push_str(&format!("#### {heading} ({})\n", s.engine));
                md.push_str(&format!(
                    "- **Classical Grounding**: {}\n",
                    s.classical_grounding
                ));
                md.push_str(&format!(
                    "- **Modern Translation**: {}\n",
                    s.modern_translation
                ));
                md.push_str(&format!("- **Shadow & Risk**: {}\n", s.shadow_and_caution));
                md.push_str(&format!("- **Tactical Remedy**: {}\n\n", s.tactical_remedy));
            }
        }

        if !hb.tactical_dos.is_empty() || !hb.tactical_donts.is_empty() {
            md.push_str("### Tactical Directives\n\n");
            md.push_str("**DO**:\n");
            for d in &hb.tactical_dos {
                md.push_str(&format!("- [x] {}\n", d));
            }
            md.push_str("\n**DON'T**:\n");
            for d in &hb.tactical_donts {
                md.push_str(&format!("- [ ] {}\n", d));
            }
            md.push('\n');
        }
    }

    md
}
