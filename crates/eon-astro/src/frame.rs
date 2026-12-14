//! Shared per-epoch frame for apparent geocentric positions (Sun,
//! Mercury–Neptune, Pluto and Chiron).
//!
//! `xalen-ephem` recomputes everything that depends only on the epoch for each
//! body: Earth's VSOP87 position (twice, once more inside the aberration step),
//! the IAU 2006 precession matrix, IAU 2000B nutation, and per-body light-time
//! re-evaluations.
//!
//! This module evaluates Earth once per epoch (or as a single-pass `[t-0.5, t,
//! t+0.5]` triplet when speeds are requested) via `crate::vsop87a`, caches up
//! to [`CACHED_FRAMES`] center epochs per thread, and drives the apparent-place
//! pipeline using single-pass Taylor jets for VSOP87A planets plus shared-frame
//! evaluation for Pluto and Chiron.

use std::cell::RefCell;

use xalen_coords::{
    cartesian_to_ecliptic, ecliptic_to_cartesian, general_precession_longitude, nutation_2000b,
    precess_ecliptic_to_of_date, precession_matrix_p03_nobias, CartesianPosition, EclipticPosition,
    ARCSEC_TO_RAD,
};
use xalen_time::{JdTT, JulianDay};

use crate::vsop87a::{
    earth_pos, earth_pos_triplet, planet_jet, planet_jet_triplet, Planet, PlanetJet,
};
use crate::AstroError;

/// Speed of light in AU per day, as `xalen-ephem`'s VSOP87 provider uses it.
const LIGHT_SPEED_AU_PER_DAY: f64 = 173.14463267;
/// Frames kept per thread (keyed strictly by center `jd_tt`).
pub(crate) const CACHED_FRAMES: usize = 3;

/// Bodies served by the shared frame, by Swiss Ephemeris number.
pub(crate) fn is_frame_body(planet_id: i32) -> bool {
    matches!(planet_id, 0 | 2..=9 | 15)
}

/// True when Pluto's analytic Goffin/Meeus series stays comfortably inside its
/// 1885–2099 validity window (including ±0.5 day speed samples). Boundary
/// epochs fall back to the provider path.
pub(crate) fn is_pluto_frame_epoch(jd_tt: f64) -> bool {
    let year_approx = |jde: f64| 2000.0 + ((jde - 2_451_545.0) / 36_525.0) * 100.0;
    year_approx(jd_tt - 0.5) > 1885.01 && year_approx(jd_tt + 0.5) < 2099.99
}

/// True when Chiron's 1950–2050 element window covers the epoch plus a 1-day
/// margin (covering ±0.5 day speed samples and light-time).
pub(crate) fn is_chiron_frame_epoch(jd_tt: f64) -> bool {
    jd_tt - 1.0 >= 2_433_282.5 && jd_tt + 1.0 <= 2_469_807.5
}

#[derive(Clone, Copy)]
struct EpochFrame {
    jd_tt: f64,
    earth: (f64, f64, f64),
    t: f64,
    prec: [[f64; 3]; 3],
    delta_psi: f64,
    delta_epsilon: f64,
    /// Geometric solar longitude (scalar precession), the aberration reference.
    sun_lon: f64,
}

impl EpochFrame {
    fn from_earth(jd_tt: f64, earth: (f64, f64, f64)) -> Self {
        let t = JdTT(jd_tt).julian_centuries_from_j2000();
        let sun_j2000 = cartesian_to_ecliptic(&CartesianPosition {
            x: -earth.0,
            y: -earth.1,
            z: -earth.2,
        });
        let nut = nutation_2000b(t);
        Self {
            jd_tt,
            earth,
            t,
            prec: precession_matrix_p03_nobias(t),
            delta_psi: nut.delta_psi,
            delta_epsilon: nut.delta_epsilon,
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

    fn geocentric_sun(&self) -> EclipticPosition {
        let (ex, ey, ez) = self.earth;
        self.apparent(cartesian_to_ecliptic(&CartesianPosition {
            x: -ex,
            y: -ey,
            z: -ez,
        }))
    }

    fn geocentric_from_jet(&self, jet: &PlanetJet) -> EclipticPosition {
        let (ex, ey, ez) = self.earth;
        let dist = |(px, py, pz): (f64, f64, f64)| {
            let (dx, dy, dz) = (px - ex, py - ey, pz - ez);
            (dx * dx + dy * dy + dz * dz).sqrt()
        };
        let tau_0 = dist(jet.pos()) / LIGHT_SPEED_AU_PER_DAY;
        let p1 = jet.eval_at(self.jd_tt - tau_0);
        let tau_1 = dist(p1) / LIGHT_SPEED_AU_PER_DAY;
        let (px, py, pz) = jet.eval_at(self.jd_tt - tau_1);
        self.apparent(cartesian_to_ecliptic(&CartesianPosition {
            x: px - ex,
            y: py - ey,
            z: pz - ez,
        }))
    }
}

#[derive(Clone, Copy)]
struct FrameEntry {
    center: EpochFrame,
    wings: Option<(EpochFrame, EpochFrame)>,
}

thread_local! {
    static FRAMES: RefCell<([Option<FrameEntry>; CACHED_FRAMES], usize)> =
        const { RefCell::new(([None; CACHED_FRAMES], 0)) };
}

fn frame_entry(jd_tt: f64, with_speed: bool) -> FrameEntry {
    FRAMES.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(entry) = cache
            .0
            .iter_mut()
            .flatten()
            .find(|e| e.center.jd_tt == jd_tt)
        {
            if with_speed && entry.wings.is_none() {
                let [em, _, ep] = earth_pos_triplet(jd_tt);
                entry.wings = Some((
                    EpochFrame::from_earth(jd_tt - 0.5, em),
                    EpochFrame::from_earth(jd_tt + 0.5, ep),
                ));
            }
            return *entry;
        }

        let entry = if with_speed {
            let [em, e0, ep] = earth_pos_triplet(jd_tt);
            FrameEntry {
                center: EpochFrame::from_earth(jd_tt, e0),
                wings: Some((
                    EpochFrame::from_earth(jd_tt - 0.5, em),
                    EpochFrame::from_earth(jd_tt + 0.5, ep),
                )),
            }
        } else {
            FrameEntry {
                center: EpochFrame::from_earth(jd_tt, earth_pos(jd_tt)),
                wings: None,
            }
        };
        let slot = cache.1;
        cache.0[slot] = Some(entry);
        cache.1 = (slot + 1) % CACHED_FRAMES;
        entry
    })
}

/// True obliquity of date (IAU 2006 mean + IAU 2000B nutation in obliquity)
/// in radians, reusing the cached `delta_epsilon` when `jd_tt` is already
/// present in the thread-local frame cache.
pub(crate) fn true_obliquity(jd_tt: f64) -> f64 {
    let delta_eps = FRAMES.with(|cell| {
        cell.borrow()
            .0
            .iter()
            .flatten()
            .find(|e| e.center.jd_tt == jd_tt)
            .map(|e| e.center.delta_epsilon)
    });
    let t = (jd_tt - 2_451_545.0) / 36_525.0;
    let delta_eps = delta_eps.unwrap_or_else(|| nutation_2000b(t).delta_epsilon);
    xalen_coords::obliquity::true_obliquity(t, delta_eps)
}

/// 43-term Goffin (1989) / Meeus Table 37.A series for Pluto (J2000 dynamical
/// mean ecliptic).
type PlutoTerm = (i8, i8, i8, f64, f64, f64, f64, f64, f64);

#[rustfmt::skip]
const PLUTO_TABLE_37A: [PlutoTerm; 43] = [
    ( 0, 0,  1, -19.799805,   19.850055,   -5.452852,  -14.974862,   6.6865439,   6.8951812),
    ( 0, 0,  2,   0.897144,   -4.954829,    3.527812,    1.672790,  -1.1827535,  -0.0332538),
    ( 0, 0,  3,   0.611149,    1.211027,   -1.050748,    0.327647,   0.1593179,  -0.1438890),
    ( 0, 0,  4,  -0.341243,   -0.189585,    0.178690,   -0.292153,  -0.0018444,   0.0483220),
    ( 0, 0,  5,   0.129287,   -0.034992,    0.018650,    0.100340,  -0.0065977,  -0.0085431),
    ( 0, 0,  6,  -0.038164,    0.030893,   -0.030697,   -0.025823,   0.0031174,  -0.0006032),
    ( 0, 1, -1,   0.020442,   -0.009987,    0.004878,    0.011248,  -0.0005794,   0.0022161),
    ( 0, 1,  0,  -0.004063,   -0.005071,    0.000226,   -0.000064,   0.0004601,   0.0004032),
    ( 0, 1,  1,  -0.006016,   -0.003336,    0.002030,   -0.000836,  -0.0001729,   0.0000234),
    ( 0, 1,  2,  -0.003956,    0.003039,    0.000069,   -0.000604,  -0.0000415,   0.0000702),
    ( 0, 1,  3,  -0.000667,    0.003572,   -0.000247,   -0.000567,   0.0000239,   0.0000723),
    ( 0, 2, -2,   0.001276,    0.000501,   -0.000057,    0.000001,   0.0000067,  -0.0000067),
    ( 0, 2, -1,   0.001152,   -0.000917,   -0.000122,    0.000175,   0.0001034,  -0.0000451),
    ( 0, 2,  0,   0.000630,   -0.001277,   -0.000049,   -0.000164,  -0.0000129,   0.0000504),
    ( 1,-1,  0,   0.002571,   -0.000459,   -0.000197,    0.000199,   0.0000480,  -0.0000231),
    ( 1,-1,  1,   0.000899,   -0.001449,   -0.000025,    0.000217,   0.0000002,  -0.0000441),
    ( 1, 0, -3,  -0.001016,    0.001043,    0.000589,   -0.000248,  -0.0003359,   0.0000265),
    ( 1, 0, -2,  -0.002343,   -0.001012,   -0.000269,    0.000711,   0.0007856,  -0.0007832),
    ( 1, 0, -1,   0.007042,    0.000788,    0.000185,    0.000193,   0.0000036,   0.0045763),
    ( 1, 0,  0,   0.001199,   -0.000338,    0.000315,    0.000807,   0.0008663,   0.0008547),
    ( 1, 0,  1,   0.000418,   -0.000067,   -0.000130,   -0.000043,  -0.0000809,  -0.0000769),
    ( 1, 0,  2,   0.000120,   -0.000274,    0.000005,    0.000003,   0.0000263,  -0.0000144),
    ( 1, 0,  3,  -0.000060,   -0.000159,    0.000002,    0.000017,  -0.0000126,   0.0000032),
    ( 1, 0,  4,  -0.000082,   -0.000029,    0.000002,    0.000005,  -0.0000035,  -0.0000016),
    ( 1, 1, -3,  -0.000036,   -0.000029,    0.000002,    0.000003,  -0.0000019,  -0.0000004),
    ( 1, 1, -2,  -0.000040,    0.000007,    0.000003,    0.000001,  -0.0000015,   0.0000008),
    ( 1, 1, -1,  -0.000014,    0.000022,    0.000002,   -0.000001,  -0.0000004,   0.0000012),
    ( 1, 1,  0,   0.000004,    0.000013,    0.000001,   -0.000001,   0.0000005,   0.0000006),
    ( 1, 1,  1,   0.000005,    0.000002,    0.000000,   -0.000001,   0.0000003,   0.0000001),
    ( 1, 1,  3,  -0.000001,    0.000000,    0.000000,    0.000000,   0.0000006,  -0.0000002),
    ( 2, 0, -6,   0.000002,    0.000000,    0.000000,   -0.000002,   0.0000002,   0.0000002),
    ( 2, 0, -5,  -0.000004,    0.000005,    0.000002,    0.000002,  -0.0000002,  -0.0000002),
    ( 2, 0, -4,   0.000004,   -0.000007,   -0.000007,    0.000000,   0.0000014,   0.0000013),
    ( 2, 0, -3,   0.000014,    0.000024,    0.000010,   -0.000008,  -0.0000063,   0.0000013),
    ( 2, 0, -2,  -0.000049,   -0.000034,   -0.000003,    0.000020,   0.0000136,  -0.0000236),
    ( 2, 0, -1,   0.000163,   -0.000048,    0.000006,    0.000005,   0.0000273,   0.0001065),
    ( 2, 0,  0,   0.000009,   -0.000024,    0.000014,    0.000017,   0.0000251,   0.0000149),
    ( 2, 0,  1,  -0.000004,    0.000001,   -0.000002,    0.000000,  -0.0000025,  -0.0000009),
    ( 2, 0,  2,  -0.000003,    0.000001,    0.000000,    0.000000,   0.0000009,  -0.0000002),
    ( 2, 0,  3,   0.000001,    0.000003,    0.000000,    0.000000,  -0.0000008,   0.0000007),
    ( 3, 0, -2,  -0.000003,   -0.000001,    0.000000,    0.000001,   0.0000002,  -0.0000010),
    ( 3, 0, -1,   0.000005,   -0.000003,    0.000000,    0.000000,   0.0000019,   0.0000035),
    ( 3, 0,  0,   0.000000,    0.000000,    0.000001,    0.000000,   0.0000010,   0.0000003),
];

fn pluto_helio_cart(jd_tt: f64) -> CartesianPosition {
    let t = (jd_tt - 2_451_545.0) / 36_525.0;
    let d2r = std::f64::consts::PI / 180.0;
    let j = (34.35 + 3034.9057 * t) * d2r;
    let s = (50.08 + 1222.1138 * t) * d2r;
    let p = (238.96 + 144.9600 * t) * d2r;

    let mut sum_l = 0.0_f64;
    let mut sum_b = 0.0_f64;
    let mut sum_r = 0.0_f64;

    for &(ai, aj, ak, l_a, l_b, b_a, b_b, r_a, r_b) in &PLUTO_TABLE_37A {
        let alpha = ai as f64 * j + aj as f64 * s + ak as f64 * p;
        let (sin_a, cos_a) = alpha.sin_cos();
        sum_l += l_a * sin_a + l_b * cos_a;
        sum_b += b_a * sin_a + b_b * cos_a;
        sum_r += r_a * sin_a + r_b * cos_a;
    }

    let lon_deg = 238.958116 + 144.9600 * t + sum_l;
    let lat_deg = -3.908239 + sum_b;
    let radius_au = 40.7241346 + sum_r;

    ecliptic_to_cartesian(&EclipticPosition {
        longitude: (lon_deg * d2r).rem_euclid(std::f64::consts::TAU),
        latitude: lat_deg * d2r,
        distance: radius_au,
    })
}

fn geocentric_pluto(frame: &EpochFrame) -> EclipticPosition {
    let (ex, ey, ez) = frame.earth;
    let dist = |c: &CartesianPosition| {
        let (dx, dy, dz) = (c.x - ex, c.y - ey, c.z - ez);
        (dx * dx + dy * dy + dz * dz).sqrt()
    };
    let cart_0 = pluto_helio_cart(frame.jd_tt);
    let tau_0 = dist(&cart_0) / LIGHT_SPEED_AU_PER_DAY;
    let cart_1 = pluto_helio_cart(frame.jd_tt - tau_0);
    let tau_1 = dist(&cart_1) / LIGHT_SPEED_AU_PER_DAY;
    let cart_f = pluto_helio_cart(frame.jd_tt - tau_1);

    frame.apparent(cartesian_to_ecliptic(&CartesianPosition {
        x: cart_f.x - ex,
        y: cart_f.y - ey,
        z: cart_f.z - ez,
    }))
}

#[derive(Clone, Copy)]
struct ChironElements {
    jd: f64,
    e: f64,
    i_deg: f64,
    omega_node_deg: f64,
    omega_peri_deg: f64,
    m_deg: f64,
    a: f64,
    n_deg_per_day: f64,
}

/// 11-epoch JPL Horizons osculating elements for 2060 Chiron (1950–2050, J2000).
const CHIRON_OSCULATING: &[ChironElements] = &[
    ChironElements {
        jd: 2433282.5,
        e: 0.381413,
        i_deg: 6.9255,
        omega_node_deg: 209.491,
        omega_peri_deg: 339.870,
        m_deg: 30.430,
        a: 13.709085,
        n_deg_per_day: 0.0194175,
    },
    ChironElements {
        jd: 2436934.5,
        e: 0.379787,
        i_deg: 6.9298,
        omega_node_deg: 209.363,
        omega_peri_deg: 340.034,
        m_deg: 101.428,
        a: 13.704607,
        n_deg_per_day: 0.0194270,
    },
    ChironElements {
        jd: 2440587.5,
        e: 0.381931,
        i_deg: 6.9416,
        omega_node_deg: 209.392,
        omega_peri_deg: 339.520,
        m_deg: 173.482,
        a: 13.641905,
        n_deg_per_day: 0.0195610,
    },
    ChironElements {
        jd: 2444239.5,
        e: 0.381479,
        i_deg: 6.9360,
        omega_node_deg: 209.464,
        omega_peri_deg: 339.305,
        m_deg: 245.248,
        a: 13.661625,
        n_deg_per_day: 0.0195186,
    },
    ChironElements {
        jd: 2447892.5,
        e: 0.381900,
        i_deg: 6.9276,
        omega_node_deg: 209.372,
        omega_peri_deg: 339.005,
        m_deg: 316.791,
        a: 13.721853,
        n_deg_per_day: 0.0193908,
    },
    ChironElements {
        jd: 2451544.5,
        e: 0.379344,
        i_deg: 6.9416,
        omega_node_deg: 209.397,
        omega_peri_deg: 339.142,
        m_deg: 27.987,
        a: 13.605073,
        n_deg_per_day: 0.0196404,
    },
    ChironElements {
        jd: 2455197.5,
        e: 0.378765,
        i_deg: 6.9297,
        omega_node_deg: 209.338,
        omega_peri_deg: 339.900,
        m_deg: 98.669,
        a: 13.703938,
        n_deg_per_day: 0.0194279,
    },
    ChironElements {
        jd: 2458849.5,
        e: 0.379397,
        i_deg: 6.9424,
        omega_node_deg: 209.232,
        omega_peri_deg: 339.819,
        m_deg: 169.889,
        a: 13.679673,
        n_deg_per_day: 0.0194797,
    },
    ChironElements {
        jd: 2462502.5,
        e: 0.381814,
        i_deg: 6.9483,
        omega_node_deg: 209.302,
        omega_peri_deg: 339.625,
        m_deg: 241.652,
        a: 13.649125,
        n_deg_per_day: 0.0195454,
    },
    ChironElements {
        jd: 2466154.5,
        e: 0.382437,
        i_deg: 6.9331,
        omega_node_deg: 209.326,
        omega_peri_deg: 339.016,
        m_deg: 313.625,
        a: 13.735089,
        n_deg_per_day: 0.0193622,
    },
    ChironElements {
        jd: 2469807.5,
        e: 0.380428,
        i_deg: 6.9374,
        omega_node_deg: 209.236,
        omega_peri_deg: 339.536,
        m_deg: 24.361,
        a: 13.656077,
        n_deg_per_day: 0.0195307,
    },
];

fn lerp_angle(a_deg: f64, b_deg: f64, t: f64) -> f64 {
    let diff = ((b_deg - a_deg + 180.0).rem_euclid(360.0)) - 180.0;
    (a_deg + t * diff).rem_euclid(360.0)
}

fn chiron_helio_rect(jd: f64) -> Result<(f64, f64, f64), AstroError> {
    let n = CHIRON_OSCULATING.len();
    let (ea, eb, t) = if jd <= CHIRON_OSCULATING[0].jd {
        (&CHIRON_OSCULATING[0], &CHIRON_OSCULATING[1], 0.0)
    } else if jd >= CHIRON_OSCULATING[n - 1].jd {
        (&CHIRON_OSCULATING[n - 2], &CHIRON_OSCULATING[n - 1], 1.0)
    } else {
        let mut found = (&CHIRON_OSCULATING[n - 2], &CHIRON_OSCULATING[n - 1], 1.0);
        for i in 0..n - 1 {
            let a = &CHIRON_OSCULATING[i];
            let b = &CHIRON_OSCULATING[i + 1];
            if jd >= a.jd && jd < b.jd {
                found = (a, b, (jd - a.jd) / (b.jd - a.jd));
                break;
            }
        }
        found
    };

    let lerp = |x: f64, y: f64| x + t * (y - x);
    let e = lerp(ea.e, eb.e);
    let i_deg = lerp(ea.i_deg, eb.i_deg);
    let omega_node_deg = lerp_angle(ea.omega_node_deg, eb.omega_node_deg, t);
    let omega_peri_deg = lerp_angle(ea.omega_peri_deg, eb.omega_peri_deg, t);
    let ma_a = (ea.m_deg + ea.n_deg_per_day * (jd - ea.jd)).rem_euclid(360.0);
    let ma_b = (eb.m_deg + eb.n_deg_per_day * (jd - eb.jd)).rem_euclid(360.0);
    let m_deg = lerp_angle(ma_a, ma_b, t);
    let semi = lerp(ea.a, eb.a);

    let d2r = std::f64::consts::PI / 180.0;
    let i = i_deg * d2r;
    let omega_node = omega_node_deg * d2r;
    let omega_peri = omega_peri_deg * d2r;
    let mean_anom = (m_deg * d2r).rem_euclid(std::f64::consts::TAU);

    let mut ea_rad = if e < 0.8 {
        mean_anom
    } else {
        std::f64::consts::PI
    };
    let mut converged = false;
    for _ in 0..50 {
        let delta = ea_rad - e * ea_rad.sin() - mean_anom;
        let deriv = 1.0 - e * ea_rad.cos();
        if deriv.abs() < 1e-15 {
            return Err(AstroError::FfiError(
                "Kepler equation: derivative vanished".into(),
            ));
        }
        let correction = delta / deriv;
        ea_rad -= correction;
        if correction.abs() < 1e-12 {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(AstroError::FfiError(
            "Kepler equation did not converge in 50 iterations".into(),
        ));
    }

    let (sin_e, cos_e) = ea_rad.sin_cos();
    let true_anom = ((1.0 - e * e).sqrt() * sin_e).atan2(cos_e - e);
    let r = semi * (1.0 - e * cos_e);

    let (sin_om, cos_om) = omega_node.sin_cos();
    let cos_i = i.cos();
    let sin_i = i.sin();
    let (sin_u, cos_u) = (omega_peri + true_anom).sin_cos();

    let x_h = r * (cos_om * cos_u - sin_om * sin_u * cos_i);
    let y_h = r * (sin_om * cos_u + cos_om * sin_u * cos_i);
    let z_h = r * (sin_u * sin_i);
    Ok((x_h, y_h, z_h))
}

fn geocentric_chiron(frame: &EpochFrame) -> Result<EclipticPosition, AstroError> {
    let (ex, ey, ez) = frame.earth;
    let dist = |(px, py, pz): (f64, f64, f64)| {
        let (dx, dy, dz) = (px - ex, py - ey, pz - ez);
        (dx * dx + dy * dy + dz * dz).sqrt()
    };
    let tau_0 = dist(chiron_helio_rect(frame.jd_tt)?) / LIGHT_SPEED_AU_PER_DAY;
    let tau_1 = dist(chiron_helio_rect(frame.jd_tt - tau_0)?) / LIGHT_SPEED_AU_PER_DAY;
    let (cxf, cyf, czf) = chiron_helio_rect(frame.jd_tt - tau_1)?;

    Ok(frame.apparent(cartesian_to_ecliptic(&CartesianPosition {
        x: cxf - ex,
        y: cyf - ey,
        z: czf - ez,
    })))
}

fn central_diff_speed(before: &EclipticPosition, after: &EclipticPosition) -> f64 {
    use std::f64::consts::{PI, TAU};
    const DT: f64 = 0.5;
    let mut dlon = after.longitude - before.longitude;
    if dlon > PI {
        dlon -= TAU;
    } else if dlon < -PI {
        dlon += TAU;
    }
    (dlon / (2.0 * DT)).to_degrees()
}

/// Apparent geocentric `(longitude°, latitude°, longitude speed °/day)` at a
/// TT epoch using the shared frame and single-pass Taylor/triplet evaluation.
pub(crate) fn apparent(
    jd_tt: f64,
    planet_id: i32,
    with_speed: bool,
) -> Result<[f64; 3], AstroError> {
    let entry = frame_entry(jd_tt, with_speed);
    let center = &entry.center;
    let wings = if with_speed {
        entry.wings.as_ref()
    } else {
        None
    };

    let (pos, speed) = if planet_id == 0 {
        let pos = center.geocentric_sun();
        let speed = match wings {
            Some((before_f, after_f)) => {
                central_diff_speed(&before_f.geocentric_sun(), &after_f.geocentric_sun())
            }
            None => 0.0,
        };
        (pos, speed)
    } else if let Some(planet) = Planet::from_se_id(planet_id) {
        match wings {
            Some((before_f, after_f)) => {
                let [jm, j0, jp] = planet_jet_triplet(planet, jd_tt);
                let pos = center.geocentric_from_jet(&j0);
                let before = before_f.geocentric_from_jet(&jm);
                let after = after_f.geocentric_from_jet(&jp);
                (pos, central_diff_speed(&before, &after))
            }
            None => {
                let j0 = planet_jet(planet, jd_tt);
                (center.geocentric_from_jet(&j0), 0.0)
            }
        }
    } else if planet_id == 9 {
        let pos = geocentric_pluto(center);
        let speed = match wings {
            Some((before_f, after_f)) => {
                central_diff_speed(&geocentric_pluto(before_f), &geocentric_pluto(after_f))
            }
            None => 0.0,
        };
        (pos, speed)
    } else if planet_id == 15 {
        let pos = geocentric_chiron(center)?;
        let speed = match wings {
            Some((before_f, after_f)) => {
                central_diff_speed(&geocentric_chiron(before_f)?, &geocentric_chiron(after_f)?)
            }
            None => 0.0,
        };
        (pos, speed)
    } else {
        unreachable!("not a frame body: {planet_id}");
    };

    Ok([
        pos.longitude.to_degrees().rem_euclid(360.0),
        pos.latitude.to_degrees(),
        speed,
    ])
}

/// Frames currently cached on this thread (never more than [`CACHED_FRAMES`]).
#[cfg(test)]
pub(crate) fn cached_frames() -> usize {
    FRAMES.with(|cell| cell.borrow().0.iter().flatten().count())
}
