//! Memoized 24 solar-term instants.
//!
//! A term instant is a pure function of `(cycle year, term index)`, where
//! cycle `c` starts at Lichun (Sun at 315°) in early February of year `c`
//! and term 23 (Dahan) falls in January of `c + 1`. Every instant is solved
//! from the same seed whatever the query, so the table is deterministic and
//! independent of call order. Results are shared across threads.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use chrono::{DateTime, Datelike, Utc};

use crate::search::SUN_TOLERANCE_DEG;
use crate::{julian_day_gregorian, AstroEngine, AstroError};

/// Mean spacing between consecutive terms: tropical year / 24, in seconds.
const TERM_STEP_SECS: f64 = 365.2422 / 24.0 * 86400.0;
/// Upper bound on |seed − instant|: calendar drift plus the equation of center.
const SEED_SLACK_SECS: i64 = 8 * 86400;
/// A term this close to the query counts as happening at the query. Instants
/// are rounded to the second, so the Sun's longitude at the query (which the
/// pillars use) can sit on either side of the target within this window.
const AT_TERM_SECS: i64 = 2;

fn table() -> &'static Mutex<HashMap<(i32, u8), i64>> {
    static TABLE: OnceLock<Mutex<HashMap<(i32, u8), i64>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(HashMap::new()))
}

thread_local! {
    /// Last Sun longitude per thread, keyed by `(unix seconds, nanos)`.
    /// The pillars and luck code ask for the same instant several times in a row.
    static LAST_SUN: Cell<Option<(i64, u32, f64)>> = const { Cell::new(None) };
}

pub(crate) fn target_longitude(term_idx: u8) -> f64 {
    (315.0 + f64::from(term_idx) * 15.0) % 360.0
}

/// Seed for term `term_idx` of cycle `cycle`, in unix seconds.
fn seed_secs(cycle: i32, term_idx: u8) -> i64 {
    let lichun_jd = julian_day_gregorian(cycle, 2, 4, 0.0);
    ((lichun_jd - 2_440_587.5) * 86400.0 + f64::from(term_idx) * TERM_STEP_SECS) as i64
}

/// Signed angle in (−180°, 180°].
fn wrap_degrees(d: f64) -> f64 {
    let d = d.rem_euclid(360.0);
    if d > 180.0 {
        d - 360.0
    } else {
        d
    }
}

/// Low-precision apparent solar longitude (Meeus, *Astronomical Algorithms*,
/// ch. 25), good to ~0.01° near J2000. Only used to seed the solver.
fn approx_sun_longitude(jd: f64) -> f64 {
    let t = (jd - 2_451_545.0) / 36525.0;
    let l0 = 280.46646 + 36000.76983 * t + 0.0003032 * t * t;
    let m = (357.52911 + 35999.05029 * t - 0.0001537 * t * t).to_radians();
    let c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * m.sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
        + 0.000289 * (3.0 * m).sin();
    let omega = (125.04 - 1934.136 * t).to_radians();
    l0 + c - 0.00569 - 0.00478 * omega.sin()
}

/// Mean daily motion of the Sun, degrees per day.
const SUN_DEG_PER_DAY: f64 = 0.985_647_36;

/// Solves the instant of term `term_idx` in cycle `cycle` and rounds it to
/// the nearest second (unix seconds).
fn solve_term(cycle: i32, term_idx: u8) -> Result<i64, AstroError> {
    let target = target_longitude(term_idx);
    let mut jd = 2_440_587.5 + seed_secs(cycle, term_idx) as f64 / 86400.0;
    for _ in 0..4 {
        jd += wrap_degrees(target - approx_sun_longitude(jd)) / SUN_DEG_PER_DAY;
    }

    // Secant iteration on the full ephemeris.
    let gap = |jd: f64| -> Result<f64, AstroError> {
        let (lon, _) = crate::ephemeris::planet_full(jd, 0, 0)?;
        Ok(wrap_degrees(target - lon))
    };
    let (mut x0, mut f0) = (jd, gap(jd)?);
    let mut x1 = x0 + f0 / SUN_DEG_PER_DAY;
    // Converged once a step falls under 0.05 s (or the secant goes flat) with
    // the last residual inside the solar tolerance.
    let mut converged = false;
    for _ in 0..10 {
        let f1 = gap(x1)?;
        if f1 == f0 {
            converged = f1.abs() <= SUN_TOLERANCE_DEG;
            break;
        }
        let step = f1 * (x1 - x0) / (f0 - f1);
        (x0, f0) = (x1, f1);
        x1 += step;
        if step.abs() * 86400.0 < 0.05 {
            converged = f1.abs() <= SUN_TOLERANCE_DEG;
            break;
        }
    }
    if !converged || !x1.is_finite() {
        return Err(AstroError::NoConvergence(format!(
            "solar term {term_idx} of cycle {cycle} did not converge"
        )));
    }
    let secs = ((x1 - 2_440_587.5) * 86400.0).round() as i64;
    // The cycle search below assumes every instant lies within the seed slack.
    if (secs - seed_secs(cycle, term_idx)).abs() > SEED_SLACK_SECS {
        return Err(AstroError::NoConvergence(format!(
            "solar term {term_idx} of cycle {cycle} landed outside its seed window"
        )));
    }
    Ok(secs)
}

fn to_datetime(secs: i64) -> Result<DateTime<Utc>, AstroError> {
    DateTime::from_timestamp(secs, 0)
        .ok_or_else(|| AstroError::FfiError(format!("timestamp {secs} out of range")))
}

impl AstroEngine {
    pub(crate) fn sun_longitude_memo(&self, datetime: DateTime<Utc>) -> Result<f64, AstroError> {
        let (secs, nanos) = (datetime.timestamp(), datetime.timestamp_subsec_nanos());
        if let Some((s, n, lon)) = LAST_SUN.get() {
            if (s, n) == (secs, nanos) {
                return Ok(lon);
            }
        }
        let lon = self.get_planet_position(datetime, 0, 0)?;
        LAST_SUN.set(Some((secs, nanos, lon)));
        Ok(lon)
    }

    /// Instant (unix seconds) of term `term_idx` in cycle `cycle`.
    fn term_instant_secs(&self, cycle: i32, term_idx: u8) -> Result<i64, AstroError> {
        let key = (cycle, term_idx);
        if let Some(&secs) = table().lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return Ok(secs);
        }
        let secs = solve_term(cycle, term_idx)?;
        table()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key, secs);
        Ok(secs)
    }

    /// First instant of term `term_idx` at or after `t`. A term within
    /// [`AT_TERM_SECS`] of `t` counts as happening at `t` and returns `t`
    /// when it falls just before, so a query on the instant never skips a year.
    pub(crate) fn next_term_instant(
        &self,
        t: DateTime<Utc>,
        term_idx: u8,
    ) -> Result<DateTime<Utc>, AstroError> {
        let ts = t.timestamp();
        let year = t.year();
        for cycle in year - 1..=year + 1 {
            if seed_secs(cycle, term_idx) < ts - SEED_SLACK_SECS {
                continue;
            }
            let secs = self.term_instant_secs(cycle, term_idx)?;
            if secs >= ts - AT_TERM_SECS {
                return if secs < ts { Ok(t) } else { to_datetime(secs) };
            }
        }
        Err(AstroError::NoConvergence(format!(
            "solar term {term_idx} not found after {t}"
        )))
    }

    /// Last instant of term `term_idx` at or before `t`, with the same
    /// [`AT_TERM_SECS`] tolerance as [`Self::next_term_instant`].
    pub(crate) fn previous_term_instant(
        &self,
        t: DateTime<Utc>,
        term_idx: u8,
    ) -> Result<DateTime<Utc>, AstroError> {
        let ts = t.timestamp();
        let year = t.year();
        for cycle in (year - 2..=year).rev() {
            if seed_secs(cycle, term_idx) > ts + SEED_SLACK_SECS {
                continue;
            }
            let secs = self.term_instant_secs(cycle, term_idx)?;
            if secs <= ts + AT_TERM_SECS {
                return if secs > ts { Ok(t) } else { to_datetime(secs) };
            }
        }
        Err(AstroError::NoConvergence(format!(
            "solar term {term_idx} not found before {t}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, FixedOffset, TimeZone};

    fn kst(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        FixedOffset::east_opt(9 * 3600)
            .unwrap()
            .with_ymd_and_hms(y, mo, d, h, mi, 0)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn terms_match_kasi_to_the_minute() {
        let e = AstroEngine::new();
        // KASI (Korea Astronomy and Space Science Institute) published times, KST.
        let cases = [
            (2024, 0, kst(2024, 2, 4, 17, 27)),
            (2025, 0, kst(2025, 2, 3, 23, 10)),
            (2026, 0, kst(2026, 2, 4, 5, 2)),
            (2024, 6, kst(2024, 5, 5, 9, 10)),
            (2024, 18, kst(2024, 11, 7, 7, 20)),
        ];
        for (year, idx, expected) in cases {
            let jan1 = Utc.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap();
            let got = e.find_solar_term_time(jan1, idx).unwrap();
            assert!(
                (got - expected).num_seconds().abs() <= 60,
                "{year} term {idx}: {got} vs {expected}"
            );
        }
    }

    #[test]
    fn instants_do_not_depend_on_the_query() {
        let e = AstroEngine::new();
        let jie = e
            .find_solar_term_time(Utc.with_ymd_and_hms(1987, 9, 1, 0, 0, 0).unwrap(), 16)
            .unwrap();
        for days_before in [0, 3, 17, 29] {
            let q = jie - Duration::days(days_before);
            assert_eq!(e.find_solar_term_time(q, 16).unwrap(), jie);
        }
        for days_after in [0, 1, 11, 300] {
            let q = jie + Duration::days(days_after);
            assert_eq!(e.find_previous_solar_term_time(q, 16).unwrap(), jie);
        }
        assert_eq!(solve_term(1987, 16).unwrap(), jie.timestamp());
    }

    #[test]
    fn queries_at_the_instant_and_across_year_ends() {
        let e = AstroEngine::new();
        let lichun = e
            .find_solar_term_time(Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap(), 0)
            .unwrap();
        assert_eq!(e.find_solar_term_time(lichun, 0).unwrap(), lichun);
        assert_eq!(e.find_previous_solar_term_time(lichun, 0).unwrap(), lichun);

        let after = lichun + Duration::minutes(1);
        let next = e.find_solar_term_time(after, 0).unwrap();
        assert!((next - lichun).num_days() >= 365);
        let before = lichun - Duration::minutes(1);
        let prev = e.find_previous_solar_term_time(before, 0).unwrap();
        assert!((lichun - prev).num_days() >= 365);

        // Dahan (23) and Xiaohan (22) fall in January of the next calendar year.
        let dec = Utc.with_ymd_and_hms(2010, 12, 31, 0, 0, 0).unwrap();
        let dahan = e.find_solar_term_time(dec, 23).unwrap();
        assert_eq!((dahan.year(), dahan.month()), (2011, 1));
        let jan = Utc.with_ymd_and_hms(2011, 1, 2, 0, 0, 0).unwrap();
        let xiaohan_prev = e.find_previous_solar_term_time(jan, 22).unwrap();
        assert_eq!((xiaohan_prev.year(), xiaohan_prev.month()), (2010, 1));
    }

    #[test]
    fn ancient_and_far_future_terms_land_on_the_target_longitude() {
        let e = AstroEngine::new();
        for (year, idx) in [(-3099, 0u8), (-2999, 12), (-500, 6), (5998, 18)] {
            let q = Utc.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap();
            let t = e.find_solar_term_time(q, idx).unwrap();
            let lon = e.get_sun_longitude(t).unwrap();
            let gap = wrap_degrees(target_longitude(idx) - lon);
            assert!(gap.abs() < 1e-4, "{year} term {idx}: off by {gap}°");
            assert!(t >= q && (t - q).num_days() <= 366);
        }
    }
}
