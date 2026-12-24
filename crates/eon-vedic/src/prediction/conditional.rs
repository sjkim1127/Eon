//! Conditional nakshatra dashas (BPHS ch. 46): Shodashottari, Dwadashottari,
//! Panchottari, Shatabdika, Chaturashiti-sama, Dwisaptati-sama, Shashtihayani
//! and Shattrimsha-sama.
//!
//! Each system has a birth condition ([`ConditionalDashaSystem::applies`]). The
//! condition is reported, never enforced: every system can be calculated for
//! every chart.

use crate::analysis::dasha::DashaPeriod;
use crate::core::chart::VedicChart;
use crate::core::config::VedicYearType;
use crate::core::planets::VedicPlanet::{
    self, Jupiter as Ju, Ketu as Ke, Mars as Ma, Mercury as Me, Moon as Mo, Rahu as Ra,
    Saturn as Sa, Sun as Su, Venus as Ve,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

const NAKSHATRA_SPAN: f64 = 360.0 / 27.0;
/// Start of Abhijit, the 28th nakshatra, inside the Uttarashadha-Shravana arc.
const ABHIJIT_START: f64 = 276.0 + 40.0 / 60.0;
const SHRAVANA_START: f64 = 280.0 + 53.0 / 60.0 + 20.0 / 3600.0;
/// Mahadashas are listed until one ends at or beyond this many years after birth.
const HORIZON_YEARS: f64 = 120.0;
/// Nakshatras (of 28, from Ashwini) ruled by each Shashtihayani lord.
const SHASHTIHAYANI_BLOCKS: [usize; 8] = [3, 4, 3, 4, 3, 4, 3, 4];

/// One of the eight conditional nakshatra dasha systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConditionalDashaSystem {
    Shodashottari,
    Dwadashottari,
    Panchottari,
    Shatabdika,
    Chaturashiti,
    Dwisaptati,
    Shashtihayani,
    #[serde(rename = "shattrimsha")]
    ShatTrimsha,
}

impl ConditionalDashaSystem {
    pub const ALL: [Self; 8] = [
        Self::Shodashottari,
        Self::Dwadashottari,
        Self::Panchottari,
        Self::Shatabdika,
        Self::Chaturashiti,
        Self::Dwisaptati,
        Self::Shashtihayani,
        Self::ShatTrimsha,
    ];

    /// Stable lower-case identifier, as accepted by the CLI and the MCP tool.
    pub fn id(self) -> &'static str {
        match self {
            Self::Shodashottari => "shodashottari",
            Self::Dwadashottari => "dwadashottari",
            Self::Panchottari => "panchottari",
            Self::Shatabdika => "shatabdika",
            Self::Chaturashiti => "chaturashiti",
            Self::Dwisaptati => "dwisaptati",
            Self::Shashtihayani => "shashtihayani",
            Self::ShatTrimsha => "shattrimsha",
        }
    }

    /// Length of one full cycle in years.
    pub fn total_years(self) -> u32 {
        self.cycle().iter().map(|(_, years)| years).sum()
    }

    /// Whether the classical condition for using this system holds.
    ///
    /// Sign lords are the classical ones (Mars for Scorpio, Saturn for Aquarius).
    /// Some software takes only the dwadasamsa condition for Panchottari; this
    /// requires both the Lagna and its dwadasamsa to be Cancer.
    pub fn applies(self, chart: &VedicChart) -> bool {
        let ascendant = &chart.ascendant;
        let house_of_sign = |sign: u8| (sign + 12 - ascendant.rasi) % 12 + 1;
        // Whole-sign house occupied by the lord of the given house.
        let house_of_lord = |house: u8| {
            let lord = VedicPlanet::get_ruler_of((ascendant.rasi + house - 2) % 12 + 1);
            chart
                .planets
                .iter()
                .find(|p| p.planet == lord)
                .map(|p| house_of_sign(p.rasi))
        };
        let tithi = chart.panchanga.tithi;
        match self {
            Self::Shodashottari => match ascendant.hora_rasi {
                4 => (16..=30).contains(&tithi),
                5 => (1..=15).contains(&tithi),
                _ => false,
            },
            Self::Dwadashottari => matches!(ascendant.navamsa_rasi, 2 | 7),
            Self::Panchottari => ascendant.rasi == 4 && ascendant.dwadasamsa_rasi == 4,
            Self::Shatabdika => ascendant.rasi == ascendant.navamsa_rasi,
            Self::Chaturashiti => house_of_lord(10) == Some(10),
            Self::Dwisaptati => house_of_lord(1) == Some(7) || house_of_lord(7) == Some(1),
            Self::Shashtihayani => chart
                .planets
                .iter()
                .any(|p| p.planet == Su && p.rasi == ascendant.rasi),
            Self::ShatTrimsha => {
                ascendant.hora_rasi == if chart.panchanga.is_day_birth { 5 } else { 4 }
            }
        }
    }

    /// The Mahadasha timeline for a sidereal Moon longitude, from birth until at
    /// least 120 years after it. `max_level` is clamped to 1..=3.
    pub fn calculate(
        self,
        moon_sidereal_deg: f64,
        birth: DateTime<Utc>,
        max_level: u8,
        year_type: VedicYearType,
    ) -> Vec<DashaPeriod> {
        let moon = moon_sidereal_deg.rem_euclid(360.0);
        // Not finite, or rounded up to a full circle.
        let moon = if moon < 360.0 { moon } else { 0.0 };
        let cycle = self.cycle();
        let (mut lord, elapsed) = self.birth_position(moon);
        let timeline = Timeline {
            system: self,
            birth,
            year_seconds: year_type.days() * 86_400.0,
            max_level: max_level.clamp(1, 3),
        };
        let horizon = timeline.seconds(HORIZON_YEARS);
        // Offsets are in years from birth; the first Mahadasha began before it.
        let mut start = -f64::from(cycle[lord].1) * elapsed;
        let mut periods = Vec::new();
        loop {
            let end = start + f64::from(cycle[lord].1);
            periods.extend(timeline.period(lord, start, end, 1));
            if timeline.seconds(end) >= horizon {
                return periods;
            }
            start = end;
            lord = (lord + 1) % cycle.len();
        }
    }

    /// Lords of one cycle with their years, in order.
    fn cycle(self) -> &'static [(VedicPlanet, u32)] {
        match self {
            Self::Shodashottari => &[
                (Su, 11),
                (Ma, 12),
                (Ju, 13),
                (Sa, 14),
                (Ke, 15),
                (Mo, 16),
                (Me, 17),
                (Ve, 18),
            ],
            Self::Dwadashottari => &[
                (Su, 7),
                (Ju, 9),
                (Ke, 11),
                (Me, 13),
                (Ra, 15),
                (Ma, 17),
                (Sa, 19),
                (Mo, 21),
            ],
            Self::Panchottari => &[
                (Su, 12),
                (Me, 13),
                (Sa, 14),
                (Ma, 15),
                (Ve, 16),
                (Mo, 17),
                (Ju, 18),
            ],
            Self::Shatabdika => &[
                (Su, 5),
                (Mo, 5),
                (Ve, 10),
                (Me, 10),
                (Ju, 20),
                (Ma, 20),
                (Sa, 30),
            ],
            Self::Chaturashiti => &[
                (Su, 12),
                (Mo, 12),
                (Ma, 12),
                (Me, 12),
                (Ju, 12),
                (Ve, 12),
                (Sa, 12),
            ],
            Self::Dwisaptati => &[
                (Su, 9),
                (Mo, 9),
                (Ma, 9),
                (Me, 9),
                (Ju, 9),
                (Ve, 9),
                (Sa, 9),
                (Ra, 9),
            ],
            Self::Shashtihayani => &[
                (Ju, 10),
                (Su, 10),
                (Ma, 10),
                (Mo, 6),
                (Me, 6),
                (Ve, 6),
                (Sa, 6),
                (Ra, 6),
            ],
            Self::ShatTrimsha => &[
                (Mo, 1),
                (Su, 2),
                (Ju, 3),
                (Ma, 4),
                (Me, 5),
                (Sa, 6),
                (Ve, 7),
                (Ra, 8),
            ],
        }
    }

    /// Index of the birth lord in the cycle and the fraction of its Mahadasha
    /// already elapsed at birth, for a Moon longitude in `0..360`.
    fn birth_position(self, moon: f64) -> (usize, f64) {
        // Seed nakshatra (1..=27) and whether counting runs from the Moon to it.
        let (seed, to_seed) = match self {
            Self::Shodashottari => (8, false),
            Self::Dwadashottari => (27, true),
            Self::Panchottari => (17, false),
            Self::Shatabdika => (27, false),
            Self::Chaturashiti => (15, false),
            Self::Dwisaptati => (19, false),
            Self::ShatTrimsha => (22, false),
            Self::Shashtihayani => return shashtihayani_position(moon),
        };
        let position = moon / NAKSHATRA_SPAN;
        let nakshatra = position.floor() as i32 + 1;
        let count = if to_seed {
            seed - nakshatra
        } else {
            nakshatra - seed
        };
        (
            count.rem_euclid(27) as usize % self.cycle().len(),
            position - position.floor(),
        )
    }
}

/// Shashtihayani counts 28 nakshatras; a lord's years are shared equally by the
/// nakshatras of its block.
fn shashtihayani_position(moon: f64) -> (usize, f64) {
    let (nakshatra, fraction) = nakshatra_of_28(moon);
    let mut first = 0;
    for (lord, size) in SHASHTIHAYANI_BLOCKS.into_iter().enumerate() {
        if nakshatra < first + size {
            return (lord, ((nakshatra - first) as f64 + fraction) / size as f64);
        }
        first += size;
    }
    (0, 0.0)
}

/// Index (0..28, Abhijit is 21) of the nakshatra holding `moon` and the fraction
/// of it already traversed.
fn nakshatra_of_28(moon: f64) -> (usize, f64) {
    let uttarashadha_start = 20.0 * NAKSHATRA_SPAN;
    let shravana_end = 22.0 * NAKSHATRA_SPAN;
    let (index, start, end) = if moon < uttarashadha_start || moon >= shravana_end {
        let position = moon / NAKSHATRA_SPAN;
        let index = position.floor() as usize + usize::from(moon >= shravana_end);
        return (index, position - position.floor());
    } else if moon < ABHIJIT_START {
        (20, uttarashadha_start, ABHIJIT_START)
    } else if moon < SHRAVANA_START {
        (21, ABHIJIT_START, SHRAVANA_START)
    } else {
        (22, SHRAVANA_START, shravana_end)
    };
    (index, (moon - start) / (end - start))
}

struct Timeline {
    system: ConditionalDashaSystem,
    birth: DateTime<Utc>,
    year_seconds: f64,
    max_level: u8,
}

impl Timeline {
    fn seconds(&self, years: f64) -> i64 {
        (years * self.year_seconds) as i64
    }

    fn at(&self, years: f64) -> DateTime<Utc> {
        self.birth + Duration::seconds(self.seconds(years))
    }

    /// The period of the `lord`-th entry of the cycle spanning `start..end`
    /// (years from birth), clipped at birth, with its sub-periods. `None` if it
    /// ends at or before birth.
    fn period(&self, lord: usize, start: f64, end: f64, level: u8) -> Option<DashaPeriod> {
        if self.seconds(end) <= 0 {
            return None;
        }
        let cycle = self.system.cycle();
        let mut sub_periods = Vec::new();
        if level < self.max_level {
            let total = f64::from(self.system.total_years());
            let length = end - start;
            let mut from = start;
            let mut elapsed = 0;
            for step in 0..cycle.len() {
                let sub_lord = (lord + step) % cycle.len();
                elapsed += cycle[sub_lord].1;
                let to = if step + 1 == cycle.len() {
                    end
                } else {
                    start + length * f64::from(elapsed) / total
                };
                sub_periods.extend(self.period(sub_lord, from, to, level + 1));
                from = to;
            }
        }
        let clipped = start.max(0.0);
        Some(DashaPeriod {
            planet: cycle[lord].0,
            start_date: self.at(clipped),
            end_date: self.at(end),
            duration_years: end - clipped,
            level,
            name: None,
            interpretation: None,
            is_favorable: None,
            sub_periods,
        })
    }
}
