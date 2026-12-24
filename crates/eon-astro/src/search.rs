//! Event searches: when a body reaches a longitude or crosses a sign
//! boundary, when the Moon and Sun meet, when the Sun reaches a solstice.
//!
//! # Contract shared by every search
//!
//! A search returns an instant it has checked against the ephemeris, or an
//! [`AstroError`]. It never returns the last iterate of a solver that ran out
//! of iterations.
//!
//! - **Tolerance.** Event instants are within 2 s of the exact crossing,
//!   checked through the angular residual at the returned instant, with a
//!   lower bound on the body's speed where one exists (Sun, Moon − Sun). For
//!   planets that can be stationary, the residual is at most 1e-5°, or a sign
//!   change brackets the crossing within ±2 s. Each search states its own
//!   numbers.
//! - **Direction.** Each search documents whether it returns the nearest
//!   crossing, the first one at or after a time, or the last one at or before
//!   a time.
//! - **Failure.**
//!   - A non-finite angle gives [`AstroError::InvalidInput`]. So does time
//!     arithmetic that leaves chrono's range.
//!   - An epoch outside the ephemeris gives the ephemeris error
//!     ([`AstroError::FfiError`]). The ephemeris covers about 3100 BCE to
//!     5999 CE; Pluto covers the same window as the planets and Chiron 1950–2050.
//!   - No verified crossing within the iteration and scan budgets gives
//!     [`AstroError::NoConvergence`].
//!
//! The Newton iterations are the ones earlier releases ran, step for step, so
//! a search that converged before returns the same instant. A bracketing
//! search runs only when that instant fails verification: Newton ran out of
//! iterations, stalled at a station, or landed on the wrong crossing.

use chrono::{DateTime, TimeDelta, Timelike, Utc};

use crate::{AstroEngine, AstroError};

/// Time tolerance of an event instant, in seconds.
const TOLERANCE_SECS: i64 = 2;

/// Mean solar motion the Newton steps divide by, degrees per day.
const SUN_NEWTON_SPEED: f64 = 0.9856;
/// Bounds on the Sun's apparent motion, degrees per day (aphelion ≈ 0.953,
/// perihelion ≈ 1.019).
const SUN_MIN_SPEED: f64 = 0.95;
const SUN_MAX_SPEED: f64 = 1.02;
/// Solar residual equivalent to [`TOLERANCE_SECS`] at the slowest solar
/// motion (≈ 2.2e-5°).
pub(crate) const SUN_TOLERANCE_DEG: f64 = SUN_MIN_SPEED / 86_400.0 * TOLERANCE_SECS as f64;

/// Mean Moon − Sun motion the Newton steps divide by, degrees per day.
const ELONGATION_NEWTON_SPEED: f64 = 12.19;
/// Bounds on the Moon − Sun motion, degrees per day (measured ≈ 10.7–14.5).
const ELONGATION_MIN_SPEED: f64 = 10.0;
const ELONGATION_MAX_SPEED: f64 = 15.5;
/// Elongation residual equivalent to [`TOLERANCE_SECS`] at the slowest
/// relative motion (≈ 2.3e-4°).
const ELONGATION_TOLERANCE_DEG: f64 = ELONGATION_MIN_SPEED / 86_400.0 * TOLERANCE_SECS as f64;

/// Planet residual accepted without a bracket check. Near a station the
/// crossing instant is ill-defined and this angular test is the contract.
const PLANET_TOLERANCE_DEG: f64 = 1e-5;
/// Newton never jumps further than this in one step, seconds.
const PLANET_MAX_JUMP_SECS: f64 = 30.0 * 86_400.0;

/// Fallback scan step and horizon for planet longitudes (each direction).
const PLANET_SCAN_DAYS: u32 = 1100;
/// Sign-entry scan horizon.
const SIGN_SCAN_DAYS: u32 = 1100;

const DAY_SECS: i64 = 86_400;

/// Signed angle in [−180°, 180°]. Inputs within ±540° take exactly the
/// subtractions earlier releases did, so iterates are bit-identical.
pub(crate) fn wrap180(mut d: f64) -> f64 {
    if !(-540.0..=540.0).contains(&d) {
        d = d.rem_euclid(360.0);
    }
    while d > 180.0 {
        d -= 360.0;
    }
    while d < -180.0 {
        d += 360.0;
    }
    d
}

/// Checks a longitude is finite and maps it to [0°, 360°).
fn normalize_longitude(what: &str, deg: f64) -> Result<f64, AstroError> {
    if !deg.is_finite() {
        return Err(AstroError::InvalidInput(format!(
            "{what} must be finite, got {deg}"
        )));
    }
    if (0.0..360.0).contains(&deg) {
        return Ok(deg);
    }
    let r = deg.rem_euclid(360.0);
    Ok(if r >= 360.0 { 0.0 } else { r })
}

/// `t + secs`, failing instead of panicking outside chrono's range.
pub(crate) fn shift(t: DateTime<Utc>, secs: i64) -> Result<DateTime<Utc>, AstroError> {
    TimeDelta::try_seconds(secs)
        .and_then(|d| t.checked_add_signed(d))
        .ok_or_else(|| {
            AstroError::InvalidInput(format!("{t} + {secs} s is outside the supported range"))
        })
}

/// `t + secs` with `secs` truncated toward zero, as the Newton loops always
/// stepped.
fn shift_f64(t: DateTime<Utc>, secs: f64) -> Result<DateTime<Utc>, AstroError> {
    if !secs.is_finite() {
        return Err(AstroError::NoConvergence(format!(
            "non-finite search step at {t}"
        )));
    }
    shift(t, secs as i64)
}

/// Days from `a` to `b`, to the second.
fn days_between(a: DateTime<Utc>, b: DateTime<Utc>) -> f64 {
    (b - a).num_seconds() as f64 / DAY_SECS as f64
}

/// Whether a wrapped angular difference changes sign between two samples
/// through zero, rather than through the ±180° seam.
fn is_crossing(ga: f64, gb: f64) -> bool {
    (ga <= 0.0) != (gb <= 0.0) && (ga - gb).abs() < 180.0
}

/// A sign change of the residual between two instants, `lo < hi`.
#[derive(Clone, Copy, Debug)]
struct Bracket {
    lo: DateTime<Utc>,
    g_lo: f64,
    hi: DateTime<Utc>,
    g_hi: f64,
}

/// Narrows a bracket to at most one second. Returns the end with the smaller
/// residual, which is within one second of the crossing.
fn bisect<G>(g: &mut G, mut b: Bracket) -> Result<DateTime<Utc>, AstroError>
where
    G: FnMut(DateTime<Utc>) -> Result<f64, AstroError>,
{
    let one_second = TimeDelta::seconds(1);
    // 2^64 seconds is far beyond chrono's range, so this never runs out.
    for _ in 0..64 {
        if b.hi - b.lo <= one_second {
            return Ok(if b.g_lo.abs() <= b.g_hi.abs() {
                b.lo
            } else {
                b.hi
            });
        }
        let mid = b.lo + (b.hi - b.lo) / 2;
        let g_mid = g(mid)?;
        if g_mid == 0.0 {
            return Ok(mid);
        }
        if is_crossing(b.g_lo, g_mid) {
            (b.hi, b.g_hi) = (mid, g_mid);
        } else {
            (b.lo, b.g_lo) = (mid, g_mid);
        }
    }
    Err(AstroError::NoConvergence(format!(
        "bisection did not narrow [{}, {}]",
        b.lo, b.hi
    )))
}

/// Samples `g` every `step_secs` away from `from` in both directions,
/// forward first, and returns the bracket nearest to `from`.
///
/// A direction that fails (typically by leaving the ephemeris) stops there
/// while the other carries on, so a crossing inside coverage is still found.
/// If no bracket turns up and a direction failed, its error is returned.
fn scan_nearest<G>(
    g: &mut G,
    from: DateTime<Utc>,
    g_from: f64,
    step_secs: i64,
    steps: u32,
) -> Result<Option<Bracket>, AstroError>
where
    G: FnMut(DateTime<Utc>) -> Result<f64, AstroError>,
{
    // Each direction: the last sample, or `None` once it has failed.
    let mut fwd = Some((from, g_from));
    let mut back = Some((from, g_from));
    let mut failure = None;
    for _ in 0..steps {
        if fwd.is_none() && back.is_none() {
            break;
        }
        if let Some((t, g_t)) = fwd {
            match shift(t, step_secs).and_then(|next| Ok((next, g(next)?))) {
                Ok((next, g_next)) if is_crossing(g_t, g_next) => {
                    return Ok(Some(Bracket {
                        lo: t,
                        g_lo: g_t,
                        hi: next,
                        g_hi: g_next,
                    }));
                }
                Ok(sample) => fwd = Some(sample),
                Err(e) => {
                    failure.get_or_insert(e);
                    fwd = None;
                }
            }
        }
        if let Some((t, g_t)) = back {
            match shift(t, -step_secs).and_then(|prev| Ok((prev, g(prev)?))) {
                Ok((prev, g_prev)) if is_crossing(g_prev, g_t) => {
                    return Ok(Some(Bracket {
                        lo: prev,
                        g_lo: g_prev,
                        hi: t,
                        g_hi: g_t,
                    }));
                }
                Ok(sample) => back = Some(sample),
                Err(e) => {
                    failure.get_or_insert(e);
                    back = None;
                }
            }
        }
    }
    match failure {
        Some(e) => Err(e),
        None => Ok(None),
    }
}

/// Samples `g` every `step_secs` backwards from `from` and returns the first
/// (latest) bracket.
fn scan_backward<G>(
    g: &mut G,
    from: DateTime<Utc>,
    step_secs: i64,
    steps: u32,
) -> Result<Option<Bracket>, AstroError>
where
    G: FnMut(DateTime<Utc>) -> Result<f64, AstroError>,
{
    let (mut hi, mut g_hi) = (from, g(from)?);
    if g_hi == 0.0 {
        return Ok(Some(Bracket {
            lo: hi,
            g_lo: g_hi,
            hi,
            g_hi,
        }));
    }
    for _ in 0..steps {
        let lo = shift(hi, -step_secs)?;
        let g_lo = g(lo)?;
        if is_crossing(g_lo, g_hi) {
            return Ok(Some(Bracket { lo, g_lo, hi, g_hi }));
        }
        (hi, g_hi) = (lo, g_lo);
    }
    Ok(None)
}

/// Whether a crossing of `g` lies within [`TOLERANCE_SECS`] of `t`. The side
/// `ahead` points to is tried first.
fn crossing_within_tolerance<G>(
    g: &mut G,
    t: DateTime<Utc>,
    g_t: f64,
    ahead: bool,
) -> Result<bool, AstroError>
where
    G: FnMut(DateTime<Utc>) -> Result<f64, AstroError>,
{
    let sides = if ahead {
        [TOLERANCE_SECS, -TOLERANCE_SECS]
    } else {
        [-TOLERANCE_SECS, TOLERANCE_SECS]
    };
    for d in sides {
        let g_side = g(shift(t, d)?)?;
        let crossed = if d < 0 {
            is_crossing(g_side, g_t)
        } else {
            is_crossing(g_t, g_side)
        };
        if crossed {
            return Ok(true);
        }
    }
    Ok(false)
}

impl AstroEngine {
    /// Instant when the Sun's apparent tropical longitude equals `target_long`.
    ///
    /// - **Tolerance:** the residual |λ☉ − target| at the returned instant is
    ///   at most 2.2e-5°. That is the Sun's slowest motion over 2 s, so the
    ///   crossing is within 2 s.
    /// - **Direction:** the nearest crossing. That is the one reached by moving
    ///   less than 180° of solar longitude from `start_time`, within about
    ///   ±190 days of it. When the target is almost exactly opposite the Sun at
    ///   `start_time`, either neighbouring crossing may be returned.
    /// - **Input:** `target_long` may be any finite angle; it is reduced
    ///   modulo 360°.
    /// - **Failure:** a non-finite target gives [`AstroError::InvalidInput`];
    ///   an epoch outside the ephemeris gives its error; no verified crossing
    ///   gives [`AstroError::NoConvergence`].
    ///
    /// Newton steps at the mean solar motion find the crossing. If the result
    /// fails the residual or direction check, a 1-day bracket scan around
    /// `start_time` and bisection replace it.
    pub fn find_time_for_longitude(
        &self,
        start_time: DateTime<Utc>,
        target_long: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        let target = normalize_longitude("target longitude", target_long)?;
        let mut gap = |t| self.get_sun_longitude(t).map(|lon| wrap180(target - lon));

        let g0 = gap(start_time)?;
        let (mut t, mut g_t) = (start_time, g0);
        for _ in 0..10 {
            if g_t.abs() < 0.00001 {
                break;
            }
            let next = shift_f64(t, (g_t / SUN_NEWTON_SPEED) * 86400.0)?;
            if next == t {
                // A sub-second step truncates to zero: the iteration has settled.
                break;
            }
            t = next;
            g_t = gap(t)?;
        }

        // The reached crossing must lie on the side `g0` points to, no further
        // than |g0| degrees at the slowest solar motion.
        let moved = days_between(start_time, t) * g0.signum();
        let reach = g0.abs() / SUN_MIN_SPEED + TOLERANCE_SECS as f64 / DAY_SECS as f64;
        let toward_target = moved >= -(TOLERANCE_SECS as f64) / DAY_SECS as f64 && moved <= reach;
        if g_t.abs() <= SUN_TOLERANCE_DEG && toward_target {
            return Ok(t);
        }

        match scan_nearest(&mut gap, start_time, g0, DAY_SECS, 200)? {
            Some(b) => bisect(&mut gap, b),
            None => Err(AstroError::NoConvergence(format!(
                "Sun longitude {target}° not reached within 200 days of {start_time}"
            ))),
        }
    }

    /// Instant when body `planet_id` (Swiss numbering) reaches apparent
    /// tropical longitude `target_long`.
    ///
    /// - **Tolerance:** either the residual at the returned instant is at
    ///   most 1e-5°, or the residual changes sign within ±2 s of it, so a true
    ///   crossing lies within 2 s. Near a station the instant is ill-defined
    ///   and the angular test applies.
    /// - **Direction:**
    ///   - The search starts with Newton's method from `start_time`, which uses
    ///     the body's own speed and caps each step at 30 days. Its crossing is
    ///     usually the nearest one. It need not be when the body stations
    ///     between `start_time` and the target, or when the Moon is
    ///     involved, since Newton may follow the Moon's fast motion to a pass
    ///     on either side.
    ///   - If Newton's instant fails verification, the search takes the
    ///     crossing nearest `start_time`. It samples every day out to 1100
    ///     days in both directions, forward first, then bisects. A crossing
    ///     and recrossing inside one day may be missed. A direction that
    ///     leaves the ephemeris stops there, so near a coverage edge the
    ///     result is the nearest crossing inside coverage.
    /// - **Input:** `target_long` may be any finite angle; it is reduced
    ///   modulo 360°.
    /// - **Failure:**
    ///   - A non-finite target gives [`AstroError::InvalidInput`].
    ///   - An unsupported body or an epoch outside its ephemeris gives the
    ///     ephemeris error.
    ///   - No crossing within the 1100-day horizon gives
    ///     [`AstroError::NoConvergence`], or the ephemeris error if the scan
    ///     ran out of coverage first.
    pub fn find_time_for_planet_longitude(
        &self,
        start_time: DateTime<Utc>,
        target_long: f64,
        planet_id: i32,
    ) -> Result<DateTime<Utc>, AstroError> {
        let target = normalize_longitude("target longitude", target_long)?;

        let (lon0, speed0) = self.get_planet_full(start_time, planet_id, 256)?;
        let (mut t, mut g_t, mut speed) = (start_time, wrap180(target - lon0), speed0);
        for _ in 0..20 {
            if g_t.abs() < 0.00001 {
                break;
            }
            // Guard against division by zero when the planet is stationary.
            let mut safe_speed = speed;
            if safe_speed.abs() < 0.001 {
                safe_speed = if safe_speed >= 0.0 { 0.001 } else { -0.001 };
            }
            let seconds =
                ((g_t / safe_speed) * 86400.0).clamp(-PLANET_MAX_JUMP_SECS, PLANET_MAX_JUMP_SECS);
            let next = shift_f64(t, seconds)?;
            if next == t {
                break;
            }
            t = next;
            let (lon, s) = self.get_planet_full(t, planet_id, 256)?;
            (g_t, speed) = (wrap180(target - lon), s);
        }

        let mut gap = |t| {
            self.get_planet_position(t, planet_id, 0)
                .map(|lon| wrap180(target - lon))
        };
        if g_t.abs() <= PLANET_TOLERANCE_DEG
            || crossing_within_tolerance(&mut gap, t, g_t, g_t * speed > 0.0)?
        {
            return Ok(t);
        }

        let g_start = gap(start_time)?;
        if g_start == 0.0 {
            return Ok(start_time);
        }
        match scan_nearest(&mut gap, start_time, g_start, DAY_SECS, PLANET_SCAN_DAYS)? {
            Some(b) => bisect(&mut gap, b),
            None => Err(AstroError::NoConvergence(format!(
                "body {planet_id} does not reach {target}° within {PLANET_SCAN_DAYS} days of {start_time}"
            ))),
        }
    }

    /// First entry into a new tropical sign (30° boundary) by body
    /// `planet_id` after `start_time`.
    ///
    /// - **Tolerance:** the returned instant already shows the new sign and
    ///   is less than 2 s after the boundary crossing.
    /// - **Direction:** strictly after `start_time`. This is the first
    ///   crossing seen when sampling once a day from `start_time`, then
    ///   bisecting. A boundary crossed and recrossed within one day (only
    ///   possible near a station) is missed. Retrograde entries count.
    /// - **Failure:** an epoch outside the ephemeris gives its error. No sign
    ///   change within 1100 days gives [`AstroError::NoConvergence`].
    pub fn find_next_planet_sign_entry(
        &self,
        start_time: DateTime<Utc>,
        planet_id: i32,
    ) -> Result<DateTime<Utc>, AstroError> {
        self.sign_entry(start_time, planet_id, &|_| Ok(0.0), true)
    }

    /// Most recent entry into the current tropical sign by body `planet_id`,
    /// at or before `end_time`.
    ///
    /// - **Tolerance:** the returned instant already shows the new sign and
    ///   is less than 2 s after the boundary crossing.
    /// - **Direction:** at or before `end_time`. This is the latest crossing
    ///   seen when sampling once a day backwards from `end_time`, then
    ///   bisecting. A boundary crossed and recrossed within one day is
    ///   missed.
    /// - **Failure:** as [`Self::find_next_planet_sign_entry`].
    pub fn find_previous_planet_sign_entry(
        &self,
        end_time: DateTime<Utc>,
        planet_id: i32,
    ) -> Result<DateTime<Utc>, AstroError> {
        self.sign_entry(end_time, planet_id, &|_| Ok(0.0), false)
    }

    /// Most recent sidereal sign entry, using the supplied ayanamsa. Vedic
    /// sign-entry calculations must use this method.
    ///
    /// The contract is that of [`Self::find_previous_planet_sign_entry`],
    /// with sign boundaries at multiples of 30° after subtracting
    /// `ayanamsa`. The ayanamsa is held fixed over the search. A non-finite
    /// `ayanamsa` gives [`AstroError::InvalidInput`].
    pub fn find_previous_planet_sidereal_sign_entry(
        &self,
        end_time: DateTime<Utc>,
        planet_id: i32,
        ayanamsa: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        if !ayanamsa.is_finite() {
            return Err(AstroError::InvalidInput(format!(
                "ayanamsa must be finite, got {ayanamsa}"
            )));
        }
        self.sign_entry(end_time, planet_id, &|_| Ok(ayanamsa), false)
    }

    /// [`Self::find_previous_planet_sidereal_sign_entry`] with the ayanamsa
    /// evaluated at every sampled instant. The result is then the entry as it
    /// happened, and does not move as `end_time` advances within the sign.
    /// A non-finite ayanamsa gives [`AstroError::InvalidInput`].
    pub fn find_previous_planet_sidereal_sign_entry_with(
        &self,
        end_time: DateTime<Utc>,
        planet_id: i32,
        ayanamsa_at: impl Fn(DateTime<Utc>) -> Result<f64, AstroError>,
    ) -> Result<DateTime<Utc>, AstroError> {
        let finite = |t| {
            let ayanamsa = ayanamsa_at(t)?;
            if ayanamsa.is_finite() {
                Ok(ayanamsa)
            } else {
                Err(AstroError::InvalidInput(format!(
                    "ayanamsa must be finite, got {ayanamsa}"
                )))
            }
        };
        self.sign_entry(end_time, planet_id, &finite, false)
    }

    /// Daily scan from `from` (forward or backward) for a sign change,
    /// bisected on whole seconds. Returns the first whole second with the new
    /// sign, so the result does not depend on the sub-day phase of `from`
    /// (backward, it may then be under 1 s after `from`).
    fn sign_entry(
        &self,
        from: DateTime<Utc>,
        planet_id: i32,
        ayanamsa_at: &dyn Fn(DateTime<Utc>) -> Result<f64, AstroError>,
        forward: bool,
    ) -> Result<DateTime<Utc>, AstroError> {
        let sign_at = |t| -> Result<i32, AstroError> {
            let longitude = self.get_planet_position(t, planet_id, 0)? - ayanamsa_at(t)?;
            Ok((longitude.rem_euclid(360.0) / 30.0).floor() as i32)
        };
        let day = if forward { DAY_SECS } else { -DAY_SECS };

        let mut near = from;
        let mut near_sign = sign_at(near)?;
        for _ in 0..SIGN_SCAN_DAYS {
            let far = shift(near, day)?;
            let far_sign = sign_at(far)?;
            if far_sign != near_sign {
                // Forward, `near_sign` is the old sign and stays at `low`;
                // backward, it is the new sign and stays at `high`.
                let (mut low, mut high) = if forward { (near, far) } else { (far, near) };
                // Widen the bracket to whole seconds before bisecting.
                low = low.with_nanosecond(0).unwrap_or(low);
                high = shift(high, i64::from(high.nanosecond() > 0))?
                    .with_nanosecond(0)
                    .unwrap_or(high);
                while (high - low).num_seconds() > 1 {
                    let mid = low + TimeDelta::seconds((high - low).num_seconds() / 2);
                    let on_near_side = sign_at(mid)? == near_sign;
                    if on_near_side == forward {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
                return Ok(high);
            }
            near = far;
            near_sign = far_sign;
        }

        Err(AstroError::NoConvergence(format!(
            "no sign entry of body {planet_id} within {SIGN_SCAN_DAYS} days {} {from}",
            if forward { "after" } else { "before" }
        )))
    }

    /// Latest new moon (apparent Moon − Sun longitude 0°) at or before
    /// `datetime`.
    ///
    /// - **Tolerance:** the elongation residual at the returned instant is at
    ///   most 2.3e-4°. That is the slowest Moon − Sun motion over 2 s, so the
    ///   conjunction is within 2 s.
    /// - **Direction:** the last conjunction at or before `datetime`; no
    ///   conjunction lies between the result and `datetime`. At the solver's
    ///   1 s resolution, a conjunction within about a second of `datetime`
    ///   may come back up to 1 s after `datetime`, as in earlier releases.
    ///   A conjunction further after `datetime` is never returned.
    /// - **Failure:** an epoch outside the ephemeris gives its error. No
    ///   verified conjunction gives [`AstroError::NoConvergence`].
    pub fn find_new_moon_before(
        &self,
        datetime: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, AstroError> {
        self.find_relative_conjunction_backward(datetime, 0.0)
    }

    /// Latest winter solstice (apparent solar longitude 270°) at or before
    /// `datetime`. Used to align the lunar calendar year.
    ///
    /// - **Tolerance:** the solar residual at the returned instant is at most
    ///   2.2e-5°, so the solstice is within 2 s.
    /// - **Direction:** at or before `datetime`; no solstice lies between the
    ///   result and `datetime`. One exception keeps earlier releases'
    ///   behaviour: if the solver lands up to 10 s after `datetime` (a
    ///   solstice within about a second of it), `datetime` itself is
    ///   returned.
    /// - **Failure:** an epoch outside the ephemeris gives its error. No
    ///   verified solstice gives [`AstroError::NoConvergence`].
    pub fn find_winter_solstice_before(
        &self,
        datetime: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, AstroError> {
        self.find_longitude_time_backward(datetime, 270.0)
    }

    /// Latest instant at or before `start_time` (up to 1 s after it) when the
    /// Moon − Sun elongation equals `target_diff`.
    fn find_relative_conjunction_backward(
        &self,
        start_time: DateTime<Utc>,
        target_diff: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        let elongation = |t| -> Result<f64, AstroError> {
            let sun = self.get_sun_longitude(t)?;
            let moon = self.get_planet_position(t, 1, 0)?;
            Ok((moon - sun + 360.0) % 360.0)
        };
        let mut gap = |t| elongation(t).map(|d| wrap180(target_diff - d));

        let e_start = elongation(start_time)?;
        let mut s = start_time;
        let mut e_s = e_start;
        // Normally one pass. A pass that lands after `s` moves `s` back a month.
        for pass in 0..3 {
            if pass > 0 {
                e_s = elongation(s)?;
            }
            // Seed: back by the elongation at the mean relative motion.
            let mut t = shift_f64(s, -((e_s / ELONGATION_NEWTON_SPEED) * 86400.0))?;
            let mut g_t = gap(t)?;
            for _ in 0..10 {
                if g_t.abs() < 0.000001 {
                    break;
                }
                let next = shift_f64(t, (g_t / ELONGATION_NEWTON_SPEED) * 86400.0)?;
                if next == t {
                    break;
                }
                t = next;
                g_t = gap(t)?;
            }

            if t > shift(s, 1)? {
                s = shift(t, -29 * DAY_SECS)?;
                continue;
            }
            // Latest: the elongation advanced less than 360° from `t` to
            // `start_time`. More would take at least (360° + e) / max speed.
            let latest = days_between(t, start_time) * ELONGATION_MAX_SPEED < 360.0 + e_start;
            if g_t.abs() <= ELONGATION_TOLERANCE_DEG && latest {
                return Ok(t);
            }
            break;
        }

        // Safeguard: scan back from the query in 12 h steps (≤ 7.8°).
        match scan_backward(&mut gap, start_time, DAY_SECS / 2, 64)? {
            Some(b) => bisect(&mut gap, b),
            None => Err(AstroError::NoConvergence(format!(
                "no Moon − Sun elongation {target_diff}° within 32 days before {start_time}"
            ))),
        }
    }

    /// Latest instant at or before `start_time` when the Sun reaches
    /// `target_long` (in [0°, 360°)). A Newton landing up to 10 s after
    /// `start_time` returns `start_time`.
    fn find_longitude_time_backward(
        &self,
        start_time: DateTime<Utc>,
        target_long: f64,
    ) -> Result<DateTime<Utc>, AstroError> {
        /// A Newton landing this close after the query counts as at the query.
        const AT_QUERY_SECS: i64 = 10;
        let sun = |t| self.get_sun_longitude(t);
        let mut gap = |t| sun(t).map(|lon| wrap180(target_long - lon));
        // Degrees the Sun has moved past the target, in [0°, 360°).
        let past_target = |t| -> Result<f64, AstroError> {
            let mut diff = sun(t)? - target_long;
            if diff < 0.0 {
                diff += 360.0;
            }
            Ok(diff)
        };

        let past_start = past_target(start_time)?;
        let mut s = start_time;
        let mut past_s = past_start;
        // Normally one pass. A pass that lands after `s` moves `s` back a year.
        for pass in 0..3 {
            if pass > 0 {
                past_s = past_target(s)?;
            }
            let mut t = shift_f64(s, -((past_s / SUN_NEWTON_SPEED) * 86400.0))?;
            let mut g_t = gap(t)?;
            for _ in 0..10 {
                if g_t.abs() < 0.000001 {
                    break;
                }
                let next = shift_f64(t, (g_t / SUN_NEWTON_SPEED) * 86400.0)?;
                if next == t {
                    break;
                }
                t = next;
                g_t = gap(t)?;
            }

            if t > s {
                if pass == 0 && (t - s).num_seconds() <= AT_QUERY_SECS {
                    if g_t.abs() <= SUN_TOLERANCE_DEG {
                        return Ok(start_time);
                    }
                    break;
                }
                s = shift(t, -360 * DAY_SECS)?;
                continue;
            }
            // Latest: the Sun moved less than 360° from `t` to `start_time`.
            let latest = days_between(t, start_time) * SUN_MAX_SPEED < 360.0 + past_start;
            if g_t.abs() <= SUN_TOLERANCE_DEG && latest {
                return Ok(t);
            }
            break;
        }

        // Safeguard: scan back from the query in 1-day steps.
        match scan_backward(&mut gap, start_time, DAY_SECS, 380)? {
            Some(b) => bisect(&mut gap, b),
            None => Err(AstroError::NoConvergence(format!(
                "Sun longitude {target_long}° not reached within 380 days before {start_time}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, s).unwrap()
    }

    fn sun_gap(e: &AstroEngine, t: DateTime<Utc>, target: f64) -> f64 {
        wrap180(target - e.get_sun_longitude(t).unwrap())
    }

    fn planet_gap(e: &AstroEngine, t: DateTime<Utc>, target: f64, id: i32) -> f64 {
        wrap180(target - e.get_planet_position(t, id, 0).unwrap())
    }

    /// A crossing of `target` by body `id` lies within `secs` of `t`.
    fn crossing_near(e: &AstroEngine, t: DateTime<Utc>, target: f64, id: i32, secs: i64) -> bool {
        let g = planet_gap(e, t, target, id);
        let before = planet_gap(e, t - Duration::seconds(secs), target, id);
        let after = planet_gap(e, t + Duration::seconds(secs), target, id);
        g.abs() <= PLANET_TOLERANCE_DEG || is_crossing(before, g) || is_crossing(g, after)
    }

    #[test]
    fn wrap180_matches_the_old_subtractions() {
        for d in [
            0.0, 179.9, 180.0, 180.1, -180.0, -180.1, 359.0, -359.0, 539.0, -539.0,
        ] {
            let mut old = d;
            while old > 180.0 {
                old -= 360.0;
            }
            while old < -180.0 {
                old += 360.0;
            }
            assert_eq!(wrap180(d).to_bits(), old.to_bits(), "{d}");
        }
        assert_eq!(wrap180(720.0 + 10.0), 10.0);
        assert_eq!(wrap180(-3600.0 - 10.0), -10.0);
        assert!(wrap180(f64::NAN).is_nan());
        assert!(wrap180(f64::INFINITY).is_nan());
    }

    #[test]
    fn sun_search_wraps_through_0_and_360() {
        let e = AstroEngine::new();
        // March equinox 2024 is 2024-03-20 03:06 UT.
        for start in [utc(2024, 3, 10, 0, 0, 0), utc(2024, 3, 30, 0, 0, 0)] {
            let base = e.find_time_for_longitude(start, 0.0).unwrap();
            assert!((base - utc(2024, 3, 20, 3, 6, 0)).num_seconds().abs() < 120);
            assert!(sun_gap(&e, base, 0.0).abs() <= SUN_TOLERANCE_DEG);
            // 360°, 720°, −360° and −0° name the same longitude.
            for target in [360.0, 720.0, -360.0, -0.0] {
                assert_eq!(e.find_time_for_longitude(start, target).unwrap(), base);
            }
            // Just either side of the seam.
            for target in [359.999_99, 0.000_01] {
                let t = e.find_time_for_longitude(start, target).unwrap();
                assert!(sun_gap(&e, t, target).abs() <= SUN_TOLERANCE_DEG);
                assert!((t - base).num_seconds().abs() < 5);
            }
        }
    }

    #[test]
    fn sun_search_returns_the_nearest_crossing() {
        let e = AstroEngine::new();
        let start = utc(2010, 6, 1, 0, 0, 0);
        let lon = e.get_sun_longitude(start).unwrap();
        for offset in [-170.0, -90.0, -1.0, 1.0, 90.0, 170.0] {
            let target = (lon + offset).rem_euclid(360.0);
            let t = e.find_time_for_longitude(start, target).unwrap();
            assert!(sun_gap(&e, t, target).abs() <= SUN_TOLERANCE_DEG);
            let days = days_between(start, t);
            assert_eq!(days.signum(), f64::signum(offset), "offset {offset}");
            assert!(
                days.abs() <= offset.abs() / SUN_MIN_SPEED,
                "offset {offset}: {days} d"
            );
        }
    }

    #[test]
    fn exact_event_instants_are_fixed_points() {
        let e = AstroEngine::new();
        let t = utc(1999, 8, 11, 11, 3, 0);
        let lon = e.get_sun_longitude(t).unwrap();
        assert_eq!(e.find_time_for_longitude(t, lon).unwrap(), t);
        let (moon, _) = e.get_planet_full(t, 1, 256).unwrap();
        assert_eq!(e.find_time_for_planet_longitude(t, moon, 1).unwrap(), t);

        let nm = e.find_new_moon_before(utc(2024, 4, 10, 0, 0, 0)).unwrap();
        // Total solar eclipse new moon: 2024-04-08 18:21 UT.
        assert!((nm - utc(2024, 4, 8, 18, 21, 0)).num_seconds().abs() < 120);
        let again = e.find_new_moon_before(nm + Duration::seconds(5)).unwrap();
        assert!((again - nm).num_seconds().abs() <= TOLERANCE_SECS);
        let earlier = e.find_new_moon_before(nm - Duration::seconds(3)).unwrap();
        assert!((nm - earlier).num_days() >= 29);
    }

    #[test]
    fn mercury_station_and_retrograde_crossings_are_verified() {
        let e = AstroEngine::new();
        // Mercury stationed retrograde on 2024-04-01 and direct on 2024-04-25,
        // crossing the 16°–27° Aries band three times.
        let station = utc(2024, 4, 1, 22, 0, 0);
        let (lon_station, speed) = e.get_planet_full(station, 2, 256).unwrap();
        assert!(speed.abs() < 0.05, "speed {speed}");
        for offset in [-5.0, -1.0, -0.2, -0.01] {
            let target = (lon_station + offset).rem_euclid(360.0);
            for start_days in [-25, -10, -2, 0, 2, 10, 25] {
                let start = station + Duration::days(start_days);
                let t = e.find_time_for_planet_longitude(start, target, 2).unwrap();
                assert!(
                    crossing_near(&e, t, target, 2, TOLERANCE_SECS),
                    "offset {offset} start {start}: {t} misses the target"
                );
            }
        }
        // A target just past the station longitude is never reached nearby:
        // the result is a verified crossing months away, not the station.
        let beyond = (lon_station + 0.5).rem_euclid(360.0);
        let t = e
            .find_time_for_planet_longitude(station, beyond, 2)
            .unwrap();
        assert!(crossing_near(&e, t, beyond, 2, TOLERANCE_SECS));
        assert!((t - station).num_days().abs() > 20);
    }

    #[test]
    fn retrograde_outer_planet_returns_are_verified() {
        let e = AstroEngine::new();
        // Saturn around its 2023 retrograde loop, Mars around its 2022 loop.
        for (id, base) in [
            (6, utc(2023, 6, 17, 0, 0, 0)),
            (4, utc(2022, 10, 30, 0, 0, 0)),
        ] {
            let (lon, _) = e.get_planet_full(base, id, 256).unwrap();
            for offset in [-3.0, -0.5, 0.5, 3.0] {
                let target = (lon + offset).rem_euclid(360.0);
                for start_days in [-120, -30, 0, 30, 120] {
                    let start = base + Duration::days(start_days);
                    let t = e.find_time_for_planet_longitude(start, target, id).unwrap();
                    assert!(
                        crossing_near(&e, t, target, id, TOLERANCE_SECS),
                        "body {id}"
                    );
                }
            }
        }
    }

    #[test]
    fn unreachable_targets_fail_with_no_convergence() {
        let e = AstroEngine::new();
        let start = utc(2000, 1, 1, 0, 0, 0);
        for id in [8, 9] {
            let lon = e.get_planet_position(start, id, 0).unwrap();
            let target = (lon + 180.0).rem_euclid(360.0);
            let err = e
                .find_time_for_planet_longitude(start, target, id)
                .unwrap_err();
            assert!(
                matches!(err, AstroError::NoConvergence(_)),
                "body {id}: {err}"
            );
        }
    }

    #[test]
    fn forced_non_convergence_is_reported() {
        let start = utc(2000, 1, 1, 0, 0, 0);
        // A residual that never changes sign: no bracket.
        let mut flat = |_t| Ok(42.0);
        assert!(scan_nearest(&mut flat, start, 42.0, DAY_SECS, 10)
            .unwrap()
            .is_none());
        assert!(scan_backward(&mut flat, start, DAY_SECS, 10)
            .unwrap()
            .is_none());
        // A residual that only flips across the ±180° seam is not a crossing.
        let mut seam = |t: DateTime<Utc>| Ok(if t < start { 179.0 } else { -179.0 });
        assert!(scan_nearest(&mut seam, start, -179.0, DAY_SECS, 5)
            .unwrap()
            .is_none());
        // Ephemeris errors propagate out of the scan.
        let mut failing = |_t| Err(AstroError::FfiError("boom".into()));
        assert!(scan_backward(&mut failing, start, DAY_SECS, 3).is_err());
        assert!(scan_nearest(&mut failing, start, 1.0, DAY_SECS, 3).is_err());
        // A direction that leaves coverage stops; the other still finds the crossing.
        let edge = start + Duration::days(2);
        let root = start - Duration::days(5);
        let mut one_sided = |t: DateTime<Utc>| {
            if t > edge {
                Err(AstroError::FfiError("outside coverage".into()))
            } else {
                Ok(-((t - root).num_seconds() as f64) * 1e-5)
            }
        };
        let g_start = one_sided(start).unwrap();
        let b = scan_nearest(&mut one_sided, start, g_start, DAY_SECS, 10)
            .unwrap()
            .unwrap();
        assert!(b.lo <= root && root <= b.hi);
        // Non-finite steps are rejected rather than truncated to zero.
        assert!(matches!(
            shift_f64(start, f64::NAN),
            Err(AstroError::NoConvergence(_))
        ));
        assert!(matches!(
            shift(start, i64::MAX),
            Err(AstroError::InvalidInput(_))
        ));
    }

    #[test]
    fn bisection_lands_within_a_second() {
        let root = utc(2000, 1, 1, 12, 0, 0);
        // An angular residual falling 1e-4° per second through zero at `root`.
        let mut g = |t: DateTime<Utc>| Ok(-((t - root).num_milliseconds() as f64) * 1e-7);
        let lo = root - Duration::days(3);
        let hi = root + Duration::hours(7);
        let b = Bracket {
            lo,
            g_lo: g(lo).unwrap(),
            hi,
            g_hi: g(hi).unwrap(),
        };
        let t = bisect(&mut g, b).unwrap();
        assert!((t - root).num_milliseconds().abs() <= 1000);
    }

    #[test]
    fn invalid_inputs_are_typed_errors() {
        let e = AstroEngine::new();
        let t = utc(2024, 1, 1, 0, 0, 0);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                e.find_time_for_longitude(t, bad),
                Err(AstroError::InvalidInput(_))
            ));
            assert!(matches!(
                e.find_time_for_planet_longitude(t, bad, 2),
                Err(AstroError::InvalidInput(_))
            ));
            assert!(matches!(
                e.find_previous_planet_sidereal_sign_entry(t, 0, bad),
                Err(AstroError::InvalidInput(_))
            ));
        }
        assert!(e.find_time_for_planet_longitude(t, 10.0, 99).is_err());
        assert!(e.find_next_planet_sign_entry(t, 17).is_err());
    }

    #[test]
    fn backward_searches_respect_their_direction() {
        let e = AstroEngine::new();
        let mut q = utc(1995, 1, 1, 0, 0, 0);
        for _ in 0..40 {
            let nm = e.find_new_moon_before(q).unwrap();
            assert!(nm <= q + Duration::seconds(1));
            assert!((q - nm).num_hours() < 30 * 24, "{q}: {nm}");
            let next = e.find_new_moon_before(nm + Duration::days(35)).unwrap();
            assert!(next > q, "a new moon was skipped before {q}");

            let ws = e.find_winter_solstice_before(q).unwrap();
            assert!(ws <= q);
            assert!(sun_gap(&e, ws, 270.0).abs() <= SUN_TOLERANCE_DEG || ws == q);
            assert!((q - ws).num_days() < 366);
            q += Duration::days(47) + Duration::seconds(12_345);
        }

        let ws = e
            .find_winter_solstice_before(utc(2020, 12, 31, 0, 0, 0))
            .unwrap();
        // 2020 December solstice: 10:02 UT on the 21st.
        assert!((ws - utc(2020, 12, 21, 10, 2, 0)).num_seconds().abs() < 120);
        let again = e
            .find_winter_solstice_before(ws + Duration::seconds(5))
            .unwrap();
        assert!((again - ws).num_seconds().abs() <= TOLERANCE_SECS);
        let prev = e
            .find_winter_solstice_before(ws - Duration::seconds(60))
            .unwrap();
        assert!((ws - prev).num_days() >= 365);
    }

    #[test]
    fn sign_entries_respect_their_direction() {
        let e = AstroEngine::new();
        let t = utc(2024, 4, 10, 0, 0, 0);
        for id in [0, 1, 2, 4] {
            let next = e.find_next_planet_sign_entry(t, id).unwrap();
            let prev = e.find_previous_planet_sign_entry(t, id).unwrap();
            assert!(next > t && prev <= t, "body {id}");
            let sign = |t| (e.get_planet_position(t, id, 0).unwrap() / 30.0).floor();
            for entry in [next, prev] {
                assert_ne!(sign(entry - Duration::seconds(2)), sign(entry), "body {id}");
            }
        }
    }

    #[test]
    fn bce_epochs_and_coverage_edges() {
        let e = AstroEngine::new();
        // Deep BCE epochs inside coverage solve and verify.
        for year in [-3099, -2999, -1500] {
            let start = utc(year, 6, 1, 0, 0, 0);
            for target in [0.0, 90.0, 180.0, 270.0] {
                let t = e.find_time_for_longitude(start, target).unwrap();
                assert!(sun_gap(&e, t, target).abs() <= SUN_TOLERANCE_DEG);
            }
            let nm = e.find_new_moon_before(start).unwrap();
            assert!(nm <= start && (start - nm).num_days() < 30);
            let (lon, _) = e.get_planet_full(start, 2, 256).unwrap();
            let t = e
                .find_time_for_planet_longitude(start, (lon + 3.0) % 360.0, 2)
                .unwrap();
            assert!(crossing_near(&e, t, (lon + 3.0) % 360.0, 2, TOLERANCE_SECS));
        }
        // Before 3100 BCE there is no ephemeris: errors, not guesses.
        let too_early = utc(-3101, 6, 1, 0, 0, 0);
        assert!(e.find_time_for_longitude(too_early, 90.0).is_err());
        assert!(e.find_new_moon_before(too_early).is_err());
        assert!(e.find_winter_solstice_before(too_early).is_err());
        // Coverage starts in late 3102 BCE: that year's Liqiu (Sun at 135°) is out.
        assert!(e.find_solar_term_time(too_early, 12).is_err());
        assert!(e.find_next_planet_sign_entry(too_early, 0).is_err());
        // A search that would cross the far-future edge fails too.
        let edge = utc(6000, 3, 1, 0, 0, 0);
        assert!(e.find_time_for_longitude(edge, 90.0).is_err());
        assert!(e.find_solar_term_time(edge, 0).is_err());
    }
}
