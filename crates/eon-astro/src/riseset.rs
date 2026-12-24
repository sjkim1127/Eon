//! Rise, set, meridian transit and twilight of the Sun and Moon on Eon's own
//! apparent positions, the same ones the charts use.
//!
//! # Conventions
//!
//! - **Positions.** Apparent geocentric place of date: the Sun from the frame's
//!   VSOP87A Earth, the Moon from the same lunar series as the charts, turned
//!   into equatorial coordinates with the true obliquity. Sidereal time is
//!   Greenwich apparent sidereal time.
//! - **Observer.** WGS84 ellipsoid, geodetic latitude, east-positive longitude,
//!   at [`Observer::height_above_horizon_m`] above sea level, with the ground
//!   taken at sea level.
//! - **Time.** `DateTime<Utc>` is used as UT1, as everywhere in Eon. Instants
//!   are rounded to the nearest whole second.
//! - **Events.** See [`DiscReference`] and [`TwilightKind`]. A transit is the
//!   upper culmination, with the airless altitude of the centre.
//! - **Windows.** Half open, `[start, end)`, at most 40 days. No crossing is not
//!   an error: [`HorizonCrossings::above_at_start`] tells polar day from polar
//!   night.
//!
//! Atmospheric conditions (pressure, temperature) are not modelled. Where a body
//! only grazes the horizon (near the polar circles), a few tenths of an
//! arcminute of refraction move an event by minutes and can create or remove
//! it, so such times are uncertain by nature. Far from J2000 the clock times
//! also carry the uncertainty of ΔT, hours before about 1000 BCE.
//!
//! The observer reduction and the topocentric correction follow Meeus,
//! *Astronomical Algorithms*, 2nd ed., ch. 11 and 40; the almanac refraction of
//! 34' follows ch. 15.

use chrono::{DateTime, TimeDelta, Utc};

use crate::{AstroEngine, AstroError};

/// Luminary whose events are searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiseBody {
    /// The Sun.
    Sun,
    /// The Moon.
    Moon,
}

/// What "rising" and "setting" refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiscReference {
    /// Upper limb with 34' of refraction, the almanac standard.
    #[default]
    UpperLimb,
    /// Centre of the disc, no refraction (the Indian "Hindu rising").
    Centre,
}

/// Twilight, by the geometric altitude of the Sun's centre. No refraction,
/// semidiameter or horizon dip applies, and the observer is at height 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwilightKind {
    /// Sun 6° below the horizon.
    Civil,
    /// Sun 12° below the horizon.
    Nautical,
    /// Sun 18° below the horizon.
    Astronomical,
}

impl TwilightKind {
    /// Altitude of the Sun's centre that bounds this twilight, degrees.
    pub const fn sun_altitude_deg(self) -> f64 {
        match self {
            Self::Civil => -6.0,
            Self::Nautical => -12.0,
            Self::Astronomical => -18.0,
        }
    }
}

/// A place on the WGS84 ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observer {
    /// Geodetic latitude in degrees, -90..=90, north positive.
    pub latitude: f64,
    /// Longitude in degrees, -180..=180, east positive.
    pub longitude: f64,
    /// Height above the visible horizon in metres, 0..=100_000. It lowers the
    /// horizon by the dip angle.
    pub height_above_horizon_m: f64,
}

impl Observer {
    /// An observer on the horizon (height 0).
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            height_above_horizon_m: 0.0,
        }
    }

    /// The same place `metres` above the visible horizon.
    pub fn with_height_above_horizon(mut self, metres: f64) -> Self {
        self.height_above_horizon_m = metres;
        self
    }
}

/// One rising or setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HorizonCrossing {
    /// Instant of the event.
    pub at: DateTime<Utc>,
    /// Upwards (rise, dawn) rather than downwards (set, dusk).
    pub rising: bool,
}

/// The crossings of one window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HorizonCrossings {
    /// Crossings in ascending time order.
    pub crossings: Vec<HorizonCrossing>,
    /// Whether the body was above the threshold at the window start. With no
    /// crossing this tells polar day (`true`) from polar night (`false`).
    pub above_at_start: bool,
}

/// An upper culmination (meridian transit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Culmination {
    /// Instant the local hour angle crosses 0.
    pub at: DateTime<Utc>,
    /// Airless topocentric altitude of the centre, degrees.
    pub altitude_deg: f64,
}

const AU_KM: f64 = 149_597_870.7;
const SUN_RADIUS_KM: f64 = 695_700.0;
const MOON_RADIUS_KM: f64 = 1_737.4;
const WGS84_A_KM: f64 = 6_378.137;
const WGS84_F: f64 = 1.0 / 298.257_223_563;
const REFRACTION_DEG: f64 = 34.0 / 60.0;
const STEP_S: f64 = 3600.0;
const MAX_WINDOW_S: i64 = 40 * 86_400;
const MAX_HEIGHT_M: f64 = 100_000.0;

/// A body as the observer sees it at one instant.
struct Sky {
    /// Geometric (airless) topocentric altitude of the centre, degrees.
    altitude: f64,
    /// Local hour angle, degrees in [-180, 180).
    hour_angle: f64,
    distance_km: f64,
}

fn sky(body: RiseBody, jd_ut: f64, observer: Observer) -> Sky {
    let jd_tt = crate::ephemeris::jd_tt(jd_ut);
    let id = match body {
        RiseBody::Sun => 0,
        RiseBody::Moon => 1,
    };
    let (lambda, beta, dist_au) = crate::frame::sun_moon_geocentric(jd_tt, id);
    let eps = crate::frame::true_obliquity(jd_tt);
    let (sl, cl) = lambda.sin_cos();
    let (sb, cb) = beta.sin_cos();
    let (se, ce) = eps.sin_cos();
    let d = dist_au * AU_KM;
    let x = d * cb * cl;
    let y = d * (cb * sl * ce - sb * se);
    let z = d * (cb * sl * se + sb * ce);

    let t = (jd_tt - 2_451_545.0) / 36_525.0;
    let theta = (xalen_coords::gast_deg(jd_ut, t) + observer.longitude).to_radians();
    let phi = observer.latitude.to_radians();
    let u = ((1.0 - WGS84_F) * phi.tan()).atan();
    let h_a = observer.height_above_horizon_m / 1000.0 / WGS84_A_KM;
    let rho_cos = u.cos() + h_a * phi.cos();
    let rho_sin = (1.0 - WGS84_F) * u.sin() + h_a * phi.sin();
    let tx = x - WGS84_A_KM * rho_cos * theta.cos();
    let ty = y - WGS84_A_KM * rho_cos * theta.sin();
    let tz = z - WGS84_A_KM * rho_sin;

    let distance_km = (tx * tx + ty * ty + tz * tz).sqrt();
    let dec = (tz / distance_km).clamp(-1.0, 1.0).asin();
    let ha = theta - ty.atan2(tx);
    let altitude = (phi.sin() * dec.sin() + phi.cos() * dec.cos() * ha.cos())
        .clamp(-1.0, 1.0)
        .asin();
    Sky {
        altitude: altitude.to_degrees(),
        hour_angle: (ha.to_degrees() + 180.0).rem_euclid(360.0) - 180.0,
        distance_km,
    }
}

// Horizon dip after astronomy-engine `HorizonDipAngle`
// (MIT, Copyright (c) 2019-2025 Don Cross, https://github.com/cosinekitty/astronomy).
fn dip_deg(observer: Observer) -> f64 {
    let h = observer.height_above_horizon_m;
    if h <= 0.0 {
        return 0.0;
    }
    let phi = observer.latitude.to_radians();
    let f = 0.996_647_180_302_104_f64;
    let a = 6378.1366_f64;
    let c = 1.0 / phi.cos().hypot(phi.sin() * f);
    let s = c * f * f;
    let radius_m = 1000.0 * (a * c * phi.cos()).hypot(a * s * phi.sin());
    let k = 0.175 * (1.0 - (6.5e-3 / 283.15) * (h - (2.0 / 3.0) * h)).powf(3.256);
    ((2.0 * (1.0 - k) * h / radius_m).sqrt() / (1.0 - k)).to_degrees()
}

/// Bisects a sign change of `f` in `[lo, hi]` to 0.05 s.
fn bisect(f: &impl Fn(f64) -> f64, mut lo: f64, mut hi: f64, lo_negative: bool) -> f64 {
    while hi - lo > 0.05 {
        let mid = 0.5 * (lo + hi);
        if (f(mid) < 0.0) == lo_negative {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Golden-section search for the maximum of `sign * f` on `[a, b]`, to 1 s.
fn extremum(f: &impl Fn(f64) -> f64, mut a: f64, mut b: f64, sign: f64) -> f64 {
    let g = (5.0_f64.sqrt() - 1.0) / 2.0;
    let mut c1 = b - g * (b - a);
    let mut c2 = a + g * (b - a);
    let mut f1 = sign * f(c1);
    let mut f2 = sign * f(c2);
    while b - a > 1.0 {
        if f1 < f2 {
            a = c1;
            c1 = c2;
            f1 = f2;
            c2 = a + g * (b - a);
            f2 = sign * f(c2);
        } else {
            b = c2;
            c2 = c1;
            f2 = f1;
            c1 = b - g * (b - a);
            f1 = sign * f(c1);
        }
    }
    0.5 * (a + b)
}

/// Sign changes of `f` over `[0, span)` seconds as `(rising, t)`. Extrema are
/// refined first, so grazing events shorter than the sampling step are found.
fn sign_changes(span: f64, f: impl Fn(f64) -> f64) -> Vec<(bool, f64)> {
    let n = (span / STEP_S).ceil() as usize;
    let mut xs = vec![-STEP_S];
    xs.extend((0..=n).map(|i| (i as f64 * STEP_S).min(span)));
    xs.push(span + STEP_S);
    let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();

    let mut points: Vec<(f64, f64)> = xs
        .iter()
        .zip(&ys)
        .filter(|(x, _)| (0.0..=span).contains(*x))
        .map(|(&x, &y)| (x, y))
        .collect();
    for i in 1..xs.len() - 1 {
        let is_max = ys[i] >= ys[i - 1] && ys[i] >= ys[i + 1];
        let is_min = ys[i] <= ys[i - 1] && ys[i] <= ys[i + 1];
        if is_max || is_min {
            let sign = if is_max { 1.0 } else { -1.0 };
            let x = extremum(&f, xs[i - 1], xs[i + 1], sign);
            if x > 0.0 && x < span {
                points.push((x, f(x)));
            }
        }
    }
    points.sort_by(|p, q| p.0.total_cmp(&q.0));

    // Between consecutive points `f` is monotonic: one event per sign change.
    points
        .windows(2)
        .filter(|w| (w[0].1 < 0.0) != (w[1].1 < 0.0))
        .map(|w| (w[0].1 < 0.0, bisect(&f, w[0].0, w[1].0, w[0].1 < 0.0)))
        .filter(|&(_, x)| x >= 0.0 && x < span)
        .collect()
}

/// A validated search window.
struct Window {
    jd0: f64,
    /// Length in seconds.
    span: f64,
    start: DateTime<Utc>,
}

impl Window {
    fn new(
        observer: Observer,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Self, AstroError> {
        let Observer {
            latitude,
            longitude,
            height_above_horizon_m: height,
        } = observer;
        if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
            return Err(AstroError::InvalidCoordinates);
        }
        if !(0.0..=MAX_HEIGHT_M).contains(&height) {
            return Err(AstroError::InvalidInput(format!(
                "height above horizon must be 0..={MAX_HEIGHT_M} m, got {height}"
            )));
        }
        let length = end - start;
        if end <= start || length > TimeDelta::seconds(MAX_WINDOW_S) {
            return Err(AstroError::InvalidInput(
                "window must be positive and at most 40 days".into(),
            ));
        }
        let jd0 = 2_440_587.5
            + (start.timestamp() as f64 + f64::from(start.timestamp_subsec_nanos()) * 1e-9)
                / 86_400.0;
        let span = length.num_milliseconds() as f64 / 1000.0;
        // The search samples one step beyond both ends.
        let margin = STEP_S / 86_400.0;
        if crate::ephemeris::jd_tt(jd0 - margin) < crate::ephemeris::EXTENDED_START_JD_TT
            || crate::ephemeris::jd_tt(jd0 + span / 86_400.0 + margin)
                > crate::ephemeris::VSOP87_END_JD_TT
        {
            return Err(AstroError::FfiError(format!(
                "ephemeris is not available at JD {jd0}"
            )));
        }
        Ok(Self { jd0, span, start })
    }

    fn jd(&self, sec: f64) -> f64 {
        self.jd0 + sec / 86_400.0
    }

    /// The instant `sec` seconds into the window, to the nearest whole second.
    fn instant(&self, sec: f64) -> DateTime<Utc> {
        let nanos = self.start.timestamp_subsec_nanos();
        let whole = (f64::from(nanos) * 1e-9 + sec + 0.5).floor() as i64;
        self.start - TimeDelta::nanoseconds(nanos.into()) + TimeDelta::seconds(whole)
    }

    fn horizon(&self, residual: impl Fn(f64) -> f64) -> HorizonCrossings {
        let above_at_start = residual(0.0) >= 0.0;
        let crossings = sign_changes(self.span, residual)
            .into_iter()
            .map(|(rising, x)| HorizonCrossing {
                at: self.instant(x),
                rising,
            })
            .collect();
        HorizonCrossings {
            crossings,
            above_at_start,
        }
    }
}

impl AstroEngine {
    /// Rising and setting of `body` in `[start, end)`, in ascending order.
    ///
    /// A window without a crossing is not an error; see
    /// [`HorizonCrossings::above_at_start`].
    ///
    /// # Errors
    /// [`AstroError::InvalidCoordinates`] for a place off the globe,
    /// [`AstroError::InvalidInput`] for an empty window, one over 40 days or a
    /// height outside 0..=100 000 m, and [`AstroError::FfiError`] outside the
    /// ephemeris.
    pub fn find_horizon_crossings(
        &self,
        body: RiseBody,
        disc: DiscReference,
        observer: Observer,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<HorizonCrossings, AstroError> {
        let window = Window::new(observer, start, end)?;
        let dip = dip_deg(observer);
        let radius = match body {
            RiseBody::Sun => SUN_RADIUS_KM,
            RiseBody::Moon => MOON_RADIUS_KM,
        };
        Ok(window.horizon(|sec| {
            let s = sky(body, window.jd(sec), observer);
            let lift = match disc {
                DiscReference::UpperLimb => {
                    (radius / s.distance_km).asin().to_degrees() + REFRACTION_DEG
                }
                DiscReference::Centre => 0.0,
            };
            s.altitude + lift + dip
        }))
    }

    /// Dawn (`rising`) and dusk of the Sun's centre through the altitude of
    /// `kind`. The observer's height does not apply.
    ///
    /// # Errors
    /// As [`AstroEngine::find_horizon_crossings`].
    pub fn find_twilight_crossings(
        &self,
        kind: TwilightKind,
        observer: Observer,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<HorizonCrossings, AstroError> {
        let observer = Observer {
            height_above_horizon_m: 0.0,
            ..observer
        };
        let window = Window::new(observer, start, end)?;
        let altitude = kind.sun_altitude_deg();
        Ok(window.horizon(|sec| sky(RiseBody::Sun, window.jd(sec), observer).altitude - altitude))
    }

    /// Upper culminations of `body` in `[start, end)`, in ascending order,
    /// including those below the horizon.
    ///
    /// # Errors
    /// As [`AstroEngine::find_horizon_crossings`].
    pub fn find_culminations(
        &self,
        body: RiseBody,
        observer: Observer,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<Culmination>, AstroError> {
        let window = Window::new(observer, start, end)?;
        let hour_angle = |sec: f64| sky(body, window.jd(sec), observer).hour_angle;
        let n = (window.span / STEP_S).ceil() as usize;
        let mut out = Vec::new();
        let (mut x0, mut h0) = (0.0, hour_angle(0.0));
        for i in 1..=n {
            let x1 = (i as f64 * STEP_S).min(window.span);
            let h1 = hour_angle(x1);
            // East to west: a jump of 180° or more is the wrap at ±180°.
            if h0 < 0.0 && h1 >= 0.0 && h1 - h0 < 180.0 {
                let x = bisect(&hour_angle, x0, x1, true);
                if x < window.span {
                    out.push(Culmination {
                        at: window.instant(x),
                        altitude_deg: sky(body, window.jd(x), observer).altitude,
                    });
                }
            }
            x0 = x1;
            h0 = h1;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// Expected events of one body; `transit` is `None` when the vector does not
    /// state it and `Some(None)` when there must be none.
    struct Events {
        rise: &'static [&'static str],
        set: &'static [&'static str],
        transit: Option<Option<(&'static str, f64)>>,
    }

    /// Dawns and dusks.
    type Twilight = Option<(&'static [&'static str], &'static [&'static str])>;

    struct Day {
        name: &'static str,
        lat: f64,
        lon: f64,
        start: &'static str,
        end: &'static str,
        height_m: f64,
        centre: bool,
        sun: Events,
        moon: Events,
        civil: Twilight,
        nautical: Twilight,
        astronomical: Twilight,
    }

    // Provenance: astronomy-engine 2.1.19 (MIT), cross-checked against the USNO
    // API, Skyfield 1.55 + DE440s and Swiss Ephemeris. All times are UTC and
    // `start`/`end` is the local civil day.
    const DAYS: &[Day] = &[
        Day {
            name: "seoul_equinox",
            lat: 37.5665,
            lon: 126.978,
            start: "2024-03-19T15:00:00Z",
            end: "2024-03-20T15:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-03-19T21:35:39Z"],
                set: &["2024-03-20T09:43:58Z"],
                transit: Some(Some(("2024-03-20T03:39:30Z", 52.441))),
            },
            moon: Events {
                rise: &["2024-03-20T04:53:27Z"],
                set: &["2024-03-19T19:17:54Z"],
                transit: Some(Some(("2024-03-20T12:27:13Z", 75.018))),
            },
            civil: Some((&["2024-03-19T21:09:35Z"], &["2024-03-20T10:10:05Z"])),
            nautical: Some((&["2024-03-19T20:39:07Z"], &["2024-03-20T10:40:38Z"])),
            astronomical: Some((&["2024-03-19T20:08:12Z"], &["2024-03-20T11:11:37Z"])),
        },
        Day {
            name: "london_solstice",
            lat: 51.5074,
            lon: -0.1278,
            start: "2024-06-20T23:00:00Z",
            end: "2024-06-21T23:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-06-21T03:43:14Z"],
                set: &["2024-06-21T20:21:36Z"],
                transit: Some(Some(("2024-06-21T12:02:26Z", 61.929))),
            },
            moon: Events {
                rise: &["2024-06-21T20:44:03Z"],
                set: &["2024-06-21T02:24:25Z"],
                transit: Some(Some(("2024-06-20T23:01:26Z", 10.307))),
            },
            civil: Some((&["2024-06-21T02:55:26Z"], &["2024-06-21T21:09:24Z"])),
            nautical: Some((&["2024-06-21T01:40:46Z"], &["2024-06-21T22:24:02Z"])),
            astronomical: Some((&[], &[])),
        },
        Day {
            name: "sydney_dec",
            lat: -33.8688,
            lon: 151.2093,
            start: "2024-12-20T13:00:00Z",
            end: "2024-12-21T13:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-12-20T18:40:50Z"],
                set: &["2024-12-21T09:05:40Z"],
                transit: Some(Some(("2024-12-21T01:53:15Z", 79.569))),
            },
            moon: Events {
                rise: &[],
                set: &["2024-12-21T00:10:05Z"],
                transit: Some(Some(("2024-12-20T18:28:49Z", 43.913))),
            },
            civil: Some((&["2024-12-20T18:11:42Z"], &["2024-12-21T09:34:48Z"])),
            nautical: Some((&["2024-12-20T17:35:48Z"], &["2024-12-21T10:10:42Z"])),
            astronomical: Some((&["2024-12-20T16:56:28Z"], &["2024-12-21T10:50:02Z"])),
        },
        Day {
            name: "quito_sep",
            lat: -0.1807,
            lon: -78.4678,
            start: "2024-09-22T05:00:00Z",
            end: "2024-09-23T05:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-09-22T11:03:05Z"],
                set: &["2024-09-22T23:09:33Z"],
                transit: Some(Some(("2024-09-22T17:06:19Z", 89.89))),
            },
            moon: Events {
                rise: &["2024-09-23T03:35:32Z"],
                set: &["2024-09-22T15:03:59Z"],
                transit: Some(Some(("2024-09-22T08:50:27Z", 65.357))),
            },
            civil: Some((&["2024-09-22T10:42:26Z"], &["2024-09-22T23:30:13Z"])),
            nautical: Some((&["2024-09-22T10:18:26Z"], &["2024-09-22T23:54:13Z"])),
            astronomical: Some((&["2024-09-22T09:54:26Z"], &["2024-09-23T00:18:13Z"])),
        },
        Day {
            name: "newyork_dst_23h",
            lat: 40.7128,
            lon: -74.006,
            start: "2024-03-10T05:00:00Z",
            end: "2024-03-11T04:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-03-10T11:14:54Z"],
                set: &["2024-03-10T22:57:56Z"],
                transit: Some(Some(("2024-03-10T17:06:05Z", 45.567))),
            },
            moon: Events {
                rise: &["2024-03-10T11:33:52Z"],
                set: &["2024-03-10T23:33:52Z"],
                transit: Some(Some(("2024-03-10T17:27:24Z", 45.185))),
            },
            civil: Some((&["2024-03-10T10:47:39Z"], &["2024-03-10T23:25:14Z"])),
            nautical: Some((&["2024-03-10T10:15:58Z"], &["2024-03-10T23:56:59Z"])),
            astronomical: Some((&["2024-03-10T09:44:01Z"], &["2024-03-11T00:29:01Z"])),
        },
        Day {
            name: "seoul_moon_waning",
            lat: 37.5665,
            lon: 126.978,
            start: "2024-04-01T15:00:00Z",
            end: "2024-04-02T15:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-04-01T21:16:03Z"],
                set: &["2024-04-02T09:55:46Z"],
                transit: Some(Some(("2024-04-02T03:35:36Z", 57.522))),
            },
            moon: Events {
                rise: &["2024-04-01T17:01:48Z"],
                set: &["2024-04-02T02:05:46Z"],
                transit: Some(Some(("2024-04-01T21:33:01Z", 23.216))),
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "tromso_midnight_sun",
            lat: 69.6492,
            lon: 18.9553,
            start: "2024-06-20T22:00:00Z",
            end: "2024-06-21T22:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &[],
                set: &[],
                transit: Some(Some(("2024-06-21T10:46:05Z", 43.786))),
            },
            moon: Events {
                rise: &[],
                set: &[],
                transit: Some(None),
            },
            civil: Some((&[], &[])),
            nautical: Some((&[], &[])),
            astronomical: Some((&[], &[])),
        },
        Day {
            name: "tromso_polar_night",
            lat: 69.6492,
            lon: 18.9553,
            start: "2024-12-20T23:00:00Z",
            end: "2024-12-21T23:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &[],
                set: &[],
                transit: Some(Some(("2024-12-21T10:42:27Z", -3.09))),
            },
            moon: Events {
                rise: &["2024-12-21T21:04:12Z"],
                set: &["2024-12-21T11:10:18Z"],
                transit: Some(Some(("2024-12-21T03:33:12Z", 29.032))),
            },
            civil: Some((&["2024-12-21T08:31:32Z"], &["2024-12-21T12:53:22Z"])),
            nautical: Some((&["2024-12-21T06:46:58Z"], &["2024-12-21T14:37:55Z"])),
            astronomical: Some((&["2024-12-21T05:28:35Z"], &["2024-12-21T15:56:18Z"])),
        },
        Day {
            name: "longyearbyen_dec",
            lat: 78.2232,
            lon: 15.6267,
            start: "2024-12-20T23:00:00Z",
            end: "2024-12-21T23:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &[],
                set: &[],
                transit: Some(Some(("2024-12-21T10:55:46Z", -11.664))),
            },
            moon: Events {
                rise: &["2024-12-21T20:25:27Z"],
                set: &["2024-12-21T12:32:53Z"],
                transit: Some(Some(("2024-12-21T03:46:54Z", 20.347))),
            },
            civil: Some((&[], &[])),
            nautical: Some((&["2024-12-21T09:58:51Z"], &["2024-12-21T11:52:41Z"])),
            astronomical: Some((&["2024-12-21T06:37:24Z"], &["2024-12-21T15:14:08Z"])),
        },
        Day {
            name: "reykjavik_june",
            lat: 64.1466,
            lon: -21.9426,
            start: "2024-06-21T00:00:00Z",
            end: "2024-06-22T00:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-06-21T02:55:25Z"],
                set: &["2024-06-21T00:03:47Z"],
                transit: Some(Some(("2024-06-21T13:29:42Z", 49.289))),
            },
            moon: Events {
                rise: &[],
                set: &[],
                transit: Some(Some(("2024-06-21T00:32:09Z", -2.463))),
            },
            civil: Some((&[], &[])),
            nautical: Some((&[], &[])),
            astronomical: Some((&[], &[])),
        },
        Day {
            name: "tromso_56min_night",
            lat: 69.6492,
            lon: 18.9553,
            start: "2024-05-16T22:00:00Z",
            end: "2024-05-17T22:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-05-16T23:08:25Z"],
                set: &["2024-05-16T22:11:52Z"],
                transit: Some(Some(("2024-05-17T10:40:36Z", 39.84))),
            },
            moon: Events {
                rise: &["2024-05-17T11:11:17Z"],
                set: &["2024-05-17T01:45:28Z"],
                transit: Some(Some(("2024-05-17T18:35:01Z", 24.455))),
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "tromso_4min_night",
            lat: 69.57,
            lon: 18.9553,
            start: "2024-05-17T22:00:00Z",
            end: "2024-05-18T22:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-05-17T22:42:26Z"],
                set: &["2024-05-17T22:37:58Z"],
                transit: Some(Some(("2024-05-18T10:40:38Z", 40.138))),
            },
            moon: Events {
                rise: &["2024-05-18T12:58:25Z"],
                set: &["2024-05-18T01:20:49Z"],
                transit: Some(Some(("2024-05-18T19:13:53Z", 18.715))),
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "tromso_51min_day",
            lat: 69.6492,
            lon: 18.9553,
            start: "2024-11-25T23:00:00Z",
            end: "2024-11-26T23:00:00Z",
            height_m: 0.0,
            centre: false,
            sun: Events {
                rise: &["2024-11-26T10:05:35Z"],
                set: &["2024-11-26T10:56:51Z"],
                transit: Some(Some(("2024-11-26T10:31:35Z", -0.721))),
            },
            moon: Events {
                rise: &["2024-11-26T01:19:25Z"],
                set: &["2024-11-26T12:04:18Z"],
                transit: Some(Some(("2024-11-26T06:56:04Z", 15.296))),
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "seoul_centre",
            lat: 37.5665,
            lon: 126.978,
            start: "2024-03-19T15:00:00Z",
            end: "2024-03-20T15:00:00Z",
            height_m: 0.0,
            centre: true,
            sun: Events {
                rise: &["2024-03-19T21:39:52Z"],
                set: &["2024-03-20T09:39:45Z"],
                transit: None,
            },
            moon: Events {
                rise: &["2024-03-20T04:58:26Z"],
                set: &["2024-03-19T19:12:56Z"],
                transit: None,
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "london_centre",
            lat: 51.5074,
            lon: -0.1278,
            start: "2024-06-20T23:00:00Z",
            end: "2024-06-21T23:00:00Z",
            height_m: 0.0,
            centre: true,
            sun: Events {
                rise: &["2024-06-21T03:50:14Z"],
                set: &["2024-06-21T20:14:37Z"],
                transit: None,
            },
            moon: Events {
                rise: &["2024-06-21T20:52:49Z"],
                set: &["2024-06-21T02:16:06Z"],
                transit: None,
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "quito_centre",
            lat: -0.1807,
            lon: -78.4678,
            start: "2024-09-22T05:00:00Z",
            end: "2024-09-23T05:00:00Z",
            height_m: 0.0,
            centre: true,
            sun: Events {
                rise: &["2024-09-22T11:06:25Z"],
                set: &["2024-09-22T23:06:14Z"],
                transit: None,
            },
            moon: Events {
                rise: &["2024-09-23T03:39:25Z"],
                set: &["2024-09-22T15:00:09Z"],
                transit: None,
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "seoul_1000m",
            lat: 37.5665,
            lon: 126.978,
            start: "2024-03-19T15:00:00Z",
            end: "2024-03-20T15:00:00Z",
            height_m: 1000.0,
            centre: false,
            sun: Events {
                rise: &["2024-03-19T21:30:02Z"],
                set: &["2024-03-20T09:49:35Z"],
                transit: None,
            },
            moon: Events {
                rise: &["2024-03-20T04:46:36Z"],
                set: &["2024-03-19T19:24:47Z"],
                transit: None,
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "london_1000m",
            lat: 51.5074,
            lon: -0.1278,
            start: "2024-06-20T23:00:00Z",
            end: "2024-06-21T23:00:00Z",
            height_m: 1000.0,
            centre: false,
            sun: Events {
                rise: &["2024-06-21T03:33:35Z"],
                set: &["2024-06-21T20:31:15Z"],
                transit: None,
            },
            moon: Events {
                rise: &["2024-06-21T20:32:41Z"],
                set: &["2024-06-21T02:35:16Z"],
                transit: None,
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
        Day {
            name: "quito_1000m",
            lat: -0.1807,
            lon: -78.4678,
            start: "2024-09-22T05:00:00Z",
            end: "2024-09-23T05:00:00Z",
            height_m: 1000.0,
            centre: false,
            sun: Events {
                rise: &["2024-09-22T10:58:38Z"],
                set: &["2024-09-22T23:14:01Z"],
                transit: None,
            },
            moon: Events {
                rise: &["2024-09-23T03:30:21Z"],
                set: &["2024-09-22T15:09:07Z"],
                transit: None,
            },
            civil: None,
            nautical: None,
            astronomical: None,
        },
    ];

    fn utc(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&Utc)
    }

    /// Event tolerance in seconds.
    fn tolerance(day: &Day) -> i64 {
        match day.name {
            "tromso_4min_night" | "tromso_56min_night" => 90,
            _ if day.lat.abs() > 60.0 => 30,
            _ => 10,
        }
    }

    fn assert_times(label: &str, got: &[DateTime<Utc>], want: &[&str], tolerance: i64) {
        assert_eq!(got.len(), want.len(), "{label}: {got:?} vs {want:?}");
        for (got, want) in got.iter().zip(want) {
            let diff = (*got - utc(want)).num_seconds();
            assert!(
                diff.abs() <= tolerance,
                "{label}: {got} vs {want} ({diff} s)"
            );
        }
    }

    fn split(found: &HorizonCrossings) -> (Vec<DateTime<Utc>>, Vec<DateTime<Utc>>) {
        let pick = |rising: bool| {
            found
                .crossings
                .iter()
                .filter(|c| c.rising == rising)
                .map(|c| c.at)
                .collect()
        };
        (pick(true), pick(false))
    }

    fn observer(day: &Day) -> Observer {
        Observer::new(day.lat, day.lon).with_height_above_horizon(day.height_m)
    }

    fn crossings(day: &Day, body: RiseBody) -> HorizonCrossings {
        let disc = if day.centre {
            DiscReference::Centre
        } else {
            DiscReference::UpperLimb
        };
        AstroEngine::new()
            .find_horizon_crossings(body, disc, observer(day), utc(day.start), utc(day.end))
            .unwrap()
    }

    fn twilight(day: &Day, kind: TwilightKind) -> HorizonCrossings {
        AstroEngine::new()
            .find_twilight_crossings(kind, observer(day), utc(day.start), utc(day.end))
            .unwrap()
    }

    fn culminations(day: &Day, body: RiseBody) -> Vec<Culmination> {
        AstroEngine::new()
            .find_culminations(body, observer(day), utc(day.start), utc(day.end))
            .unwrap()
    }

    fn day(name: &str) -> &'static Day {
        DAYS.iter().find(|d| d.name == name).unwrap()
    }

    #[test]
    fn rises_sets_and_transits_match_the_oracle() {
        for d in DAYS {
            let tolerance = tolerance(d);
            for (body, want) in [(RiseBody::Sun, &d.sun), (RiseBody::Moon, &d.moon)] {
                let label = format!("{} {body:?}", d.name);
                let found = crossings(d, body);
                assert!(
                    found.crossings.windows(2).all(|w| w[0].at < w[1].at),
                    "{label}: not ascending"
                );
                let (rises, sets) = split(&found);
                assert_times(&format!("{label} rise"), &rises, want.rise, tolerance);
                assert_times(&format!("{label} set"), &sets, want.set, tolerance);

                let Some(transit) = want.transit else {
                    continue;
                };
                let got = culminations(d, body);
                let times: Vec<_> = got.iter().map(|c| c.at).collect();
                let want_times: Vec<&str> = transit.iter().map(|(t, _)| *t).collect();
                assert_times(&format!("{label} transit"), &times, &want_times, tolerance);
                if let Some((_, altitude)) = transit {
                    let diff = got[0].altitude_deg - altitude;
                    assert!(
                        diff.abs() <= 0.01,
                        "{label} transit altitude: {} vs {altitude}",
                        got[0].altitude_deg
                    );
                }
            }
        }
    }

    #[test]
    fn twilights_match_the_oracle() {
        for d in DAYS {
            for (kind, want) in [
                (TwilightKind::Civil, d.civil),
                (TwilightKind::Nautical, d.nautical),
                (TwilightKind::Astronomical, d.astronomical),
            ] {
                let Some((dawns, dusks)) = want else { continue };
                let label = format!("{} {kind:?}", d.name);
                let (got_dawns, got_dusks) = split(&twilight(d, kind));
                assert_times(&format!("{label} dawn"), &got_dawns, dawns, tolerance(d));
                assert_times(&format!("{label} dusk"), &got_dusks, dusks, tolerance(d));
            }
        }
    }

    #[test]
    fn polar_and_edge_cases_report_what_the_sky_did() {
        let midnight_sun = day("tromso_midnight_sun");
        let sun = crossings(midnight_sun, RiseBody::Sun);
        assert!(sun.crossings.is_empty() && sun.above_at_start, "{sun:?}");
        for kind in [
            TwilightKind::Civil,
            TwilightKind::Nautical,
            TwilightKind::Astronomical,
        ] {
            let t = twilight(midnight_sun, kind);
            assert!(
                t.crossings.is_empty() && t.above_at_start,
                "{kind:?}: {t:?}"
            );
        }
        let moon = crossings(midnight_sun, RiseBody::Moon);
        assert!(
            moon.crossings.is_empty() && !moon.above_at_start,
            "{moon:?}"
        );
        assert!(culminations(midnight_sun, RiseBody::Moon).is_empty());

        let dark = day("longyearbyen_dec");
        let civil = twilight(dark, TwilightKind::Civil);
        assert!(
            civil.crossings.is_empty() && !civil.above_at_start,
            "{civil:?}"
        );
        let (dawns, dusks) = split(&twilight(dark, TwilightKind::Nautical));
        assert_eq!((dawns.len(), dusks.len()), (1, 1));

        // The set after local midnight precedes the rise.
        let reykjavik = crossings(day("reykjavik_june"), RiseBody::Sun);
        let rising: Vec<bool> = reykjavik.crossings.iter().map(|c| c.rising).collect();
        assert_eq!(rising, [false, true]);

        let (rises, sets) = split(&crossings(day("sydney_dec"), RiseBody::Moon));
        assert_eq!((rises.len(), sets.len()), (0, 1));

        let dst = day("newyork_dst_23h");
        assert_eq!((utc(dst.end) - utc(dst.start)).num_hours(), 23);

        // A night of under five minutes: both events are found.
        let graze = crossings(day("tromso_4min_night"), RiseBody::Sun);
        let rising: Vec<bool> = graze.crossings.iter().map(|c| c.rising).collect();
        assert_eq!(rising, [false, true]);
        let night = graze.crossings[1].at - graze.crossings[0].at;
        assert!(night.num_minutes() < 10, "{night}");
    }

    #[test]
    fn twilight_ignores_the_height_of_the_observer() {
        let d = day("seoul_equinox");
        let low = twilight(d, TwilightKind::Civil);
        let high = AstroEngine::new()
            .find_twilight_crossings(
                TwilightKind::Civil,
                observer(d).with_height_above_horizon(1000.0),
                utc(d.start),
                utc(d.end),
            )
            .unwrap();
        assert_eq!(low, high);
        assert_eq!(TwilightKind::Civil.sun_altitude_deg(), -6.0);
        assert_eq!(TwilightKind::Nautical.sun_altitude_deg(), -12.0);
        assert_eq!(TwilightKind::Astronomical.sun_altitude_deg(), -18.0);
    }

    #[test]
    fn instants_are_whole_seconds_and_the_window_is_half_open() {
        let d = day("seoul_equinox");
        let engine = AstroEngine::new();
        let search = |start: DateTime<Utc>, end: DateTime<Utc>| {
            engine
                .find_horizon_crossings(
                    RiseBody::Sun,
                    DiscReference::UpperLimb,
                    observer(d),
                    start,
                    end,
                )
                .unwrap()
                .crossings
        };
        // A start with a fraction of a second still gives whole seconds.
        let start = utc(d.start) + TimeDelta::milliseconds(123);
        let found = search(start, utc(d.end));
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|c| c.at.timestamp_subsec_nanos() == 0));
        // An event belongs to the window that holds it, not to the one ending before it.
        let rise = found[0].at;
        let minute = TimeDelta::minutes(1);
        assert!(search(utc(d.start), rise - minute).is_empty());
        assert_eq!(search(rise - minute, rise + minute).len(), 1);
    }

    #[test]
    fn invalid_requests_are_errors() {
        let engine = AstroEngine::new();
        let start = utc("2024-03-19T15:00:00Z");
        let day = TimeDelta::days(1);
        let seoul = Observer::new(37.5665, 126.978);
        let search = |observer: Observer, start: DateTime<Utc>, end: DateTime<Utc>| {
            engine.find_horizon_crossings(
                RiseBody::Sun,
                DiscReference::UpperLimb,
                observer,
                start,
                end,
            )
        };

        for observer in [
            Observer::new(90.1, 0.0),
            Observer::new(0.0, 180.1),
            Observer::new(f64::NAN, 0.0),
        ] {
            assert_eq!(
                search(observer, start, start + day),
                Err(AstroError::InvalidCoordinates)
            );
            assert_eq!(
                engine.find_culminations(RiseBody::Moon, observer, start, start + day),
                Err(AstroError::InvalidCoordinates)
            );
        }
        let invalid = |result: Result<HorizonCrossings, AstroError>| {
            assert!(
                matches!(result, Err(AstroError::InvalidInput(_))),
                "{result:?}"
            );
        };
        invalid(search(seoul, start, start));
        invalid(search(seoul, start, start - day));
        invalid(search(seoul, start, start + TimeDelta::days(41)));
        for height in [-1.0, 100_000.1, f64::NAN, f64::INFINITY] {
            invalid(search(
                seoul.with_height_above_horizon(height),
                start,
                start + day,
            ));
        }
        assert!(search(seoul, start, start + TimeDelta::days(40)).is_ok());

        // Before 3100 BCE there is no ephemeris.
        let ancient = Utc.with_ymd_and_hms(-3101, 6, 1, 0, 0, 0).unwrap();
        let result = search(seoul, ancient, ancient + day);
        assert!(matches!(result, Err(AstroError::FfiError(_))), "{result:?}");
        // Back to 3100 BCE and up to about 6000 CE it works.
        for year in [-2999, 5998] {
            let t = Utc.with_ymd_and_hms(year, 6, 1, 0, 0, 0).unwrap();
            assert_eq!(
                search(seoul, t, t + day).unwrap().crossings.len(),
                2,
                "{year}"
            );
        }
    }
}
