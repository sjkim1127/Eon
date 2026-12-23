use crate::dto::CrossEngineSynthesisGuideline;

/// What the evaluated engines contribute to the synthesis. `None` or `false` means the engine
/// did not run or found nothing, and the text then does not speak for it.
#[derive(Debug, Clone, Copy, Default)]
pub struct SynthesisInput<'a> {
    /// Saju day stem; Saju always runs.
    pub day_master: &'a str,
    /// Western Sun sign.
    pub sun_sign: Option<&'a str>,
    /// Human Design type.
    pub hd_type: Option<&'a str>,
    /// Numerology Life Path.
    pub life_path: Option<u8>,
    /// Numerology Personal Year.
    pub personal_year: Option<u8>,
    /// Vedic ran.
    pub vedic: bool,
    /// Vedic found a Dhana or Raja Yoga.
    pub vedic_wealth_yoga: bool,
    /// QiMen DunJia ran.
    pub qimen: bool,
    /// A Seven Killings structure or a T-Square.
    pub is_intense: bool,
    /// A BaZi wealth structure, or a Dhana or Raja Yoga.
    pub has_wealth: bool,
}

/// "a", "a and b" or "a, b, and c".
fn join_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [head @ .., last] => format!("{}, and {last}", head.join(", ")),
    }
}

pub fn generate_synthesis(
    input: SynthesisInput<'_>,
) -> (
    String,
    String,
    Vec<CrossEngineSynthesisGuideline>,
    Vec<String>,
    Vec<String>,
) {
    let SynthesisInput {
        day_master: dm_clean,
        sun_sign,
        hd_type,
        life_path: numerology_lp,
        personal_year: numerology_py,
        vedic,
        vedic_wealth_yoga,
        qimen,
        is_intense,
        has_wealth,
    } = input;
    let sun_clean = sun_sign.unwrap_or("Unknown");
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

    // 2. Core Essence Summary: only the systems that produced a result are named.
    let mut systems = vec!["classical BaZi structural mechanics".to_string()];
    let mut factors = vec![format!("Day Master '{dm_clean}'")];
    if vedic {
        systems.push("Vedic karmic yogas".to_string());
    }
    if let Some(sun) = sun_sign {
        systems.push("Western planetary aspect geometry".to_string());
        factors.push(format!("Western Sun '{sun}'"));
    }
    if let Some(chart_type) = hd_type {
        systems.push("Human Design energetic mechanics".to_string());
        factors.push(format!("Human Design '{chart_type}' type"));
    }
    if let Some(lp) = numerology_lp {
        systems.push("Pythagorean numerological epicycles".to_string());
        factors.push(format!("Numerology Life Path '{lp}'"));
    }
    let reading = if systems.len() > 1 {
        format!(
            "This chart displays remarkable multi-dimensional convergence across {}.",
            join_list(&systems)
        )
    } else {
        format!("This chart is read from {} alone.", join_list(&systems))
    };
    let verb = if factors.len() > 1 {
        "harmonize"
    } else {
        "serves"
    };
    let core_essence_summary = format!(
        "{reading} The core energy of {} {verb} to forge a sovereign leadership blueprint—one that releases immense real-world executive power when governing independent systems and executing without external subordination.",
        join_list(&factors)
    );

    // 3. Cross-Engine Synthesis Guidelines
    let mut drivers = vec!["commanding structural momentum in BaZi".to_string()];
    if vedic_wealth_yoga {
        drivers.push("auspicious Vedic Dhana/Raja Yogas".to_string());
    }
    if numerology_lp.is_some() {
        drivers.push("high-frequency numerological drive".to_string());
    }
    let career_lead = if drivers.len() > 1 {
        format!("The chart's {} amplify one another.", join_list(&drivers))
    } else {
        format!("The chart shows {}.", join_list(&drivers))
    };
    let career_guideline = if has_wealth {
        CrossEngineSynthesisGuideline {
            domain: "Career & Wealth Architecture".to_string(),
            combined_insight: format!("{career_lead} This configuration explicitly promises major enterprise attainment by fusing proprietary intellectual assets with capital leverage beyond linear labor."),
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

    let cycles = if qimen {
        "QiMen DunJia spatial vectors and major life-cycle progressions"
    } else {
        "major life-cycle progressions"
    };
    let (timing_insight, timing_action) = match numerology_py {
        Some(py_val) => (
            format!("Currently aligned with Pythagorean Personal Year {py_val} vibration, intersecting with {cycles}. Discerning between macro energetic ebbs and flows unlocks maximum strategic harvest with minimal resistance."),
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
        "Monetize high-barrier intangible assets early: proprietary intellectual property, patents, specialized architecture, and brand equity.".to_string(),
        "Enforce mandatory solitary thinking and recharge blocks (Solo Buffer Time) in your weekly calendar to prevent cognitive and nervous depletion.".to_string(),
    ];

    let mut tactical_donts = vec![
        "Never intervene in external disputes or offer unsolicited advice without explicit recognition, invitation, or commercial mandate.".to_string(),
        "Never compromise your foundational principles or long-term vision under the pressure of transient external approval or vanity.".to_string(),
        "Refuse the trap of operational micromanagement and solitary hero syndrome; delegate execution to empowered lieutenants.".to_string(),
        "Never execute irreversible capital bets or bind yourself to long-term contracts during moments of acute emotional volatility or haste.".to_string(),
    ];

    if hd_type.is_some() {
        tactical_dos.insert(
            1,
            "Base pivotal strategic decisions on somatic intuition (gut/sacral response) and formal strategy invitation rather than mental pressure."
                .to_string(),
        );
    }

    if is_intense {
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
        let (persona, summary, guidelines, _, _) = generate_synthesis(SynthesisInput {
            day_master: "Xin",
            life_path: lp,
            personal_year: py,
            has_wealth: wealth,
            ..Default::default()
        });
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

    /// Saju alone: a single system neither converges with another nor amplifies it.
    #[test]
    fn a_single_system_is_not_described_as_a_convergence() {
        let (_, summary, guidelines) = synthesize(None, None, true);
        assert!(
            summary.starts_with(
                "This chart is read from classical BaZi structural mechanics alone. The core energy of Day Master 'Xin' serves to forge"
            ),
            "{summary}"
        );
        assert!(
            guidelines[0]
                .combined_insight
                .starts_with("The chart shows commanding structural momentum in BaZi. "),
            "{}",
            guidelines[0].combined_insight
        );
    }

    #[test]
    fn present_numerology_is_stated_and_used() {
        let (persona, summary, guidelines) = synthesize(Some(1), Some(4), true);
        assert_eq!(
            persona,
            "The Sovereign Architect & Civilizational Pioneer [Day Master: Xin | Sun: Unknown | Type: Unknown | LP: 1]"
        );
        assert!(summary.starts_with(
            "This chart displays remarkable multi-dimensional convergence across classical BaZi structural mechanics and Pythagorean numerological epicycles. "
        ));
        assert!(
            summary.contains("Day Master 'Xin' and Numerology Life Path '1' harmonize to forge")
        );
        assert!(guidelines[0].combined_insight.starts_with(
            "The chart's commanding structural momentum in BaZi and high-frequency numerological drive amplify one another. "
        ));
        assert!(guidelines[2]
            .combined_insight
            .starts_with("Currently aligned with Pythagorean Personal Year 4 vibration"));
        assert!(guidelines[2]
            .strategic_action
            .starts_with("Exercise strategic restraint"));
    }
}
