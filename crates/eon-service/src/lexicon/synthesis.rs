use crate::dto::CrossEngineSynthesisGuideline;

pub fn generate_synthesis(
    day_master_name: Option<&str>,
    sun_sign_name: Option<&str>,
    hd_type: Option<&str>,
    numerology_lp: Option<u8>,
    numerology_py: Option<u8>,
    is_seven_killings_or_intense: bool,
    has_wealth_yoga_or_structure: bool,
) -> (
    String,
    String,
    Vec<CrossEngineSynthesisGuideline>,
    Vec<String>,
    Vec<String>,
) {
    let dm_clean = day_master_name.unwrap_or("Unknown");
    let sun_clean = sun_sign_name.unwrap_or("Unknown");
    let hd_clean = hd_type.unwrap_or("Unknown");

    // 1. Archetypal Persona Determination
    let persona_title = if dm_clean.contains("Jia")
        || dm_clean.contains("Geng")
        || numerology_lp == Some(1)
        || numerology_lp == Some(8)
        || hd_clean.to_lowercase().contains("manifestor")
        || hd_clean.to_lowercase().contains("manifesting")
    {
        "The Sovereign Architect & Civilizational Pioneer"
    } else if dm_clean.contains("Bing")
        || dm_clean.contains("Ding")
        || numerology_lp == Some(3)
        || numerology_lp == Some(5)
        || sun_clean.contains("Leo")
        || sun_clean.contains("Aries")
        || sun_clean.contains("Sagittarius")
    {
        "The Radiant Catalyst & Paradigm Innovator"
    } else if dm_clean.contains("Ren")
        || dm_clean.contains("Gui")
        || numerology_lp == Some(7)
        || numerology_lp == Some(11)
        || hd_clean.to_lowercase().contains("projector")
    {
        "The Intuitive Strategist & Abyss Navigator"
    } else if dm_clean.contains("Wu")
        || dm_clean.contains("Ji")
        || numerology_lp == Some(4)
        || numerology_lp == Some(22)
    {
        "The Master Builder & Bedrock Infrastructure Operator"
    } else {
        "The Harmonizing Alchemist & Universal Values Transmitter"
    };

    // Without numerology the Life Path is left out, never replaced by a number.
    let lp_label = numerology_lp.map_or_else(String::new, |lp| format!(" | LP: {lp}"));
    let archetypal_persona = format!(
        "{} [Day Master: {} | Sun: {} | Type: {}{}]",
        persona_title, dm_clean, sun_clean, hd_clean, lp_label
    );

    // 2. Core Essence Summary
    let (systems, type_and_lp) = match numerology_lp {
        Some(lp) => (
            "Human Design energetic mechanics, and Pythagorean numerological epicycles",
            format!("Human Design '{hd_clean}' type, and Numerology Life Path '{lp}'"),
        ),
        None => (
            "and Human Design energetic mechanics",
            format!("and Human Design '{hd_clean}' type"),
        ),
    };
    let core_essence_summary = format!(
        "This chart displays remarkable multi-dimensional convergence across classical BaZi structural mechanics, Vedic karmic yogas, Western planetary aspect geometry, {}. The core energy of Day Master '{}', Western Sun '{}', {} harmonize to forge a sovereign leadership blueprint—one that releases immense real-world executive power when governing independent systems and executing without external subordination.",
        systems, dm_clean, sun_clean, type_and_lp
    );

    // 3. Cross-Engine Synthesis Guidelines
    let career_drivers = if numerology_lp.is_some() {
        "commanding structural momentum in BaZi, auspicious Vedic Dhana/Raja Yogas, and high-frequency numerological drive"
    } else {
        "commanding structural momentum in BaZi and auspicious Vedic Dhana/Raja Yogas"
    };
    let career_guideline = if has_wealth_yoga_or_structure {
        CrossEngineSynthesisGuideline {
            domain: "Career & Wealth Architecture".to_string(),
            combined_insight: format!("The chart's {career_drivers} amplify one another. This configuration explicitly promises major enterprise attainment by fusing proprietary intellectual assets with capital leverage beyond linear labor."),
            strategic_action: "Look beyond temporary short-term ripples; build proprietary platforms and high-barrier intellectual property (IP) systems that generate compound enterprise value. Prioritize establishing clear governance frameworks that command elite talent and capital.".to_string(),
        }
    } else {
        CrossEngineSynthesisGuideline {
            domain: "Career & Wealth Architecture".to_string(),
            combined_insight: "Deep investigative research, proprietary technical engineering, and creative vision serve as the primary engine converting specialized capability into enterprise equity. Recognized credentials, patents, and technical defensibility constitute your most valuable balance sheet assets.".to_string(),
            strategic_action: "Establish streamlined commercial distribution pipelines that bridge technical and creative breakthroughs directly to market liquidity. Partner with pragmatic operational and commercial co-founders.".to_string(),
        }
    };

    let relationship_guideline = CrossEngineSynthesisGuideline {
        domain: "Interpersonal Chemistry & Leadership".to_string(),
        combined_insight: "Profound diagnostic insight and sovereign autonomy enable you to instantly detect structural inefficiencies, pretense, and hidden liabilities in external parties. While this forms the bedrock of visionary leadership, zero tolerance for compromise can provoke unnecessary friction.".to_string(),
        strategic_action: "Do not attempt to fix or recalibrate every person you encounter. Intervene only within spheres where you possess formal mandate, recognition, and invitation. Establishing clear mutual division of responsibilities (R&R) and psychological buffer zones preserves optimal collaborative synergy.".to_string(),
    };

    let (timing_insight, timing_action) = match numerology_py {
        Some(py_val) => (
            format!("Currently aligned with Pythagorean Personal Year {py_val} vibration, intersecting with QiMen DunJia spatial vectors and major life-cycle progressions. Discerning between macro energetic ebbs and flows unlocks maximum strategic harvest with minimal resistance."),
            match py_val {
                1 | 8 => "A supreme window for bold sovereign initiatives, venture creation, or major capital deployment. Execute decisive strategic initiatives with uncompromising focus.".to_string(),
                2 | 6 => "A period dedicated to strategic alliances, team cohesion, and internal governance hardening. Avoid head-on collisions; build defensive, collaborative coalitions.".to_string(),
                3 | 5 => "Highly advantageous for outbound public communication, brand evangelism, global market expansion, and business model pivots. Radiate creative firepower into the world.".to_string(),
                4 | 7 => "Exercise strategic restraint against external expansion; prioritize R&D, core infrastructure optimization, patent filings, and psychological renewal. Defer speculative bets.".to_string(),
                _ => "A grand transition phase dedicated to cleanly concluding multi-year initiatives, deprecating legacy liabilities, and clearing operational runway for the next cycle.".to_string(),
            },
        ),
        None => (
            "Numerology timing is not evaluated: no Personal Year is available for this input."
                .to_string(),
            "No timing advice is given without a Personal Year.".to_string(),
        ),
    };
    let timing_guideline = CrossEngineSynthesisGuideline {
        domain: "Operational Rhythm & Timing Strategy".to_string(),
        combined_insight: timing_insight,
        strategic_action: timing_action,
    };

    let synthesis_guidelines = vec![career_guideline, relationship_guideline, timing_guideline];

    // 4. Tactical DOs and DON'Ts
    let mut tactical_dos = vec![
        "Build and defend your sovereign niche and institutional governance system independently.".to_string(),
        "Base pivotal strategic decisions on somatic intuition (gut/sacral response) and formal strategy invitation rather than mental pressure.".to_string(),
        "Monetize high-barrier intangible assets early: proprietary intellectual property, patents, specialized architecture, and brand equity.".to_string(),
        "Enforce mandatory solitary thinking and recharge blocks (Solo Buffer Time) in your weekly calendar to prevent cognitive and nervous depletion.".to_string(),
    ];

    let mut tactical_donts = vec![
        "Never intervene in external disputes or offer unsolicited advice without explicit recognition, invitation, or commercial mandate.".to_string(),
        "Never compromise your foundational principles or long-term vision under the pressure of transient external approval or vanity.".to_string(),
        "Refuse the trap of operational micromanagement and solitary hero syndrome; delegate execution to empowered lieutenants.".to_string(),
        "Never execute irreversible capital bets or bind yourself to long-term contracts during moments of acute emotional volatility or haste.".to_string(),
    ];

    if is_seven_killings_or_intense {
        tactical_dos.insert(
            0,
            "During high-pressure crisis inflection points, enforce a strict 48-hour strategic reflection buffer before reacting."
                .to_string(),
        );
        tactical_donts.insert(
            0,
            "Never express unilateral wrath during crises; burning trust equity with core allies in an instant can cause permanent systemic damage.".to_string(),
        );
    }

    (
        archetypal_persona,
        core_essence_summary,
        synthesis_guidelines,
        tactical_dos,
        tactical_donts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Persona line, essence summary and guidelines for a Xin day master, which
    /// selects no persona by itself.
    fn synthesize(
        lp: Option<u8>,
        py: Option<u8>,
        wealth: bool,
    ) -> (String, String, Vec<CrossEngineSynthesisGuideline>) {
        let (persona, summary, guidelines, _, _) =
            generate_synthesis(Some("Xin"), None, None, lp, py, false, wealth);
        (persona, summary, guidelines)
    }

    #[test]
    fn missing_life_path_selects_no_persona_and_prints_no_number() {
        let (persona, summary, _) = synthesize(None, None, false);
        assert_eq!(
            persona,
            "The Harmonizing Alchemist & Universal Values Transmitter [Day Master: Xin | Sun: Unknown | Type: Unknown]"
        );
        assert!(!summary.contains("Life Path"), "{summary}");
        assert!(!summary.contains("umerolog"), "{summary}");
        assert!(!summary.contains(|c: char| c.is_ascii_digit()), "{summary}");
    }

    #[test]
    fn missing_personal_year_gives_no_timing_advice() {
        let (_, _, guidelines) = synthesize(None, None, false);
        let timing = &guidelines[2];
        assert_eq!(timing.domain, "Operational Rhythm & Timing Strategy");
        assert!(
            timing.combined_insight.contains("not evaluated"),
            "{}",
            timing.combined_insight
        );
        assert!(!timing
            .combined_insight
            .contains(|c: char| c.is_ascii_digit()));
        for py in 1..=9 {
            let (_, _, present) = synthesize(Some(1), Some(py), false);
            assert_ne!(timing.strategic_action, present[2].strategic_action);
        }
    }

    #[test]
    fn missing_numerology_is_not_cited_for_the_career_guideline() {
        let (_, _, guidelines) = synthesize(None, None, true);
        let insight = &guidelines[0].combined_insight;
        assert!(!insight.contains("numerolog"), "{insight}");
    }

    #[test]
    fn present_numerology_is_stated_and_used() {
        let (persona, summary, guidelines) = synthesize(Some(1), Some(4), true);
        assert_eq!(
            persona,
            "The Sovereign Architect & Civilizational Pioneer [Day Master: Xin | Sun: Unknown | Type: Unknown | LP: 1]"
        );
        assert!(summary.contains("Human Design energetic mechanics, and Pythagorean numerological epicycles. The core energy"));
        assert!(summary.contains(
            "Human Design 'Unknown' type, and Numerology Life Path '1' harmonize to forge"
        ));
        assert!(guidelines[0].combined_insight.contains(
            "auspicious Vedic Dhana/Raja Yogas, and high-frequency numerological drive amplify"
        ));
        assert!(guidelines[2]
            .combined_insight
            .starts_with("Currently aligned with Pythagorean Personal Year 4 vibration"));
        assert!(guidelines[2]
            .strategic_action
            .starts_with("Exercise strategic restraint"));
    }
}
