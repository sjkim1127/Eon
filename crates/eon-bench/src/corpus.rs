//! Fixed, deterministic input sets.
//!
//! Nothing here reads the clock, the network or the engines themselves: every
//! birth is either written out by hand or drawn from a SplitMix64 stream with a
//! fixed seed, so the same build always measures the same inputs.

use chrono::{DateTime, Duration, NaiveDate, Utc};

/// One birth: a civil local time, the offset that turns it into UTC, a place and a sex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Birth {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// Offset of the civil time from UTC, in minutes (KST = +540).
    pub offset_minutes: i32,
    pub latitude: f64,
    pub longitude: f64,
    pub female: bool,
}

impl Birth {
    /// The birth instant in UTC.
    pub fn utc(&self) -> DateTime<Utc> {
        let local = NaiveDate::from_ymd_opt(self.year, self.month, self.day)
            .and_then(|date| date.and_hms_opt(self.hour, self.minute, 0))
            .expect("corpus dates are valid");
        (local - Duration::minutes(self.offset_minutes as i64)).and_utc()
    }

    fn from_utc(utc: DateTime<Utc>, place: &Place, female: bool) -> Self {
        let local = utc.naive_utc() + Duration::minutes(place.offset_minutes as i64);
        use chrono::{Datelike, Timelike};
        Self {
            year: local.year(),
            month: local.month(),
            day: local.day(),
            hour: local.hour(),
            minute: local.minute(),
            offset_minutes: place.offset_minutes,
            latitude: place.latitude,
            longitude: place.longitude,
            female,
        }
    }
}

/// A named place with its standard-time offset.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub name: &'static str,
    pub latitude: f64,
    pub longitude: f64,
    pub offset_minutes: i32,
}

/// Places used by the generated sets. Reykjavík keeps a high-latitude
/// (but non-circumpolar) Placidus case in every run.
pub const PLACES: [Place; 8] = [
    Place {
        name: "Seoul",
        latitude: 37.5665,
        longitude: 126.978,
        offset_minutes: 540,
    },
    Place {
        name: "Mumbai",
        latitude: 19.076,
        longitude: 72.8777,
        offset_minutes: 330,
    },
    Place {
        name: "New York",
        latitude: 40.7128,
        longitude: -74.006,
        offset_minutes: -300,
    },
    Place {
        name: "London",
        latitude: 51.5074,
        longitude: -0.1278,
        offset_minutes: 0,
    },
    Place {
        name: "Sydney",
        latitude: -33.8688,
        longitude: 151.2093,
        offset_minutes: 600,
    },
    Place {
        name: "São Paulo",
        latitude: -23.5505,
        longitude: -46.6333,
        offset_minutes: -180,
    },
    Place {
        name: "Reykjavík",
        latitude: 64.1466,
        longitude: -21.9426,
        offset_minutes: 0,
    },
    Place {
        name: "Cairo",
        latitude: 30.0444,
        longitude: 31.2357,
        offset_minutes: 120,
    },
];

/// The input sets a workload can run over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputSet {
    /// Unique births spread over 1900–2100.
    Modern,
    /// Unique births spread over 3000 BCE – 1582 CE (proleptic Gregorian).
    Ancient,
    /// Hand-picked births next to calendar, solar-term, hour and sign boundaries.
    Boundary,
    /// One UTC instant seen from many coordinates (repeated-instant workload).
    SameInstant,
}

impl InputSet {
    pub const ALL: [InputSet; 4] = [
        InputSet::Modern,
        InputSet::Ancient,
        InputSet::Boundary,
        InputSet::SameInstant,
    ];

    pub fn name(self) -> &'static str {
        match self {
            InputSet::Modern => "modern",
            InputSet::Ancient => "ancient",
            InputSet::Boundary => "boundary",
            InputSet::SameInstant => "same_instant",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|set| set.name() == name)
    }

    /// The births of this set. `quick` shrinks the generated sets for smoke runs;
    /// the hand-picked boundary set is always complete.
    pub fn births(self, quick: bool) -> Vec<Birth> {
        match self {
            InputSet::Modern => {
                generated(0x4544_4f4e_0001, if quick { 48 } else { 384 }, 1900, 2100)
            }
            InputSet::Ancient => {
                generated(0x4544_4f4e_0002, if quick { 8 } else { 64 }, -2999, 1582)
            }
            InputSet::Boundary => boundary(),
            InputSet::SameInstant => same_instant(if quick { 8 } else { 32 }),
        }
    }
}

/// SplitMix64: tiny, well known and identical on every platform.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

fn generated(seed: u64, count: usize, first_year: i32, last_year: i32) -> Vec<Birth> {
    let mut rng = SplitMix64(seed);
    let span = (last_year - first_year + 1) as u64;
    (0..count)
        .map(|_| {
            let place = PLACES[rng.below(PLACES.len() as u64) as usize];
            Birth {
                year: first_year + rng.below(span) as i32,
                month: 1 + rng.below(12) as u32,
                day: 1 + rng.below(28) as u32,
                hour: rng.below(24) as u32,
                minute: rng.below(60) as u32,
                offset_minutes: place.offset_minutes,
                latitude: place.latitude,
                longitude: place.longitude,
                female: rng.below(2) == 1,
            }
        })
        .collect()
}

fn at(place: usize, y: i32, mo: u32, d: u32, h: u32, mi: u32, female: bool) -> Birth {
    let place = PLACES[place];
    Birth {
        year: y,
        month: mo,
        day: d,
        hour: h,
        minute: mi,
        offset_minutes: place.offset_minutes,
        latitude: place.latitude,
        longitude: place.longitude,
        female,
    }
}

/// Births that sit on boundaries where a tiny numeric change flips a discrete
/// answer. Instants are published values (to the minute), not computed here.
fn boundary() -> Vec<Birth> {
    const SEOUL: usize = 0;
    const NEW_YORK: usize = 2;
    const LONDON: usize = 3;
    const SYDNEY: usize = 4;
    const REYKJAVIK: usize = 6;
    vec![
        // Ipchun (start of spring, year pillar change) 2024-02-04 17:27 KST.
        at(SEOUL, 2024, 2, 4, 17, 26, false),
        at(SEOUL, 2024, 2, 4, 17, 27, true),
        at(SEOUL, 2024, 2, 4, 17, 28, false),
        // Rat hour around Seoul's longitude-corrected midnight (local mean −32 min).
        at(SEOUL, 2023, 3, 1, 23, 30, true),
        at(SEOUL, 2023, 3, 1, 23, 32, false),
        at(SEOUL, 2023, 3, 1, 23, 34, true),
        // Civil year and century rollover.
        at(SEOUL, 1999, 12, 31, 23, 59, false),
        at(SEOUL, 2000, 1, 1, 0, 0, true),
        // Leap days: a leap century, a non-leap century, an ordinary leap year.
        at(LONDON, 2000, 2, 29, 12, 0, false),
        at(LONDON, 1900, 2, 28, 12, 0, true),
        at(NEW_YORK, 2024, 2, 29, 23, 59, false),
        // Gregorian reform day (the corpus is proleptic Gregorian throughout).
        at(LONDON, 1582, 10, 15, 12, 0, true),
        // March equinox 2024-03-20 03:06 UTC: Sun crosses 0° Aries.
        at(LONDON, 2024, 3, 20, 3, 5, false),
        at(LONDON, 2024, 3, 20, 3, 7, true),
        // June solstice 2024-06-20 20:51 UTC at high latitude.
        at(REYKJAVIK, 2024, 6, 20, 20, 51, false),
        // Southern hemisphere, December solstice 2024-12-21 09:20 UTC.
        at(SYDNEY, 2024, 12, 21, 20, 20, true),
        // Edges of the supported range and of the Chiron window (1950–2050).
        at(SEOUL, -2999, 6, 15, 12, 0, false),
        at(SEOUL, 1949, 12, 31, 23, 59, true),
        at(SEOUL, 2050, 12, 31, 23, 59, false),
        at(NEW_YORK, 2100, 12, 31, 23, 59, true),
    ]
}

/// One instant, 1990-05-15 01:30 UTC, seen from a lat/lon grid.
fn same_instant(count: usize) -> Vec<Birth> {
    let utc = NaiveDate::from_ymd_opt(1990, 5, 15)
        .and_then(|date| date.and_hms_opt(1, 30, 0))
        .expect("valid instant")
        .and_utc();
    (0..count)
        .map(|i| {
            let latitude = -60.0 + 120.0 * (i % 8) as f64 / 7.0;
            let longitude = -180.0 + 360.0 * ((i * 5) % count) as f64 / count as f64 + 7.5;
            let offset_minutes = ((longitude / 15.0).round() as i32) * 60;
            let place = Place {
                name: "grid",
                latitude,
                longitude,
                offset_minutes,
            };
            Birth::from_utc(utc, &place, i % 2 == 1)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_are_stable_and_round_trip_to_utc() {
        for set in InputSet::ALL {
            let a = set.births(false);
            assert_eq!(a, set.births(false), "{} is not deterministic", set.name());
            for birth in &a {
                let _ = birth.utc();
            }
        }
        let same = InputSet::SameInstant.births(false);
        assert!(same.windows(2).all(|w| w[0].utc() == w[1].utc()));
    }
}
