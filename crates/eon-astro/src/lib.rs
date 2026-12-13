//! eon-astro: High-precision pure-Rust astronomical calculation engine.
//!
//! The ephemeris backend is selected with cargo features; both are 100% Rust
//! with no external C/FFI toolchain or data files:
//!
//! - `swisseph` (default): `swisseph-rs`, a port of Swiss Ephemeris running the
//!   Moshier analytical ephemeris. Licensed AGPL-3.0-or-later.
//! - `xalen`: `xalen-ephem`, VSOP87 / ELP2000 analytical theories. Apache-2.0.
//!
//! All public APIs keep Swiss Ephemeris numbering (planet IDs, flag bits,
//! house-system letters, sidereal modes) whichever backend is active.

#[cfg(not(any(feature = "swisseph", feature = "xalen")))]
compile_error!("eon-astro needs at least one ephemeris backend: enable `swisseph` or `xalen`");

#[cfg(feature = "swisseph")]
mod swisseph_backend;
#[cfg(feature = "xalen")]
mod xalen_backend;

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

    #[error("Invalid house system code: {0}")]
    InvalidHouseSystem(i32),
}

/// Ephemeris backend used by an [`AstroEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Swiss Ephemeris / Moshier via `swisseph-rs` (AGPL-3.0-or-later).
    #[cfg(feature = "swisseph")]
    Swisseph,
    /// VSOP87 / ELP2000 via `xalen-ephem` (Apache-2.0).
    #[cfg(feature = "xalen")]
    Xalen,
}

impl Backend {
    /// Every backend compiled into this build.
    pub const ALL: &'static [Backend] = &[
        #[cfg(feature = "swisseph")]
        Backend::Swisseph,
        #[cfg(feature = "xalen")]
        Backend::Xalen,
    ];
}

impl Default for Backend {
    /// Swiss Ephemeris when compiled in, otherwise xalen.
    fn default() -> Self {
        Self::ALL[0]
    }
}

/// Julian Day (UT) for a proleptic Gregorian calendar date and fractional hour.
///
/// Meeus, *Astronomical Algorithms*, ch. 7; identical to `swe_julday` with
/// `SE_GREG_CAL`.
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
pub struct AstroEngine {
    backend: Backend,
}

impl AstroEngine {
    /// Engine on the default backend (see [`Backend::default`]).
    pub fn new() -> Self {
        Self::default()
    }

    /// Engine on an explicit backend.
    pub fn with_backend(backend: Backend) -> Self {
        Self { backend }
    }

    /// The backend this engine computes with.
    pub fn backend(&self) -> Backend {
        self.backend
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
        self.get_planet_position(datetime, 0, 0)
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

    /// Track exact time when the Sun reaches a target tropical longitude (Root Finding).
    pub fn find_time_for_longitude(
        &self,
        start_time: DateTime<Utc>,
        target_long: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;

        let mut current_time = start_time;

        // Iterate up to 10 times for convergence
        for _ in 0..10 {
            let current_long = self.get_sun_longitude(current_time)?;

            // Calculate angular difference (-180 to +180 deg)
            let mut diff = target_long - current_long;
            while diff > 180.0 {
                diff -= 360.0;
            }
            while diff < -180.0 {
                diff += 360.0;
            }

            if diff.abs() < 0.00001 {
                // Precision within ~1 second
                break;
            }

            // The Sun moves ~0.9856 deg/day
            // Convert degree offset to seconds
            let seconds_to_move = (diff / 0.9856) * 86400.0;
            current_time += Duration::seconds(seconds_to_move as i64);
        }

        Ok(current_time)
    }

    /// Track exact time when a specific planet reaches a target tropical longitude.
    /// Uses dynamic speed to handle retrograde motion and converges via Newton's method.
    pub fn find_time_for_planet_longitude(
        &self,
        start_time: DateTime<Utc>,
        target_long: f64,
        planet_id: i32,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;

        let mut current_time = start_time;

        // Iterate up to 20 times
        for _ in 0..20 {
            let (current_long, speed) = self.get_planet_full(current_time, planet_id, 256)?;

            // Angular difference (-180 to +180 deg)
            let mut diff = target_long - current_long;
            while diff > 180.0 {
                diff -= 360.0;
            }
            while diff < -180.0 {
                diff += 360.0;
            }

            if diff.abs() < 0.00001 {
                // Converged to high precision
                break;
            }

            // Guard against division by zero if planet speed is stationary
            let mut safe_speed = speed;
            if safe_speed.abs() < 0.001 {
                safe_speed = if safe_speed >= 0.0 { 0.001 } else { -0.001 };
            }

            // Speed in deg/day converted to second adjustment
            let seconds_to_move = (diff / safe_speed) * 86400.0;

            // Clamp max single-step jump (e.g. max 30 days)
            let max_jump = 30.0 * 86400.0;
            let clamped_seconds = if seconds_to_move > max_jump {
                max_jump
            } else if seconds_to_move < -max_jump {
                -max_jump
            } else {
                seconds_to_move
            };

            current_time += Duration::seconds(clamped_seconds as i64);
        }

        Ok(current_time)
    }

    /// Find the exact start time of a given 24 Solar Term occurring AT or AFTER birth_time.
    pub fn find_solar_term_time(
        &self,
        birth_time: DateTime<Utc>,
        term_idx: u8, // 0: Lichun, 1: Yushui ... 23: Dahan
    ) -> Result<DateTime<Utc>, AstroError> {
        let target_long = (315.0 + (term_idx as f64) * 15.0) % 360.0;
        let current_long = self.get_sun_longitude(birth_time)?;

        let diff = (target_long - current_long).rem_euclid(360.0);

        use chrono::Duration;
        let approx_time = birth_time + Duration::seconds((diff * 86400.0 / 0.9856) as i64);

        self.find_time_for_longitude(approx_time, target_long)
    }

    /// Find the exact start time of a given 24 Solar Term occurring BEFORE or AT the reference time.
    pub fn find_previous_solar_term_time(
        &self,
        reference_time: DateTime<Utc>,
        term_idx: u8, // 0: Lichun, 1: Yushui ... 23: Dahan
    ) -> Result<DateTime<Utc>, AstroError> {
        let target_long = (315.0 + (term_idx as f64) * 15.0) % 360.0;
        self.find_longitude_time_backward(reference_time, target_long)
    }

    /// Calculate detailed planet/moon/node data (longitude, speed).
    pub fn get_planet_full(
        &self,
        datetime: DateTime<Utc>,
        planet_id: i32,
        flag: i32,
    ) -> Result<(f64, f64), AstroError> {
        let julian_day = self.to_julian_day(datetime);
        match self.backend {
            #[cfg(feature = "swisseph")]
            Backend::Swisseph => swisseph_backend::planet_full(julian_day, planet_id, flag),
            #[cfg(feature = "xalen")]
            Backend::Xalen => xalen_backend::planet_full(julian_day, planet_id, flag),
        }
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

    /// Finds the next rasi (30-degree sign) boundary crossed by a planet.
    /// The scan is direction-agnostic, so retrograde planets are handled too.
    pub fn find_next_planet_sign_entry(
        &self,
        start_time: DateTime<Utc>,
        planet_id: i32,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;

        let sign = |longitude: f64| (longitude.rem_euclid(360.0) / 30.0).floor() as i32;
        let mut before_time = start_time;
        let mut before_sign = sign(self.get_planet_position(before_time, planet_id, 0)?);

        for _ in 0..1100 {
            let after_time = before_time + Duration::days(1);
            let after_sign = sign(self.get_planet_position(after_time, planet_id, 0)?);
            if after_sign != before_sign {
                let mut low = before_time;
                let mut high = after_time;
                while (high - low).num_seconds() > 1 {
                    let mid = low + (high - low) / 2;
                    if sign(self.get_planet_position(mid, planet_id, 0)?) == before_sign {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
                return Ok(high);
            }
            before_time = after_time;
            before_sign = after_sign;
        }

        Err(AstroError::FfiError(
            "No planetary sign entry found within 1100 days".to_string(),
        ))
    }

    /// Finds the most recent rasi boundary crossed by a planet before the
    /// supplied time. This is useful for sign-entry-based transit readings.
    pub fn find_previous_planet_sign_entry(
        &self,
        end_time: DateTime<Utc>,
        planet_id: i32,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;

        let sign = |longitude: f64| (longitude.rem_euclid(360.0) / 30.0).floor() as i32;
        let mut after_time = end_time;
        let mut after_sign = sign(self.get_planet_position(after_time, planet_id, 0)?);

        for _ in 0..1100 {
            let before_time = after_time - Duration::days(1);
            let before_sign = sign(self.get_planet_position(before_time, planet_id, 0)?);
            if before_sign != after_sign {
                let mut low = before_time;
                let mut high = after_time;
                while (high - low).num_seconds() > 1 {
                    let mid = low + (high - low) / 2;
                    if sign(self.get_planet_position(mid, planet_id, 0)?) == after_sign {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                return Ok(high);
            }
            after_time = before_time;
            after_sign = before_sign;
        }

        Err(AstroError::FfiError(
            "No planetary sign entry found within 1100 days".to_string(),
        ))
    }

    /// Finds the most recent sidereal rasi boundary, using the supplied
    /// ayanamsa. Vedic sign-entry calculations must use this method.
    pub fn find_previous_planet_sidereal_sign_entry(
        &self,
        end_time: DateTime<Utc>,
        planet_id: i32,
        ayanamsa: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;

        if !ayanamsa.is_finite() {
            return Err(AstroError::FfiError("Non-finite ayanamsa".to_string()));
        }
        let sign =
            |longitude: f64| ((longitude - ayanamsa).rem_euclid(360.0) / 30.0).floor() as i32;
        let mut after_time = end_time;
        let mut after_sign = sign(self.get_planet_position(after_time, planet_id, 0)?);

        for _ in 0..1100 {
            let before_time = after_time - Duration::days(1);
            let before_sign = sign(self.get_planet_position(before_time, planet_id, 0)?);
            if before_sign != after_sign {
                let mut low = before_time;
                let mut high = after_time;
                while (high - low).num_seconds() > 1 {
                    let mid = low + (high - low) / 2;
                    if sign(self.get_planet_position(mid, planet_id, 0)?) == after_sign {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                return Ok(high);
            }
            after_time = before_time;
            after_sign = before_sign;
        }

        Err(AstroError::FfiError(
            "No sidereal planetary sign entry found within 1100 days".to_string(),
        ))
    }

    /// Calculate equatorial coordinates (RA, Declination).
    pub fn get_planet_equatorial(
        &self,
        datetime: DateTime<Utc>,
        planet_id: i32,
    ) -> Result<(f64, f64), AstroError> {
        let julian_day = self.to_julian_day(datetime);
        match self.backend {
            #[cfg(feature = "swisseph")]
            Backend::Swisseph => swisseph_backend::planet_equatorial(julian_day, planet_id),
            #[cfg(feature = "xalen")]
            Backend::Xalen => xalen_backend::planet_equatorial(julian_day, planet_id),
        }
    }

    /// Find the nearest New Moon occurring before or at the given datetime.
    pub fn find_new_moon_before(
        &self,
        datetime: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, AstroError> {
        self.find_relative_conjunction_backward(datetime, 0.0)
    }

    /// Find the nearest Winter Solstice (Sun tropical longitude 270 deg) before the given datetime.
    /// Used for aligning the lunar calendar year to the Winter Solstice.
    pub fn find_winter_solstice_before(
        &self,
        datetime: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, AstroError> {
        self.find_longitude_time_backward(datetime, 270.0)
    }

    /// Find the point in time backwards where the Moon-Sun angular separation equals target_diff.
    fn find_relative_conjunction_backward(
        &self,
        start_time: DateTime<Utc>,
        target_diff: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;

        let mut t = start_time;

        // 1. Initial angular difference check (Newton-Raphson approximation seed)
        let sun_l = self.get_sun_longitude(t)?;
        let moon_l = self.get_planet_position(t, 1, 0)?;
        let diff = (moon_l - sun_l + 360.0) % 360.0;

        // Relative speed of Moon vs Sun is ~12.19 deg/day
        let days_back = diff / 12.19;
        t -= Duration::seconds((days_back * 86400.0) as i64);

        // 2. Convergence loop
        for _ in 0..10 {
            let s = self.get_sun_longitude(t)?;
            let m = self.get_planet_position(t, 1, 0)?;
            let d = (m - s + 360.0) % 360.0;

            let mut err = target_diff - d;
            while err > 180.0 {
                err -= 360.0;
            }
            while err < -180.0 {
                err += 360.0;
            }

            if err.abs() < 0.000001 {
                break;
            }

            let days_adj = err / 12.19;
            t += Duration::seconds((days_adj * 86400.0) as i64);
        }

        // 3. If result is ahead of start_time, step back one month and re-evaluate
        if t > start_time + Duration::seconds(1) {
            t -= Duration::days(29);
            return self.find_relative_conjunction_backward(t, target_diff);
        }

        Ok(t)
    }

    /// Find the point in time backwards where the Sun reaches a target tropical longitude.
    fn find_longitude_time_backward(
        &self,
        start_time: DateTime<Utc>,
        target_long: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        use chrono::Duration;
        let mut t = start_time;

        let current_long = self.get_sun_longitude(t)?;
        let mut diff = current_long - target_long;
        while diff < 0.0 {
            diff += 360.0;
        }

        // Sun speed is ~0.9856 deg/day
        let days_back = diff / 0.9856;
        t -= Duration::seconds((days_back * 86400.0) as i64);

        for _ in 0..10 {
            let c = self.get_sun_longitude(t)?;
            let mut d = target_long - c;
            while d > 180.0 {
                d -= 360.0;
            }
            while d < -180.0 {
                d += 360.0;
            }

            if d.abs() < 0.000001 {
                break;
            }

            let days_adj = d / 0.9856;
            t += Duration::seconds((days_adj * 86400.0) as i64);
        }

        if t > start_time {
            let sec_diff = (t - start_time).num_seconds();
            if sec_diff <= 10 {
                return Ok(start_time);
            }
            t -= Duration::days(360);
            return self.find_longitude_time_backward(t, target_long);
        }
        Ok(t)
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
        if !(0..=u8::MAX as i32).contains(&house_system) {
            return Err(AstroError::InvalidHouseSystem(house_system));
        }

        let hsys = house_system as u8;
        let julian_day = self.to_julian_day(datetime);
        match self.backend {
            #[cfg(feature = "swisseph")]
            Backend::Swisseph => swisseph_backend::houses(julian_day, latitude, longitude, hsys),
            #[cfg(feature = "xalen")]
            Backend::Xalen => xalen_backend::houses(julian_day, latitude, longitude, hsys),
        }
    }

    /// Calculate Ayanamsa value at a given datetime (default: Lahiri).
    pub fn get_ayanamsa_ut(&self, datetime: DateTime<Utc>) -> f64 {
        self.get_ayanamsa_ut_for_mode(datetime, 1, 0.0, 0.0)
    }

    /// Sidereal mode configuration (in stateless engine, get_ayanamsa_ut_for_mode is recommended).
    pub fn set_sidereal_mode(&self, _method_id: i32, _t0: f64, _ayan_t0: f64) {}

    /// Set a sidereal mode and read its ayanamsa statelessly (thread-safe, zero locks).
    pub fn get_ayanamsa_ut_for_mode(
        &self,
        datetime: DateTime<Utc>,
        method_id: i32,
        t0: f64,
        ayan_t0: f64,
    ) -> f64 {
        let julian_day = self.to_julian_day(datetime);
        match self.backend {
            #[cfg(feature = "swisseph")]
            Backend::Swisseph => swisseph_backend::ayanamsa(julian_day, method_id, t0, ayan_t0),
            #[cfg(feature = "xalen")]
            Backend::Xalen => xalen_backend::ayanamsa(julian_day, method_id, t0, ayan_t0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AstroEngine, AstroError, Backend};
    use chrono::{TimeZone, Utc};
    use std::thread;

    /// One engine per backend compiled into this build.
    fn engines() -> impl Iterator<Item = AstroEngine> {
        Backend::ALL.iter().copied().map(AstroEngine::with_backend)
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

    #[cfg(feature = "swisseph")]
    #[test]
    fn julian_day_matches_swe_julday() {
        for (y, m, d, h) in [
            (-500, 3, 1, 0.0),
            (1582, 10, 15, 6.5),
            (1900, 2, 28, 23.999),
            (2024, 2, 29, 12.25),
            (2400, 12, 31, 18.0),
        ] {
            let ours = super::julian_day_gregorian(y, m, d, h);
            let swiss = super::swisseph_backend::julday_gregorian(y, m, d, h);
            assert!(
                (ours - swiss).abs() < 1e-9,
                "{y}-{m}-{d}: {ours} vs {swiss}"
            );
        }
    }

    #[test]
    fn sidereal_mode_and_ayanamsa_are_atomic_across_threads() {
        let time = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
        for engine in engines() {
            let expected_lahiri = engine.get_ayanamsa_ut_for_mode(time, 1, 0.0, 0.0);
            let expected_raman = engine.get_ayanamsa_ut_for_mode(time, 3, 0.0, 0.0);
            assert!((expected_lahiri - expected_raman).abs() > 1e-3);

            let handles = (0..16)
                .map(|i| {
                    thread::spawn(move || {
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
    }

    #[test]
    fn houses_reject_non_finite_or_out_of_range_coordinates() {
        let time = Utc.with_ymd_and_hms(2024, 4, 15, 12, 0, 0).unwrap();
        for engine in engines() {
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

            assert!(engine.get_houses(time, 90.0, 180.0, b'W' as i32).is_ok());
            assert!(engine.get_houses(time, 0.0, 0.0, b'V' as i32).is_ok());
            assert_eq!(
                engine.get_houses(time, 0.0, 0.0, b'Z' as i32),
                Err(AstroError::InvalidHouseSystem(b'Z' as i32))
            );
        }
    }

    #[test]
    fn finds_next_solar_rasi_entry() {
        let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for engine in engines() {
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
    }

    #[test]
    fn finds_next_lunar_rasi_entry() {
        let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for engine in engines() {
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
    }

    #[test]
    fn finds_previous_solar_rasi_entry() {
        let end = Utc.with_ymd_and_hms(2024, 2, 1, 0, 0, 0).unwrap();
        for engine in engines() {
            let entry = engine.find_previous_planet_sign_entry(end, 0).unwrap();

            assert!(entry >= Utc.with_ymd_and_hms(2024, 1, 19, 0, 0, 0).unwrap());
            assert!(entry <= Utc.with_ymd_and_hms(2024, 1, 22, 0, 0, 0).unwrap());
            assert!(entry < end);
        }
    }

    #[test]
    fn finds_previous_sidereal_solar_rasi_entry() {
        let end = Utc.with_ymd_and_hms(2024, 3, 1, 0, 0, 0).unwrap();
        for engine in engines() {
            let entry = engine
                .find_previous_planet_sidereal_sign_entry(end, 0, 24.0)
                .unwrap();

            assert!(entry >= Utc.with_ymd_and_hms(2024, 2, 12, 0, 0, 0).unwrap());
            assert!(entry <= Utc.with_ymd_and_hms(2024, 2, 16, 0, 0, 0).unwrap());
        }
    }

    #[test]
    fn rejects_non_finite_sidereal_ayanamsa() {
        let time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for engine in engines() {
            for ayanamsa in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert!(engine
                    .find_previous_planet_sidereal_sign_entry(time, 0, ayanamsa)
                    .is_err());
            }
        }
    }

    #[test]
    fn finds_previous_sidereal_saturn_rasi_entry() {
        let end = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for engine in engines() {
            let entry = engine
                .find_previous_planet_sidereal_sign_entry(end, 6, 24.0)
                .unwrap();

            assert!(entry >= Utc.with_ymd_and_hms(2023, 1, 15, 0, 0, 0).unwrap());
            assert!(entry <= Utc.with_ymd_and_hms(2023, 1, 20, 0, 0, 0).unwrap());
        }
    }

    /// Swiss Ephemeris oracle for four 2024 solar terms.
    fn solar_term_oracle() -> [chrono::DateTime<Utc>; 4] {
        [
            Utc.with_ymd_and_hms(2024, 2, 4, 8, 27, 8).unwrap(),
            Utc.with_ymd_and_hms(2024, 5, 5, 0, 10, 4).unwrap(),
            Utc.with_ymd_and_hms(2024, 8, 7, 0, 9, 15).unwrap(),
            Utc.with_ymd_and_hms(2024, 11, 6, 22, 20, 5).unwrap(),
        ]
    }

    fn assert_solar_terms_within(engine: AstroEngine, tolerance_secs: i64) {
        let year_start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for (term_idx, expected_time) in [0u8, 6, 12, 18].into_iter().zip(solar_term_oracle()) {
            let actual = engine.find_solar_term_time(year_start, term_idx).unwrap();
            assert!(
                (actual - expected_time).num_seconds().abs() <= tolerance_secs,
                "{:?} term {term_idx} differs by {} seconds",
                engine.backend(),
                (actual - expected_time).num_seconds()
            );
        }
    }

    #[cfg(feature = "swisseph")]
    #[test]
    fn solar_term_crossings_match_swiss_ephemeris_oracle() {
        assert_solar_terms_within(AstroEngine::with_backend(Backend::Swisseph), 2);
    }

    /// VSOP87 differs from Swiss/Moshier by ~0.2-0.6" in solar longitude
    /// (a few seconds of time); the backend comparison measured <= 16 s over
    /// 1600-2099.
    #[cfg(feature = "xalen")]
    #[test]
    fn solar_term_crossings_stay_close_to_swiss_ephemeris_oracle() {
        assert_solar_terms_within(AstroEngine::with_backend(Backend::Xalen), 20);
    }

    /// Chiron and the main-belt asteroids need Swiss data files under the
    /// swisseph backend; xalen computes them from Keplerian elements.
    #[cfg(feature = "xalen")]
    #[test]
    fn xalen_computes_chiron_and_asteroids() {
        let engine = AstroEngine::with_backend(Backend::Xalen);
        let time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for id in 15..=20 {
            let (lon, speed) = engine.get_planet_full(time, id, 256).unwrap();
            assert!((0.0..360.0).contains(&lon), "body {id}: {lon}");
            assert!(speed.is_finite() && speed.abs() < 1.0, "body {id}: {speed}");
        }
    }

    /// The analytical Pluto theory only covers 1885-2099: it must fail loudly
    /// outside that window rather than extrapolate.
    #[cfg(feature = "xalen")]
    #[test]
    fn xalen_pluto_is_limited_to_1885_2099() {
        let engine = AstroEngine::with_backend(Backend::Xalen);
        let inside = Utc.with_ymd_and_hms(2099, 6, 1, 0, 0, 0).unwrap();
        let after = Utc.with_ymd_and_hms(2100, 6, 1, 0, 0, 0).unwrap();
        let before = Utc.with_ymd_and_hms(1884, 6, 1, 0, 0, 0).unwrap();
        assert!(engine.get_planet_full(inside, 9, 256).is_ok());
        assert!(engine.get_planet_full(after, 9, 256).is_err());
        assert!(engine.get_planet_full(before, 9, 256).is_err());
    }

    #[cfg(feature = "xalen")]
    #[test]
    fn xalen_rejects_unsupported_frame_flags() {
        let engine = AstroEngine::with_backend(Backend::Xalen);
        let time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        for flag in [8, 16, 2048, 65536] {
            assert!(engine.get_planet_full(time, 0, 256 | flag).is_err());
        }
        // Ephemeris-source bits only choose a source and are accepted.
        assert!(engine.get_planet_full(time, 0, 256 | 2 | 4).is_ok());
    }
}
