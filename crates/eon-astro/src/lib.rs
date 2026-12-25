//! eon-astro: High-precision pure-Rust astronomical calculation engine.
//!
//! Built on `xalen-ephem` (Apache-2.0): VSOP87 planetary theory, ELP2000
//! lunar theory, IAU 2006 precession / IAU 2000B nutation, in 100% Rust with
//! no C/FFI toolchain, data files or network access.
//!
//! Public APIs keep Swiss Ephemeris numbering (planet IDs, flag bits,
//! house-system letters, sidereal modes) so callers are unaffected.

mod ayanamsa;
mod cheb;
mod eclipse;
mod ephemeris;
mod frame;
mod lunar;
mod nutation;
mod pluto_long;
mod riseset;
mod scan;
mod search;
mod solar_terms;
mod vsop87a;

pub use ayanamsa::Ayanamsa;
pub use eclipse::{find_eclipses, Eclipse, EclipseType, LunarContactTimes};
pub use riseset::*;
pub use scan::{
    body_coverage, find_longitude_crossings, scan_profile, series_ids, LongitudeCrossing,
    ScanProfile,
};

use chrono::{DateTime, Datelike, Timelike, Utc};

/// Astronomical calculation errors
#[derive(Debug, thiserror::Error, serde::Serialize, Clone, PartialEq, Eq)]
#[serde(tag = "type", content = "message")]
pub enum AstroError {
    #[error("Mutex lock poisoned")]
    LockPoisoned,

    #[error("Ephemeris error: {0}")]
    FfiError(String),

    #[error("Failed to calculate houses")]
    HouseCalculationError,

    #[error(
        "Invalid geographic coordinates: latitude must be [-90, 90] and longitude [-180, 180]"
    )]
    InvalidCoordinates,

    /// At latitude ±90 the horizon coincides with the equator, so no point of
    /// the ecliptic rises.
    #[error("The Ascendant and houses are undefined at the geographic poles (latitude ±90)")]
    UndefinedAscendant,

    #[error("Invalid house system code: {0}")]
    InvalidHouseSystem(i32),

    /// A search argument is unusable: a non-finite angle, or a time that
    /// leaves the supported range.
    #[error("Invalid search input: {0}")]
    InvalidInput(String),

    /// An event search found no instant meeting its documented tolerance
    /// within its iteration and scan budget.
    #[error("Search did not converge: {0}")]
    NoConvergence(String),
}

/// Julian Day (UT) for a proleptic Gregorian calendar date and fractional hour.
///
/// Meeus, *Astronomical Algorithms*, ch. 7 (same convention as Swiss
/// Ephemeris `swe_julday` with `SE_GREG_CAL`).
fn julian_day_gregorian(year: i32, month: i32, day: i32, hour: f64) -> f64 {
    let (y, m) = if month <= 2 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let a = y.div_euclid(100);
    let b = 2 - a + a.div_euclid(4);
    (365.25 * (f64::from(y) + 4716.0)).floor()
        + (30.6001 * f64::from(m + 1)).floor()
        + f64::from(day)
        + f64::from(b)
        - 1524.5
        + hour / 24.0
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AstroEngine;

impl AstroEngine {
    pub fn new() -> Self {
        Self
    }

    /// Convert Chrono DateTime to Julian Day.
    fn to_julian_day(self, dt: DateTime<Utc>) -> f64 {
        let year = dt.year();
        let month = dt.month() as i32;
        let day = dt.day() as i32;
        let hour = dt.hour() as f64
            + (dt.minute() as f64 / 60.0)
            + (dt.second() as f64 / 3600.0)
            + (dt.timestamp_subsec_nanos() as f64 / 3_600_000_000_000.0);

        julian_day_gregorian(year, month, day, hour)
    }

    /// Calculate tropical longitude of the Sun at a given datetime.
    pub fn get_sun_longitude(&self, datetime: DateTime<Utc>) -> Result<f64, AstroError> {
        self.sun_longitude_memo(datetime)
    }

    /// Calculate the 24 solar term index (0~23) for a given datetime.
    /// 0: Lichun, 1: Yushui, 2: Jingzhe ... 23: Dahan
    pub fn get_solar_term_index(&self, datetime: DateTime<Utc>) -> Result<u8, AstroError> {
        let sun_long = self.get_sun_longitude(datetime)?;

        // Align Lichun (315 degrees) to index 0
        let adjusted = (sun_long - 315.0 + 360.0) % 360.0;

        // Solar term changes every 15 degrees (24 terms total)
        let index = (adjusted / 15.0).floor() as u8;
        Ok(index % 24)
    }

    /// First instant of solar term `term_idx` (0 Lichun, 1 Yushui … 23 Dahan;
    /// reduced modulo 24) at or after `birth_time`.
    ///
    /// - **Tolerance:** term instants are solved with a secant method. The
    ///   method must reach a step under 0.05 s with a solar residual of at
    ///   most 2.2e-5°. The instant is then rounded to the nearest whole
    ///   second, so it is within 1 s of the exact crossing.
    /// - **Direction:** at or after `birth_time`, with one allowance. A term
    ///   instant up to 2 s before `birth_time` counts as happening at
    ///   `birth_time`, and `birth_time` is returned. A query on the instant
    ///   therefore never skips a year.
    /// - **Determinism:** instants are memoized per (cycle year, term) and
    ///   solved from a fixed seed, so they do not depend on query order.
    ///   Repeated queries for the same term are lookups.
    /// - **Failure:**
    ///   - A year outside the ephemeris gives its error.
    ///   - [`AstroError::NoConvergence`] if the solver does not converge.
    ///   - Also [`AstroError::NoConvergence`] if it lands more than 8 days
    ///     from the calendar seed, since that would break the at-or-after
    ///     guarantee.
    pub fn find_solar_term_time(
        &self,
        birth_time: DateTime<Utc>,
        term_idx: u8, // 0: Lichun, 1: Yushui ... 23: Dahan
    ) -> Result<DateTime<Utc>, AstroError> {
        self.next_term_instant(birth_time, term_idx % 24)
    }

    /// Last instant of solar term `term_idx` at or before `reference_time`.
    ///
    /// The tolerance, determinism and failure contract is that of
    /// [`Self::find_solar_term_time`]. The allowance is mirrored: a term
    /// instant up to 2 s after `reference_time` returns `reference_time`.
    pub fn find_previous_solar_term_time(
        &self,
        reference_time: DateTime<Utc>,
        term_idx: u8, // 0: Lichun, 1: Yushui ... 23: Dahan
    ) -> Result<DateTime<Utc>, AstroError> {
        self.previous_term_instant(reference_time, term_idx % 24)
    }

    /// Calculate detailed planet/moon/node data (longitude, speed).
    pub fn get_planet_full(
        &self,
        datetime: DateTime<Utc>,
        planet_id: i32,
        flag: i32,
    ) -> Result<(f64, f64), AstroError> {
        let julian_day = self.to_julian_day(datetime);
        ephemeris::planet_full(julian_day, planet_id, flag)
    }

    /// Several bodies at one instant: per-body results in `planet_ids` order,
    /// each identical to [`Self::get_planet_full`] for that body (an
    /// unavailable body yields its own error without affecting the others).
    ///
    /// The instant is converted once. Epoch-dependent terms (Earth, precession,
    /// nutation) are shared through a per-thread cache bounded at three TT
    /// epochs, the instant and its ±0.5 day speed samples, so asking for
    /// bodies one by one at the same instant shares the same work; this entry
    /// point only removes the per-call conversion and dispatch.
    pub fn get_planets_full(
        &self,
        datetime: DateTime<Utc>,
        planet_ids: &[i32],
        flag: i32,
    ) -> Vec<Result<(f64, f64), AstroError>> {
        let julian_day = self.to_julian_day(datetime);
        planet_ids
            .iter()
            .map(|&id| ephemeris::planet_full(julian_day, id, flag))
            .collect()
    }

    /// Calculate position of planet, moon, or node (for Vedic/Western astrology).
    pub fn get_planet_position(
        &self,
        datetime: DateTime<Utc>,
        planet_id: i32,
        flag: i32,
    ) -> Result<f64, AstroError> {
        self.get_planet_full(datetime, planet_id, flag)
            .map(|(long, _)| long)
    }

    /// Calculate equatorial coordinates (RA, Declination).
    pub fn get_planet_equatorial(
        &self,
        datetime: DateTime<Utc>,
        planet_id: i32,
    ) -> Result<(f64, f64), AstroError> {
        let julian_day = self.to_julian_day(datetime);
        ephemeris::planet_equatorial(julian_day, planet_id)
    }

    /// Calculate both ecliptic `(longitude, speed)` and equatorial `(RA, Declination)`
    /// in a single ephemeris pass.
    pub fn get_planet_full_and_equatorial(
        &self,
        datetime: DateTime<Utc>,
        planet_id: i32,
        flag: i32,
    ) -> Result<(f64, f64, f64, f64), AstroError> {
        let julian_day = self.to_julian_day(datetime);
        ephemeris::planet_full_and_equatorial(julian_day, planet_id, flag)
    }

    /// Calculate houses (1~12) and ASC/MC at a given datetime and coordinates.
    pub fn get_houses(
        &self,
        datetime: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
        house_system: i32, // 'P' as char as i32, etc.
    ) -> Result<(Vec<f64>, [f64; 10]), AstroError> {
        if !latitude.is_finite()
            || !longitude.is_finite()
            || !(-90.0..=90.0).contains(&latitude)
            || !(-180.0..=180.0).contains(&longitude)
        {
            return Err(AstroError::InvalidCoordinates);
        }
        if latitude.abs() == 90.0 {
            return Err(AstroError::UndefinedAscendant);
        }
        if !(0..=u8::MAX as i32).contains(&house_system) {
            return Err(AstroError::InvalidHouseSystem(house_system));
        }

        let hsys = house_system as u8;
        let julian_day = self.to_julian_day(datetime);
        ephemeris::houses(julian_day, latitude, longitude, hsys)
    }

    /// Calculate Ayanamsa value at a given datetime (default: Lahiri).
    ///
    /// Returns `0.0` if the calculation fails; use
    /// [`Self::try_get_ayanamsa_ut_for_mode`] to tell failure from a value.
    pub fn get_ayanamsa_ut(&self, datetime: DateTime<Utc>) -> f64 {
        self.get_ayanamsa_ut_for_mode(datetime, 1, 0.0, 0.0)
    }

    /// Sidereal mode configuration (in stateless engine, get_ayanamsa_ut_for_mode is recommended).
    pub fn set_sidereal_mode(&self, _method_id: i32, _t0: f64, _ayan_t0: f64) {}

    /// Ayanamsa in degrees for a Swiss Ephemeris sidereal mode (`SE_SIDM_*`),
    /// or an error for an unsupported mode (including the user-defined mode
    /// 255) or a non-finite result.
    pub fn try_get_ayanamsa_ut_for_mode(
        &self,
        datetime: DateTime<Utc>,
        method_id: i32,
    ) -> Result<f64, AstroError> {
        ephemeris::try_ayanamsa(self.to_julian_day(datetime), method_id)
    }

    /// Set a sidereal mode and read its ayanamsa statelessly (thread-safe, zero locks).
    ///
    /// An unsupported mode yields `0.0` (Swiss Ephemeris compatibility), which
    /// cannot be told apart from a real value; prefer
    /// [`Self::try_get_ayanamsa_ut_for_mode`].
    pub fn get_ayanamsa_ut_for_mode(
        &self,
        datetime: DateTime<Utc>,
        method_id: i32,
        t0: f64,
        ayan_t0: f64,
    ) -> f64 {
        let julian_day = self.to_julian_day(datetime);
        ephemeris::ayanamsa(julian_day, method_id, t0, ayan_t0)
    }
}

#[cfg(test)]
mod tests {
    use super::{AstroEngine, AstroError};
    use chrono::{TimeZone, Utc};
    use std::thread;

    #[test]
    fn strict_ayanamsa_reports_failures() {
        let e = AstroEngine::new();
        let t = Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap();
        for mode in [0, 1, 3, 5] {
            let strict = e.try_get_ayanamsa_ut_for_mode(t, mode).unwrap();
            assert_eq!(
                strict.to_bits(),
                e.get_ayanamsa_ut_for_mode(t, mode, 0.0, 0.0).to_bits()
            );
            assert!((20.0..30.0).contains(&strict), "mode {mode}: {strict}");
        }
        // Unknown and user-defined modes: an error, where the lenient API says 0.0.
        for mode in [-1, 255, 9999] {
            assert!(e.try_get_ayanamsa_ut_for_mode(t, mode).is_err(), "{mode}");
            assert_eq!(e.get_ayanamsa_ut_for_mode(t, mode, 0.0, 0.0), 0.0);
        }
        // Works across the whole ephemeris range.
        let ancient = Utc.with_ymd_and_hms(-2999, 6, 15, 0, 0, 0).unwrap();
        assert!(e.try_get_ayanamsa_ut_for_mode(ancient, 1).is_ok());
    }

    /// Every body id the engine knows of, including unavailable ones.
    const ALL_IDS: [i32; 23] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, -1,
    ];

    fn batch_instants() -> Vec<chrono::DateTime<Utc>> {
        [
            (1985, 6, 1, 3),
            (1999, 12, 31, 23),
            (2024, 2, 4, 8),
            (1890, 1, 1, 0),
            (-500, 3, 21, 12),
            (-2999, 6, 15, 6),
            (4500, 9, 9, 9),
        ]
        .iter()
        .map(|&(y, m, d, h)| Utc.with_ymd_and_hms(y, m, d, h, 17, 31).unwrap())
        .collect()
    }

    fn bits(r: &Result<(f64, f64), AstroError>) -> Result<(u64, u64), AstroError> {
        r.clone().map(|(a, b)| (a.to_bits(), b.to_bits()))
    }

    #[test]
    fn batch_matches_scalar_calls_body_by_body() {
        let e = AstroEngine::new();
        for t in batch_instants() {
            for flag in [0, 256, 4 | 256, 2, 8] {
                let batch = e.get_planets_full(t, &ALL_IDS, flag);
                assert_eq!(batch.len(), ALL_IDS.len());
                for (&id, got) in ALL_IDS.iter().zip(&batch) {
                    let scalar = e.get_planet_full(t, id, flag);
                    assert_eq!(bits(got), bits(&scalar), "{t} id {id} flag {flag}");
                }
            }
        }
    }

    #[test]
    fn batch_results_do_not_depend_on_order_or_thread() {
        let e = AstroEngine::new();
        let t = Utc.with_ymd_and_hms(1985, 6, 1, 3, 17, 31).unwrap();
        let forward: Vec<_> = e
            .get_planets_full(t, &ALL_IDS, 256)
            .iter()
            .map(bits)
            .collect();
        let mut reversed_ids = ALL_IDS;
        reversed_ids.reverse();
        let mut reversed: Vec<_> = e
            .get_planets_full(t, &reversed_ids, 256)
            .iter()
            .map(bits)
            .collect();
        reversed.reverse();
        assert_eq!(forward, reversed);

        let handles: Vec<_> = (0..4)
            .map(|k| {
                thread::spawn(move || {
                    let e = AstroEngine::new();
                    // Interleave other instants so each thread's cache churns differently.
                    for d in 0..k * 3 {
                        let _ = e.get_planet_full(t + chrono::Duration::days(d + 1), 4, 256);
                    }
                    e.get_planets_full(t, &ALL_IDS, 256)
                        .iter()
                        .map(bits)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap(), forward);
        }
    }

    #[test]
    fn shared_frame_cache_stays_bounded() {
        let e = AstroEngine::new();
        let t = Utc.with_ymd_and_hms(1985, 6, 1, 3, 0, 0).unwrap();
        for d in 0..500 {
            let _ = e.get_planets_full(t + chrono::Duration::hours(d), &[0, 3, 6], 256);
            assert!(crate::frame::cached_frames() <= crate::frame::CACHED_FRAMES);
        }
        assert_eq!(crate::frame::cached_frames(), crate::frame::CACHED_FRAMES);
    }

    /// Smallest absolute angular difference in arcminutes.
    fn arcmin(a: f64, b: f64) -> f64 {
        ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() * 60.0
    }

    #[test]
    fn julian_day_matches_reference_epochs() {
        // Meeus, Astronomical Algorithms, examples 7.a / 7.b and J2000.0.
        assert_eq!(super::julian_day_gregorian(2000, 1, 1, 12.0), 2_451_545.0);
        assert_eq!(
            super::julian_day_gregorian(1957, 10, 4, 19.26),
            2_436_116.302_5
        );
        assert_eq!(super::julian_day_gregorian(1600, 1, 1, 0.0), 2_305_447.5);
        assert_eq!(super::julian_day_gregorian(1988, 6, 19, 12.0), 2_447_332.0);
    }

    #[test]
    fn sidereal_mode_and_ayanamsa_are_atomic_across_threads() {
        let time = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
        let expected_lahiri = AstroEngine::new().get_ayanamsa_ut_for_mode(time, 1, 0.0, 0.0);
        let expected_raman = AstroEngine::new().get_ayanamsa_ut_for_mode(time, 3, 0.0, 0.0);
        assert!((expected_lahiri - expected_raman).abs() > 1e-3);

        let handles = (0..16)
            .map(|i| {
                thread::spawn(move || {
                    let engine = AstroEngine::new();
                    let method = if i % 2 == 0 { 1 } else { 3 };
                    let actual = engine.get_ayanamsa_ut_for_mode(time, method, 0.0, 0.0);
                    let expected = if method == 1 {
                        expected_lahiri
                    } else {
                        expected_raman
                    };
                    assert!((actual - expected).abs() < 1e-12);
                })
            })
            .collect::<Vec<_>>();

        for handle in handles {
            handle.join().unwrap();
        }
    }

    #[test]
    fn houses_reject_non_finite_or_out_of_range_coordinates() {
        let engine = AstroEngine::new();
        let time = Utc.with_ymd_and_hms(2024, 4, 15, 12, 0, 0).unwrap();

        for (lat, lon) in [
            (90.0001, 0.0),
            (-90.0001, 0.0),
            (0.0, 180.0001),
            (0.0, f64::NAN),
        ] {
            assert_eq!(
                engine.get_houses(time, lat, lon, b'W' as i32),
                Err(AstroError::InvalidCoordinates)
            );
        }

        // At a pole the horizon is the equator of date: nothing rises.
        for lat in [90.0, -90.0] {
            assert_eq!(
                engine.get_houses(time, lat, 0.0, b'W' as i32),
                Err(AstroError::UndefinedAscendant)
            );
        }
        assert!(engine.get_houses(time, 89.9, 180.0, b'W' as i32).is_ok());
        assert!(engine.get_houses(time, 0.0, 0.0, b'V' as i32).is_ok());
        assert_eq!(
            engine.get_houses(time, 0.0, 0.0, b'Z' as i32),
            Err(AstroError::InvalidHouseSystem(b'Z' as i32))
        );
    }

    #[test]
    fn finds_next_solar_rasi_entry() {
        let engine = AstroEngine::new();
        let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let entry = engine.find_next_planet_sign_entry(start, 0).unwrap();

        assert!(entry >= Utc.with_ymd_and_hms(2024, 1, 19, 0, 0, 0).unwrap());
        assert!(entry <= Utc.with_ymd_and_hms(2024, 1, 22, 0, 0, 0).unwrap());
        let before = engine
            .get_planet_position(entry - chrono::Duration::seconds(2), 0, 256)
            .unwrap();
        let after = engine
            .get_planet_position(entry + chrono::Duration::seconds(2), 0, 256)
            .unwrap();
        assert_ne!((before / 30.0).floor(), (after / 30.0).floor());
    }

    #[test]
    fn finds_next_lunar_rasi_entry() {
        let engine = AstroEngine::new();
        let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let entry = engine.find_next_planet_sign_entry(start, 1).unwrap();

        assert!(entry > start);
        assert!(entry <= start + chrono::Duration::days(4));
        let before = engine
            .get_planet_position(entry - chrono::Duration::seconds(2), 1, 256)
            .unwrap();
        let after = engine
            .get_planet_position(entry + chrono::Duration::seconds(2), 1, 256)
            .unwrap();
        assert_ne!((before / 30.0).floor(), (after / 30.0).floor());
    }

    #[test]
    fn finds_previous_solar_rasi_entry() {
        let engine = AstroEngine::new();
        let end = Utc.with_ymd_and_hms(2024, 2, 1, 0, 0, 0).unwrap();
        let entry = engine.find_previous_planet_sign_entry(end, 0).unwrap();

        assert!(entry >= Utc.with_ymd_and_hms(2024, 1, 19, 0, 0, 0).unwrap());
        assert!(entry <= Utc.with_ymd_and_hms(2024, 1, 22, 0, 0, 0).unwrap());
        assert!(entry < end);
    }

    #[test]
    fn finds_previous_sidereal_solar_rasi_entry() {
        let engine = AstroEngine::new();
        let end = Utc.with_ymd_and_hms(2024, 3, 1, 0, 0, 0).unwrap();
        let entry = engine
            .find_previous_planet_sidereal_sign_entry(end, 0, 24.0)
            .unwrap();

        assert!(entry >= Utc.with_ymd_and_hms(2024, 2, 12, 0, 0, 0).unwrap());
        assert!(entry <= Utc.with_ymd_and_hms(2024, 2, 16, 0, 0, 0).unwrap());
    }

    #[test]
    fn rejects_non_finite_sidereal_ayanamsa() {
        let engine = AstroEngine::new();
        let time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        for ayanamsa in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(engine
                .find_previous_planet_sidereal_sign_entry(time, 0, ayanamsa)
                .is_err());
        }
    }

    #[test]
    fn finds_previous_sidereal_saturn_rasi_entry() {
        let engine = AstroEngine::new();
        let end = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let entry = engine
            .find_previous_planet_sidereal_sign_entry(end, 6, 24.0)
            .unwrap();

        assert!(entry >= Utc.with_ymd_and_hms(2023, 1, 15, 0, 0, 0).unwrap());
        assert!(entry <= Utc.with_ymd_and_hms(2023, 1, 20, 0, 0, 0).unwrap());
    }

    /// The crossing is a property of the sky, not of where the search began.
    #[test]
    fn sign_entry_does_not_depend_on_the_search_start() {
        use chrono::Duration;
        let engine = AstroEngine::new();
        let end = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let starts = [
            Duration::zero(),
            Duration::milliseconds(1),
            Duration::milliseconds(777),
            Duration::seconds(3_600 * 5 + 13),
        ];
        for planet in [0, 1, 6] {
            let previous = |d| {
                engine
                    .find_previous_planet_sidereal_sign_entry(end + d, planet, 24.0)
                    .unwrap()
            };
            let next = |d| engine.find_next_planet_sign_entry(end + d, planet).unwrap();
            for offset in starts {
                assert_eq!(
                    previous(offset),
                    previous(Duration::zero()),
                    "{planet} {offset}"
                );
                assert_eq!(next(offset), next(Duration::zero()), "{planet} {offset}");
            }
        }
    }

    /// Reference: Swiss Ephemeris 2.10.3 (Moshier). VSOP87 agrees with it to
    /// ~0.2-0.6" in solar longitude; over 1600-2099 solar-term instants were
    /// measured within 16 s of Swiss Ephemeris.
    #[test]
    fn solar_term_crossings_match_swiss_ephemeris_reference() {
        let engine = AstroEngine::new();
        let year_start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let expected = [
            Utc.with_ymd_and_hms(2024, 2, 4, 8, 27, 8).unwrap(),
            Utc.with_ymd_and_hms(2024, 5, 5, 0, 10, 4).unwrap(),
            Utc.with_ymd_and_hms(2024, 8, 7, 0, 9, 15).unwrap(),
            Utc.with_ymd_and_hms(2024, 11, 6, 22, 20, 5).unwrap(),
        ];

        for (term_idx, expected_time) in [0u8, 6, 12, 18].into_iter().zip(expected) {
            let actual = engine.find_solar_term_time(year_start, term_idx).unwrap();
            assert!(
                (actual - expected_time).num_seconds().abs() <= 20,
                "term {term_idx} differs by {} seconds",
                (actual - expected_time).num_seconds()
            );
        }
    }

    /// Reference: JPL Horizons, apparent geocentric ecliptic longitude of date
    /// (QUANTITIES=31), UT 1990-05-15 10:00.
    #[test]
    fn pluto_and_chiron_match_jpl_horizons() {
        let engine = AstroEngine::new();
        let time = Utc.with_ymd_and_hms(1990, 5, 15, 10, 0, 0).unwrap();
        for (id, jpl, tolerance_arcmin) in [(9, 226.169_696_4, 0.1), (15, 103.205_753_7, 2.0)] {
            let (lon, _) = engine.get_planet_full(time, id, 256).unwrap();
            let diff = arcmin(lon, jpl);
            assert!(
                diff <= tolerance_arcmin,
                "body {id}: {lon} vs {jpl} ({diff:.2}')"
            );
        }
    }

    /// A flag that would change the frame or centre must not be dropped: the
    /// caller would take an apparent geocentric value for the one asked for.
    #[test]
    fn frame_and_center_flags_are_rejected_not_ignored() {
        let engine = AstroEngine::new();
        let at = Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap();
        // J2000, NONUT, NOGDEFL, NOABERR, XYZ, RADIANS, BARYCTR, TOPOCTR
        for flag in [32, 64, 512, 1024, 4096, 8192, 16384, 32768] {
            assert!(engine.get_planet_full(at, 0, flag | 256).is_err(), "{flag}");
        }
        for flag in [0, 2, 4, 256] {
            assert!(engine.get_planet_full(at, 0, flag).is_ok(), "{flag}");
        }
    }

    /// Chiron's element table only covers 1950-2050: outside it the engine
    /// must fail rather than return an extrapolated position. Pluto leaves its
    /// 1885-2099 series for the DE441 table instead.
    #[test]
    fn chiron_fails_outside_its_range_and_pluto_does_not() {
        let engine = AstroEngine::new();
        let at = |y| Utc.with_ymd_and_hms(y, 6, 1, 0, 0, 0).unwrap();

        for year in [1884, 1885, 2099, 2100] {
            assert!(engine.get_planet_full(at(year), 9, 256).is_ok(), "{year}");
        }

        assert!(engine.get_planet_full(at(1949), 15, 256).is_err());
        assert!(engine.get_planet_full(at(1950), 15, 256).is_ok());
        assert!(engine.get_planet_full(at(2049), 15, 256).is_ok());
        assert!(engine.get_planet_full(at(2051), 15, 256).is_err());
    }

    /// Before VSOP87's nominal window (2001 BCE) the same theory is extended
    /// to 3100 BCE. Reference: JPL Horizons DE441, apparent geocentric
    /// ecliptic longitude of date (quantity 31), UT epochs.
    #[test]
    fn ancient_positions_match_jpl() {
        let engine = AstroEngine::new();
        // JD (UT) -> Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune
        let cases: [(f64, [f64; 9]); 3] = [
            // -2499-06-15 (proleptic Gregorian) = 2500 BCE
            (
                808_119.0,
                [
                    81.4814432,
                    145.2400135,
                    97.3301261,
                    119.6057323,
                    154.0777222,
                    203.2192036,
                    87.9253287,
                    49.3927718,
                    131.0106802,
                ],
            ),
            // -2999-06-15 = 3000 BCE
            (
                625_863.0,
                [
                    81.4633484,
                    237.2966079,
                    66.1695361,
                    103.2291168,
                    83.9764452,
                    172.0145605,
                    100.2262325,
                    65.6581236,
                    114.4360598,
                ],
            ),
            // -3100-06-15 = 3101 BCE
            (
                588_974.0,
                [
                    81.9441665,
                    164.5691197,
                    108.9075996,
                    77.5279458,
                    148.9861445,
                    15.2092814,
                    295.0518347,
                    351.3042465,
                    251.4764672,
                ],
            ),
        ];
        for (jd, jpl) in cases {
            let secs = ((jd - 2_440_587.5) * 86_400.0).round() as i64;
            let time = Utc.timestamp_opt(secs, 0).unwrap();
            for (id, want) in jpl.iter().enumerate() {
                let lon = engine.get_planet_position(time, id as i32, 0).unwrap();
                let diff = ((lon - want + 540.0).rem_euclid(360.0) - 180.0).abs();
                // Planets measured within 0.07°, the Moon within 0.16° (ΔT model spread).
                let tolerance = if id == 1 { 0.25 } else { 0.1 };
                assert!(
                    diff <= tolerance,
                    "JD {jd} body {id}: {lon} vs {want} ({diff:.3}°)"
                );
            }
        }
    }

    /// Before 3100 BCE and after about 6000 CE there is no ephemeris, for
    /// Pluto as for the other planets.
    #[test]
    fn ancient_window_has_hard_edges() {
        let engine = AstroEngine::new();
        let at = |y| Utc.with_ymd_and_hms(y, 6, 1, 0, 0, 0).unwrap();
        assert!(engine.get_planet_full(at(-3099), 0, 256).is_ok());
        assert!(engine.get_planet_full(at(-3101), 0, 256).is_err());
        assert!(engine.get_planet_full(at(-2999), 9, 256).is_ok());
        assert!(engine.get_planet_full(at(-3099), 9, 256).is_ok());
        assert!(engine.get_planet_full(at(-3101), 9, 0).is_err());
        assert!(engine.get_planet_full(at(5999), 9, 256).is_ok());
        assert!(engine.get_planet_full(at(6001), 9, 0).is_err());
        assert!(engine.get_planet_full(at(-2999), 15, 256).is_err());
        // The lunar nodes are served too (Vedic Rahu/Ketu, Western True Node).
        assert!(engine.get_planet_full(at(-2999), 10, 256).is_ok());
        assert!(engine.get_planet_full(at(-2999), 11, 256).is_ok());
        // Houses only need sidereal time and obliquity.
        assert!(engine
            .get_houses(at(-2999), 30.0, 31.2, b'P' as i32)
            .is_ok());
    }

    /// The UT instant of a Julian Day, to the millisecond.
    fn at_jd(jd_ut: f64) -> chrono::DateTime<Utc> {
        let millis = ((jd_ut - 2_440_587.5) * 86_400_000.0).round() as i64;
        Utc.timestamp_millis_opt(millis).unwrap()
    }

    /// Reference: JPL Horizons, apparent geocentric ecliptic longitude of date
    /// (`COMMAND='9'`, quantity 31), UT epochs. Outside 1885-2099 Pluto comes
    /// from the DE441 table; what differs far from J2000 comes from the
    /// precession and nutation models every body shares.
    #[test]
    fn pluto_outside_the_series_window_matches_jpl_horizons() {
        let engine = AstroEngine::new();
        for (jd_ut, jpl) in [
            (625_863.0, 53.501_186_3),
            (1_355_876.5, 129.012_652_6),
            (1_721_425.5, 177.508_882_4),
            (2_086_302.5, 215.880_821_4),
            (2_305_599.5, 23.784_804_4),
            (2_369_916.208_333_333_5, 297.556_723_2),
            (2_407_850.562_5, 56.829_738_8),
            (2_409_328.5, 60.921_671_6),
            (2_488_220.5, 34.640_320_3),
            (2_506_331.5, 80.800_140_7),
            (2_816_787.5, 281.254_560_2),
            (3_547_272.5, 332.371_940_2),
        ] {
            for flag in [0, 256] {
                let (lon, _) = engine.get_planet_full(at_jd(jd_ut), 9, flag).unwrap();
                // 30" (0.0083°).
                let diff = arcmin(lon, jpl);
                assert!(diff <= 0.5, "JD {jd_ut}: {lon} vs {jpl} ({diff:.2}')");
            }
        }
    }

    /// Where the Meeus series and the DE441 table meet (1885.0 plus the light
    /// time, and 2100.0) the step is a few arcseconds and no speed sample
    /// straddles the two sources.
    #[test]
    fn pluto_sources_meet_without_a_jump() {
        let engine = AstroEngine::new();
        for (before, after) in [(2_409_541.50, 2_409_541.55), (2_488_069.95, 2_488_070.05)] {
            let (a, speed_a) = engine.get_planet_full(at_jd(before), 9, 256).unwrap();
            let (b, speed_b) = engine.get_planet_full(at_jd(after), 9, 256).unwrap();
            let motion = 0.5 * (speed_a + speed_b) * (after - before);
            let step = ((b - a + 180.0).rem_euclid(360.0) - 180.0 - motion).abs() * 3600.0;
            assert!(step < 5.0, "JD {before}: step of {step:.2}\"");
            assert!(
                (speed_a - speed_b).abs() < 1e-4,
                "JD {before}: speed {speed_a} then {speed_b}"
            );
        }
    }

    /// Pholus, Ceres, Pallas, Juno and Vesta have no reliable analytical
    /// ephemeris here, so they are reported unavailable instead of guessed.
    #[test]
    fn minor_asteroids_are_unavailable() {
        let engine = AstroEngine::new();
        let time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for id in 16..=20 {
            assert!(engine.get_planet_full(time, id, 256).is_err(), "body {id}");
        }
    }

    #[test]
    fn rejects_unsupported_frame_flags() {
        let engine = AstroEngine::new();
        let time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for flag in [8, 16, 2048, 65536] {
            assert!(engine.get_planet_full(time, 0, 256 | flag).is_err());
        }
        // Ephemeris-source bits only choose a source and are accepted.
        assert!(engine.get_planet_full(time, 0, 256 | 2 | 4).is_ok());
    }
}
