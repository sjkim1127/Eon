//! Kalachakra Dasha (Wheel of Time) — Brihat Parashara Hora Shastra (BPHS) Ch. 46.
//!
//! Uses the canonical 12-pada Savya (direct) and Apasavya (reverse) 9-sign sequences,
//! exact Paramayush totals (`100`, `85`, `83`, `86` years), Deha/Jeeva assignments,
//! Gati jump classification (Normal / Manduka / Markata / Simhavalokana), exact birth
//! balance from the Moon's longitude within its 3°20′ pada, and proportional Antardasha
//! sub-periods.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

const SECONDS_PER_YEAR: f64 = 365.2425 * 24.0 * 60.0 * 60.0;
const NAKSHATRA_SPAN: f64 = 360.0 / 27.0; // 13°20'
const PADA_SPAN: f64 = 360.0 / 108.0; // 3°20'

/// Non-linear transition type ("gait") into a Kalachakra Dasha sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KalaChakraGati {
    #[default]
    Normal,
    /// Frog leap: skipping a sign (`Virgo↔Cancer`, `Gemini↔Leo`).
    Manduka,
    /// Monkey leap: direction reversal at the Cancer–Leo hinge (`Virgo→Cancer→Leo` / `Gemini→Leo→Cancer`).
    Markata,
    /// Lion's gaze: trinal leap (`Pisces↔Scorpio`, `Sagittarius↔Aries`).
    Simhavalokana,
}

/// Proportional sub-period (Antardasha) inside a Kalachakra Mahadasha sign.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KalaChakraSubPeriod {
    pub rasi: u8,
    pub duration_years: f64,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

/// A single Kalachakra Dasha major period (Mahadasha).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KalaChakraPeriod {
    pub rasi: u8,
    pub duration_years: u32,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    #[serde(default)]
    pub gati: KalaChakraGati,
    #[serde(default)]
    pub deha_rasi: u8,
    #[serde(default)]
    pub jeeva_rasi: u8,
    #[serde(default)]
    pub is_savya: bool,
    #[serde(default)]
    pub sub_periods: Vec<KalaChakraSubPeriod>,
}

/// Complete Kalachakra Dasha calculation metadata and timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KalaChakraResult {
    pub nakshatra: u8,
    pub pada: u8,
    pub is_savya: bool,
    pub paramayush: u32,
    pub deha_rasi: u8,
    pub jeeva_rasi: u8,
    pub elapsed_years_at_birth: f64,
    pub periods: Vec<KalaChakraPeriod>,
}

/// BPHS Savya (direct) 9-sign sequences for the 12-pada repeating cycle.
/// Applies to 3-nakshatra groups: 1–3, 7–9, 13–15, 19–21, 25–27.
/// Row sums: `[100, 85, 83, 86]` repeated 3 times.
const SAVYA_SEQUENCES: [[u8; 9]; 12] = [
    // Group 1 (Ashwini / Punarvasu / Hasta / Mula / P.Bhadra)
    [1, 2, 3, 4, 5, 6, 7, 8, 9],    // Pada 1: 100 yrs
    [10, 11, 12, 8, 7, 6, 4, 5, 3], // Pada 2:  85 yrs
    [2, 1, 12, 11, 10, 9, 1, 2, 3], // Pada 3:  83 yrs
    [4, 5, 6, 7, 8, 9, 10, 11, 12], // Pada 4:  86 yrs
    // Group 2 (Bharani / Pushya / Chitra / P.Ashadha / U.Bhadra)
    [8, 7, 6, 4, 5, 3, 2, 1, 12],   // Pada 1: 100 yrs
    [11, 10, 9, 1, 2, 3, 4, 5, 6],  // Pada 2:  85 yrs
    [7, 8, 9, 10, 11, 12, 8, 7, 6], // Pada 3:  83 yrs
    [4, 5, 3, 2, 1, 12, 11, 10, 9], // Pada 4:  86 yrs
    // Group 3 (Krittika / Ashlesha / Swati / U.Ashadha / Revati)
    [1, 2, 3, 4, 5, 6, 7, 8, 9],    // Pada 1: 100 yrs
    [10, 11, 12, 8, 7, 6, 4, 5, 3], // Pada 2:  85 yrs
    [2, 1, 12, 11, 10, 9, 1, 2, 3], // Pada 3:  83 yrs
    [4, 5, 6, 7, 8, 9, 10, 11, 12], // Pada 4:  86 yrs
];

/// BPHS Apasavya (reverse) 9-sign sequences for the 12-pada repeating cycle.
/// Applies to 3-nakshatra groups: 4–6, 10–12, 16–18, 22–24.
/// Row sums: `[86, 83, 85, 100]` repeated 3 times.
const APASAVYA_SEQUENCES: [[u8; 9]; 12] = [
    // Group 1 (Rohini / Magha / Vishakha / Shravana)
    [9, 10, 11, 12, 1, 2, 3, 5, 4], // Pada 1:  86 yrs
    [6, 7, 8, 12, 11, 10, 9, 8, 7], // Pada 2:  83 yrs
    [6, 5, 4, 3, 2, 1, 9, 10, 11],  // Pada 3:  85 yrs
    [12, 1, 2, 3, 5, 4, 6, 7, 8],   // Pada 4: 100 yrs
    // Group 2 (Mrigashira / P.Phalguni / Anuradha / Dhanishta)
    [12, 11, 10, 9, 8, 7, 6, 5, 4], // Pada 1:  86 yrs
    [3, 2, 1, 9, 10, 11, 12, 1, 2], // Pada 2:  83 yrs
    [3, 5, 4, 6, 7, 8, 12, 11, 10], // Pada 3:  85 yrs
    [9, 8, 7, 6, 5, 4, 3, 2, 1],    // Pada 4: 100 yrs
    // Group 3 (Ardra / U.Phalguni / Jyeshtha / Shatabhisha)
    [9, 10, 11, 12, 1, 2, 3, 5, 4], // Pada 1:  86 yrs
    [6, 7, 8, 12, 11, 10, 9, 8, 7], // Pada 2:  83 yrs
    [6, 5, 4, 3, 2, 1, 9, 10, 11],  // Pada 3:  85 yrs
    [12, 1, 2, 3, 5, 4, 6, 7, 8],   // Pada 4: 100 yrs
];

pub struct KalaChakraDasha;

impl KalaChakraDasha {
    /// Returns the timeline of Kalachakra Mahadasha periods starting from `birth_date`
    /// (with exact birth balance deducted from the active sign at birth).
    pub fn calculate(moon_longitude: f64, birth_date: DateTime<Utc>) -> Vec<KalaChakraPeriod> {
        Self::calculate_full(moon_longitude, birth_date).periods
    }

    /// Computes full Kalachakra Dasha metadata (Savya/Apasavya, Paramayush, Deha/Jeeva,
    /// Gati jumps, birth balance, and proportional Antardasha sub-periods).
    pub fn calculate_full(moon_longitude: f64, birth_date: DateTime<Utc>) -> KalaChakraResult {
        let lon = moon_longitude.rem_euclid(360.0);
        let nak_idx = ((lon / NAKSHATRA_SPAN).floor() as usize).min(26);
        let nakshatra = (nak_idx + 1) as u8;
        let offset_in_nak = lon - (nak_idx as f64) * NAKSHATRA_SPAN;
        let pada_idx = ((offset_in_nak / PADA_SPAN).floor() as usize).min(3);
        let pada = (pada_idx + 1) as u8;
        let offset_in_pada = offset_in_nak - (pada_idx as f64) * PADA_SPAN;
        let elapsed_frac = (offset_in_pada / PADA_SPAN).clamp(0.0, 1.0);

        // BPHS 3-nakshatra alternation:
        // Even groups (0,2,4,6,8 = 1..3, 7..9, 13..15, 19..21, 25..27) -> Savya
        // Odd groups  (1,3,5,7   = 4..6, 10..12, 16..18, 22..24)       -> Apasavya
        let group_idx = nak_idx / 3;
        let is_savya = (group_idx & 1) == 0;
        let row_idx = (nak_idx % 3) * 4 + pada_idx;
        let sequence = if is_savya {
            SAVYA_SEQUENCES[row_idx]
        } else {
            APASAVYA_SEQUENCES[row_idx]
        };

        let paramayush: u32 = sequence.iter().map(|&r| Self::get_years_for_rasi(r)).sum();
        let (deha_rasi, jeeva_rasi) = if is_savya {
            (sequence[0], sequence[8])
        } else {
            // In Apasavya chakras, Deha is the last sign and Jeeva is the first sign.
            (sequence[8], sequence[0])
        };

        let elapsed_years_at_birth = elapsed_frac * f64::from(paramayush);
        let mut remaining_to_skip = elapsed_years_at_birth;
        let mut current_start = birth_date;
        let mut periods = Vec::with_capacity(9);

        for (i, &rasi) in sequence.iter().enumerate() {
            let full_years = Self::get_years_for_rasi(rasi);
            let full_years_f = f64::from(full_years);
            let gati = if i == 0 {
                KalaChakraGati::Normal
            } else {
                let prev = sequence[i - 1];
                let prev_prev = (i >= 2).then(|| sequence[i - 2]);
                Self::classify_gati(prev_prev, prev, rasi)
            };

            let (skip_years, active_years) = if remaining_to_skip >= full_years_f {
                remaining_to_skip -= full_years_f;
                continue;
            } else if remaining_to_skip > 0.0 {
                let skip = remaining_to_skip;
                remaining_to_skip = 0.0;
                (skip, full_years_f - skip)
            } else {
                (0.0, full_years_f)
            };

            let md_start_full =
                current_start - Duration::seconds((skip_years * SECONDS_PER_YEAR).round() as i64);
            let end_time =
                current_start + Duration::seconds((active_years * SECONDS_PER_YEAR).round() as i64);

            // Build proportional Antardashas across the 9 signs of the cycle, clipped to >= birth_date.
            let mut sub_periods = Vec::with_capacity(9);
            let mut ad_cursor = md_start_full;
            for &ad_rasi in &sequence {
                let ad_full_years = full_years_f * f64::from(Self::get_years_for_rasi(ad_rasi))
                    / f64::from(paramayush);
                let ad_end = ad_cursor
                    + Duration::seconds((ad_full_years * SECONDS_PER_YEAR).round() as i64);
                if ad_end > birth_date {
                    let clipped_start = if ad_cursor < birth_date {
                        birth_date
                    } else {
                        ad_cursor
                    };
                    let clipped_years =
                        (ad_end - clipped_start).num_seconds() as f64 / SECONDS_PER_YEAR;
                    sub_periods.push(KalaChakraSubPeriod {
                        rasi: ad_rasi,
                        duration_years: clipped_years,
                        start_time: clipped_start,
                        end_time: ad_end,
                    });
                }
                ad_cursor = ad_end;
            }

            periods.push(KalaChakraPeriod {
                rasi,
                duration_years: full_years,
                start_time: current_start,
                end_time,
                gati,
                deha_rasi,
                jeeva_rasi,
                is_savya,
                sub_periods,
            });
            current_start = end_time;
        }

        KalaChakraResult {
            nakshatra,
            pada,
            is_savya,
            paramayush,
            deha_rasi,
            jeeva_rasi,
            elapsed_years_at_birth,
            periods,
        }
    }

    pub fn is_savya_nakshatra(nakshatra: u8) -> bool {
        let idx = nakshatra.saturating_sub(1) as usize;
        ((idx / 3) & 1) == 0
    }

    pub fn classify_gati(prev_prev: Option<u8>, prev: u8, curr: u8) -> KalaChakraGati {
        match (prev, curr) {
            (6, 4) | (4, 6) | (3, 5) | (5, 3) => KalaChakraGati::Manduka,
            (12, 8) | (8, 12) | (9, 1) | (1, 9) => KalaChakraGati::Simhavalokana,
            (4, 5) if prev_prev == Some(6) => KalaChakraGati::Markata,
            (5, 4) if prev_prev == Some(3) => KalaChakraGati::Markata,
            _ => KalaChakraGati::Normal,
        }
    }

    pub fn get_years_for_rasi(rasi: u8) -> u32 {
        match rasi {
            1 | 8 => 7,   // Aries, Scorpio
            2 | 7 => 16,  // Taurus, Libra
            3 | 6 => 9,   // Gemini, Virgo
            4 => 21,      // Cancer
            5 => 5,       // Leo
            9 | 12 => 10, // Sagittarius, Pisces
            10 | 11 => 4, // Capricorn, Aquarius
            _ => 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn birth() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap()
    }

    #[test]
    fn all_108_padas_have_canonical_paramayush_and_deha_jeeva() {
        let b = birth();
        for nak in 0..27u32 {
            for pada in 0..4u32 {
                let lon = (nak * 4 + pada) as f64 * PADA_SPAN + 0.001;
                let res = KalaChakraDasha::calculate_full(lon, b);
                assert_eq!(res.nakshatra, (nak + 1) as u8);
                assert_eq!(res.pada, (pada + 1) as u8);

                let expected_savya = ((nak / 3) & 1) == 0;
                assert_eq!(
                    res.is_savya,
                    expected_savya,
                    "nak={} pada={}",
                    nak + 1,
                    pada + 1
                );

                let expected_years = if expected_savya {
                    [100, 85, 83, 86][pada as usize]
                } else {
                    [86, 83, 85, 100][pada as usize]
                };
                assert_eq!(
                    res.paramayush,
                    expected_years,
                    "nak={} pada={}",
                    nak + 1,
                    pada + 1
                );
                assert_eq!(res.periods.len(), 9);
                if expected_savya {
                    assert_eq!(res.deha_rasi, res.periods[0].rasi);
                    assert_eq!(res.jeeva_rasi, res.periods[8].rasi);
                } else {
                    assert_eq!(res.jeeva_rasi, res.periods[0].rasi);
                    assert_eq!(res.deha_rasi, res.periods[8].rasi);
                }
            }
        }
    }

    #[test]
    fn birth_balance_skips_elapsed_signs_and_clips_subperiods() {
        let b = birth();
        // Halfway through Ashwini Pada 1 (100 yrs -> 50 yrs elapsed: Ar7 + Ta16 + Ge9 + Cn21 = 53,
        // so at birth we should be 3 years remaining inside Cancer).
        let mid_pada1 = PADA_SPAN * 0.5;
        let res = KalaChakraDasha::calculate_full(mid_pada1, b);
        assert!((res.elapsed_years_at_birth - 50.0).abs() < 1e-6);
        assert_eq!(res.periods[0].rasi, 4); // Cancer
        let first_rem_years = (res.periods[0].end_time - res.periods[0].start_time).num_seconds()
            as f64
            / SECONDS_PER_YEAR;
        assert!((first_rem_years - 3.0).abs() < 1e-4);

        let total_rem =
            (res.periods.last().unwrap().end_time - b).num_seconds() as f64 / SECONDS_PER_YEAR;
        assert!((total_rem - 50.0).abs() < 1e-3);
        assert!(!res.periods[0].sub_periods.is_empty());
        assert_eq!(res.periods[0].sub_periods[0].start_time, b);
    }

    #[test]
    fn gati_transitions_classify_manduka_markata_and_simhavalokana() {
        assert_eq!(
            KalaChakraDasha::classify_gati(Some(7), 6, 4),
            KalaChakraGati::Manduka
        );
        assert_eq!(
            KalaChakraDasha::classify_gati(Some(6), 4, 5),
            KalaChakraGati::Markata
        );
        assert_eq!(
            KalaChakraDasha::classify_gati(Some(3), 5, 4),
            KalaChakraGati::Markata
        );
        assert_eq!(
            KalaChakraDasha::classify_gati(Some(11), 12, 8),
            KalaChakraGati::Simhavalokana
        );
        assert_eq!(
            KalaChakraDasha::classify_gati(Some(1), 2, 3),
            KalaChakraGati::Normal
        );
        // Ashwini Pada 2: [10,11,12,8,7,6,4,5,3] contains Simhavalokana (12->8), Manduka (6->4, 5->3), Markata (4->5).
        let res = KalaChakraDasha::calculate_full(PADA_SPAN + 0.001, birth());
        let gatis: Vec<_> = res.periods.iter().map(|p| p.gati).collect();
        assert!(gatis.contains(&KalaChakraGati::Simhavalokana));
        assert!(gatis.contains(&KalaChakraGati::Manduka));
        assert!(gatis.contains(&KalaChakraGati::Markata));
    }
}
