use crate::chart::{VedicChart, VedicPosition};
use crate::constants::*;
use crate::planets::VedicPlanet;

use serde::{Deserialize, Serialize}; // Time calculation needed

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanetStrength {
    pub planet: VedicPlanet,
    pub exaltation_score: f64,   // 0.0 ~ 60.0 (Uchcha Bala)
    pub directional_score: f64,  // 0.0 ~ 60.0 (Dig Bala)
    pub chesta_score: f64,       // 0.0 ~ 60.0 (Chesta Bala - Motion)
    pub naisargika_score: f64,   // 0.0 ~ 60.0 (Natural strength)
    pub kala_score: f64,         // 0.0 ~ 60.0 (Time strength - Day/Night)
    pub drik_score: f64,         // Aspect strength (can be negative)
    pub paksha_score: f64,       // Moon Phase strength
    pub ayana_score: f64,        // Declination strength
    pub saptavargaja_score: f64, // 0.0 ~ 60.0 (Strength across 7 Vargas)
    // Additional Sthana Bala components (BPHS)
    pub kendra_bala: f64,           // 0.0 ~ 60.0 (Kendra house strength)
    pub drekkana_bala: f64,         // 0.0 ~ 60.0 (Drekkana strength)
    pub ojayugmarasyamsa_bala: f64, // 0.0 ~ 15.0 (Odd/Even sign strength)
    pub yuddha_bala: f64,           // Planetary war adjustment (can be positive or negative)
    pub ishta_phala: f64,           // Auspiciousness (0-60)
    pub kashta_phala: f64,          // Inauspiciousness (0-60)
    pub total_score: f64,           // Aggregate for MVP
    pub status: String,             // "Exalted", "Debilitated", "Strong", "Weak", "Neutral"
    pub sthana_bala: f64,
    pub dig_bala: f64,
    pub kala_bala: f64,
    pub chesta_bala: f64,
    pub naisargika_bala: f64,
    pub drik_bala: f64,
}

#[derive(Clone, Copy)]
struct ProvisionalParts {
    ex_score: f64,
    dig_score: f64,
    chesta_score: f64,
    naisargika_score: f64,
    kala_score: f64,
    ayana_score: f64,
    drik_score: f64,
    paksha_score: f64,
    sapta_score: f64,
    kendra_bala: f64,
    drekkana_bala: f64,
    ojayugmarasyamsa_bala: f64,
    provisional_total: f64,
}

const WAR_PARTICIPANTS: [VedicPlanet; 5] = [
    VedicPlanet::Mars,
    VedicPlanet::Mercury,
    VedicPlanet::Jupiter,
    VedicPlanet::Venus,
    VedicPlanet::Saturn,
];

pub struct StrengthEngine;

impl StrengthEngine {
    fn provisional_parts(
        pos: &VedicPosition,
        chart: &crate::chart::VedicChart,
    ) -> ProvisionalParts {
        let ex_score = Self::calculate_uchcha_bala(pos.planet, pos.sidereal_deg);
        let dig_score = Self::calculate_dig_bala(pos.planet, pos.house_index);
        let chesta_score = Self::calculate_chesta_bala(pos, chart);
        let naisargika_score = Self::calculate_naisargika_bala(pos.planet);
        let kala_score = Self::calculate_kala_bala(pos.planet, chart);
        let ayana_score = Self::calculate_ayana_bala(pos.planet, pos.declination);
        let drik_score = Self::calculate_drik_bala(pos, chart);
        let paksha_score = Self::calculate_paksha_bala(pos.planet, chart);
        let sapta_score = Self::calculate_saptavargaja_bala(pos, chart);
        let kendra_bala = Self::calculate_kendra_bala(pos.house_index);
        let drekkana_bala = Self::calculate_drekkana_bala(pos);
        let ojayugmarasyamsa_bala = Self::calculate_ojayugmarasyamsa_bala(pos);

        let provisional_total = ex_score
            + dig_score
            + chesta_score
            + naisargika_score
            + kala_score
            + drik_score
            + paksha_score
            + ayana_score
            + sapta_score
            + kendra_bala
            + drekkana_bala
            + ojayugmarasyamsa_bala;

        ProvisionalParts {
            ex_score,
            dig_score,
            chesta_score,
            naisargika_score,
            kala_score,
            ayana_score,
            drik_score,
            paksha_score,
            sapta_score,
            kendra_bala,
            drekkana_bala,
            ojayugmarasyamsa_bala,
            provisional_total,
        }
    }

    fn build_strength(
        pos: &VedicPosition,
        parts: ProvisionalParts,
        base_total: f64,
        yuddha_bala: f64,
    ) -> PlanetStrength {
        let (ishta_phala, kashta_phala) =
            Self::calculate_ishta_kashta(parts.ex_score, parts.chesta_score);
        let total = base_total + yuddha_bala;

        // Simple status determination
        let status = if parts.ex_score >= 50.0 {
            "Exalted".to_string()
        } else if parts.ex_score <= 10.0 {
            "Debilitated".to_string()
        } else if total > 240.0 {
            "Strong".to_string()
        } else if total < 120.0 {
            "Weak".to_string()
        } else {
            "Neutral".to_string()
        };

        let sthana_bala = parts.ex_score
            + parts.sapta_score
            + parts.kendra_bala
            + parts.drekkana_bala
            + parts.ojayugmarasyamsa_bala;

        PlanetStrength {
            planet: pos.planet,
            exaltation_score: parts.ex_score,
            directional_score: parts.dig_score,
            chesta_score: parts.chesta_score, // Store the final value (Paksha for Moon)
            naisargika_score: parts.naisargika_score,
            kala_score: parts.kala_score,
            drik_score: parts.drik_score,
            paksha_score: parts.paksha_score,
            ayana_score: parts.ayana_score,
            saptavargaja_score: parts.sapta_score,
            kendra_bala: parts.kendra_bala,
            drekkana_bala: parts.drekkana_bala,
            ojayugmarasyamsa_bala: parts.ojayugmarasyamsa_bala,
            yuddha_bala,
            ishta_phala,
            kashta_phala,
            total_score: total,
            status,
            sthana_bala,
            dig_bala: parts.dig_score,
            kala_bala: parts.kala_score,
            chesta_bala: parts.chesta_score,
            naisargika_bala: parts.naisargika_score,
            drik_bala: parts.drik_score.clamp(-60.0, 60.0),
        }
    }

    fn yuddha_pair_winner_is_first(pos1: &VedicPosition, pos2: &VedicPosition) -> bool {
        let dec1 = pos1.declination;
        let dec2 = pos2.declination;
        if (dec1 - dec2).abs() > 0.1 {
            dec1 > dec2
        } else {
            Self::get_planet_relative_size(pos1.planet)
                > Self::get_planet_relative_size(pos2.planet)
        }
    }

    fn war_long_diff(pos1: &VedicPosition, pos2: &VedicPosition) -> f64 {
        let mut long_diff = (pos1.sidereal_deg - pos2.sidereal_deg).abs();
        if long_diff > 180.0 {
            long_diff = 360.0 - long_diff;
        }
        long_diff
    }

    /// Compute Shadbala strengths for every planet in `chart.planets` in a
    /// single pass over provisional totals.
    pub(crate) fn calculate_all(chart: &crate::chart::VedicChart) -> Vec<PlanetStrength> {
        let mut entries = Vec::with_capacity(chart.planets.len());
        for p_pos in &chart.planets {
            entries.push((p_pos, Self::provisional_parts(p_pos, chart)));
        }

        let mut war_slots = [0usize; 5];
        let mut war_len = 0usize;
        for &planet in &WAR_PARTICIPANTS {
            if let Some(idx) = entries.iter().position(|(p, _)| p.planet == planet) {
                war_slots[war_len] = idx;
                war_len += 1;
            }
        }

        let mut war_yuddha = [0.0_f64; 5];
        for i in 0..war_len {
            for j in (i + 1)..war_len {
                let (pos1, parts1) = entries[war_slots[i]];
                let (pos2, parts2) = entries[war_slots[j]];
                if Self::war_long_diff(pos1, pos2) <= 1.0 {
                    let diff = (parts1.provisional_total - parts2.provisional_total).abs();
                    if Self::yuddha_pair_winner_is_first(pos1, pos2) {
                        war_yuddha[i] += diff;
                        war_yuddha[j] -= diff;
                    } else {
                        war_yuddha[j] += diff;
                        war_yuddha[i] -= diff;
                    }
                }
            }
        }

        let mut out = Vec::with_capacity(entries.len());
        for &(pos, parts) in &entries {
            let yuddha_bala = war_slots[..war_len]
                .iter()
                .enumerate()
                .find(|(_, &idx)| entries[idx].0.planet == pos.planet)
                .map_or(0.0, |(slot, _)| war_yuddha[slot]);
            out.push(Self::build_strength(
                pos,
                parts,
                parts.provisional_total,
                yuddha_bala,
            ));
        }
        out
    }

    /// Calculate basic strength metrics (Shadbala with BPHS Sthana Bala)
    pub fn calculate(pos: &VedicPosition, chart: &crate::chart::VedicChart) -> PlanetStrength {
        let parts = Self::provisional_parts(pos, chart);
        let chart_match = chart.planets.iter().rfind(|p| p.planet == pos.planet);
        let base_total = match chart_match {
            Some(c_pos) if c_pos.sidereal_deg == pos.sidereal_deg && c_pos.rasi == pos.rasi => {
                parts.provisional_total
            }
            Some(c_pos) => Self::provisional_parts(c_pos, chart).provisional_total,
            None => 0.0,
        };

        let yuddha_bala = if let Some(target_idx) =
            WAR_PARTICIPANTS.iter().position(|&p| p == pos.planet)
        {
            if let Some(target_pos) = chart.planets.iter().find(|p| p.planet == pos.planet) {
                let target_total = if target_pos.sidereal_deg == pos.sidereal_deg {
                    parts.provisional_total
                } else {
                    Self::provisional_parts(target_pos, chart).provisional_total
                };
                let mut adj = 0.0;
                for (other_idx, &other_planet) in WAR_PARTICIPANTS.iter().enumerate() {
                    if other_idx == target_idx {
                        continue;
                    }
                    if let Some(other_pos) = chart.planets.iter().find(|p| p.planet == other_planet)
                    {
                        if Self::war_long_diff(target_pos, other_pos) <= 1.0 {
                            let other_total =
                                Self::provisional_parts(other_pos, chart).provisional_total;
                            let diff = (target_total - other_total).abs();
                            let first_wins = if target_idx < other_idx {
                                Self::yuddha_pair_winner_is_first(target_pos, other_pos)
                            } else {
                                !Self::yuddha_pair_winner_is_first(other_pos, target_pos)
                            };
                            if first_wins {
                                adj += diff;
                            } else {
                                adj -= diff;
                            }
                        }
                    }
                }
                adj
            } else {
                0.0
            }
        } else {
            0.0
        };

        Self::build_strength(pos, parts, base_total, yuddha_bala)
    }

    fn calculate_ishta_kashta(uchcha: f64, chesta: f64) -> (f64, f64) {
        // BPHS: Ishta = sqrt(Uchcha Bala * Chesta Bala)
        // This geometric mean standard is used to determine auspiciousness.
        let ishta = (uchcha * chesta).sqrt();
        let kashta = (60.0 - ishta).max(0.0);
        (ishta, kashta)
    }

    /// Ayana Bala (Equinoctial/Declination Strength) - BPHS Standard
    /// Based on planet's declination and nature.
    /// BPHS Formula: (Ecliptic Obliquity ± Declination) / (2 * Ecliptic Obliquity) * 60
    /// Ecliptic Obliquity = 23°27' = 23.45°
    /// Sun, Mars, Jupiter, Venus, Mercury: Strong in North (+).
    /// Moon, Saturn: Strong in South (-).
    fn calculate_ayana_bala(planet: VedicPlanet, declination: f64) -> f64 {
        use crate::core::constants::ECLIPTIC_OBLIQUITY;

        let direction_factor = match planet {
            VedicPlanet::Sun
            | VedicPlanet::Mars
            | VedicPlanet::Jupiter
            | VedicPlanet::Venus
            | VedicPlanet::Mercury => 1.0, // BPHS: Mercury is North-strong, not neutral
            VedicPlanet::Moon | VedicPlanet::Saturn => -1.0,
            _ => return 30.0,
        };

        // BPHS Formula: (23.45 + direction * dec) / (2 * 23.45) * 60
        // For north-strong planets with max north declination (+23.45): (23.45 + 23.45) / 46.9 * 60 = 60
        // For north-strong planets with max south declination (-23.45): (23.45 - 23.45) / 46.9 * 60 = 0
        let score = (ECLIPTIC_OBLIQUITY + direction_factor * declination)
            / (2.0 * ECLIPTIC_OBLIQUITY)
            * 60.0;

        score.max(0.0).min(60.0)
    }

    /// Paksha Bala (Moon Phase Strength)
    /// Benefics (Jup, Ven, Mon, Mer) gain in Waxing (Shukla).
    /// Malefics (Sun, Mar, Sat) gain in Waning (Krishna).
    fn calculate_paksha_bala(planet: VedicPlanet, chart: &crate::chart::VedicChart) -> f64 {
        let sun = chart.planets.iter().find(|p| p.planet == VedicPlanet::Sun);
        let moon = chart.planets.iter().find(|p| p.planet == VedicPlanet::Moon);

        if let (Some(s), Some(m)) = (sun, moon) {
            let mut angle = m.sidereal_deg - s.sidereal_deg;
            if angle < 0.0 {
                angle += 360.0;
            }

            // Paksha Point (0 to 60)
            // 0 (New Moon) -> 180 (Full Moon) -> 360 (New Moon)
            // Waxing: 0 to 180. Point increases.
            // Waning: 180 to 360. Point decreases.

            let moon_strength_base = if angle <= 180.0 {
                // Waxing: 0 -> 60 (at 180 deg)
                angle / 3.0
            } else {
                // Waning: 60 -> 0
                (360.0 - angle) / 3.0
            };

            let is_benefic = match planet {
                VedicPlanet::Jupiter
                | VedicPlanet::Venus
                | VedicPlanet::Moon
                | VedicPlanet::Mercury => true,
                _ => false,
            };

            if is_benefic {
                moon_strength_base
            } else {
                60.0 - moon_strength_base
            }
        } else {
            30.0
        }
    }

    /// Drik Bala (Aspect Strength) - BPHS Standard
    /// Calculates the sum of aspect values (Drishti) from all other planets.
    /// Benefic aspects add positive strength, malefic aspects subtract.
    /// No arbitrary scaling - direct aspect values are used.
    fn calculate_drik_bala(pos: &VedicPosition, chart: &crate::chart::VedicChart) -> f64 {
        let mut total_drik = 0.0;

        for aspector in &chart.planets {
            if aspector.planet == pos.planet {
                continue;
            }

            let diff = (pos.sidereal_deg - aspector.sidereal_deg + 360.0) % 360.0;
            let val = Self::get_aspect_value(aspector.planet, diff);

            // Influence of aspecting planet nature (BPHS standard)
            let is_malefic = matches!(
                aspector.planet,
                VedicPlanet::Sun
                    | VedicPlanet::Mars
                    | VedicPlanet::Saturn
                    | VedicPlanet::Rahu
                    | VedicPlanet::Ketu
            );

            // BPHS: Direct aspect values (no division by 4)
            if is_malefic {
                total_drik -= val;
            } else {
                total_drik += val;
            }
        }

        total_drik
    }

    fn get_aspect_value(planet: VedicPlanet, diff: f64) -> f64 {
        // BPHS standard aspect strength in Virupas (1 Virupa = 1/60 of full strength)
        // Fixed formula based on BPHS Chapter 27, Verse 23-25
        let mut val = if diff > 30.0 && diff <= 60.0 {
            // 30° to 60°: (D - 30) / 2 → 0 to 15 Virupas
            (diff - 30.0) / 2.0
        } else if diff > 60.0 && diff <= 90.0 {
            // 60° to 90°: (D - 60) + 15 → 15 to 45 Virupas (increasing)
            (diff - 60.0) + 15.0
        } else if diff > 90.0 && diff <= 120.0 {
            // 90° to 120°: 45 - (D - 90) / 2 → 45 to 30 Virupas (decreasing)
            45.0 - (diff - 90.0) / 2.0
        } else if diff > 120.0 && diff <= 150.0 {
            // 120° to 150°: 30 - (D - 120) → 30 to 0 Virupas (decreasing)
            30.0 - (diff - 120.0)
        } else if diff > 150.0 && diff <= 180.0 {
            // 150° to 180°: (D - 150) * 2 → 0 to 60 Virupas (increasing to maximum)
            (diff - 150.0) * 2.0
        } else if diff > 180.0 && diff <= 300.0 {
            // 180° to 300°: Mirror of 60° to 180° (decreasing from 60)
            let reverse_diff = 360.0 - diff; // Convert to equivalent forward angle
            if reverse_diff <= 30.0 {
                0.0
            } else if reverse_diff <= 60.0 {
                (reverse_diff - 30.0) / 2.0
            } else if reverse_diff <= 90.0 {
                (reverse_diff - 60.0) + 15.0
            } else if reverse_diff <= 120.0 {
                45.0 - (reverse_diff - 90.0) / 2.0
            } else if reverse_diff <= 150.0 {
                30.0 - (reverse_diff - 120.0)
            } else {
                (reverse_diff - 150.0) * 2.0
            }
        } else {
            0.0
        };

        // Special Aspects (these override the standard curve)
        // BPHS: Special aspects peak at 60.0 and decrease linearly within ±15°
        match planet {
            VedicPlanet::Mars => {
                // Mars has full aspect (60) at 4th (90°) and 8th (210°)
                let diff_4th = (diff - 90.0).abs();
                if diff_4th < 15.0 {
                    let special_val = 60.0 * (1.0 - diff_4th / 15.0);
                    val = val.max(special_val);
                }
                let diff_8th = (diff - 210.0).abs();
                if diff_8th < 15.0 {
                    let special_val = 60.0 * (1.0 - diff_8th / 15.0);
                    val = val.max(special_val);
                }
            }
            VedicPlanet::Jupiter => {
                // Jupiter has full aspect (60) at 5th (120°) and 9th (240°)
                let diff_5th = (diff - 120.0).abs();
                if diff_5th < 15.0 {
                    let special_val = 60.0 * (1.0 - diff_5th / 15.0);
                    val = val.max(special_val);
                }
                let diff_9th = (diff - 240.0).abs();
                if diff_9th < 15.0 {
                    let special_val = 60.0 * (1.0 - diff_9th / 15.0);
                    val = val.max(special_val);
                }
            }
            VedicPlanet::Saturn => {
                // Saturn has full aspect (60) at 3rd (60°) and 10th (270°)
                let diff_3rd = (diff - 60.0).abs();
                if diff_3rd < 15.0 {
                    let special_val = 60.0 * (1.0 - diff_3rd / 15.0);
                    val = val.max(special_val);
                }
                let diff_10th = (diff - 270.0).abs();
                if diff_10th < 15.0 {
                    let special_val = 60.0 * (1.0 - diff_10th / 15.0);
                    val = val.max(special_val);
                }
            }
            _ => {}
        }

        val.max(0.0).min(60.0)
    }

    /// Naisargika Bala (Natural Strength)
    /// Fixed values from Sun (strongest) to Saturn (weakest)
    fn calculate_naisargika_bala(planet: VedicPlanet) -> f64 {
        match planet {
            VedicPlanet::Sun => 60.0,
            VedicPlanet::Moon => 51.43,
            VedicPlanet::Venus => 42.86,
            VedicPlanet::Jupiter => 34.29,
            VedicPlanet::Mercury => 25.71,
            VedicPlanet::Mars => 17.14,
            VedicPlanet::Saturn => 8.57,
            _ => 0.0,
        }
    }

    /// Kala Bala (Time Strength) - Updated with Tribhaga Logic
    fn calculate_kala_bala(planet: VedicPlanet, chart: &VedicChart) -> f64 {
        let mut score = 0.0;
        let p = &chart.panchanga;

        // 1. Nathonnata Bala (Diva-Ratri)
        let div_ratri = if planet == VedicPlanet::Mercury {
            60.0
        } else {
            let is_day_strong = matches!(
                planet,
                VedicPlanet::Sun | VedicPlanet::Jupiter | VedicPlanet::Venus
            );
            let is_night_strong = matches!(
                planet,
                VedicPlanet::Moon | VedicPlanet::Mars | VedicPlanet::Saturn
            );
            if p.is_day_birth && is_day_strong {
                60.0
            } else if !p.is_day_birth && is_night_strong {
                60.0
            } else {
                0.0
            }
        };
        score += div_ratri;

        // 2. Vara Bala (Day Lord)
        if planet == p.day_lord {
            score += 45.0;
        }

        // 3. Hora Bala (Hour Lord)
        if planet == p.hour_lord {
            score += 60.0;
        }

        // 4. Tribhaga Bala (Day/Night 3 Parts)
        // Jupiter always gets 60. The lord of the birth-time third (calculated using full UTC timestamps) gets 60.
        if planet == VedicPlanet::Jupiter || planet == p.tribhaga_lord {
            score += 60.0;
        }

        score
    }

    /// Chesta Bala (Motion Strength) - BPHS Standard
    /// Planets gain strength based on their motion state classification.
    /// BPHS defines 7-8 motion states with specific scores:
    /// - Vakra (Retrograde): 60
    /// - Anuvakra (Post-retrograde stationary): 30  
    /// - Vikala (Very Slow): 15
    /// - Mandatara (Slow): 7.5
    /// - Manda (Medium): 15
    /// - Sama (Average): 30
    /// - Chara (Fast): 45
    /// - Ati-chara (Very Fast): 60
    ///
    /// For Sun and Moon (which don't retrograde), BPHS uses Ayana-based calculation:
    /// - Sun: Based on Uttarayana (northward) vs Dakshinayana (southward) movement
    /// - Moon: Based on Paksha (waxing vs waning) already covered in Paksha Bala
    fn calculate_chesta_bala(pos: &VedicPosition, chart: &VedicChart) -> f64 {
        use crate::core::constants::*;

        // Sun: BPHS Ayana-based Chesta Bala
        // Base: Declination produces 0~60 range
        //   - Summer solstice (+23.45 deg) = 60, Winter solstice (-23.45 deg) = 0
        // Directional correction (Uttarayana/Dakshinayana):
        //   - Even with identical declination, northward-moving Sun (Uttarayana) is stronger
        //   - Sidereal reference: Makara (270 deg) ~ Mithuna (90 deg) = Uttarayana -> +5
        //   - Karka (90 deg) ~ Dhanu (270 deg) = Dakshinayana -> 0
        if pos.planet == VedicPlanet::Sun {
            let dec = pos.declination;
            let lon = pos.sidereal_deg;

            // Base Ayana Chesta Bala (pure declination proportion)
            let base = ((dec + ECLIPTIC_OBLIQUITY) / (2.0 * ECLIPTIC_OBLIQUITY)) * 60.0;

            // Uttarayana directional bonus: Winter Solstice (Makara 270) -> Summer Solstice (Mithuna 90)
            // Grants additional strength to Sun moving northward
            let is_uttarayana = !(90.0..270.0).contains(&lon);
            let direction_bonus = if is_uttarayana { 5.0 } else { 0.0 };

            return (base + direction_bonus).clamp(0.0, 60.0);
        }

        // Moon: Paksha-based strength
        if pos.planet == VedicPlanet::Moon {
            return Self::calculate_paksha_bala(VedicPlanet::Moon, chart);
        }

        // Get speed in degrees per day
        let speed = pos.speed;

        // Retrograde planets always get maximum Chesta Bala
        if pos.is_retrograde || speed < 0.0 {
            return 60.0;
        }

        // Select appropriate motion state thresholds based on planet
        let motion_states: &[(&str, f64, f64, f64)] = match pos.planet {
            VedicPlanet::Mars => &MARS_MOTION_STATES,
            VedicPlanet::Mercury => &MERCURY_MOTION_STATES,
            VedicPlanet::Jupiter => &JUPITER_MOTION_STATES,
            VedicPlanet::Venus => &VENUS_MOTION_STATES,
            VedicPlanet::Saturn => &SATURN_MOTION_STATES,
            _ => return 30.0, // Rahu/Ketu get neutral
        };

        // Find which motion state the planet is in based on its current speed
        for &(_name, min_speed, max_speed, score) in motion_states {
            if speed >= min_speed && speed < max_speed {
                return score;
            }
        }

        // Default to average if somehow no match (shouldn't happen with proper thresholds)
        30.0
    }

    /// Uchcha Bala (Exaltation Strength)
    /// Max 60 units at Deep Exaltation point, 0 units at Deep Debilitation point.
    fn calculate_uchcha_bala(planet: VedicPlanet, longitude: f64) -> f64 {
        let deep_exalt_deg = match planet {
            VedicPlanet::Sun => DEEP_EXALT_SUN,
            VedicPlanet::Moon => DEEP_EXALT_MOON,
            VedicPlanet::Mars => DEEP_EXALT_MARS,
            VedicPlanet::Mercury => DEEP_EXALT_MERCURY,
            VedicPlanet::Jupiter => DEEP_EXALT_JUPITER,
            VedicPlanet::Venus => DEEP_EXALT_VENUS,
            VedicPlanet::Saturn => DEEP_EXALT_SATURN,
            _ => return 30.0, // Nodes/ASC default
        };

        let deep_debilit_deg = (deep_exalt_deg + 180.0) % 360.0;

        // Arc distance from Deep Debilitation point
        let mut arc = (longitude - deep_debilit_deg).abs();
        if arc > 180.0 {
            arc = 360.0 - arc;
        }

        // Score = Distance / 3 (since 180 degrees = 60 units)
        arc / 3.0
    }

    /// Dig Bala (Directional Strength)
    /// Max 60 units at powerful house, 0 units at opposite (weakest) house.
    fn calculate_dig_bala(planet: VedicPlanet, house: u8) -> f64 {
        let power_house = match planet {
            VedicPlanet::Mercury | VedicPlanet::Jupiter => 1,
            VedicPlanet::Sun | VedicPlanet::Mars => 10,
            VedicPlanet::Saturn => 7,
            VedicPlanet::Moon | VedicPlanet::Venus => 4,
            _ => return 30.0,
        };

        let weak_house = match power_house {
            1 => 7,
            10 => 4,
            7 => 1,
            4 => 10,
            _ => 1,
        };

        // Shortest distance in houses (12 houses total)
        let diff = (house as i32 - weak_house).abs();
        let dist_houses = if diff > 6 { 12 - diff } else { diff };

        // Score = (Houses Dist / 6) * 60 = Houses Dist * 10
        dist_houses as f64 * 10.0
    }

    /// Saptavargaja Bala (Strength across 7 Vargas) - Updated with Panchadha Maitri
    /// D1, D2, D3, D7, D9, D12, D30
    /// Points: Great Friend/Own (45), Friend (30), Neutral (15), Enemy (10), Great Enemy (5) -> Normalize to 0~60 (sum / 7)
    fn calculate_saptavargaja_bala(pos: &VedicPosition, chart: &crate::chart::VedicChart) -> f64 {
        let vargas = [
            pos.rasi,
            pos.hora_rasi,
            pos.drekkana_rasi,
            pos.saptamsa_rasi,
            pos.navamsa_rasi,
            pos.dwadasamsa_rasi,
            pos.trimsamsa_rasi,
        ];

        let p_house = pos.house_index;

        let mut total_v_points = 0.0;
        for rasi in vargas {
            let lord = VedicPlanet::get_ruler_of(rasi);

            // Find lord's house in D1 for Temporal Friendship (Tatkalika)
            let l_house = chart
                .planets
                .iter()
                .find(|p| p.planet == lord)
                .map(|p| p.house_index)
                .unwrap_or(0);

            // BPHS: Use Panchadha Maitri (Natural + Temporal Relationship)
            let relation = if l_house == 0 {
                pos.planet.naisargika_relation(lord)
            } else {
                pos.planet.panchadha_relation(lord, p_house, l_house)
            };

            let pts = if pos.planet == lord {
                45.0 // Own Sign (Swakshetra)
            } else {
                match relation {
                    2 => 45.0,  // Adhimitra (Great Friend)
                    1 => 30.0,  // Mitra (Friend)
                    0 => 15.0,  // Sama (Neutral)
                    -1 => 10.0, // Shatru (Enemy)
                    -2 => 5.0,  // Adhishatru (Great Enemy)
                    _ => 15.0,
                }
            };

            total_v_points += pts;
        }

        // Normalize sum (max 45*7 = 315) to 60 units
        (total_v_points / 315.0) * 60.0
    }

    /// Kendra Bala (BPHS Sthana Bala component)
    /// Planets in Kendra houses (1, 4, 7, 10) get full strength (60)
    /// Planets in Panaphara houses (2, 5, 8, 11) get half strength (30)
    /// Planets in Apoklima houses (3, 6, 9, 12) get quarter strength (15)
    fn calculate_kendra_bala(house: u8) -> f64 {
        match house {
            1 | 4 | 7 | 10 => 60.0, // Kendra (Angular)
            2 | 5 | 8 | 11 => 30.0, // Panaphara (Succedent)
            3 | 6 | 9 | 12 => 15.0, // Apoklima (Cadent)
            _ => 0.0,
        }
    }

    /// Drekkana Bala (BPHS Sthana Bala component)
    /// Based on masculine/feminine/neuter nature of planet and drekkana placement
    /// Masculine planets: Sun, Mars, Jupiter
    /// Feminine planets: Moon, Venus
    /// Neuter planets: Mercury, Saturn
    fn calculate_drekkana_bala(pos: &VedicPosition) -> f64 {
        // Determine planet nature
        let is_masculine = matches!(
            pos.planet,
            VedicPlanet::Sun | VedicPlanet::Mars | VedicPlanet::Jupiter
        );
        let is_feminine = matches!(pos.planet, VedicPlanet::Moon | VedicPlanet::Venus);

        // Get drekkana sign (D3)
        let drekk_rasi = pos.drekkana_rasi;

        // Odd signs (1,3,5,7,9,11) are masculine
        // Even signs (2,4,6,8,10,12) are feminine
        let drekk_is_masculine = drekk_rasi % 2 == 1;

        // BPHS: Matching nature gets 15 points
        if is_masculine && drekk_is_masculine {
            15.0
        } else if is_feminine && !drekk_is_masculine {
            15.0
        } else if !is_masculine && !is_feminine {
            // Neuter planets (Mercury, Saturn) get 7.5 always
            7.5
        } else {
            0.0
        }
    }

    /// Ojayugmarasyamsa Bala (BPHS Sthana Bala component)
    /// Based on odd/even sign placement in D1 (Rasi) and D9 (Navamsa)
    /// Masculine planets get strength in odd signs
    /// Feminine planets get strength in even signs
    /// Mercury gets strength in both (neuter)
    fn calculate_ojayugmarasyamsa_bala(pos: &VedicPosition) -> f64 {
        let is_masculine = matches!(
            pos.planet,
            VedicPlanet::Sun | VedicPlanet::Mars | VedicPlanet::Jupiter
        );
        let is_feminine = matches!(pos.planet, VedicPlanet::Moon | VedicPlanet::Venus);
        let is_mercury = pos.planet == VedicPlanet::Mercury;

        let rasi_is_odd = pos.rasi % 2 == 1;
        let navamsa_is_odd = pos.navamsa_rasi % 2 == 1;

        let mut score = 0.0;

        // D1 (Rasi) strength: 7.5 points max
        if is_mercury {
            score += 7.5; // Mercury always gets points
        } else if is_masculine && rasi_is_odd {
            score += 7.5;
        } else if is_feminine && !rasi_is_odd {
            score += 7.5;
        }

        // D9 (Navamsa) strength: 7.5 points max
        if is_mercury {
            score += 7.5; // Mercury always gets points
        } else if is_masculine && navamsa_is_odd {
            score += 7.5;
        } else if is_feminine && !navamsa_is_odd {
            score += 7.5;
        }

        score
    }

    /// Classical planetary disc diameter (*bimba*, in yojanas) from *Sūrya Siddhānta* 7.13,
    /// used as the Graha Yuddha tie-breaker when declinations are nearly equal (<= 0.1°).
    /// Order: Venus (60.0) > Jupiter (52.5) > Mercury (45.0) > Saturn (37.5) > Mars (30.0).
    fn get_planet_relative_size(planet: VedicPlanet) -> f64 {
        match planet {
            VedicPlanet::Venus => 60.0,
            VedicPlanet::Jupiter => 52.5,
            VedicPlanet::Mercury => 45.0,
            VedicPlanet::Saturn => 37.5,
            VedicPlanet::Mars => 30.0,
            _ => 0.0, // Should not happen (only war participants)
        }
    }
}

#[cfg(test)]
mod graha_yuddha_tests {
    use super::*;

    fn pos_with(planet: VedicPlanet, sidereal_deg: f64, declination: f64) -> VedicPosition {
        VedicPosition {
            planet,
            tropical_deg: sidereal_deg,
            sidereal_deg,
            nakshatra: 1,
            pada: 1,
            rasi: 1,
            house_index: 1,
            speed: 1.0,
            is_retrograde: false,
            is_combust: false,
            declination,
            hora_rasi: 1,
            drekkana_rasi: 1,
            chaturthamsha_rasi: 1,
            panchamsa_rasi: 1,
            saptamsa_rasi: 1,
            ashtamsa_rasi: 1,
            navamsa_rasi: 1,
            dasamsa_rasi: 1,
            shashtamsa_rasi: 1,
            rudramsa_rasi: 1,
            dwadasamsa_rasi: 1,
            shodashamsa_rasi: 1,
            vimsamsa_rasi: 1,
            chaturvimshamsa_rasi: 1,
            saptavimsamsa_rasi: 1,
            trimsamsa_rasi: 1,
            khavedamsa_rasi: 1,
            akshavedamsa_rasi: 1,
            shashtyamsa_rasi: 1,
            navanavamsa_rasi: 1,
            ashtottaramsa_rasi: 1,
            dwadasdwadasamsa_rasi: 1,
        }
    }

    #[test]
    fn northern_declination_wins_when_separated() {
        let mars = pos_with(VedicPlanet::Mars, 10.0, 5.5);
        let venus = pos_with(VedicPlanet::Venus, 10.2, 5.0);
        assert!(StrengthEngine::yuddha_pair_winner_is_first(&mars, &venus));
    }

    #[test]
    fn surya_siddhanta_bimba_breaks_near_declination_ties() {
        let order = [
            VedicPlanet::Venus,
            VedicPlanet::Jupiter,
            VedicPlanet::Mercury,
            VedicPlanet::Saturn,
            VedicPlanet::Mars,
        ];
        for i in 0..order.len() {
            for j in (i + 1)..order.len() {
                let a = pos_with(order[i], 10.0, 5.00);
                let b = pos_with(order[j], 10.2, 5.05);
                assert!(
                    StrengthEngine::yuddha_pair_winner_is_first(&a, &b),
                    "{:?} must defeat {:?} by Surya Siddhanta 7.13 bimba order",
                    order[i],
                    order[j]
                );
            }
        }
    }
}
