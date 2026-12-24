//! Every crossing of a set of longitudes by a moving body in a time range,
//! grouped into series of direct and retrograde passes.
//!
//! The error contract is that of the event searches in this crate: a returned
//! instant has been bracketed against the position function, and any failure
//! of that function or of the time arithmetic is returned as an
//! [`AstroError`].

use chrono::{DateTime, TimeDelta, Utc};

use crate::ephemeris::{jd_tt, EXTENDED_START_JD_TT, VSOP87_END_JD_TT};
use crate::search::wrap180;
use crate::AstroError;

/// One instant at which the moving longitude equals a target longitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LongitudeCrossing {
    pub time: DateTime<Utc>,
    /// Index into `targets`.
    pub target: usize,
    pub longitude: f64,
    /// Degrees per day, negative on a retrograde pass.
    pub speed: f64,
}

/// Bracket width at which a station is located.
const STATION_TOLERANCE: TimeDelta = TimeDelta::seconds(60);
/// Bracket width at which a crossing is located.
const CROSSING_TOLERANCE: TimeDelta = TimeDelta::seconds(1);

type Position<'a> = dyn FnMut(DateTime<Utc>) -> Result<(f64, f64), AstroError> + 'a;

/// Narrows `[a, b]` to at most `tolerance`, keeping `below(lo)` true and
/// `below(hi)` false, and returns the upper end.
fn bisect_up(
    mut a: DateTime<Utc>,
    mut b: DateTime<Utc>,
    tolerance: TimeDelta,
    mut below: impl FnMut(DateTime<Utc>) -> Result<bool, AstroError>,
) -> Result<DateTime<Utc>, AstroError> {
    while b - a > tolerance {
        let mid = a + (b - a) / 2;
        if below(mid)? {
            a = mid;
        } else {
            b = mid;
        }
    }
    Ok(b)
}

/// Every instant in `[start, end)` at which the longitude returned by
/// `position` (degrees, degrees per day) equals one of `targets`, sorted by
/// time and then target index.
///
/// The range is sampled every `step`; a change of sign of the speed splits a
/// step at the station. This finds every crossing when the body has at most
/// one station per step and moves less than 180° in one step. A target that
/// the body only touches exactly at a station is not reported.
pub fn find_longitude_crossings(
    position: &mut Position<'_>,
    targets: &[f64],
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    step: TimeDelta,
) -> Result<Vec<LongitudeCrossing>, AstroError> {
    if step <= TimeDelta::zero() {
        return Err(AstroError::InvalidInput(
            "the scan step must be positive".to_string(),
        ));
    }
    if let Some(bad) = targets.iter().find(|t| !t.is_finite()) {
        return Err(AstroError::InvalidInput(format!(
            "target longitude must be finite, got {bad}"
        )));
    }
    let mut found = Vec::new();
    if start >= end || targets.is_empty() {
        return Ok(found);
    }

    let mut t0 = start;
    let (mut l0, mut v0) = position(t0)?;
    for (index, &x) in targets.iter().enumerate() {
        if wrap180(l0 - x) == 0.0 {
            found.push(LongitudeCrossing {
                time: start,
                target: index,
                longitude: l0,
                speed: v0,
            });
        }
    }

    while t0 < end {
        let t1 = t0.checked_add_signed(step).map_or(end, |t| t.min(end));
        let (l1, v1) = position(t1)?;
        let mut nodes = [(t0, l0); 3];
        let mut len = 1;
        if (v0 < 0.0) != (v1 < 0.0) {
            let ts = bisect_up(t0, t1, STATION_TOLERANCE, |t| {
                Ok((position(t)?.1 < 0.0) == (v0 < 0.0))
            })?;
            nodes[len] = (ts, position(ts)?.0);
            len += 1;
        }
        nodes[len] = (t1, l1);
        len += 1;

        for pair in nodes[..len].windows(2) {
            let [(a, la), (b, lb)] = [pair[0], pair[1]];
            for (index, &x) in targets.iter().enumerate() {
                let (ga, gb) = (wrap180(la - x), wrap180(lb - x));
                // A jump through the antipode is not a crossing.
                if (gb - ga).abs() >= 180.0 {
                    continue;
                }
                if !((ga < 0.0 && gb >= 0.0) || (ga > 0.0 && gb <= 0.0)) {
                    continue;
                }
                let time = bisect_up(a, b, CROSSING_TOLERANCE, |t| {
                    let g = wrap180(position(t)?.0 - x);
                    Ok((ga < 0.0 && g < 0.0) || (ga > 0.0 && g > 0.0))
                })?;
                if time < end {
                    let (longitude, speed) = position(time)?;
                    found.push(LongitudeCrossing {
                        time,
                        target: index,
                        longitude,
                        speed,
                    });
                }
            }
        }
        (t0, l0, v0) = (t1, l1, v1);
    }

    found.sort_by_key(|c| (c.time, c.target));
    Ok(found)
}

/// Series index of each crossing of **one** target, given the speeds of the
/// crossings in time order.
///
/// Consecutive crossings of one level by a continuous path alternate in
/// direction unless the path went once around the circle, so two crossings
/// in the same direction belong to different series.
pub fn series_ids(speeds: &[f64]) -> Vec<usize> {
    let mut ids = Vec::with_capacity(speeds.len());
    let mut id = 0;
    for (i, speed) in speeds.iter().enumerate() {
        if i > 0 && (*speed < 0.0) == (speeds[i - 1] < 0.0) {
            id += 1;
        }
        ids.push(id);
    }
    ids
}

/// Sampling step of a body's scan, and the padding that holds its longest
/// series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanProfile {
    pub step: TimeDelta,
    pub pad: TimeDelta,
}

/// The scan profile of a body (Swiss numbering): Sun to Pluto and Chiron.
pub fn scan_profile(planet_id: i32) -> Option<ScanProfile> {
    let (step, pad) = match planet_id {
        0 => (5, 5),
        1 => (1, 1),
        2 => (2, 60),
        3 => (4, 110),
        4 => (5, 200),
        5 => (10, 270),
        6 => (10, 300),
        7 => (10, 330),
        8 => (10, 660),
        9 => (10, 1000),
        15 => (10, 660),
        _ => return None,
    };
    Some(ScanProfile {
        step: TimeDelta::days(step),
        pad: TimeDelta::days(pad),
    })
}

/// TT Julian Days of the Chiron element table (1950-01-01 to 2050-01-01).
const CHIRON_JD_TT: (f64, f64) = (2_433_282.5, 2_469_807.5);
const UNIX_EPOCH_JD: f64 = 2_440_587.5;

/// The first and last instants at which a position **with speed** is
/// available for a body: the planet window (about 3100 BCE to 5999 CE), or
/// 1950-2050 for Chiron. `None` for bodies without a [`scan_profile`].
pub fn body_coverage(planet_id: i32) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
    scan_profile(planet_id)?;
    let (first, last) = if planet_id == 15 {
        CHIRON_JD_TT
    } else {
        (EXTENDED_START_JD_TT, VSOP87_END_JD_TT)
    };
    // The speed is a ±0.5 day difference; the extra 0.001 day absorbs the
    // change of delta T between the two ends.
    let margin = 0.501;
    let to_ut = |jd: f64| jd - (jd_tt(jd) - jd);
    let instant =
        |jd: f64| DateTime::from_timestamp(((jd - UNIX_EPOCH_JD) * 86_400.0).round() as i64, 0);
    Some((
        instant(to_ut(first) + margin)?,
        instant(to_ut(last) - margin)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn start() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2000, 1, 1, 0, 0, 0).unwrap()
    }

    fn days(t: DateTime<Utc>) -> f64 {
        (t - start()).num_milliseconds() as f64 / 86_400_000.0
    }

    /// Runs a synthetic body `f(days) -> (longitude, speed)` and returns
    /// `(days, target index)` of every crossing.
    fn run(
        f: impl Fn(f64) -> (f64, f64),
        targets: &[f64],
        from: i64,
        to: i64,
        step: i64,
    ) -> Vec<(f64, usize)> {
        find_longitude_crossings(
            &mut |t| Ok(f(days(t))),
            targets,
            start() + TimeDelta::days(from),
            start() + TimeDelta::days(to),
            TimeDelta::days(step),
        )
        .unwrap()
        .iter()
        .map(|c| (days(c.time), c.target))
        .collect()
    }

    fn assert_times(found: &[(f64, usize)], expected: &[(f64, usize)]) {
        assert_eq!(found.len(), expected.len(), "{found:?}");
        for ((t, i), (et, ei)) in found.iter().zip(expected) {
            assert_eq!(i, ei, "{found:?}");
            assert!((t - et).abs() <= 1.0 / 86_400.0, "{found:?}");
        }
    }

    #[test]
    fn s1_a_station_inside_one_step() {
        let body = |t: f64| {
            (
                (10.0 - (t - 10.0).powi(2) / 10.0).rem_euclid(360.0),
                -(t - 10.0) / 5.0,
            )
        };
        let found = run(body, &[7.5, 9.999, 10.001], 0, 20, 4);
        assert_times(&found, &[(5.0, 0), (9.9, 1), (10.1, 1), (15.0, 0)]);
    }

    #[test]
    fn s2_wrap_and_antipode() {
        let body = |t: f64| ((359.0 + t).rem_euclid(360.0), 1.0);
        let found = run(body, &[0.5, 359.5, 179.5], 0, 10, 1);
        assert_times(&found, &[(0.5, 1), (1.5, 0)]);
    }

    #[test]
    fn s3_the_range_is_half_open() {
        let found = run(|t| (t, 1.0), &[2.0, 5.0, 3.0], 2, 5, 1);
        assert_times(&found, &[(2.0, 0), (3.0, 2)]);
    }

    #[test]
    fn s4_series_grouping() {
        let (d, r) = (1.0, -1.0);
        assert_eq!(series_ids(&[d, r, d, d, d, r, d]), [0, 0, 0, 1, 2, 2, 2]);
        assert_eq!(series_ids(&[r, r]), [0, 1]);
        assert!(series_ids(&[]).is_empty());
    }

    #[test]
    fn bad_arguments_are_refused() {
        let mut body = |_| Ok((0.0, 1.0));
        let t = start();
        for (targets, step) in [([f64::NAN], 1), ([1.0], 0)] {
            assert!(find_longitude_crossings(
                &mut body,
                &targets,
                t,
                t + TimeDelta::days(1),
                TimeDelta::days(step)
            )
            .is_err());
        }
    }

    #[test]
    fn coverage_edges_can_be_sampled_with_speed() {
        let engine = crate::AstroEngine::new();
        for id in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15] {
            let (first, last) = body_coverage(id).unwrap();
            for t in [first, last] {
                engine
                    .get_planet_full(t, id, 256)
                    .unwrap_or_else(|e| panic!("body {id} at {t}: {e}"));
            }
        }
        assert!(body_coverage(11).is_none());
    }
}
