//! Shared per-epoch frame for the VSOP87 bodies (Sun, Mercury–Neptune).
//!
//! `xalen-ephem` recomputes everything that depends only on the epoch for
//! each body: Earth's VSOP87 position (twice, once more inside the aberration
//! step), the IAU 2006 precession matrix and IAU 2000B nutation. A chart asks
//! for many bodies at the same instant, and a speed doubles that at ±0.5 day.
//! This module computes those epoch terms once per TT epoch, keeps the last
//! few per thread, and runs the same apparent-place pipeline as
//! `xalen_ephem::Vsop87Provider::geocentric_ecliptic`, operation for
//! operation, so results are bit-identical (checked against the provider in
//! the tests below).

use std::cell::RefCell;

use xalen_coords::{
    cartesian_to_ecliptic, general_precession_longitude, nutation_2000b,
    precess_ecliptic_to_of_date, precession_matrix_p03_nobias, CartesianPosition, EclipticPosition,
    ARCSEC_TO_RAD,
};
use xalen_time::{JdTT, JulianDay};

/// Speed of light in AU per day, as `xalen-ephem`'s VSOP87 provider uses it.
const LIGHT_SPEED_AU_PER_DAY: f64 = 173.14463267;
/// Frames kept per thread: the epoch and its ±0.5 day speed samples.
pub(crate) const CACHED_FRAMES: usize = 3;

/// Bodies served by the shared frame, by Swiss Ephemeris number.
pub(crate) fn is_frame_body(planet_id: i32) -> bool {
    matches!(planet_id, 0 | 2..=8)
}

#[derive(Clone, Copy)]
struct Frame {
    jd_tt: f64,
    earth: (f64, f64, f64),
    t: f64,
    prec: [[f64; 3]; 3],
    delta_psi: f64,
    /// Geometric solar longitude (scalar precession), the aberration reference.
    sun_lon: f64,
}

impl Frame {
    fn new(jd_tt: f64) -> Self {
        let e = vsop87::vsop87a::earth(jd_tt);
        let t = JdTT(jd_tt).julian_centuries_from_j2000();
        let sun_j2000 = cartesian_to_ecliptic(&CartesianPosition {
            x: -e.x,
            y: -e.y,
            z: -e.z,
        });
        Self {
            jd_tt,
            earth: (e.x, e.y, e.z),
            t,
            prec: precession_matrix_p03_nobias(t),
            delta_psi: nutation_2000b(t).delta_psi,
            sun_lon: sun_j2000.longitude + general_precession_longitude(t),
        }
    }

    /// J2000 ecliptic geocentric → precess → nutate → aberrate → normalize.
    fn apparent(&self, pos: EclipticPosition) -> EclipticPosition {
        let mut pos = precess_ecliptic_to_of_date(pos, self.prec, self.t);
        pos.longitude += self.delta_psi;

        let kappa = 20.49552 * ARCSEC_TO_RAD;
        let cos_beta = pos.latitude.cos();
        if cos_beta.abs() >= 1e-12 {
            let diff = self.sun_lon - pos.longitude;
            let delta_lon = -kappa * diff.cos() / cos_beta;
            let delta_lat = -kappa * pos.latitude.sin() * diff.sin();
            pos = EclipticPosition {
                longitude: pos.longitude + delta_lon,
                latitude: pos.latitude + delta_lat,
                distance: pos.distance,
            };
        }
        pos.normalize()
    }

    fn geocentric(&self, planet_id: i32) -> EclipticPosition {
        let (ex, ey, ez) = self.earth;
        if planet_id == 0 {
            return self.apparent(cartesian_to_ecliptic(&CartesianPosition {
                x: -ex,
                y: -ey,
                z: -ez,
            }));
        }

        // One light-time pass, Earth at the observation epoch.
        let helio = |jde: f64| {
            let c = match planet_id {
                2 => vsop87::vsop87a::mercury(jde),
                3 => vsop87::vsop87a::venus(jde),
                4 => vsop87::vsop87a::mars(jde),
                5 => vsop87::vsop87a::jupiter(jde),
                6 => vsop87::vsop87a::saturn(jde),
                7 => vsop87::vsop87a::uranus(jde),
                8 => vsop87::vsop87a::neptune(jde),
                _ => unreachable!("not a frame body: {planet_id}"),
            };
            (c.x, c.y, c.z)
        };
        let distance = |(px, py, pz): (f64, f64, f64)| {
            let (dx, dy, dz) = (px - ex, py - ey, pz - ez);
            (dx * dx + dy * dy + dz * dz).sqrt()
        };
        let tau_0 = distance(helio(self.jd_tt)) / LIGHT_SPEED_AU_PER_DAY;
        let tau_1 = distance(helio(self.jd_tt - tau_0)) / LIGHT_SPEED_AU_PER_DAY;
        let (px, py, pz) = helio(self.jd_tt - tau_1);
        self.apparent(cartesian_to_ecliptic(&CartesianPosition {
            x: px - ex,
            y: py - ey,
            z: pz - ez,
        }))
    }
}

thread_local! {
    static FRAMES: RefCell<([Option<Frame>; CACHED_FRAMES], usize)> =
        const { RefCell::new(([None; CACHED_FRAMES], 0)) };
}

fn frame(jd_tt: f64) -> Frame {
    FRAMES.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(f) = cache.0.iter().flatten().find(|f| f.jd_tt == jd_tt) {
            return *f;
        }
        let f = Frame::new(jd_tt);
        let slot = cache.1;
        cache.0[slot] = Some(f);
        cache.1 = (slot + 1) % CACHED_FRAMES;
        f
    })
}

/// Apparent geocentric `(longitude°, latitude°, longitude speed °/day)` at a
/// TT epoch, matching `Almanac::geocentric_ecliptic` / `geocentric_speed`
/// for the VSOP87 provider. Coverage is the caller's job.
pub(crate) fn apparent(jd_tt: f64, planet_id: i32, with_speed: bool) -> [f64; 3] {
    let pos = frame(jd_tt).geocentric(planet_id);
    let speed = if with_speed {
        use std::f64::consts::{PI, TAU};
        const DT: f64 = 0.5;
        let before = frame(jd_tt - DT).geocentric(planet_id);
        let after = frame(jd_tt + DT).geocentric(planet_id);
        let mut dlon = after.longitude - before.longitude;
        if dlon > PI {
            dlon -= TAU;
        } else if dlon < -PI {
            dlon += TAU;
        }
        (dlon / (2.0 * DT)).to_degrees()
    } else {
        0.0
    };
    [
        pos.longitude.to_degrees().rem_euclid(360.0),
        pos.latitude.to_degrees(),
        speed,
    ]
}

/// Frames currently cached on this thread (never more than [`CACHED_FRAMES`]).
#[cfg(test)]
pub(crate) fn cached_frames() -> usize {
    FRAMES.with(|cell| cell.borrow().0.iter().flatten().count())
}
