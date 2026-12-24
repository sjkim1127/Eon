//! Ashtottari Dasha (108-year conditional Nakshatra Dasha, BPHS Ch. 46).
//!
//! Planet cycle and durations (sum = 108 years):
//! `Sun (6) -> Moon (15) -> Mars (8) -> Mercury (17) -> Saturn (10) -> Jupiter (19) -> Rahu (12) -> Venus (21)`.
//! Uses the classical 28-nakshatra Ardra-start scheme (including Abhijit).

use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

const SECONDS_PER_YEAR: f64 = 365.2425 * 24.0 * 60.0 * 60.0;
const ASHTOTTARI_TOTAL_YEARS: f64 = 108.0;

const ASHTOTTARI_ORDER: [(VedicPlanet, u32, u8); 8] = [
    // (planet, years, nakshatra count assigned in 28-nakshatra scheme: 4, 3, 4, 3, 4, 3, 4, 3 = 28)
    (VedicPlanet::Sun, 6, 4), // Ardra(6), Punarvasu(7), Pushya(8), Ashlesha(9)
    (VedicPlanet::Moon, 15, 3), // Magha(10), P.Phalguni(11), U.Phalguni(12)
    (VedicPlanet::Mars, 8, 4), // Hasta(13), Chitra(14), Swati(15), Vishakha(16)
    (VedicPlanet::Mercury, 17, 3), // Anuradha(17), Jyeshtha(18), Mula(19)
    (VedicPlanet::Saturn, 10, 4), // P.Ashadha(20), U.Ashadha(21), Abhijit(22), Shravana(23)
    (VedicPlanet::Jupiter, 19, 3), // Dhanishta(24), Shatabhisha(25), P.Bhadra(26)
    (VedicPlanet::Rahu, 12, 4), // U.Bhadra(27), Revati(28), Ashwini(1), Bharani(2)
    (VedicPlanet::Venus, 21, 3), // Krittika(3), Rohini(4), Mrigashira(5)
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AshtottariPeriod {
    pub planet: VedicPlanet,
    pub duration_years: f64,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub sub_periods: Vec<AshtottariPeriod>,
}

pub struct AshtottariDasha;

/// Longitudes bounding the nakshatras of Saturn: Purva Ashadha, Uttara Ashadha, Abhijit and
/// Shravana.
const SATURN_BOUNDS: [f64; 5] = [
    253.0 + 20.0 / 60.0,
    266.0 + 40.0 / 60.0,
    276.0 + 40.0 / 60.0,
    280.0 + 53.0 / 60.0 + 20.0 / 3600.0,
    293.0 + 20.0 / 60.0,
];

/// Elapsed share of the Saturn period: each of its four nakshatras holds a quarter of it.
fn saturn_elapsed(lon: f64) -> f64 {
    let index = SATURN_BOUNDS[1..4]
        .iter()
        .take_while(|&&bound| lon >= bound)
        .count();
    let (start, end) = (SATURN_BOUNDS[index], SATURN_BOUNDS[index + 1]);
    ((index as f64 + (lon - start) / (end - start)) / 4.0).clamp(0.0, 1.0)
}

impl AshtottariDasha {
    /// Classical BPHS applicability check:
    /// Rahu is in a Kendra (1, 4, 7, 10) or Trikona (5, 9) from the Lagna lord,
    /// and Rahu is not in the Lagna itself.
    pub fn is_applicable(rahu_house: u8, lagna_lord_house: u8) -> bool {
        if rahu_house == 1 {
            return false;
        }
        let diff = ((rahu_house as i32 - lagna_lord_house as i32).rem_euclid(12) + 1) as u8;
        matches!(diff, 1 | 4 | 5 | 7 | 9 | 10)
    }

    /// Computes the full 108-year Ashtottari Mahadasha timeline with proportional Antardasha
    /// sub-periods starting from `birth_date` (exact balance deducted from the birth nakshatra).
    pub fn calculate(moon_sidereal_deg: f64, birth_date: DateTime<Utc>) -> Vec<AshtottariPeriod> {
        let lon = moon_sidereal_deg.rem_euclid(360.0);
        // Start of Ardra = 5 * (360 / 27) = 66°40'.
        let ardra_start = 5.0 * (360.0 / 27.0);
        let rel = (lon - ardra_start).rem_euclid(360.0);

        // Arc of each lord's group. Saturn's holds Abhijit, so it has four nakshatras in the
        // arc of three.
        let group_spans_deg = [
            4.0 * (360.0 / 27.0), // Sun: 4 stars (53°20')
            3.0 * (360.0 / 27.0), // Moon: 3 stars (40°00')
            4.0 * (360.0 / 27.0), // Mars: 4 stars (53°20')
            3.0 * (360.0 / 27.0), // Mercury: 3 stars (40°00')
            3.0 * (360.0 / 27.0), // Saturn: 3 regular stars + Abhijit inside (40°00')
            3.0 * (360.0 / 27.0), // Jupiter: 3 stars (40°00')
            4.0 * (360.0 / 27.0), // Rahu: 4 stars (53°20')
            3.0 * (360.0 / 27.0), // Venus: 3 stars (40°00')
        ];

        let mut acc = 0.0;
        let mut start_idx = 0usize;
        let mut elapsed_frac = 0.0;
        for (i, &span) in group_spans_deg.iter().enumerate() {
            if rel < acc + span {
                start_idx = i;
                elapsed_frac = ((rel - acc) / span).clamp(0.0, 1.0);
                break;
            }
            acc += span;
        }
        if ASHTOTTARI_ORDER[start_idx].0 == VedicPlanet::Saturn {
            elapsed_frac = saturn_elapsed(lon);
        }

        let mut periods = Vec::with_capacity(8);
        let mut cursor = birth_date;

        for step in 0..8 {
            let idx = (start_idx + step) % 8;
            let (lord, years_u32, _) = ASHTOTTARI_ORDER[idx];
            let full_years = f64::from(years_u32);
            let skip = if step == 0 {
                elapsed_frac * full_years
            } else {
                0.0
            };
            let rem_years = full_years - skip;
            let md_start_full =
                cursor - Duration::seconds((skip * SECONDS_PER_YEAR).round() as i64);
            let md_end = cursor + Duration::seconds((rem_years * SECONDS_PER_YEAR).round() as i64);

            // Build proportional Antardashas starting from the Mahadasha lord.
            let mut sub_periods = Vec::with_capacity(8);
            let mut ad_cursor = md_start_full;
            for ad_step in 0..8 {
                let (ad_lord, ad_years_u32, _) = ASHTOTTARI_ORDER[(idx + ad_step) % 8];
                let ad_full_years = full_years * f64::from(ad_years_u32) / ASHTOTTARI_TOTAL_YEARS;
                let ad_end = ad_cursor
                    + Duration::seconds((ad_full_years * SECONDS_PER_YEAR).round() as i64);
                if ad_end > birth_date {
                    let clipped_start = if ad_cursor < birth_date {
                        birth_date
                    } else {
                        ad_cursor
                    };
                    let dur = (ad_end - clipped_start).num_seconds() as f64 / SECONDS_PER_YEAR;
                    sub_periods.push(AshtottariPeriod {
                        planet: ad_lord,
                        duration_years: dur,
                        start_time: clipped_start,
                        end_time: ad_end,
                        sub_periods: Vec::new(),
                    });
                }
                ad_cursor = ad_end;
            }

            periods.push(AshtottariPeriod {
                planet: lord,
                duration_years: rem_years,
                start_time: cursor,
                end_time: md_end,
                sub_periods,
            });
            cursor = md_end;
        }
        periods
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn saturn_balance(moon: f64) -> f64 {
        let birth = Utc.with_ymd_and_hms(2000, 1, 1, 0, 0, 0).unwrap();
        let first = AshtottariDasha::calculate(moon, birth).remove(0);
        assert_eq!(first.planet, VedicPlanet::Saturn);
        first.duration_years
    }

    /// BPHS 46.17-22: each of the four nakshatras of Saturn, Abhijit included, holds 2.5 of
    /// the 10 years, although their arcs differ.
    #[test]
    fn saturn_years_are_shared_equally_by_its_four_nakshatras() {
        let ashadha = 253.0 + 20.0 / 60.0;
        let uttara = 266.0 + 40.0 / 60.0;
        let abhijit = 276.0 + 40.0 / 60.0;
        let shravana = 280.0 + 53.0 / 60.0 + 20.0 / 3600.0;
        for (moon, balance) in [
            (ashadha, 10.0),
            (uttara, 7.5),
            (abhijit, 5.0),
            (shravana, 2.5),
            ((abhijit + shravana) / 2.0, 3.75),
        ] {
            let got = saturn_balance(moon + 1e-9);
            assert!((got - balance).abs() < 1e-6, "{moon}: {got} != {balance}");
        }
    }
}
