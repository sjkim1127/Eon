//! Meeus Chapter 47 abridged ELP-2000/82 Moon, True Node, and Osculating Apogee.
//!
//! Groups periodic terms by `|M|` (`0`, `1`, `2`) into 4-wide SoA arrays
//! evaluated via `crate::vsop87a::sincos_x4` with zero branching.

use crate::vsop87a::sincos_x4;
use std::f64::consts::{PI, TAU};
use xalen_coords::{ecliptic_to_cartesian, CartesianPosition, EclipticPosition, ARCSEC_TO_RAD};

const LIGHT_SPEED_AU_PER_DAY: f64 = 173.144_632_67;
const GM_EARTH_MOON_AU3_DAY2: f64 = 8.997_011_546_044_162e-10;
const AU_KM: f64 = 149_597_870.7;
const DEG_TO_RAD: f64 = PI / 180.0;

// Table 47.A chunk ranges for |M| == 0, |M| == 1, |M| == 2:
const A_C0: usize = 8;
const A_C1: usize = 14;
const A_C2: usize = 16;

// Table 47.B chunk ranges for |M| == 0, |M| == 1, |M| == 2:
const B_C0: usize = 9;
const B_C1: usize = 15;
const B_C2: usize = 16;

const A_D: [f64; 64] = [
    0.0, 2.0, 2.0, 0.0, 0.0, 2.0, 2.0, 1.0, 2.0, 0.0, 0.0, 4.0, 0.0, 4.0, 1.0, 2.0, 4.0, 2.0, 2.0,
    1.0, 2.0, 2.0, 0.0, 3.0, 4.0, 0.0, 1.0, 0.0, 3.0, 4.0, 2.0, 2.0, 0.0, 2.0, 2.0, 0.0, 0.0, 2.0,
    2.0, 1.0, 2.0, 0.0, 2.0, 0.0, 4.0, 2.0, 4.0, 2.0, 2.0, 4.0, 2.0, 1.0, 2.0, 1.0, 0.0, 0.0, 2.0,
    0.0, 2.0, 0.0, 2.0, 0.0, 0.0, 0.0,
];

const A_M: [f64; 64] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, -1.0, -1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0,
    0.0, 0.0, -2.0, 2.0, -2.0, 2.0, 2.0, 2.0, 0.0, 0.0,
];

const A_MP: [f64; 64] = [
    1.0, -1.0, 0.0, 2.0, 0.0, -2.0, 1.0, 0.0, 0.0, 1.0, 1.0, -1.0, 3.0, -2.0, -1.0, 2.0, 0.0, -3.0,
    -1.0, 1.0, 1.0, 0.0, 2.0, -1.0, 1.0, 4.0, -2.0, 2.0, -2.0, -3.0, 3.0, -1.0, 0.0, -1.0, 0.0,
    -1.0, 1.0, -1.0, 0.0, 0.0, 1.0, -2.0, -2.0, 2.0, -1.0, 1.0, -2.0, -2.0, 0.0, 0.0, 0.0, 1.0,
    2.0, -1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, -1.0, 1.0, 0.0, 0.0,
];

const A_F: [f64; 64] = [
    0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, -2.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    2.0, 0.0, -2.0, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0, -2.0, 0.0, 0.0, 0.0, -2.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -2.0, 0.0, -2.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
];

const A_L: [f64; 64] = [
    6288774.0, 1274027.0, 658314.0, 213618.0, -114332.0, 58793.0, 53322.0, -34720.0, 15327.0,
    -12528.0, 10980.0, 10675.0, 10034.0, 8548.0, -5163.0, 3994.0, 3861.0, 3665.0, -2602.0, -2348.0,
    -1773.0, -1595.0, -1110.0, -892.0, 549.0, 537.0, -487.0, -381.0, -340.0, 330.0, 294.0, 0.0,
    -185116.0, 57066.0, 45758.0, -40923.0, -30383.0, -7888.0, -6766.0, 4987.0, 4036.0, -2689.0,
    2390.0, -2120.0, 1215.0, -810.0, 759.0, 691.0, 596.0, 520.0, -399.0, 351.0, 327.0, 299.0, 0.0,
    0.0, 2236.0, -2069.0, 2048.0, -713.0, -700.0, -323.0, 0.0, 0.0,
];

const A_R: [f64; 64] = [
    -20905355.0,
    -3699111.0,
    -2955968.0,
    -569925.0,
    -3149.0,
    246158.0,
    -170733.0,
    108743.0,
    10321.0,
    0.0,
    79661.0,
    -34782.0,
    -23210.0,
    -21636.0,
    -8379.0,
    -10445.0,
    -11650.0,
    14403.0,
    0.0,
    6322.0,
    4130.0,
    0.0,
    0.0,
    3258.0,
    -1423.0,
    -1117.0,
    -1739.0,
    -4421.0,
    0.0,
    0.0,
    0.0,
    8752.0,
    48888.0,
    -152138.0,
    -204586.0,
    -129620.0,
    104755.0,
    24208.0,
    30824.0,
    -16675.0,
    -12831.0,
    -7003.0,
    10056.0,
    5751.0,
    -3958.0,
    2616.0,
    -1897.0,
    0.0,
    0.0,
    -1571.0,
    0.0,
    0.0,
    0.0,
    0.0,
    0.0,
    0.0,
    -9884.0,
    0.0,
    -4950.0,
    -2117.0,
    2354.0,
    1165.0,
    0.0,
    0.0,
];

const B_D: [f64; 64] = [
    0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0, 0.0, 2.0, 0.0, 2.0, 2.0, 4.0, 0.0, 1.0, 1.0, 0.0, 4.0, 4.0,
    0.0, 4.0, 2.0, 2.0, 2.0, 0.0, 2.0, 2.0, 4.0, 0.0, 1.0, 4.0, 1.0, 4.0, 1.0, 0.0, 0.0, 2.0, 2.0,
    2.0, 2.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0, 2.0, 1.0, 1.0, 0.0, 2.0, 2.0,
    0.0, 4.0, 4.0, 2.0, 2.0, 0.0, 0.0,
];

const B_M: [f64; 64] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 1.0,
    -1.0, -1.0, -1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    -1.0, 1.0, -1.0, -1.0, -2.0, -2.0, 0.0, 0.0,
];

const B_MP: [f64; 64] = [
    0.0, 1.0, 1.0, 0.0, -1.0, -1.0, 0.0, 2.0, 1.0, 2.0, -2.0, 1.0, -1.0, 0.0, 0.0, 0.0, 3.0, 0.0,
    -1.0, 1.0, -2.0, 0.0, 2.0, -2.0, 3.0, 2.0, -3.0, 0.0, 1.0, 1.0, -2.0, 1.0, 1.0, -1.0, 0.0, 0.0,
    0.0, 0.0, -1.0, 0.0, -1.0, -1.0, 0.0, -1.0, 1.0, 1.0, 0.0, 1.0, -1.0, 0.0, 1.0, 1.0, 0.0, 0.0,
    -2.0, -1.0, -2.0, 2.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0,
];

const B_F: [f64; 64] = [
    1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, -1.0, 1.0, -1.0, 3.0, 1.0, -1.0, 1.0,
    -1.0, 1.0, -3.0, 1.0, -3.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, 3.0, 1.0, -1.0, -1.0, -1.0, -1.0,
    0.0, 0.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 1.0, 1.0,
    -1.0, -1.0, 1.0, -1.0, -1.0, -1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 0.0, 0.0,
];

const B_B: [f64; 64] = [
    5128122.0, 280602.0, 277693.0, 173237.0, 55413.0, 46271.0, 32573.0, 17198.0, 9266.0, 8822.0,
    4324.0, 4200.0, 1828.0, -1749.0, -1491.0, -1335.0, 1107.0, 1021.0, 833.0, 777.0, 671.0, 607.0,
    596.0, -451.0, 439.0, 422.0, 421.0, 331.0, -283.0, -185.0, 176.0, -164.0, 132.0, -119.0, 0.0,
    0.0, 8216.0, -3359.0, 2463.0, 2211.0, 2065.0, -1870.0, -1794.0, -1565.0, -1475.0, -1410.0,
    -1344.0, 491.0, -366.0, -351.0, 315.0, -229.0, 223.0, 223.0, -220.0, -220.0, 181.0, -177.0,
    166.0, 115.0, 302.0, 107.0, 0.0, 0.0,
];

#[inline]
fn sum_47a_range(start: usize, end: usize, d_r: f64, m_r: f64, mp_r: f64, f_r: f64) -> (f64, f64) {
    let (ad_c, _) = A_D.as_chunks::<4>();
    let (am_c, _) = A_M.as_chunks::<4>();
    let (amp_c, _) = A_MP.as_chunks::<4>();
    let (af_c, _) = A_F.as_chunks::<4>();
    let (al_c, _) = A_L.as_chunks::<4>();
    let (ar_c, _) = A_R.as_chunks::<4>();

    let mut sl = [0.0_f64; 4];
    let mut sr = [0.0_f64; 4];
    for i in start..end {
        let arg = [
            d_r * ad_c[i][0] + m_r * am_c[i][0] + mp_r * amp_c[i][0] + f_r * af_c[i][0],
            d_r * ad_c[i][1] + m_r * am_c[i][1] + mp_r * amp_c[i][1] + f_r * af_c[i][1],
            d_r * ad_c[i][2] + m_r * am_c[i][2] + mp_r * amp_c[i][2] + f_r * af_c[i][2],
            d_r * ad_c[i][3] + m_r * am_c[i][3] + mp_r * amp_c[i][3] + f_r * af_c[i][3],
        ];
        let (sa, ca) = sincos_x4(arg);
        for k in 0..4 {
            sl[k] += al_c[i][k] * sa[k];
            sr[k] += ar_c[i][k] * ca[k];
        }
    }
    (sl[0] + sl[1] + sl[2] + sl[3], sr[0] + sr[1] + sr[2] + sr[3])
}

#[inline]
fn sum_47b_range(start: usize, end: usize, d_r: f64, m_r: f64, mp_r: f64, f_r: f64) -> f64 {
    let (bd_c, _) = B_D.as_chunks::<4>();
    let (bm_c, _) = B_M.as_chunks::<4>();
    let (bmp_c, _) = B_MP.as_chunks::<4>();
    let (bf_c, _) = B_F.as_chunks::<4>();
    let (bb_c, _) = B_B.as_chunks::<4>();

    let mut sb = [0.0_f64; 4];
    for i in start..end {
        let arg = [
            d_r * bd_c[i][0] + m_r * bm_c[i][0] + mp_r * bmp_c[i][0] + f_r * bf_c[i][0],
            d_r * bd_c[i][1] + m_r * bm_c[i][1] + mp_r * bmp_c[i][1] + f_r * bf_c[i][1],
            d_r * bd_c[i][2] + m_r * bm_c[i][2] + mp_r * bmp_c[i][2] + f_r * bf_c[i][2],
            d_r * bd_c[i][3] + m_r * bm_c[i][3] + mp_r * bmp_c[i][3] + f_r * bf_c[i][3],
        ];
        let (sa, _) = sincos_x4(arg);
        for k in 0..4 {
            sb[k] += bb_c[i][k] * sa[k];
        }
    }
    sb[0] + sb[1] + sb[2] + sb[3]
}

/// Computes the mean-of-date geocentric ecliptic position of the Moon (Meeus Ch.47).
pub(crate) fn geocentric_moon(jd_tt: f64) -> EclipticPosition {
    let t = (jd_tt - 2_451_545.0) / 36_525.0;
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t3 * t;

    let lp = 218.316_447_7 + 481_267.881_234_21 * t - 0.001_578_6 * t2 + t3 / 538_841.0
        - t4 / 65_194_000.0;
    let d = 297.850_192_1 + 445_267.111_403_4 * t - 0.001_881_9 * t2 + t3 / 545_868.0
        - t4 / 113_065_000.0;
    let m = 357.529_109_2 + 35_999.050_290_9 * t - 0.000_153_6 * t2 + t3 / 24_490_000.0;
    let mp = 134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t2 + t3 / 69_699.0
        - t4 / 14_712_000.0;
    let f = 93.272_095_0 + 483_202.017_523_3 * t - 0.003_653_9 * t2 - t3 / 3_526_000.0
        + t4 / 863_310_000.0;

    let a1 = (119.75 + 131.849 * t) * DEG_TO_RAD;
    let a2 = (53.09 + 479_264.290 * t) * DEG_TO_RAD;
    let a3 = (313.45 + 481_266.484 * t) * DEG_TO_RAD;

    let d_r = d * DEG_TO_RAD;
    let m_r = m * DEG_TO_RAD;
    let mp_r = mp * DEG_TO_RAD;
    let f_r = f * DEG_TO_RAD;
    let lp_r = lp * DEG_TO_RAD;

    let e = 1.0 - 0.002_516 * t - 0.000_007_4 * t2;
    let e2 = e * e;

    let (sl0, sr0) = sum_47a_range(0, A_C0, d_r, m_r, mp_r, f_r);
    let (sl1, sr1) = sum_47a_range(A_C0, A_C1, d_r, m_r, mp_r, f_r);
    let (sl2, sr2) = sum_47a_range(A_C1, A_C2, d_r, m_r, mp_r, f_r);

    let sb0 = sum_47b_range(0, B_C0, d_r, m_r, mp_r, f_r);
    let sb1 = sum_47b_range(B_C0, B_C1, d_r, m_r, mp_r, f_r);
    let sb2 = sum_47b_range(B_C1, B_C2, d_r, m_r, mp_r, f_r);

    let (add_s1, _) = sincos_x4([a1, lp_r - f_r, a2, lp_r]);
    let (add_s2, _) = sincos_x4([a3, a1 - f_r, a1 + f_r, lp_r - mp_r]);
    let add_s3 = (lp_r + mp_r).sin();

    let sigma_l =
        sl0 + e * sl1 + e2 * sl2 + 3958.0 * add_s1[0] + 1962.0 * add_s1[1] + 318.0 * add_s1[2];

    let sigma_r = sr0 + e * sr1 + e2 * sr2;

    let sigma_b = sb0 + e * sb1 + e2 * sb2 - 2235.0 * add_s1[3]
        + 382.0 * add_s2[0]
        + 175.0 * add_s2[1]
        + 175.0 * add_s2[2]
        + 127.0 * add_s2[3]
        - 115.0 * add_s3;

    let longitude = ((lp + sigma_l / 1_000_000.0) * DEG_TO_RAD).rem_euclid(TAU);
    let latitude = (sigma_b / 1_000_000.0) * DEG_TO_RAD;
    let distance = (385_000.56 + sigma_r / 1000.0) / AU_KM;

    EclipticPosition {
        longitude,
        latitude,
        distance,
    }
}

/// Apparent geocentric Moon (mean-of-date + nutation `delta_psi` + geocentric light-time).
pub(crate) fn apparent_moon(
    jd_tt: f64,
    delta_psi: f64,
    center_mean: EclipticPosition,
) -> EclipticPosition {
    const H: f64 = 0.01;
    let before = geocentric_moon(jd_tt - H);
    let after = geocentric_moon(jd_tt + H);

    let mut dlon = after.longitude - before.longitude;
    if dlon > PI {
        dlon -= TAU;
    } else if dlon < -PI {
        dlon += TAU;
    }
    let dlon_dt = dlon / (2.0 * H);
    let dlat_dt = (after.latitude - before.latitude) / (2.0 * H);
    let tau = center_mean.distance / LIGHT_SPEED_AU_PER_DAY;

    EclipticPosition {
        longitude: (center_mean.longitude + delta_psi - tau * dlon_dt).rem_euclid(TAU),
        latitude: center_mean.latitude - tau * dlat_dt,
        distance: center_mean.distance,
    }
}

#[inline]
fn moon_pos_vel(
    prev: EclipticPosition,
    now: EclipticPosition,
    next: EclipticPosition,
) -> (CartesianPosition, [f64; 3]) {
    const DT: f64 = 0.05;
    let r_prev = ecliptic_to_cartesian(&prev);
    let r_now = ecliptic_to_cartesian(&now);
    let r_next = ecliptic_to_cartesian(&next);

    let vx = (r_next.x - r_prev.x) / (2.0 * DT);
    let vy = (r_next.y - r_prev.y) / (2.0 * DT);
    let vz = (r_next.z - r_prev.z) / (2.0 * DT);
    (r_now, [vx, vy, vz])
}

/// True (osculating) ascending lunar node in radians `[0, 2*pi)` from ±0.05 d samples.
pub(crate) fn true_node_from_samples(
    prev: EclipticPosition,
    now: EclipticPosition,
    next: EclipticPosition,
) -> f64 {
    let (r_now, [vx, vy, vz]) = moon_pos_vel(prev, now, next);
    let hx = r_now.y * vz - r_now.z * vy;
    let hy = r_now.z * vx - r_now.x * vz;
    hx.atan2(-hy).rem_euclid(TAU)
}

/// True (osculating) lunar apogee (Black Moon Lilith) in radians `[0, 2*pi)` from ±0.05 d samples.
pub(crate) fn osculating_apogee_from_samples(
    prev: EclipticPosition,
    now: EclipticPosition,
    next: EclipticPosition,
) -> f64 {
    let (r_now, [vx, vy, vz]) = moon_pos_vel(prev, now, next);
    let r_mag = (r_now.x * r_now.x + r_now.y * r_now.y + r_now.z * r_now.z).sqrt();
    let v2 = vx * vx + vy * vy + vz * vz;
    let r_dot_v = r_now.x * vx + r_now.y * vy + r_now.z * vz;
    let mu = GM_EARTH_MOON_AU3_DAY2;

    let coeff = v2 - mu / r_mag;
    let ex = (coeff * r_now.x - r_dot_v * vx) / mu;
    let ey = (coeff * r_now.y - r_dot_v * vy) / mu;

    (ey.atan2(ex) + PI).rem_euclid(TAU)
}

/// Mean lunar ascending node (Rahu) in radians `[0, 2*pi)`, matching `Vsop87Provider`.
pub(crate) fn mean_lunar_node(jd_tt: f64) -> f64 {
    let t = (jd_tt - 2_451_545.0) / 36_525.0;
    let omega =
        (450_160.280 - 6_962_890.539 * t + 7.455 * t * t + 0.008 * t * t * t) * ARCSEC_TO_RAD;
    omega.rem_euclid(TAU)
}

/// Mean lunar apogee (Black Moon Lilith) in radians `[0, 2*pi)`.
pub(crate) fn mean_lilith(jd_tt: f64) -> f64 {
    let t = (jd_tt - 2_451_545.0) / 36_525.0;
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t3 * t;

    let varpi_deg =
        83.353_246_5 + 4_069.013_728_7 * t - 0.010_320_0 * t2 - t3 / 80_053.0 + t4 / 18_999_000.0;
    (varpi_deg.to_radians() + PI).rem_euclid(TAU)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nutation::nutation_2000b;
    use xalen_ephem::{Body, EphemerisProvider, Vsop87Provider};
    use xalen_time::JdTT;

    fn angle_diff_deg(a: f64, b: f64) -> f64 {
        let d = (a - b).rem_euclid(360.0);
        if d > 180.0 {
            360.0 - d
        } else {
            d
        }
    }

    fn wrap_diff_rad(after: f64, before: f64) -> f64 {
        let mut d = after - before;
        if d > PI {
            d -= TAU;
        } else if d < -PI {
            d += TAU;
        }
        d
    }

    #[test]
    fn lunar_bodies_match_xalen_provider() {
        let provider = Vsop87Provider::new();
        // Inside Vsop87Provider window: ~2000 BCE .. ~5990 CE
        let jds = [
            1_000_000.5,
            1_721_057.5,
            2_415_020.5,
            2_451_545.0,
            2_460_000.5,
            2_488_070.5,
            3_900_000.5,
        ];
        for &jd_tt in &jds {
            let center = geocentric_moon(jd_tt);
            let t = (jd_tt - 2_451_545.0) / 36_525.0;
            let (dpsi, _) = nutation_2000b(t);
            let moon = apparent_moon(jd_tt, dpsi, center);
            let ref_moon = provider
                .geocentric_ecliptic(Body::Moon, JdTT(jd_tt))
                .unwrap();
            assert!(
                angle_diff_deg(moon.longitude.to_degrees(), ref_moon.longitude.to_degrees())
                    < 1e-10
            );
            assert!((moon.latitude.to_degrees() - ref_moon.latitude.to_degrees()).abs() < 1e-10);
            assert!((moon.distance - ref_moon.distance).abs() < 1e-12);

            let prev = geocentric_moon(jd_tt - 0.05);
            let next = geocentric_moon(jd_tt + 0.05);

            let tn = true_node_from_samples(prev, center, next);
            let ref_tn = provider
                .geocentric_ecliptic(Body::TrueNode, JdTT(jd_tt))
                .unwrap();
            assert!(angle_diff_deg(tn.to_degrees(), ref_tn.longitude.to_degrees()) < 1e-10);

            let oa = osculating_apogee_from_samples(prev, center, next);
            let ref_oa = provider
                .geocentric_ecliptic(Body::OsculatingApogee, JdTT(jd_tt))
                .unwrap();
            assert!(angle_diff_deg(oa.to_degrees(), ref_oa.longitude.to_degrees()) < 1e-10);

            let mn = mean_lunar_node(jd_tt);
            let ref_mn = provider
                .geocentric_ecliptic(Body::MeanNode, JdTT(jd_tt))
                .unwrap();
            assert!(angle_diff_deg(mn.to_degrees(), ref_mn.longitude.to_degrees()) < 1e-10);

            let ml = mean_lilith(jd_tt);
            let ref_ml = provider
                .geocentric_ecliptic(Body::MeanApogee, JdTT(jd_tt))
                .unwrap();
            assert!(angle_diff_deg(ml.to_degrees(), ref_ml.longitude.to_degrees()) < 1e-10);

            // Speed parity (±0.5d central difference) for all 5 lunar bodies
            let eval_all = |jd: f64| {
                let c = geocentric_moon(jd);
                let p = geocentric_moon(jd - 0.05);
                let n = geocentric_moon(jd + 0.05);
                let tt = (jd - 2_451_545.0) / 36_525.0;
                let (dp, _) = nutation_2000b(tt);
                (
                    apparent_moon(jd, dp, c).longitude,
                    mean_lunar_node(jd),
                    true_node_from_samples(p, c, n),
                    mean_lilith(jd),
                    osculating_apogee_from_samples(p, c, n),
                )
            };
            let bm = eval_all(jd_tt - 0.5);
            let am = eval_all(jd_tt + 0.5);
            let speed_checks = [
                (Body::Moon, wrap_diff_rad(am.0, bm.0).to_degrees()),
                (Body::MeanNode, wrap_diff_rad(am.1, bm.1).to_degrees()),
                (Body::TrueNode, wrap_diff_rad(am.2, bm.2).to_degrees()),
                (Body::MeanApogee, wrap_diff_rad(am.3, bm.3).to_degrees()),
                (
                    Body::OsculatingApogee,
                    wrap_diff_rad(am.4, bm.4).to_degrees(),
                ),
            ];
            for (body, got_spd) in speed_checks {
                let ref_spd = provider
                    .geocentric_ecliptic_speed(body, JdTT(jd_tt))
                    .unwrap()
                    .longitude
                    .to_degrees();
                assert!(
                    (got_spd - ref_spd).abs() < 1e-9,
                    "speed mismatch for {body:?} at {jd_tt}: got {got_spd}, want {ref_spd}"
                );
            }
        }

        // Extended epoch (~3100 BCE) directly against public xalen_ephem functions and Vsop87Provider
        let jd_3100 = 588_465.5;
        let c_3100 = geocentric_moon(jd_3100);
        let p_3100 = geocentric_moon(jd_3100 - 0.05);
        let n_3100 = geocentric_moon(jd_3100 + 0.05);
        let (dpsi_3100, _) = nutation_2000b((jd_3100 - 2_451_545.0) / 36_525.0);

        let moon_3100 = apparent_moon(jd_3100, dpsi_3100, c_3100);
        let ref_moon_3100 = provider
            .geocentric_ecliptic(Body::Moon, JdTT(jd_3100))
            .unwrap();
        assert!(
            angle_diff_deg(
                moon_3100.longitude.to_degrees(),
                ref_moon_3100.longitude.to_degrees()
            ) < 1e-10
        );
        assert!(
            (moon_3100.latitude.to_degrees() - ref_moon_3100.latitude.to_degrees()).abs() < 1e-10
        );

        let tn_3100 = true_node_from_samples(p_3100, c_3100, n_3100);
        let ref_tn_3100 = xalen_ephem::true_lunar_node(JdTT(jd_3100)).unwrap();
        assert!(angle_diff_deg(tn_3100.to_degrees(), ref_tn_3100.to_degrees()) < 1e-10);

        let oa_3100 = osculating_apogee_from_samples(p_3100, c_3100, n_3100);
        let ref_oa_3100 = xalen_ephem::true_lilith(JdTT(jd_3100)).unwrap();
        assert!(angle_diff_deg(oa_3100.to_degrees(), ref_oa_3100.to_degrees()) < 1e-10);
    }
}
