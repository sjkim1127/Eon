use crate::analysis::nature::FunctionalNature;
use crate::chart::{VedicChart, VedicPosition};
use crate::constants::*;
use crate::panchanga::Panchanga;
use crate::planets::VedicPlanet;

use chrono::{Datelike, NaiveDate};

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
    pub ayana_score: f64,        // Declination strength (doubled for the Sun)
    pub saptavargaja_score: f64, // Sum over the 7 vargas (13.125 ~ 225.0)
    // Additional Sthana Bala components (BPHS)
    pub kendra_bala: f64,           // 0.0 ~ 60.0 (Kendra house strength)
    pub drekkana_bala: f64,         // 0.0 or 15.0 (Drekkana strength)
    pub ojayugmarasyamsa_bala: f64, // 0.0 ~ 30.0 (Odd/Even sign strength)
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
        let dig_score = Self::calculate_dig_bala(pos, chart.ascendant.sidereal_deg);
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

    /// The Shadbala total (virupas) a graha needs to be strong, BPHS ch. 27. The nodes have
    /// none.
    fn required_total(planet: VedicPlanet) -> Option<f64> {
        match planet {
            VedicPlanet::Sun | VedicPlanet::Jupiter => Some(390.0),
            VedicPlanet::Moon => Some(360.0),
            VedicPlanet::Mars | VedicPlanet::Saturn => Some(300.0),
            VedicPlanet::Mercury => Some(420.0),
            VedicPlanet::Venus => Some(330.0),
            _ => None,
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

        let status = if parts.ex_score >= 50.0 {
            "Exalted".to_string()
        } else if parts.ex_score <= 10.0 {
            "Debilitated".to_string()
        } else {
            match Self::required_total(pos.planet) {
                Some(required) if total >= required => "Strong".to_string(),
                Some(_) => "Weak".to_string(),
                None => "Neutral".to_string(),
            }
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
            drik_bala: parts.drik_score,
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

    /// Ayana Bala (declination strength), BPHS ch. 27 and Raman art. 75.
    ///
    /// `(obliquity ± declination) / (2 * obliquity) * 60`: north declination
    /// adds for the Sun, Mars, Jupiter and Venus, south declination for the
    /// Moon and Saturn, and either one for Mercury. The Sun's is doubled.
    fn calculate_ayana_bala(planet: VedicPlanet, declination: f64) -> f64 {
        let score = Self::ayana_virupas(planet, declination);
        if planet == VedicPlanet::Sun {
            score * 2.0
        } else {
            score
        }
    }

    /// Ayana Bala before the Sun's doubling (0 to 60).
    fn ayana_virupas(planet: VedicPlanet, declination: f64) -> f64 {
        let signed = match planet {
            VedicPlanet::Sun | VedicPlanet::Mars | VedicPlanet::Jupiter | VedicPlanet::Venus => {
                declination
            }
            VedicPlanet::Mercury => declination.abs(),
            VedicPlanet::Moon | VedicPlanet::Saturn => -declination,
            _ => return 30.0,
        };

        ((ECLIPTIC_OBLIQUITY + signed) / (2.0 * ECLIPTIC_OBLIQUITY) * 60.0).clamp(0.0, 60.0)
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

    /// Drik Bala (aspect strength), BPHS ch. 27 and Raman arts. 110-120: a
    /// quarter of the drishti pinda, in which the aspects of benefics add and
    /// those of malefics subtract. Only the seven grahas cast aspects; the
    /// nodes have no place in Shadbala.
    fn calculate_drik_bala(pos: &VedicPosition, chart: &VedicChart) -> f64 {
        let mut pinda = 0.0;

        for aspector in &chart.planets {
            if aspector.planet == pos.planet {
                continue;
            }
            let sign = match aspector.planet {
                VedicPlanet::Moon
                | VedicPlanet::Mercury
                | VedicPlanet::Jupiter
                | VedicPlanet::Venus => 1.0,
                VedicPlanet::Sun | VedicPlanet::Mars | VedicPlanet::Saturn => -1.0,
                _ => continue,
            };

            let angle = (pos.sidereal_deg - aspector.sidereal_deg).rem_euclid(360.0);
            pinda += sign * Self::get_aspect_value(aspector.planet, angle);
        }

        pinda / 4.0
    }

    /// Sphuta drishti in virupas (BPHS ch. 26, Raman art. 114) at `angle`
    /// degrees from the aspecting to the aspected planet, plus the visesha
    /// drishti of Mars, Jupiter and Saturn (Raman art. 115).
    fn get_aspect_value(planet: VedicPlanet, angle: f64) -> f64 {
        let ordinary = if angle < 30.0 {
            0.0
        } else if angle < 60.0 {
            (angle - 30.0) / 2.0
        } else if angle < 90.0 {
            (angle - 60.0) + 15.0
        } else if angle < 120.0 {
            (120.0 - angle) / 2.0 + 30.0
        } else if angle < 150.0 {
            150.0 - angle
        } else if angle < 180.0 {
            (angle - 150.0) * 2.0
        } else if angle < 300.0 {
            (300.0 - angle) / 2.0
        } else {
            0.0
        };

        // Each range is the house of the special aspect.
        let within = |start: f64| (start..start + 30.0).contains(&angle);
        let special = match planet {
            VedicPlanet::Mars if within(90.0) || within(210.0) => 15.0,
            VedicPlanet::Jupiter if within(120.0) || within(240.0) => 30.0,
            VedicPlanet::Saturn if within(60.0) || within(270.0) => 45.0,
            _ => 0.0,
        };

        ordinary + special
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

    /// Kala Bala (temporal strength) without Paksha and Ayana Bala, which
    /// are reported on their own.
    fn calculate_kala_bala(planet: VedicPlanet, chart: &VedicChart) -> f64 {
        let p = &chart.panchanga;
        let mut score = Self::calculate_nathonnata_bala(planet, p);

        // Abda (year lord) and Masa (month lord) Bala
        let (year_lord, month_lord) = Self::year_and_month_lords(p);
        if planet == year_lord {
            score += 15.0;
        }
        if planet == month_lord {
            score += 30.0;
        }

        // Vara Bala (day lord)
        if planet == p.day_lord {
            score += 45.0;
        }

        // Hora Bala (hour lord)
        if planet == p.hour_lord {
            score += 60.0;
        }

        // Tribhaga Bala: Jupiter always gets 60, as does the lord of the third
        // of the day or night in which the birth falls.
        if planet == VedicPlanet::Jupiter || planet == p.tribhaga_lord {
            score += 60.0;
        }

        score
    }

    /// Nathonnata (diva-ratri) Bala, BPHS ch. 27 and Raman arts. 47-51: the
    /// Sun, Jupiter and Venus go from 60 at noon to 0 at midnight, the Moon,
    /// Mars and Saturn the other way round, and Mercury always has 60.
    ///
    /// Apparent noon is the middle of sunrise and sunset. During polar day
    /// and night there is none, and the day or night birth decides.
    fn calculate_nathonnata_bala(planet: VedicPlanet, p: &Panchanga) -> f64 {
        let by_day = match planet {
            VedicPlanet::Sun | VedicPlanet::Jupiter | VedicPlanet::Venus => true,
            VedicPlanet::Moon | VedicPlanet::Mars | VedicPlanet::Saturn => false,
            VedicPlanet::Mercury => return 60.0,
            _ => return 0.0,
        };

        let daylight = (p.sunset - p.sunrise).num_seconds();
        let diva = if daylight > 0 && daylight < 86_400 {
            let noon = p.sunrise + chrono::Duration::seconds(daylight / 2);
            let after_noon = (p.current_time - noon).num_seconds().rem_euclid(86_400);
            let from_noon = after_noon.min(86_400 - after_noon);
            60.0 * (1.0 - from_noon as f64 / 43_200.0)
        } else if p.is_day_birth {
            60.0
        } else {
            0.0
        };

        if by_day {
            diva
        } else {
            60.0 - diva
        }
    }

    /// Lords of the 360-day year and 30-day month of the birth, counted by
    /// the ahargana of Raman arts. 59-64 (day 1 is Wednesday 2 May 1827).
    fn year_and_month_lords(p: &Panchanga) -> (VedicPlanet, VedicPlanet) {
        const WEEKDAY_LORDS: [VedicPlanet; 7] = [
            VedicPlanet::Sun,
            VedicPlanet::Moon,
            VedicPlanet::Mars,
            VedicPlanet::Mercury,
            VedicPlanet::Jupiter,
            VedicPlanet::Venus,
            VedicPlanet::Saturn,
        ];
        const EPOCH_WEEKDAY: i64 = 3; // Wednesday, counted from Sunday

        // The local date of the sunrise that began the Vedic day: the UTC
        // date of the sunrise or a neighbour, whichever has the day lord.
        let utc_date = p.sunrise.date_naive();
        let date = [Some(utc_date), utc_date.pred_opt(), utc_date.succ_opt()]
            .into_iter()
            .flatten()
            .find(|d| WEEKDAY_LORDS[d.weekday().num_days_from_sunday() as usize] == p.day_lord)
            .unwrap_or(utc_date);
        let epoch = NaiveDate::from_ymd_opt(1827, 5, 2).expect("valid date");
        let ahargana = (date - epoch).num_days() + 1;

        // Lord of the weekday of the first day of the period.
        let lord = |days_in_period: i64| {
            let first_day = ahargana.div_euclid(days_in_period) * days_in_period + 1;
            WEEKDAY_LORDS[(EPOCH_WEEKDAY + first_day - 1).rem_euclid(7) as usize]
        };

        (lord(360), lord(30))
    }

    /// Chesta Bala (motional strength), BPHS ch. 27.
    ///
    /// The Sun's equals its Ayana Bala (before the doubling, so that it stays
    /// within 60) and the Moon's its Paksha Bala. The other grahas get the
    /// score of their motion state: vakra 60, anuvakra 30, vikala 15, manda
    /// 30, mandatara 15, sama 7.5, chara 45, atichara 30. Anuvakra
    /// (retrograde into the previous sign) is not told apart from vakra.
    fn calculate_chesta_bala(pos: &VedicPosition, chart: &VedicChart) -> f64 {
        if pos.planet == VedicPlanet::Sun {
            return Self::ayana_virupas(VedicPlanet::Sun, pos.declination);
        }

        // Moon: Paksha-based strength
        if pos.planet == VedicPlanet::Moon {
            return Self::calculate_paksha_bala(VedicPlanet::Moon, chart);
        }

        // Get speed in degrees per day
        let speed = pos.speed;

        // Vakra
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

    /// Dig Bala (directional strength), BPHS ch. 27 and Raman arts. 41-45:
    /// the arc between the planet and its powerless point, divided by 3.
    ///
    /// The points are the cardinal points of equal houses from the ascendant.
    fn calculate_dig_bala(pos: &VedicPosition, ascendant: f64) -> f64 {
        let powerless_offset = match pos.planet {
            VedicPlanet::Sun | VedicPlanet::Mars => 90.0, // 4th
            VedicPlanet::Mercury | VedicPlanet::Jupiter => 180.0, // 7th
            VedicPlanet::Moon | VedicPlanet::Venus => 270.0, // 10th
            VedicPlanet::Saturn => 0.0,                   // ascendant
            _ => return 30.0,
        };

        let mut arc = (pos.sidereal_deg - ascendant - powerless_offset).rem_euclid(360.0);
        if arc > 180.0 {
            arc = 360.0 - arc;
        }

        arc / 3.0
    }

    /// Saptavargaja Bala: the sum over D1, D2, D3, D7, D9, D12 and D30 of the
    /// planet's dignity, on the scale of Raman art. 30. Moolatrikona (45)
    /// counts in the rasi only; own varga 30, great friend 22.5, friend 15,
    /// neutral 7.5, enemy 3.75, great enemy 1.875.
    fn calculate_saptavargaja_bala(pos: &VedicPosition, chart: &VedicChart) -> f64 {
        let vargas = [
            pos.rasi,
            pos.hora_rasi,
            pos.drekkana_rasi,
            pos.saptamsa_rasi,
            pos.navamsa_rasi,
            pos.dwadasamsa_rasi,
            pos.trimsamsa_rasi,
        ];

        let mut total = 0.0;
        for (index, rasi) in vargas.into_iter().enumerate() {
            if index == 0 && FunctionalNature::moolatrikona_rasi(pos.planet) == Some(rasi) {
                total += 45.0;
                continue;
            }

            let lord = VedicPlanet::get_ruler_of(rasi);
            if lord == pos.planet {
                total += 30.0;
                continue;
            }

            // Panchadha maitri: natural plus temporal friendship, the latter
            // from the signs occupied in the rasi chart.
            let relation = match chart.planets.iter().find(|p| p.planet == lord) {
                Some(l) => pos.planet.panchadha_relation(lord, pos.rasi, l.rasi),
                None => pos.planet.naisargika_relation(lord),
            };

            total += match relation {
                2 => 22.5,
                1 => 15.0,
                -1 => 3.75,
                -2 => 1.875,
                _ => 7.5,
            };
        }

        total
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

    /// Drekkana Bala (BPHS ch. 27): 15 for a male planet in the first
    /// decanate of its sign, a female one in the second and a neuter one in
    /// the third.
    fn calculate_drekkana_bala(pos: &VedicPosition) -> f64 {
        let strong_decanate = match pos.planet {
            VedicPlanet::Sun | VedicPlanet::Mars | VedicPlanet::Jupiter => 0,
            VedicPlanet::Moon | VedicPlanet::Venus => 1,
            VedicPlanet::Mercury | VedicPlanet::Saturn => 2,
            _ => return 0.0,
        };

        if (pos.sidereal_deg.rem_euclid(30.0) / 10.0) as u8 == strong_decanate {
            15.0
        } else {
            0.0
        }
    }

    /// Ojayugmarasyamsa Bala (BPHS ch. 27, Raman art. 31): 15 each for the
    /// rasi and the navamsa, even ones for the Moon and Venus, odd ones for
    /// the other grahas.
    fn calculate_ojayugmarasyamsa_bala(pos: &VedicPosition) -> f64 {
        let wants_odd = match pos.planet {
            VedicPlanet::Moon | VedicPlanet::Venus => false,
            VedicPlanet::Sun
            | VedicPlanet::Mars
            | VedicPlanet::Mercury
            | VedicPlanet::Jupiter
            | VedicPlanet::Saturn => true,
            _ => return 0.0,
        };

        [pos.rasi, pos.navamsa_rasi]
            .into_iter()
            .filter(|sign| (sign % 2 == 1) == wants_odd)
            .map(|_| 15.0)
            .sum()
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

/// Expected values are hand-computed from BPHS ch. 27 and B. V. Raman,
/// *Graha and Bhava Balas* (arts. 30-31, 36, 41-51, 60-75, 110-120).
#[cfg(test)]
mod shadbala_tests {
    use super::*;
    use chrono::{DateTime, TimeZone, Utc};

    fn at(planet: VedicPlanet, deg: f64) -> VedicPosition {
        VedicPosition {
            planet,
            tropical_deg: deg,
            sidereal_deg: deg,
            nakshatra: 1,
            pada: 1,
            rasi: (deg / 30.0) as u8 + 1,
            house_index: (deg / 30.0) as u8 + 1,
            speed: 1.0,
            is_retrograde: false,
            is_combust: false,
            declination: 0.0,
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

    fn chart(ascendant: f64, planets: Vec<VedicPosition>) -> VedicChart {
        VedicChart {
            midheaven_deg: None,
            ascendant: at(VedicPlanet::Ascendant, ascendant),
            planets,
            aspects: Vec::new(),
            sav: crate::analysis::ashtakavarga::Sarvashtakavarga { points: [0; 12] },
            bav: Vec::new(),
            house_cusps: Vec::new(),
            karakas: Vec::new(),
            arudha_padas: Vec::new(),
            special_lagnas: Vec::new(),
            bhava_strengths: Vec::new(),
            vimshopaka_scores: Vec::new(),
            avasthas: Vec::new(),
            panchanga: Default::default(),
            analysis_report: None,
            ayanamsa: 0.0,
            shadbalas: Vec::new(),
        }
    }

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 0.05,
            "actual {actual}, expected {expected}"
        );
    }

    fn strength(chart: &VedicChart, planet: VedicPlanet) -> PlanetStrength {
        let pos = chart.planets.iter().find(|p| p.planet == planet).unwrap();
        StrengthEngine::calculate(pos, chart)
    }

    /// Raman, examples 53-55: the Sun receives 41.50 (Jupiter) + 35.20 (Moon)
    /// - 13.25 (Saturn) = 63.45, a quarter of which is 15.86.
    #[test]
    fn drik_bala_is_a_quarter_of_the_drishti_pinda_and_nodes_cast_nothing() {
        let chart = chart(
            0.0,
            vec![
                at(VedicPlanet::Sun, 180.9),
                at(VedicPlanet::Moon, 311.283),
                at(VedicPlanet::Mars, 229.517),
                at(VedicPlanet::Mercury, 181.533),
                at(VedicPlanet::Jupiter, 84.017),
                at(VedicPlanet::Venus, 171.167),
                at(VedicPlanet::Saturn, 124.383),
                at(VedicPlanet::Rahu, 0.9),
                at(VedicPlanet::Ketu, 60.9),
            ],
        );
        let sun = strength(&chart, VedicPlanet::Sun);
        close(sun.drik_score, 15.86);
        assert_eq!(sun.drik_bala, sun.drik_score);
    }

    /// Ordinary value plus Raman's visesha drishti (art. 115), then a quarter.
    #[test]
    fn drik_bala_curve_and_special_aspects() {
        let drik = |aspector, angle: f64| {
            let chart = chart(0.0, vec![at(aspector, 0.0), at(VedicPlanet::Venus, angle)]);
            strength(&chart, VedicPlanet::Venus).drik_score
        };
        // (300 - 200) / 2 = 50
        close(drik(VedicPlanet::Sun, 200.0), -12.5);
        // Saturn at 75: (75 - 60) + 15 = 30, plus 45
        close(drik(VedicPlanet::Saturn, 75.0), -18.75);
        // Jupiter at 130: 150 - 130 = 20, plus 30
        close(drik(VedicPlanet::Jupiter, 130.0), 12.5);
        // Mars at 220: (300 - 220) / 2 = 40, plus 15
        close(drik(VedicPlanet::Mars, 220.0), -13.75);
        // Mars at 180 has no special aspect: 60
        close(drik(VedicPlanet::Mars, 180.0), -15.0);
    }

    #[test]
    fn saptavargaja_sums_the_seven_vargas_on_raman_scale() {
        let mut sun = at(VedicPlanet::Sun, 125.0); // Leo: moolatrikona, 45
        sun.hora_rasi = 4; // Moon, great friend, 22.5
        sun.drekkana_rasi = 9; // Jupiter, neutral, 7.5
        sun.saptamsa_rasi = 10; // Saturn, great enemy, 1.875
        sun.navamsa_rasi = 5; // own sign outside D1, 30
        sun.dwadasamsa_rasi = 3; // Mercury, friend, 15
        sun.trimsamsa_rasi = 1; // Mars, great friend, 22.5
        let chart = chart(
            0.0,
            vec![
                sun,
                at(VedicPlanet::Moon, 155.0),
                at(VedicPlanet::Mars, 215.0),
                at(VedicPlanet::Mercury, 95.0),
                at(VedicPlanet::Jupiter, 125.0),
                at(VedicPlanet::Saturn, 305.0),
            ],
        );
        close(
            strength(&chart, VedicPlanet::Sun).saptavargaja_score,
            144.375,
        );
    }

    #[test]
    fn ojayugma_gives_fifteen_each_for_rasi_and_navamsa() {
        let score = |planet, rasi: u8, navamsa: u8| {
            let mut pos = at(planet, f64::from(rasi - 1) * 30.0);
            pos.navamsa_rasi = navamsa;
            StrengthEngine::calculate_ojayugmarasyamsa_bala(&pos)
        };
        assert_eq!(score(VedicPlanet::Mercury, 1, 1), 30.0);
        assert_eq!(score(VedicPlanet::Saturn, 2, 3), 15.0);
        assert_eq!(score(VedicPlanet::Venus, 2, 4), 30.0);
        assert_eq!(score(VedicPlanet::Sun, 2, 2), 0.0);
        assert_eq!(score(VedicPlanet::Rahu, 1, 1), 0.0);
    }

    #[test]
    fn drekkana_bala_uses_the_decanate_of_the_occupied_sign() {
        let score = |planet, deg| StrengthEngine::calculate_drekkana_bala(&at(planet, deg));
        assert_eq!(score(VedicPlanet::Sun, 35.0), 15.0);
        assert_eq!(score(VedicPlanet::Sun, 45.0), 0.0);
        assert_eq!(score(VedicPlanet::Moon, 45.0), 15.0);
        assert_eq!(score(VedicPlanet::Saturn, 55.0), 15.0);
        assert_eq!(score(VedicPlanet::Mercury, 35.0), 0.0);
        assert_eq!(score(VedicPlanet::Rahu, 55.0), 0.0);
    }

    /// Ascendant 100 degrees: nadir 190, descendant 280, midheaven 10.
    #[test]
    fn dig_bala_is_the_arc_from_the_powerless_point_over_three() {
        for (planet, deg, expected) in [
            (VedicPlanet::Saturn, 100.0, 0.0),
            (VedicPlanet::Saturn, 280.0, 60.0),
            (VedicPlanet::Sun, 10.0, 60.0),
            (VedicPlanet::Sun, 130.0, 20.0),
            (VedicPlanet::Moon, 100.0, 30.0),
            (VedicPlanet::Jupiter, 250.0, 10.0),
        ] {
            let chart = chart(100.0, vec![at(planet, deg)]);
            close(strength(&chart, planet).dig_bala, expected);
        }
    }

    #[test]
    fn ayana_bala_doubles_the_sun_and_always_adds_for_mercury() {
        let ayana = |planet, declination| {
            let mut pos = at(planet, 0.0);
            pos.declination = declination;
            strength(&chart(0.0, vec![pos]), planet)
        };
        close(ayana(VedicPlanet::Sun, 23.45).ayana_score, 120.0);
        close(ayana(VedicPlanet::Sun, 0.0).ayana_score, 60.0);
        close(ayana(VedicPlanet::Mercury, -23.45).ayana_score, 60.0);
        close(ayana(VedicPlanet::Mars, -23.45).ayana_score, 0.0);
        // Sun's chesta bala is its (undoubled) ayana bala, without extras.
        close(ayana(VedicPlanet::Sun, 0.0).chesta_bala, 30.0);
    }

    #[test]
    fn chesta_bala_motion_scores_follow_bphs() {
        for (speed, expected) in [
            (-0.1, 60.0), // vakra
            (0.1, 15.0),  // vikala
            (0.3, 15.0),  // mandatara
            (0.45, 30.0), // manda
            (0.55, 7.5),  // sama
            (0.7, 45.0),  // chara
            (1.0, 30.0),  // atichara
        ] {
            let mut mars = at(VedicPlanet::Mars, 0.0);
            mars.speed = speed;
            let chart = chart(0.0, vec![mars]);
            close(strength(&chart, VedicPlanet::Mars).chesta_bala, expected);
        }
    }

    fn utc(day: u32, hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(1918, 10, day, hour, 0, 0).unwrap()
    }

    /// Raman's standard horoscope day, Wednesday 16 October 1918: the lord of
    /// the year is Saturn and the lord of the month Mercury (examples 24-25).
    fn standard_day(time: DateTime<Utc>) -> VedicChart {
        let mut chart = chart(0.0, Vec::new());
        let p = &mut chart.panchanga;
        p.current_time = time;
        p.sunrise = utc(16, 6);
        p.sunset = utc(16, 18);
        p.next_sunrise = utc(17, 6);
        p.is_day_birth = time < p.sunset;
        p.day_lord = VedicPlanet::Mercury;
        p.hour_lord = VedicPlanet::Moon;
        p.tribhaga_lord = VedicPlanet::Saturn;
        chart
    }

    #[test]
    fn nathonnata_bala_varies_with_the_time_from_noon() {
        let nathonnata = |time, planet| {
            StrengthEngine::calculate_nathonnata_bala(planet, &standard_day(time).panchanga)
        };
        close(nathonnata(utc(16, 9), VedicPlanet::Sun), 45.0);
        close(nathonnata(utc(16, 9), VedicPlanet::Moon), 15.0);
        close(nathonnata(utc(16, 9), VedicPlanet::Mercury), 60.0);
        close(nathonnata(utc(17, 0), VedicPlanet::Jupiter), 0.0);
        close(nathonnata(utc(17, 0), VedicPlanet::Saturn), 60.0);
        close(nathonnata(utc(17, 3), VedicPlanet::Venus), 15.0);
    }

    #[test]
    fn kala_bala_includes_the_year_and_month_lords() {
        let chart = standard_day(utc(16, 12));
        // Saturn: tribhaga 60 + year lord 15.
        close(
            StrengthEngine::calculate_kala_bala(VedicPlanet::Saturn, &chart),
            75.0,
        );
        // Mercury: nathonnata 60 + weekday 45 + month lord 30.
        close(
            StrengthEngine::calculate_kala_bala(VedicPlanet::Mercury, &chart),
            135.0,
        );
    }
}
