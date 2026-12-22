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

        // 28-nakshatra span using standard equal-share Ardra-start mapping (with Abhijit = 276°40'..280°53'20",
        // approximated on the 27-star wheel by placing 4/3 spans of 13°20' except Saturn's group covering 20..23).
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
