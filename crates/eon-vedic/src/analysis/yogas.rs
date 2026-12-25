use crate::analysis::avasthas::AvasthaEngine;
use crate::analysis::nature::{FunctionalNature, FunctionalStatus};
use crate::analysis::strength::StrengthEngine;
use crate::analysis::yoga_catalog::{self, CatalogHit};
use crate::chart::VedicChart;
use crate::planets::VedicPlanet;
use eon_core::Gender;
use serde::{Deserialize, Serialize};

pub use crate::analysis::yoga_catalog::YogaCategory;

/// `source` of the results whose rules predate the classical catalog.
const LEGACY_SOURCE: &str = "Eon legacy rule";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum YogaType {
    RajaYoga,            // Generic Raja Yoga
    GajaKesari,          // Jupiter + Moon
    Sunapha,             // Planet in 2nd from Moon
    Anapha,              // Planet in 12th from Moon
    DhanaYoga,           // Wealth Yoga
    Budhaditya,          // Sun + Mercury
    DharmaKarmaAdhipati, // 9th + 10th Lord
    PanchaMahapurusha,   // Special position for Mars, Mercury, Jupiter, Venus, or Saturn
    NeechaBhanga,        // Cancellation of debilitation
    Parivartana,         // Exchange of house lords (generic)
    ParivartanaMaha,     // Exchange between houses other than the 3rd, 6th, 8th and 12th
    ParivartanaKhala,    // Exchange involving the 3rd house but no dusthana
    ParivartanaDainya,   // Exchange involving the 6th, 8th or 12th house
    // Negative Yogas (Arishta)
    Kemadruma,         // No planets flanking Moon (poverty/hardship)
    VipareetaRajaYoga, // Lord of dusthana in dusthana (vice becomes virtue)
    // Dusthana Lord in Own House Yogas (Beneficial)
    Harsha,    // 6th lord in 6th house (victory over enemies)
    Sarala,    // 8th lord in 8th house (long life, fearlessness)
    Vimala,    // 12th lord in 12th house (spiritual liberation)
    KalaSarpa, // All planets hemmed between Rahu-Ketu axis (obstacles, delays)
    Adhi,      // Benefics in 6, 7, 8 from Moon/Lagna
    Vasumathi, // Benefics in Upachaya (3, 6, 10, 11) houses
    Sakata,    // Moon in 6, 8, 12 from Jupiter
    // ── Nabhasa Yogas (BPHS ch. 35), formed by the seven grahas ─────────
    // Sankhya: the number of signs occupied, reported only when no other
    // Nabhasa yoga holds.
    NabhasaGola,   // 1 sign
    NabhasaYuga,   // 2 signs
    NabhasaShoola, // 3 signs
    NabhasaKedara, // 4 signs
    NabhasaPasha,  // 5 signs
    NabhasaDaama,  // 6 signs
    NabhasaVeena,  // 7 signs
    // Ashraya: every graha in a sign of one modality
    NabhasaAshrita,     // Rajju: movable signs
    NabhasaSthira,      // Musala: fixed signs
    NabhasaDvisvabhava, // Nala: dual signs
    /// A rule of the classical catalog that has no variant of its own.
    Classical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct YogaActivationPeriod {
    pub mahadasha_lord: VedicPlanet,
    pub antardasha_lord: Option<VedicPlanet>,
    pub start_year: i32,
    pub end_year: i32,
    pub period_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YogaResult {
    /// Stable identifier, unique within the results of one chart.
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub yoga_type: YogaType,
    #[serde(default)]
    pub category: YogaCategory,
    /// Where the rule comes from.
    #[serde(default)]
    pub source: String,
    pub description: String,
    pub planets_involved: Vec<VedicPlanet>,
    /// Heuristic grade, set for the rules that predate the classical catalog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<YogaQuality>,
    /// Heuristic strength, set together with `quality`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength_percentage: Option<f64>,
    /// An Ashraya yoga outranked by a Dala or Akriti yoga (Saravali 21.7).
    #[serde(default)]
    pub superseded: bool,
    /// For bhava yogas, whether malefics occupy or aspect the house.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub afflicted: Option<bool>,
    #[serde(default)]
    pub activation_periods: Vec<YogaActivationPeriod>,
}

/// Facts about the person that a chart does not hold and a few yogas need.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct YogaContext {
    /// Without it the Mahabhagya yoga is not reported.
    pub gender: Option<Gender>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum YogaQuality {
    VeryHigh,
    High,
    Medium,
    Weak(String), // Reason for weakness
}

#[derive(Debug, Clone, PartialEq)]
pub enum YogaCondition {
    /// Planets are in the same sign
    Conjunction(VedicPlanet, VedicPlanet),
    /// Lord of H1 and Lord of H2 are conjunct or mutually aspecting
    LordConnection(u8, u8),
    /// Planet is in House H (from Lagna)
    Placement(VedicPlanet, u8),
    /// Lord of H1 is in House H2
    LordPlacement(u8, u8),
    /// Planet A is in Kendra (1,4,7,10) from Planet B
    KendraRelationship(VedicPlanet, VedicPlanet),
    /// Planet A is in Houses [H...] from Planet B
    RelativePlacement {
        p: VedicPlanet,
        from: VedicPlanet,
        houses: Vec<u8>,
    },
    /// Special Check: Pancha Mahapurusha Yoga (Own/Exalted in Kendra)
    PanchaMahapurushaCheck(VedicPlanet),
    /// Special Check: Neecha Bhanga (Cancellation of Debilitation) for Planet
    NeechaBhangaCheck(VedicPlanet),
    /// Special Check: Parivartana (Exchange of Lords)
    ParivartanaCheck,
    /// Special Check: Vipareeta Raja Yoga (Dusthana lord in dusthana)
    VipareetaRajaYogaCheck,
    /// Special Check: Kala Sarpa Yoga (All planets between Rahu-Ketu axis)
    KalaSarpaCheck,
    /// Special Check: Dhana Yoga (Wealth combinations)
    DhanaYogaCheck,
    /// Composite AND
    And(Vec<YogaCondition>),
    /// Special Check: Nabhasa Yoga (Planet distribution patterns, BPHS)
    NabhasaCheck,
}

pub struct YogaRule {
    pub name: String,
    pub yoga_type: YogaType,
    pub description: String,
    pub condition: YogaCondition,
}

pub struct YogaEngine;

/// One place in the reporting order of the older rules.
enum Slot {
    Rule {
        id: String,
        rule: YogaRule,
    },
    /// A catalog rule that took over an older one, with the older type.
    Catalog {
        id: &'static str,
        yoga_type: YogaType,
    },
}

impl YogaEngine {
    fn shadbala_score(chart: &VedicChart, pos: &crate::chart::VedicPosition) -> f64 {
        chart
            .shadbalas
            .iter()
            .find(|s| s.planet == pos.planet)
            .map_or_else(
                || StrengthEngine::calculate(pos, chart).total_score,
                |s| s.total_score,
            )
    }

    fn avastha_score(chart: &VedicChart, pos: &crate::chart::VedicPosition) -> f64 {
        chart
            .avasthas
            .iter()
            .find(|a| a.planet == pos.planet)
            .map_or_else(|| AvasthaEngine::calculate(pos, chart).score, |a| a.score)
    }

    /// Every yoga of the chart, without facts about the person.
    pub fn check_yogas(chart: &VedicChart) -> Vec<YogaResult> {
        Self::check_yogas_with(chart, YogaContext::default())
    }

    /// Every yoga of the chart. The older rules come first in their established
    /// order, followed by the other rules of the classical catalog.
    pub fn check_yogas_with(chart: &VedicChart, context: YogaContext) -> Vec<YogaResult> {
        let mut hits = yoga_catalog::evaluate(chart, context.gender);
        let mut results = Vec::new();

        for slot in Self::slots() {
            match slot {
                Slot::Rule { id, rule } => results.extend(Self::evaluate_rule(id, rule, chart)),
                Slot::Catalog { id, yoga_type } => {
                    if let Some(found) = hits.iter().position(|hit| hit.rule.id == *id) {
                        let hit = hits.remove(found);
                        let quality = Self::assess_quality(chart, &hit.planets);
                        results.push(Self::scored_result(chart, hit, yoga_type.clone(), quality));
                    }
                }
            }
        }

        // Parivartana is classified exchange by exchange.
        results.extend(Self::find_parivartana_exchanges(chart));

        // The Nabhasa yogas that predate the catalog keep their types and grades.
        let mut others = Vec::new();
        for hit in hits {
            match Self::older_nabhasa(hit.rule.id) {
                Some((yoga_type, quality)) => {
                    results.push(Self::scored_result(chart, hit, yoga_type, quality));
                }
                None => others.push(hit),
            }
        }
        results.extend(others.into_iter().map(Self::catalog_result));

        results
    }

    fn older_nabhasa(id: &str) -> Option<(YogaType, YogaQuality)> {
        Some(match id {
            "gola" => (YogaType::NabhasaGola, YogaQuality::High),
            "yuga" => (YogaType::NabhasaYuga, YogaQuality::Medium),
            "shoola" => (YogaType::NabhasaShoola, YogaQuality::Medium),
            "kedara" => (YogaType::NabhasaKedara, YogaQuality::High),
            "pasha" => (YogaType::NabhasaPasha, YogaQuality::Medium),
            "dama" => (YogaType::NabhasaDaama, YogaQuality::High),
            "veena" => (YogaType::NabhasaVeena, YogaQuality::VeryHigh),
            "rajju" => (YogaType::NabhasaAshrita, YogaQuality::High),
            "musala" => (YogaType::NabhasaSthira, YogaQuality::High),
            "nala" => (YogaType::NabhasaDvisvabhava, YogaQuality::High),
            _ => return None,
        })
    }

    /// A catalog rule as it stands, without heuristic scores.
    fn catalog_result(hit: CatalogHit) -> YogaResult {
        YogaResult {
            id: hit.rule.id.to_string(),
            name: hit.rule.name.to_string(),
            yoga_type: YogaType::Classical,
            category: hit.rule.category,
            source: hit.rule.source.to_string(),
            description: hit.rule.description.to_string(),
            planets_involved: hit.planets,
            quality: None,
            strength_percentage: None,
            superseded: hit.superseded,
            afflicted: hit.afflicted,
            activation_periods: Vec::new(),
        }
    }

    /// A catalog rule that replaced an older one: it keeps the older type and
    /// carries the heuristic scores.
    fn scored_result(
        chart: &VedicChart,
        hit: CatalogHit,
        yoga_type: YogaType,
        quality: YogaQuality,
    ) -> YogaResult {
        let strength = Self::strength_percentage(chart, &hit.planets, &quality);
        YogaResult {
            yoga_type,
            quality: Some(quality),
            strength_percentage: Some(strength),
            ..Self::catalog_result(hit)
        }
    }

    /// The mean avastha score of the planets, halved for a weak yoga.
    fn strength_percentage(
        chart: &VedicChart,
        planets: &[VedicPlanet],
        quality: &YogaQuality,
    ) -> f64 {
        let mut total_avastha = 0.0;
        let mut valid_planets_count = 0;
        for pl in planets {
            if let Some(pos) = chart.planets.iter().find(|p| p.planet == *pl) {
                total_avastha += Self::avastha_score(chart, pos);
                valid_planets_count += 1;
            }
        }

        let strength = if valid_planets_count > 0 {
            total_avastha / f64::from(valid_planets_count)
        } else {
            0.0
        };
        if matches!(quality, YogaQuality::Weak(_)) {
            strength * 0.5
        } else {
            strength
        }
    }

    fn evaluate_rule(id: &str, rule: &YogaRule, chart: &VedicChart) -> Option<YogaResult> {
        let mut planets = Self::evaluate_condition(&rule.condition, chart)?;
        // Determine Quality
        let mut quality = Self::assess_quality(chart, &planets);

        // [BPHS Refinement] Vipareeta Raja Yoga: Shadbala-based final quality calibration
        // Planets with score < 80 are already filtered in evaluate_condition;
        // Here, score range 80~180 (weak Yoga) is categorized as Weak.
        if rule.yoga_type == YogaType::VipareetaRajaYoga {
            let avg_shadbala = Self::mean_shadbala(chart, &planets);
            if avg_shadbala < 180.0 {
                quality = YogaQuality::Weak(format!(
                    "Insufficient Shadbala strength ({:.0}/180) — weak Yoga manifestation",
                    avg_shadbala
                ));
            }
        }

        if rule.yoga_type == YogaType::PanchaMahapurusha {
            let avg_shadbala = Self::mean_shadbala(chart, &planets);
            if avg_shadbala < 100.0 {
                quality = YogaQuality::Weak(format!(
                    "Insufficient Shadbala strength ({:.0}/100) — Mahapurusha cannot fully manifest",
                    avg_shadbala
                ));
            }
        }

        if rule.yoga_type == YogaType::NeechaBhanga {
            let has_kendra_exaltation = planets.iter().any(|pl| {
                chart
                    .planets
                    .iter()
                    .find(|p| p.planet == *pl)
                    .is_some_and(|pos| [1, 4, 7, 10].contains(&pos.house_index))
            });
            if !has_kendra_exaltation {
                quality = YogaQuality::Weak(
                    "Exalted or dispositor lord not situated in Kendra; weak Neecha Bhanga"
                        .to_string(),
                );
            } else {
                quality = YogaQuality::VeryHigh; // Decisive Raja reversal
            }
        }

        // Dedup planets
        planets.sort();
        planets.dedup();

        let strength = Self::strength_percentage(chart, &planets, &quality);
        Some(YogaResult {
            id: id.to_string(),
            name: rule.name.clone(),
            yoga_type: rule.yoga_type.clone(),
            category: YogaCategory::Legacy,
            source: LEGACY_SOURCE.to_string(),
            description: rule.description.clone(),
            planets_involved: planets,
            quality: Some(quality),
            strength_percentage: Some(strength),
            superseded: false,
            afflicted: None,
            activation_periods: Vec::new(),
        })
    }

    fn mean_shadbala(chart: &VedicChart, planets: &[VedicPlanet]) -> f64 {
        planets
            .iter()
            .filter_map(|&pl| {
                chart
                    .planets
                    .iter()
                    .find(|p| p.planet == pl)
                    .map(|pos| Self::shadbala_score(chart, pos))
            })
            .sum::<f64>()
            / planets.len().max(1) as f64
    }

    /// Attach Vimshottari Dasha activation periods for each detected Yoga.
    pub fn attach_dasha_activations(
        chart: &VedicChart,
        yogas: &mut [YogaResult],
        birth_time: chrono::DateTime<chrono::Utc>,
    ) {
        let moon_pos = chart.planets.iter().find(|p| p.planet == VedicPlanet::Moon);
        if let Some(m) = moon_pos {
            let timeline = crate::analysis::dasha::VimshottariDasha::calculate_timeline(
                birth_time,
                m.sidereal_deg,
                2, // Maha + Antar
            );
            Self::attach_dasha_activations_with_timeline(&timeline, yogas);
        }
    }

    /// Reuse a precomputed Vimshottari Dasha timeline (with at least 2 levels)
    /// to attach up to 6 activation periods per Yoga.
    pub(crate) fn attach_dasha_activations_with_timeline(
        timeline: &[crate::analysis::dasha::DashaPeriod],
        yogas: &mut [YogaResult],
    ) {
        use chrono::Datelike;
        for yoga in yogas.iter_mut() {
            // Only the older rules and the raja and dhana entries are timed,
            // which keeps the output bounded.
            let untimed = yoga.yoga_type == YogaType::Classical
                && !matches!(yoga.category, YogaCategory::Raja | YogaCategory::Dhana);
            if untimed || yoga.planets_involved.is_empty() {
                continue;
            }
            let mut activations = Vec::with_capacity(6);
            'periods: for maha in timeline {
                let maha_involved = yoga.planets_involved.contains(&maha.planet);
                for antar in &maha.sub_periods {
                    let antar_involved = yoga.planets_involved.contains(&antar.planet);
                    if maha_involved || antar_involved {
                        let summary = format!(
                            "{:?} Mahadasha / {:?} Antardasha ({:04}~{:04})",
                            maha.planet,
                            antar.planet,
                            antar.start_date.year(),
                            antar.end_date.year()
                        );
                        activations.push(YogaActivationPeriod {
                            mahadasha_lord: maha.planet,
                            antardasha_lord: Some(antar.planet),
                            start_year: antar.start_date.year(),
                            end_year: antar.end_date.year(),
                            period_summary: summary,
                        });
                        if activations.len() == 6 {
                            break 'periods;
                        }
                    }
                }
            }
            yoga.activation_periods = activations;
        }
    }

    fn slots() -> &'static [Slot] {
        static SLOTS: std::sync::OnceLock<Vec<Slot>> = std::sync::OnceLock::new();
        SLOTS.get_or_init(|| {
            let mut slots = Vec::new();
            let rule = |id: &str,
                        name: &str,
                        yoga_type: YogaType,
                        description: &str,
                        condition: YogaCondition| Slot::Rule {
                id: id.to_string(),
                rule: YogaRule {
                    name: name.to_string(),
                    yoga_type,
                    description: description.to_string(),
                    condition,
                },
            };
            let catalog = |id, yoga_type| Slot::Catalog { id, yoga_type };

            // 1. Gaja Kesari
            slots.push(catalog("kesari", YogaType::GajaKesari));

            // 2. Budhaditya
            slots.push(rule(
                "budhaditya",
                "Budhaditya Yoga",
                YogaType::Budhaditya,
                "Sun and Mercury conjunction. Intelligence and communication skills.",
                YogaCondition::Conjunction(VedicPlanet::Sun, VedicPlanet::Mercury),
            ));

            // 3. Dharma-Karma Adhipati (9th and 10th Lords)
            slots.push(rule(
                "dharma_karma_adhipati",
                "Dharma-Karma Adhipati Yoga",
                YogaType::DharmaKarmaAdhipati,
                "Connection of 9th and 10th Lords. Success.",
                YogaCondition::LordConnection(9, 10),
            ));

            // 4. Dhana Yogas
            slots.push(rule(
                "dhana_lord2_in_11",
                "Dhana Yoga (2 in 11)",
                YogaType::DhanaYoga,
                "2nd Lord in 11th House. Wealth.",
                YogaCondition::LordPlacement(2, 11),
            ));
            slots.push(rule(
                "dhana_lord11_in_2",
                "Dhana Yoga (11 in 2)",
                YogaType::DhanaYoga,
                "11th Lord in 2nd House. Wealth.",
                YogaCondition::LordPlacement(11, 2),
            ));

            // 5. Raja Yogas (Kendra + Trikona Lords)
            let kendras = [1, 4, 7, 10];
            let trikonas = [1, 5, 9];
            for &k in &kendras {
                for &t in &trikonas {
                    if k == t {
                        continue;
                    } // Skip 1-1
                    slots.push(rule(
                        &format!("raja_l{k}_l{t}"),
                        &format!("Raja Yoga (L{k} & L{t})"),
                        YogaType::RajaYoga,
                        &format!("Connection of Kendra Lord ({k}) and Trikona Lord ({t})."),
                        YogaCondition::LordConnection(k, t),
                    ));
                }
            }

            // 6. Sunapha / Anapha
            slots.push(catalog("sunapha", YogaType::Sunapha));
            slots.push(catalog("anapha", YogaType::Anapha));

            // 7. Pancha Mahapurusha Yogas
            let mahapurusha_planets = [
                (
                    VedicPlanet::Mars,
                    "ruchaka",
                    "Ruchaka Yoga",
                    "Courage and strength",
                ),
                (
                    VedicPlanet::Mercury,
                    "bhadra",
                    "Bhadra Yoga",
                    "Intelligence",
                ),
                (VedicPlanet::Jupiter, "hamsa", "Hamsa Yoga", "Wisdom"),
                (VedicPlanet::Venus, "malavya", "Malavya Yoga", "Comforts"),
                (VedicPlanet::Saturn, "sasa", "Sasa Yoga", "Authority"),
            ];
            for (p, id, name, desc) in mahapurusha_planets {
                slots.push(rule(
                    id,
                    name,
                    YogaType::PanchaMahapurusha,
                    desc,
                    YogaCondition::PanchaMahapurushaCheck(p),
                ));
            }

            // 8. Neecha Bhanga
            // We add rules for each planet potentially
            let planets = [
                VedicPlanet::Sun,
                VedicPlanet::Moon,
                VedicPlanet::Mars,
                VedicPlanet::Mercury,
                VedicPlanet::Jupiter,
                VedicPlanet::Venus,
                VedicPlanet::Saturn,
            ];
            for p in planets {
                slots.push(rule(
                    &format!("neecha_bhanga_{}", format!("{p:?}").to_lowercase()),
                    &format!("Neecha Bhanga ({p:?})"),
                    YogaType::NeechaBhanga,
                    "Cancellation of debilitation.",
                    YogaCondition::NeechaBhangaCheck(p),
                ));
            }

            // 9. Kemadruma Yoga
            slots.push(catalog("kemadruma", YogaType::Kemadruma));

            // 10. Vipareeta Raja Yoga (Lord of dusthana in another dusthana)
            slots.push(rule(
                "vipareeta_raja",
                "Vipareeta Raja Yoga",
                YogaType::VipareetaRajaYoga,
                "Lord of 6th, 8th, or 12th house in another dusthana. Vice becomes virtue.",
                YogaCondition::VipareetaRajaYogaCheck,
            ));

            // 11. Dusthana lords in their own houses
            slots.push(catalog("harsha", YogaType::Harsha));
            slots.push(catalog("sarala", YogaType::Sarala));
            slots.push(catalog("vimala", YogaType::Vimala));

            // 12. Kala Sarpa Yoga
            slots.push(rule(
                "kala_sarpa",
                "Kala Sarpa Yoga",
                YogaType::KalaSarpa,
                "All planets hemmed between Rahu and Ketu. Intense destiny.",
                YogaCondition::KalaSarpaCheck,
            ));

            // 13. Adhi, Vasumathi and Sakata
            slots.push(catalog("adhi_moon", YogaType::Adhi));
            slots.push(catalog("vasumat", YogaType::Vasumathi));
            slots.push(catalog("sakata", YogaType::Sakata));

            slots
        })
    }

    /// Find and classify all Parivartana Yoga exchanges
    fn find_parivartana_exchanges(chart: &VedicChart) -> Vec<YogaResult> {
        let mut results = Vec::new();
        let mut processed = std::collections::HashSet::new();

        // Pre-build a map from planet to its position for O(1) lookups instead of
        // repeated O(n) linear scans inside the nested loop.
        let planet_map: std::collections::HashMap<_, _> =
            chart.planets.iter().map(|p| (p.planet, p)).collect();

        for h1 in 1..=12 {
            let lord1 = Self::get_lord_of_house(chart.ascendant.rasi, h1);
            if let Some(pos1) = planet_map.get(&lord1) {
                let h2 = pos1.house_index;
                if h1 != h2 {
                    let lord2 = Self::get_lord_of_house(chart.ascendant.rasi, h2);
                    if let Some(pos2) = planet_map.get(&lord2) {
                        if pos2.house_index == h1 && !processed.contains(&(h1.min(h2), h1.max(h2)))
                        {
                            // This is a valid exchange
                            processed.insert((h1.min(h2), h1.max(h2)));

                            let (yoga_type, quality_desc) = Self::classify_parivartana(h1, h2);
                            let planets = vec![lord1, lord2];
                            let quality = Self::assess_quality(chart, &planets);
                            let strength = Self::strength_percentage(chart, &planets, &quality);

                            results.push(YogaResult {
                                id: format!("parivartana_{h1}_{h2}"),
                                name: format!("Parivartana Yoga: House {} ↔ House {}", h1, h2),
                                yoga_type,
                                category: YogaCategory::Legacy,
                                source: LEGACY_SOURCE.to_string(),
                                description: quality_desc,
                                planets_involved: planets,
                                quality: Some(quality),
                                strength_percentage: Some(strength),
                                superseded: false,
                                afflicted: None,
                                activation_periods: Vec::new(),
                            });
                        }
                    }
                }
            }
        }

        results
    }

    /// Classify an exchange of house lords (Phaladeepika 6.32): one involving the
    /// 6th, 8th or 12th house is Dainya, otherwise one involving the 3rd house is
    /// Khala, and every other pair is Maha.
    fn classify_parivartana(h1: u8, h2: u8) -> (YogaType, String) {
        let is_dusthana = |h: u8| matches!(h, 6 | 8 | 12);

        let (yoga_type, description) = if is_dusthana(h1) || is_dusthana(h2) {
            (
                YogaType::ParivartanaDainya,
                "Dainya Parivartana - Exchange involving the 6th, 8th or 12th house",
            )
        } else if h1 == 3 || h2 == 3 {
            (
                YogaType::ParivartanaKhala,
                "Khala Parivartana - Exchange involving the 3rd house",
            )
        } else {
            (
                YogaType::ParivartanaMaha,
                "Maha Parivartana - Exchange between two good houses",
            )
        };
        (yoga_type, description.to_string())
    }

    fn evaluate_condition(cond: &YogaCondition, chart: &VedicChart) -> Option<Vec<VedicPlanet>> {
        match cond {
            YogaCondition::Conjunction(p1, p2) => {
                let pos1 = chart.planets.iter().find(|p| p.planet == *p1)?;
                let pos2 = chart.planets.iter().find(|p| p.planet == *p2)?;
                if pos1.rasi == pos2.rasi {
                    Some(vec![*p1, *p2])
                } else {
                    None
                }
            }
            YogaCondition::KendraRelationship(p1, p2) => {
                let pos1 = chart.planets.iter().find(|p| p.planet == *p1)?;
                let pos2 = chart.planets.iter().find(|p| p.planet == *p2)?;

                // House from P2
                let diff = pos1.rasi as i32 - pos2.rasi as i32;
                let dist = if diff >= 0 { diff + 1 } else { diff + 13 };

                if [1, 4, 7, 10].contains(&dist) {
                    Some(vec![*p1, *p2])
                } else {
                    None
                }
            }
            YogaCondition::Placement(planet, house) => {
                let pos = chart.planets.iter().find(|p| p.planet == *planet)?;
                if pos.house_index == *house {
                    Some(vec![*planet])
                } else {
                    None
                }
            }
            YogaCondition::LordPlacement(lord_h, in_h) => {
                let lord = Self::get_lord_of_house(chart.ascendant.rasi, *lord_h);
                let pos = chart.planets.iter().find(|p| p.planet == lord)?;
                if pos.house_index == *in_h {
                    Some(vec![lord])
                } else {
                    None
                }
            }
            YogaCondition::LordConnection(h1, h2) => {
                let l1 = Self::get_lord_of_house(chart.ascendant.rasi, *h1);
                let l2 = Self::get_lord_of_house(chart.ascendant.rasi, *h2);

                if l1 == l2 {
                    return None;
                } // Same planet (e.g. for some Lagnas)

                let p1 = chart.planets.iter().find(|p| p.planet == l1)?;
                let p2 = chart.planets.iter().find(|p| p.planet == l2)?;

                // Conjunction check
                let conj = p1.rasi == p2.rasi;

                // Mutual Aspect check (7th house)
                let diff = (p1.rasi as i32 - p2.rasi as i32).abs();
                let aspect = diff == 6; // 1-7 axis

                if conj || aspect {
                    Some(vec![l1, l2])
                } else {
                    None
                }
            }
            YogaCondition::PanchaMahapurushaCheck(planet) => {
                let pos = chart.planets.iter().find(|p| p.planet == *planet)?;
                // Must be in Kendra from Lagna
                if [1, 4, 7, 10].contains(&pos.house_index) {
                    let rasi = pos.rasi;
                    let ruler = VedicPlanet::get_ruler_of(rasi);
                    let exalt = planet.exaltation_rasi();

                    if ruler == *planet || rasi == exalt {
                        Some(vec![*planet])
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            YogaCondition::NeechaBhangaCheck(planet) => {
                let pos = chart.planets.iter().find(|p| p.planet == *planet)?;
                if planet.debilitation_rasi() != pos.rasi {
                    return None; // Not debilitated
                }

                // BPHS Neecha Bhanga Raja Yoga Cancellation Rules:
                // 1. Lord of the sign where planet is debilitated is in Kendra from Lagna/Moon.
                // 2. Lord of the exaltation sign of the debilitated planet is in Kendra from Lagna/Moon.
                // 3. Exalted planet aspects the debilitated planet.
                // 4. Debilitated planet is conjunct with an exalted planet.
                // 5. Lord of debilitation sign is conjunct/aspecting debilitated planet.

                let mut cancellation_planets = vec![*planet];
                let dispositor = VedicPlanet::get_ruler_of(pos.rasi);

                // Get Moon position for Moon-based Kendra check
                let moon_pos = chart.planets.iter().find(|p| p.planet == VedicPlanet::Moon);

                // Rule 1a: Dispositor (lord of debilitation sign) in Kendra from Lagna
                if let Some(disp_pos) = chart.planets.iter().find(|p| p.planet == dispositor) {
                    if [1, 4, 7, 10].contains(&disp_pos.house_index) {
                        cancellation_planets.push(dispositor);
                        return Some(cancellation_planets);
                    }

                    // Rule 1b: Dispositor in Kendra from Moon (BPHS extension)
                    if let Some(moon) = moon_pos {
                        let moon_rasi = moon.rasi;
                        let disp_rasi = disp_pos.rasi;
                        let diff = ((disp_rasi as i32 - moon_rasi as i32 + 12) % 12) as u8;
                        // Kendra from Moon: 0 (1st), 3 (4th), 6 (7th), 9 (10th) houses
                        if [0, 3, 6, 9].contains(&diff) {
                            cancellation_planets.push(dispositor);
                            return Some(cancellation_planets);
                        }
                    }

                    // Rule 5: Dispositor conjunct with debilitated planet
                    if disp_pos.rasi == pos.rasi {
                        cancellation_planets.push(dispositor);
                        return Some(cancellation_planets);
                    }
                }

                // Rule 2a: Lord of exaltation sign in Kendra from Lagna
                let exalt_sign = planet.exaltation_rasi();
                let exalt_lord = VedicPlanet::get_ruler_of(exalt_sign);
                if let Some(exalt_lord_pos) = chart.planets.iter().find(|p| p.planet == exalt_lord)
                {
                    if [1, 4, 7, 10].contains(&exalt_lord_pos.house_index) {
                        cancellation_planets.push(exalt_lord);
                        return Some(cancellation_planets);
                    }

                    // Rule 2b: Lord of exaltation sign in Kendra from Moon (BPHS extension)
                    if let Some(moon) = moon_pos {
                        let moon_rasi = moon.rasi;
                        let exalt_lord_rasi = exalt_lord_pos.rasi;
                        let diff = ((exalt_lord_rasi as i32 - moon_rasi as i32 + 12) % 12) as u8;
                        if [0, 3, 6, 9].contains(&diff) {
                            cancellation_planets.push(exalt_lord);
                            return Some(cancellation_planets);
                        }
                    }
                }

                // Rule 3 & 4: Check for exalted planets aspecting or conjunct
                for other in &chart.planets {
                    if other.planet == *planet {
                        continue;
                    }

                    let other_exalt = other.planet.exaltation_rasi();
                    if other.rasi == other_exalt {
                        // This planet is exalted

                        // Check conjunction
                        if other.rasi == pos.rasi {
                            cancellation_planets.push(other.planet);
                            return Some(cancellation_planets);
                        }

                        // Check aspect (7th house opposition as basic aspect)
                        let diff = (other.rasi as i32 - pos.rasi as i32).abs();
                        if diff == 6 {
                            // 7th house aspect
                            cancellation_planets.push(other.planet);
                            return Some(cancellation_planets);
                        }
                    }
                }

                // No cancellation found
                None
            }
            YogaCondition::ParivartanaCheck => {
                // Return generic success if ANY exchange found?
                // The issue: Rule engine expects one result per rule.
                // But Parivartana can happen multiple times.
                // For now, let's find the FIRST one (limitation of single rule entry)
                // OR we return all planets involved in exchanges.

                let mut exchanged_planets = Vec::new();
                for h in 1..=12 {
                    let lord = Self::get_lord_of_house(chart.ascendant.rasi, h);
                    if let Some(pos) = chart.planets.iter().find(|p| p.planet == lord) {
                        let occ_h = pos.house_index;
                        if occ_h != h {
                            let lord_of_occ = Self::get_lord_of_house(chart.ascendant.rasi, occ_h);
                            if let Some(pos2) =
                                chart.planets.iter().find(|p| p.planet == lord_of_occ)
                            {
                                if pos2.house_index == h {
                                    // Exchange Match!
                                    // To avoid duplicates, we can check h < occ_h
                                    if h < occ_h {
                                        exchanged_planets.push(lord);
                                        exchanged_planets.push(lord_of_occ);
                                    }
                                }
                            }
                        }
                    }
                }

                if !exchanged_planets.is_empty() {
                    exchanged_planets.sort();
                    exchanged_planets.dedup();
                    Some(exchanged_planets)
                } else {
                    None
                }
            }
            YogaCondition::VipareetaRajaYogaCheck => {
                // Vipareeta Raja Yoga: Lord of 6th, 8th, or 12th in another dusthana
                //
                // BPHS Refinement Conditions:
                // 1. Must not have benefic 7th aspect (dilutes Vipareeta Yoga)
                // 2. Debilitated planets excluded
                // 3. Shadbala total_score gating:
                //    - score < 80  -> planet too weak for Yoga activation
                //    - 80 <= score < 180 -> weak Yoga penalty
                //    - score >= 180 -> standard Yoga strength
                let lagna_rasi = chart.ascendant.rasi;
                let mut vipareeta_planets: Vec<(VedicPlanet, f64)> = Vec::new(); // (planet, shadbala_score)

                for dusthana_house in [6u8, 8, 12] {
                    let lord = Self::get_lord_of_house(lagna_rasi, dusthana_house);

                    if let Some(lord_pos) = chart.planets.iter().find(|p| p.planet == lord) {
                        let lord_house = lord_pos.house_index;

                        if [6, 8, 12].contains(&lord_house) && lord_house != dusthana_house {
                            // 1. Check benefic 7th aspect
                            let has_benefic_aspect = chart.planets.iter().any(|p| {
                                let is_benefic = matches!(
                                    p.planet,
                                    VedicPlanet::Jupiter
                                        | VedicPlanet::Venus
                                        | VedicPlanet::Mercury
                                );
                                if !is_benefic || p.planet == lord {
                                    return false;
                                }
                                let diff =
                                    ((p.rasi as i32 - lord_pos.rasi as i32).abs() % 12) as u8;
                                diff == 6
                            });

                            // 2. Debilitation check
                            let is_debilitated = lord_pos.rasi == lord.debilitation_rasi();

                            // 3. Malefic influence (strengthens Vipareeta purity)
                            let has_malefic_influence = chart.planets.iter().any(|p| {
                                let is_malefic = matches!(
                                    p.planet,
                                    VedicPlanet::Mars | VedicPlanet::Saturn | VedicPlanet::Sun
                                );
                                if !is_malefic || p.planet == lord {
                                    return false;
                                }
                                let diff =
                                    ((p.rasi as i32 - lord_pos.rasi as i32).abs() % 12) as u8;
                                diff == 0 || diff == 6
                            });

                            // 4. Shadbala strength calculation
                            let strength_score = Self::shadbala_score(chart, lord_pos);

                            // Too weak planet cannot reverse evil into good
                            if strength_score < 80.0 {
                                continue;
                            }

                            // Debilitated + strong aspect -> exclude
                            if has_benefic_aspect && is_debilitated {
                                continue;
                            }

                            // Conditions met
                            if !has_benefic_aspect && !is_debilitated {
                                vipareeta_planets.push((lord, strength_score));
                            } else if has_malefic_influence && !is_debilitated {
                                vipareeta_planets.push((lord, strength_score));
                            }
                        }
                    }
                }

                if !vipareeta_planets.is_empty() {
                    // Sort by Shadbala score descending
                    vipareeta_planets
                        .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                    vipareeta_planets.dedup_by_key(|p| p.0);
                    Some(vipareeta_planets.into_iter().map(|(p, _)| p).collect())
                } else {
                    None
                }
            }
            YogaCondition::KalaSarpaCheck => {
                // All planets between Rahu and Ketu
                let rahu = chart
                    .planets
                    .iter()
                    .find(|p| p.planet == VedicPlanet::Rahu)?;
                let ketu = chart
                    .planets
                    .iter()
                    .find(|p| p.planet == VedicPlanet::Ketu)?;

                let mut arc1_count = 0;
                let mut arc2_count = 0;
                let planets_to_check = [
                    VedicPlanet::Sun,
                    VedicPlanet::Moon,
                    VedicPlanet::Mars,
                    VedicPlanet::Mercury,
                    VedicPlanet::Jupiter,
                    VedicPlanet::Venus,
                    VedicPlanet::Saturn,
                ];

                for &pl in &planets_to_check {
                    let pos = chart.planets.iter().find(|p| p.planet == pl)?;
                    let deg = pos.sidereal_deg;
                    let start = rahu.sidereal_deg;
                    let end = ketu.sidereal_deg;

                    // Normalize to arc starting from Rahu
                    let normalized_deg = (deg - start + 360.0) % 360.0;
                    let normalized_end = (end - start + 360.0) % 360.0;

                    if normalized_deg <= normalized_end {
                        arc1_count += 1;
                    } else {
                        arc2_count += 1;
                    }
                }

                if arc1_count == 7 || arc2_count == 7 {
                    Some(vec![VedicPlanet::Rahu, VedicPlanet::Ketu])
                } else {
                    None
                }
            }
            YogaCondition::NabhasaCheck => None, // The catalog holds the Nabhasa yogas
            _ => None,
        }
    }

    fn get_lord_of_house(lagna_rasi: u8, house: u8) -> VedicPlanet {
        let rasi_idx = ((lagna_rasi as i32 + house as i32 - 1 - 1) % 12 + 1) as u8;
        VedicPlanet::get_ruler_of(rasi_idx)
    }

    // Updated assess_quality to pass 'chart' to FunctionalNature::analyze
    fn assess_quality(chart: &VedicChart, planets: &[VedicPlanet]) -> YogaQuality {
        let mut score = 0;
        let mut reasons = Vec::new();
        let mut is_combust = false;

        for &pl in planets {
            if let Some(pos) = chart.planets.iter().find(|p| p.planet == pl) {
                if pos.is_combust {
                    is_combust = true;
                    reasons.push(format!("{:?} is Combust", pl));
                }

                // CHANGED: Passing 'chart' instead of just 'rasi'
                match FunctionalNature::analyze(chart, pl) {
                    FunctionalStatus::Yogakaraka => {
                        score += 3; // Powerful boost
                    }
                    FunctionalStatus::FunctionalBenefic => {
                        score += 1;
                    }
                    FunctionalStatus::FunctionalMalefic => {
                        score -= 2; // Significant penalty
                        reasons.push(format!("{:?} is Functional Malefic", pl));
                    }
                    FunctionalStatus::Maraka => {
                        score -= 1;
                        reasons.push(format!("{:?} is Maraka", pl));
                    }
                    FunctionalStatus::Neutral => {}
                }
            }
        }

        if is_combust {
            return YogaQuality::Weak(format!("Combustion: {}", reasons.join(", ")));
        }

        match score {
            s if s >= 3 => YogaQuality::VeryHigh,
            s if s >= 1 => YogaQuality::High,
            s if s >= -1 => YogaQuality::Medium,
            _ => YogaQuality::Weak(if reasons.is_empty() {
                "Malefic Influence".to_string()
            } else {
                reasons.join(", ")
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::panchanga::Panchanga;
    use crate::chart::VedicPosition;

    fn mock_chart(planets: Vec<VedicPosition>) -> VedicChart {
        VedicChart {
            ascendant: mock_pos(VedicPlanet::Ketu, 1, 1),
            planets,
            karakas: vec![],
            arudha_padas: vec![],
            special_lagnas: vec![],
            house_cusps: vec![],
            midheaven_deg: None,
            bhava_strengths: vec![],
            vimshopaka_scores: vec![],
            aspects: vec![],
            sav: crate::analysis::ashtakavarga::Sarvashtakavarga { points: [0; 12] },
            bav: vec![],
            avasthas: vec![],
            shadbalas: vec![],
            analysis_report: None,
            panchanga: Panchanga {
                vara: "Sunday".to_string(),
                tithi: 1,
                tithi_name: "Pratipada".to_string(),
                nakshatra: 1,
                karana: 1,
                karana_name: "Bava".to_string(),
                yoga: 1,
                day_lord: VedicPlanet::Sun,
                hour_lord: VedicPlanet::Sun,
                tribhaga_lord: VedicPlanet::Mercury,
                sunrise: chrono::DateTime::from_timestamp(21600, 0)
                    .unwrap()
                    .with_timezone(&chrono::Utc),
                sunset: chrono::DateTime::from_timestamp(64800, 0)
                    .unwrap()
                    .with_timezone(&chrono::Utc),
                next_sunrise: chrono::DateTime::from_timestamp(108000, 0)
                    .unwrap()
                    .with_timezone(&chrono::Utc),
                is_day_birth: true,
                is_night_birth: false,
                daily_parts: [VedicPlanet::Sun; 8],
                current_time: chrono::DateTime::from_timestamp(43200, 0)
                    .unwrap()
                    .with_timezone(&chrono::Utc),
                yogi_point: 0.0,
                yogi_planet: VedicPlanet::Sun,
                avayogi_planet: VedicPlanet::Saturn,
                dagdha_rashis: vec![],
                rahu_kalam: (
                    chrono::DateTime::from_timestamp(21600, 0)
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                    chrono::DateTime::from_timestamp(21600, 0)
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                ),
                yamaganda: (
                    chrono::DateTime::from_timestamp(21600, 0)
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                    chrono::DateTime::from_timestamp(21600, 0)
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                ),
                gulika: (
                    chrono::DateTime::from_timestamp(21600, 0)
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                    chrono::DateTime::from_timestamp(21600, 0)
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                ),
            },
            ayanamsa: 23.0,
        }
    }

    fn mock_pos(planet: VedicPlanet, rasi: u8, house: u8) -> VedicPosition {
        VedicPosition {
            planet,
            tropical_deg: (rasi as f64 - 1.0) * 30.0 + 15.0,
            sidereal_deg: (rasi as f64 - 1.0) * 30.0 + 15.0,
            nakshatra: 1,
            pada: 1,
            rasi,
            house_index: house,
            speed: 1.0,
            is_retrograde: false,
            is_combust: false,
            declination: 0.0,
            hora_rasi: rasi,
            drekkana_rasi: rasi,
            chaturthamsha_rasi: rasi,
            panchamsa_rasi: rasi,
            saptamsa_rasi: rasi,
            ashtamsa_rasi: rasi,
            navamsa_rasi: rasi,
            dasamsa_rasi: rasi,
            shashtamsa_rasi: rasi,
            rudramsa_rasi: rasi,
            dwadasamsa_rasi: rasi,
            shodashamsa_rasi: rasi,
            vimsamsa_rasi: rasi,
            chaturvimshamsa_rasi: rasi,
            saptavimsamsa_rasi: rasi,
            trimsamsa_rasi: rasi,
            khavedamsa_rasi: rasi,
            akshavedamsa_rasi: rasi,
            shashtyamsa_rasi: rasi,
            navanavamsa_rasi: rasi,
            ashtottaramsa_rasi: rasi,
            dwadasdwadasamsa_rasi: rasi,
        }
    }

    #[test]
    fn test_neecha_bhanga_moon_kendra() {
        // Mars debilitated in Cancer (Rasi 4), which is house 4 for Aries ascendant
        // dispositor is Moon. Exaltation lord is Saturn.
        // If Moon is in Kendra from Ascendant (e.g. 7th house, Libra), cancellation occurs.
        let mars = mock_pos(VedicPlanet::Mars, 4, 4);
        let moon = mock_pos(VedicPlanet::Moon, 7, 7); // Moon in Kendra from lagna

        let chart = mock_chart(vec![mars, moon]);

        let yogas = YogaEngine::check_yogas(&chart);
        let nb_yoga = yogas.iter().find(|y| y.yoga_type == YogaType::NeechaBhanga);
        assert!(
            nb_yoga.is_some(),
            "Neecha Bhanga should be detected due to Dispositor Moon in Kendra"
        );

        let nb_yoga = nb_yoga.unwrap();
        assert!(nb_yoga.planets_involved.contains(&VedicPlanet::Mars));
        assert!(nb_yoga.planets_involved.contains(&VedicPlanet::Moon));
    }

    #[test]
    fn test_vipareeta_raja_yoga() {
        // Aries Lagna.
        // Debilitated planet usually doesn't give a strong Vipareeta Raja Yoga according to our refinement.
        // Let's use 8th lord instead. 8th lord is Mars (Scorpio). Mars in 12th (Pisces).
        let mars = mock_pos(VedicPlanet::Mars, 12, 12);

        let chart = mock_chart(vec![mars]);
        let yogas = YogaEngine::check_yogas(&chart);
        let vr_yoga = yogas
            .iter()
            .find(|y| y.yoga_type == YogaType::VipareetaRajaYoga);
        assert!(
            vr_yoga.is_some(),
            "Vipareeta Raja Yoga should be detected for 8th lord in 12th house"
        );

        let vr_yoga = vr_yoga.unwrap();
        assert!(vr_yoga.planets_involved.contains(&VedicPlanet::Mars));
    }

    // ── Nabhasa Yoga Tests ────────────────────────────────────────────────────

    /// Phaladeepika 6.32: 30 Dainya, 8 Khala and 28 Maha exchanges.
    #[test]
    fn parivartana_classes_cover_the_66_house_pairs() {
        let class = |h1, h2| YogaEngine::classify_parivartana(h1, h2).0;
        let mut counts = [0; 3];
        for h1 in 1..=12u8 {
            for h2 in h1 + 1..=12 {
                let index = match class(h1, h2) {
                    YogaType::ParivartanaDainya => 0,
                    YogaType::ParivartanaKhala => 1,
                    YogaType::ParivartanaMaha => 2,
                    other => panic!("{other:?}"),
                };
                counts[index] += 1;
                assert_eq!(class(h1, h2), class(h2, h1), "{h1} {h2}");
            }
        }
        assert_eq!(counts, [30, 8, 28]);
        for (h1, h2) in [(1, 2), (1, 4), (2, 11)] {
            assert_eq!(class(h1, h2), YogaType::ParivartanaMaha);
        }
        assert_eq!(class(3, 5), YogaType::ParivartanaKhala);
        assert_eq!(class(6, 8), YogaType::ParivartanaDainya);
        assert_eq!(class(6, 9), YogaType::ParivartanaDainya);
    }

    #[test]
    fn test_nabhasa_veena_yoga_seven_rasi() {
        // The seven grahas in 7 distinct rasis, in no Akriti figure → Veena Yoga
        let planets = vec![
            mock_pos(VedicPlanet::Sun, 1, 1),
            mock_pos(VedicPlanet::Moon, 2, 2),
            mock_pos(VedicPlanet::Mars, 3, 3),
            mock_pos(VedicPlanet::Mercury, 4, 4),
            mock_pos(VedicPlanet::Jupiter, 5, 5),
            mock_pos(VedicPlanet::Venus, 6, 6),
            mock_pos(VedicPlanet::Saturn, 8, 8),
            mock_pos(VedicPlanet::Rahu, 7, 7), // the nodes are not counted
            mock_pos(VedicPlanet::Ketu, 1, 1),
        ];
        // Occupied rasis: {1,2,3,4,5,6,8} = 7 → Veena
        let chart = mock_chart(planets);
        let yogas = YogaEngine::check_yogas(&chart);
        assert!(
            yogas.iter().any(|y| y.yoga_type == YogaType::NabhasaVeena),
            "Veena Yoga should be detected when the seven grahas are in 7 rasis"
        );
    }

    #[test]
    fn a_single_fixed_sign_is_musala_not_gola() {
        // One sign implies one modality, and Sankhya then gives way to Ashraya.
        let planets = vec![
            mock_pos(VedicPlanet::Sun, 5, 5),
            mock_pos(VedicPlanet::Moon, 5, 5),
            mock_pos(VedicPlanet::Mars, 5, 5),
            mock_pos(VedicPlanet::Mercury, 5, 5),
            mock_pos(VedicPlanet::Jupiter, 5, 5),
            mock_pos(VedicPlanet::Venus, 5, 5),
            mock_pos(VedicPlanet::Saturn, 5, 5),
            mock_pos(VedicPlanet::Rahu, 5, 5),
            mock_pos(VedicPlanet::Ketu, 5, 5),
        ];
        let chart = mock_chart(planets);
        let yogas = YogaEngine::check_yogas(&chart);
        assert!(yogas.iter().any(|y| y.yoga_type == YogaType::NabhasaSthira));
        assert!(yogas.iter().all(|y| y.yoga_type != YogaType::NabhasaGola));
    }

    #[test]
    fn test_nabhasa_ashrita_yoga_all_chara() {
        // All planets in Chara (Cardinal) signs: Aries(1), Cancer(4), Libra(7), Capricorn(10)
        // (rasi - 1) % 3 == 0 for all
        let planets = vec![
            mock_pos(VedicPlanet::Sun, 1, 1),       // Aries
            mock_pos(VedicPlanet::Moon, 4, 4),      // Cancer
            mock_pos(VedicPlanet::Mars, 7, 7),      // Libra
            mock_pos(VedicPlanet::Mercury, 10, 10), // Capricorn
            mock_pos(VedicPlanet::Jupiter, 1, 1),
            mock_pos(VedicPlanet::Venus, 4, 4),
            mock_pos(VedicPlanet::Saturn, 7, 7),
            mock_pos(VedicPlanet::Rahu, 10, 10),
            mock_pos(VedicPlanet::Ketu, 1, 1),
        ];
        let chart = mock_chart(planets);
        let yogas = YogaEngine::check_yogas(&chart);
        assert!(
            yogas
                .iter()
                .any(|y| y.yoga_type == YogaType::NabhasaAshrita),
            "Ashrita Yoga should be detected when all planets are in Chara signs"
        );
    }

    #[test]
    fn test_nabhasa_none_if_mixed_signs() {
        // Planets in both Chara and Sthira signs → no Akriti Yoga
        let planets = vec![
            mock_pos(VedicPlanet::Sun, 1, 1),  // Aries (Chara)
            mock_pos(VedicPlanet::Moon, 2, 2), // Taurus (Sthira)
            mock_pos(VedicPlanet::Mars, 3, 3), // Gemini (Dvisvabhava)
            mock_pos(VedicPlanet::Mercury, 4, 4),
            mock_pos(VedicPlanet::Jupiter, 5, 5),
            mock_pos(VedicPlanet::Venus, 6, 6),
            mock_pos(VedicPlanet::Saturn, 7, 7),
            mock_pos(VedicPlanet::Rahu, 8, 8),
            mock_pos(VedicPlanet::Ketu, 9, 9),
        ];
        let chart = mock_chart(planets);
        let yogas = YogaEngine::check_yogas(&chart);
        let has_akriti = yogas.iter().any(|y| {
            matches!(
                y.yoga_type,
                YogaType::NabhasaAshrita | YogaType::NabhasaSthira | YogaType::NabhasaDvisvabhava
            )
        });
        assert!(
            !has_akriti,
            "No Akriti Yoga when planets span mixed sign qualities"
        );
        // Seven signs in a row form Nauka, which leaves no room for Sankhya.
        let has_sankhya = yogas.iter().any(|y| {
            matches!(
                y.yoga_type,
                YogaType::NabhasaGola
                    | YogaType::NabhasaYuga
                    | YogaType::NabhasaShoola
                    | YogaType::NabhasaKedara
                    | YogaType::NabhasaPasha
                    | YogaType::NabhasaDaama
                    | YogaType::NabhasaVeena
            )
        });
        assert!(!has_sankhya, "No Sankhya Yoga when an Akriti yoga holds");
    }
}
