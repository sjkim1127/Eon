//! Generates `crates/eon-astro/data/cheb_modern.bin` from `data/vsop87a.bin`
//! plus Pluto (Meeus Ch.37) and Chiron (1950–2050 osculating elements).
//!
//! Run to regenerate:
//!   `cargo run --release -p eon-astro --example gen_cheb_modern`
//! Run to verify binary reproduces byte-for-byte:
//!   `cargo run --release -p eon-astro --example gen_cheb_modern -- --check`

use std::f64::consts::{PI, TAU};
use std::fs;
use std::path::PathBuf;
use std::process;

const VSOP_MAGIC: &[u8; 8] = b"VSOP87A\0";
const CHEB_MAGIC: &[u8; 8] = b"CHEBMOD1";

const J2000_JD: f64 = 2_451_545.0;
const DAYS_PER_MILLENNIUM: f64 = 365_250.0;
/// 1899-12-01 00:00 TT (relative to J2000.0).
const MODERN_DT_START: f64 = -36_555.5;
/// 73,476 days -> ends at `dt = +36_920.5` (2101-02-01 00:00 TT).
const SPAN_TOTAL: f64 = 73_476.0;
const MODERN_DT_END: f64 = MODERN_DT_START + SPAN_TOTAL;

struct PlanetSpec {
    name: &'static str,
    span_days: f64,
    n_coeff: usize,
    n_f64: usize,
    eps_au: f64,
    min_geo_au: f64,
}

const PLANET_SPECS: [PlanetSpec; 8] = [
    PlanetSpec {
        name: "earth",
        span_days: 32.0,
        n_coeff: 14,
        n_f64: 6,
        eps_au: 1e-14,
        min_geo_au: 0.98,
    },
    PlanetSpec {
        name: "mercury",
        span_days: 24.0,
        n_coeff: 18,
        n_f64: 7,
        eps_au: 1e-14,
        min_geo_au: 0.50,
    },
    PlanetSpec {
        name: "venus",
        span_days: 64.0,
        n_coeff: 16,
        n_f64: 7,
        eps_au: 1e-14,
        min_geo_au: 0.25,
    },
    PlanetSpec {
        name: "mars",
        span_days: 96.0,
        n_coeff: 16,
        n_f64: 6,
        eps_au: 1e-14,
        min_geo_au: 0.35,
    },
    PlanetSpec {
        name: "jupiter",
        span_days: 128.0,
        n_coeff: 14,
        n_f64: 5,
        eps_au: 5e-14,
        min_geo_au: 3.90,
    },
    PlanetSpec {
        name: "saturn",
        span_days: 128.0,
        n_coeff: 13,
        n_f64: 5,
        eps_au: 1e-13,
        min_geo_au: 7.90,
    },
    PlanetSpec {
        name: "uranus",
        span_days: 256.0,
        n_coeff: 13,
        n_f64: 5,
        eps_au: 2e-13,
        min_geo_au: 17.2,
    },
    PlanetSpec {
        name: "neptune",
        span_days: 256.0,
        n_coeff: 12,
        n_f64: 5,
        eps_au: 5e-13,
        min_geo_au: 28.8,
    },
];

const PLUTO_SPAN: f64 = 1024.0;
const PLUTO_N_COEFF: usize = 10;
const PLUTO_N_F64: usize = 5;
const PLUTO_MIN_GEO_AU: f64 = 28.0;

const CHIRON_SUB_PER_SEG: usize = 16;
const CHIRON_N_COEFF: usize = 12;
const CHIRON_N_F64: usize = 6;
const CHIRON_MIN_GEO_AU: f64 = 7.0;

#[derive(Clone, Default)]
struct Series {
    a: Vec<f64>,
    b: Vec<f64>,
    c: Vec<f64>,
}

type PlanetTable = [[Series; 6]; 3];

fn read_u32(bytes: &[u8], cursor: &mut usize) -> u32 {
    let chunk: [u8; 4] = bytes[*cursor..*cursor + 4].try_into().unwrap();
    *cursor += 4;
    u32::from_le_bytes(chunk)
}

fn read_f64_vec(bytes: &[u8], cursor: &mut usize, count: usize) -> Vec<f64> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let chunk: [u8; 8] = bytes[*cursor..*cursor + 8].try_into().unwrap();
        *cursor += 8;
        out.push(f64::from_le_bytes(chunk));
    }
    out
}

fn decode_vsop_planet(bytes: &[u8], planet_idx: usize) -> PlanetTable {
    assert!(&bytes[..8] == VSOP_MAGIC);
    let offset_pos = 8 + planet_idx * 4;
    let mut cursor =
        u32::from_le_bytes(bytes[offset_pos..offset_pos + 4].try_into().unwrap()) as usize;
    std::array::from_fn(|_| {
        std::array::from_fn(|_| {
            let count = read_u32(bytes, &mut cursor) as usize;
            if count == 0 {
                return Series::default();
            }
            let a = read_f64_vec(bytes, &mut cursor, count);
            let b = read_f64_vec(bytes, &mut cursor, count);
            let c = read_f64_vec(bytes, &mut cursor, count);
            Series { a, b, c }
        })
    })
}

fn eval_vsop_table(table: &PlanetTable, dt_days: f64) -> [f64; 3] {
    let t = dt_days / DAYS_PER_MILLENNIUM;
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t2 * t2;
    let t5 = t2 * t3;
    let tp = [1.0, t, t2, t3, t4, t5];

    let mut xyz = [0.0_f64; 3];
    for (ax, deg_series) in table.iter().enumerate() {
        let mut sum = 0.0;
        for (deg, ser) in deg_series.iter().enumerate() {
            if ser.a.is_empty() {
                continue;
            }
            let mut s = 0.0;
            for ((&a, &b), &c) in ser.a.iter().zip(&ser.b).zip(&ser.c) {
                s += a * (b + c * t).cos();
            }
            sum += s * tp[deg];
        }
        xyz[ax] = sum;
    }
    xyz
}

fn cos_cheb_err(alpha: f64, n: usize) -> f64 {
    if alpha >= n as f64 {
        return f64::INFINITY;
    }
    let half_a = 0.5 * alpha;
    let mut term = 4.0;
    for k in 1..=n {
        term *= half_a / k as f64;
    }
    term
}

fn split_vsop_table(
    full: &PlanetTable,
    span_days: f64,
    n_coeff: usize,
    eps_au: f64,
) -> (PlanetTable, PlanetTable, usize) {
    let half_span_mill = (0.5 * span_days) / DAYS_PER_MILLENNIUM;
    let mut slow: PlanetTable = Default::default();
    let mut res: PlanetTable = Default::default();
    let mut res_count = 0usize;

    for ax in 0..3 {
        for deg in 0..6 {
            let max_abs_t_pow = 0.105_f64.powi(deg as i32);
            let src = &full[ax][deg];
            for ((&a, &b), &c) in src.a.iter().zip(&src.b).zip(&src.c) {
                let amp = a.abs() * max_abs_t_pow;
                let alpha = c.abs() * half_span_mill;
                let bound = amp * cos_cheb_err(alpha, n_coeff);
                let dst = if bound > eps_au {
                    res_count += 1;
                    &mut res[ax][deg]
                } else {
                    &mut slow[ax][deg]
                };
                dst.a.push(a);
                dst.b.push(b);
                dst.c.push(c);
            }
        }
    }
    (slow, res, res_count)
}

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

fn pluto_helio_cart(dt_days: f64) -> [f64; 3] {
    let t = dt_days / 36_525.0;
    let d2r = PI / 180.0;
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

    let lon_rad = ((238.958116 + 144.9600 * t + sum_l) * d2r).rem_euclid(TAU);
    let lat_rad = (-3.908239 + sum_b) * d2r;
    let radius = 40.7241346 + sum_r;

    let (sin_b, cos_b) = lat_rad.sin_cos();
    let (sin_l, cos_l) = lon_rad.sin_cos();
    [
        radius * cos_b * cos_l,
        radius * cos_b * sin_l,
        radius * sin_b,
    ]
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

const CHIRON_OSCULATING: [ChironElements; 11] = [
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

fn chiron_helio_rect_seg(seg: usize, dt_days: f64) -> [f64; 3] {
    let ea = &CHIRON_OSCULATING[seg];
    let eb = &CHIRON_OSCULATING[seg + 1];
    let jd = J2000_JD + dt_days;
    let t = (jd - ea.jd) / (eb.jd - ea.jd);

    let lerp = |x: f64, y: f64| x + t * (y - x);
    let e = lerp(ea.e, eb.e);
    let i_deg = lerp(ea.i_deg, eb.i_deg);
    let omega_node_deg = lerp_angle(ea.omega_node_deg, eb.omega_node_deg, t);
    let omega_peri_deg = lerp_angle(ea.omega_peri_deg, eb.omega_peri_deg, t);
    let ma_a = (ea.m_deg + ea.n_deg_per_day * (jd - ea.jd)).rem_euclid(360.0);
    let ma_b = (eb.m_deg + eb.n_deg_per_day * (jd - eb.jd)).rem_euclid(360.0);
    let m_deg = lerp_angle(ma_a, ma_b, t);
    let semi = lerp(ea.a, eb.a);

    let d2r = PI / 180.0;
    let i = i_deg * d2r;
    let omega_node = omega_node_deg * d2r;
    let omega_peri = omega_peri_deg * d2r;
    let mean_anom = (m_deg * d2r).rem_euclid(TAU);

    let mut ea_rad = if e < 0.8 { mean_anom } else { PI };
    for _ in 0..50 {
        let delta = ea_rad - e * ea_rad.sin() - mean_anom;
        let deriv = 1.0 - e * ea_rad.cos();
        let correction = delta / deriv;
        ea_rad -= correction;
        if correction.abs() < 1e-12 {
            break;
        }
    }

    let (sin_e, cos_e) = ea_rad.sin_cos();
    let true_anom = ((1.0 - e * e).sqrt() * sin_e).atan2(cos_e - e);
    let r = semi * (1.0 - e * cos_e);

    let (sin_om, cos_om) = omega_node.sin_cos();
    let (sin_i, cos_i) = i.sin_cos();
    let (sin_u, cos_u) = (omega_peri + true_anom).sin_cos();

    [
        r * (cos_om * cos_u - sin_om * sin_u * cos_i),
        r * (sin_om * cos_u + cos_om * sin_u * cos_i),
        r * (sin_u * sin_i),
    ]
}

fn fit_granule<F>(gran_dt_start: f64, span: f64, n_coeff: usize, f: F) -> [Vec<f64>; 3]
where
    F: Fn(f64) -> [f64; 3],
{
    let mut vals = vec![[0.0_f64; 3]; n_coeff];
    let inv_n = 1.0 / n_coeff as f64;
    for (k, val) in vals.iter_mut().enumerate() {
        let theta = PI * (k as f64 + 0.5) * inv_n;
        let dt_k = gran_dt_start + 0.5 * span * (1.0 + theta.cos());
        *val = f(dt_k);
    }

    let mut coeffs: [Vec<f64>; 3] = std::array::from_fn(|_| vec![0.0; n_coeff]);
    for j in 0..n_coeff {
        let scale = if j == 0 { inv_n } else { 2.0 * inv_n };
        let mut s = [0.0_f64; 3];
        for (k, val) in vals.iter().enumerate() {
            let theta = PI * (k as f64 + 0.5) * inv_n;
            let basis = (j as f64 * theta).cos();
            s[0] += val[0] * basis;
            s[1] += val[1] * basis;
            s[2] += val[2] * basis;
        }
        coeffs[0][j] = scale * s[0];
        coeffs[1][j] = scale * s[1];
        coeffs[2][j] = scale * s[2];
    }
    coeffs
}

fn encode_hybrid_granule(buf: &mut Vec<u8>, coeffs: &[Vec<f64>; 3], n_f64: usize) {
    for ax_c in coeffs {
        for &c in &ax_c[..n_f64] {
            buf.extend_from_slice(&c.to_le_bytes());
        }
        for &c in &ax_c[n_f64..] {
            buf.extend_from_slice(&(c as f32).to_le_bytes());
        }
    }
}

fn eval_hybrid_clenshaw(
    bytes: &[u8],
    offset: usize,
    n_coeff: usize,
    n_f64: usize,
    u: f64,
) -> [f64; 3] {
    let f64_bytes = n_f64 * 8;
    let f32_bytes = (n_coeff - n_f64) * 4;
    let ax_stride = f64_bytes + f32_bytes;
    let two_u = 2.0 * u;
    let mut out = [0.0_f64; 3];

    for (ax, dst) in out.iter_mut().enumerate() {
        let base = offset + ax * ax_stride;
        let f64_base = base;
        let f32_base = base + f64_bytes;

        let mut b1 = 0.0_f64;
        let mut b2 = 0.0_f64;

        for j in (n_f64..n_coeff).rev() {
            let off = f32_base + (j - n_f64) * 4;
            let c = f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as f64;
            let tmp = two_u * b1 - b2 + c;
            b2 = b1;
            b1 = tmp;
        }
        for j in (1..n_f64).rev() {
            let off = f64_base + j * 8;
            let c = f64::from_le_bytes(bytes[off..off + 8].try_into().unwrap());
            let tmp = two_u * b1 - b2 + c;
            b2 = b1;
            b1 = tmp;
        }
        let c0 = f64::from_le_bytes(bytes[f64_base..f64_base + 8].try_into().unwrap());
        *dst = u * b1 - b2 + c0;
    }
    out
}

fn verify_granule<F>(
    buf: &[u8],
    gran_offset: usize,
    gran_dt_start: f64,
    span: f64,
    n_coeff: usize,
    n_f64: usize,
    ref_fn: F,
) -> f64
where
    F: Fn(f64) -> [f64; 3],
{
    let mut max_au = 0.0_f64;
    for &u in &[-0.97_f64, -0.73, -0.37, 0.0, 0.37, 0.73, 0.97] {
        let dt = gran_dt_start + 0.5 * span * (1.0 + u);
        let cheb = eval_hybrid_clenshaw(buf, gran_offset, n_coeff, n_f64, u);
        let target = ref_fn(dt);
        let dx = cheb[0] - target[0];
        let dy = cheb[1] - target[1];
        let dz = cheb[2] - target[2];
        max_au = max_au.max((dx * dx + dy * dy + dz * dz).sqrt());
    }
    max_au
}

fn encode_residual_block(buf: &mut Vec<u8>, res: &PlanetTable) {
    for ax in res {
        for ser in ax {
            let count = ser.a.len() as u32;
            buf.extend_from_slice(&count.to_le_bytes());
            if count > 0 {
                for &v in &ser.a {
                    buf.extend_from_slice(&v.to_le_bytes());
                }
                for &v in &ser.b {
                    buf.extend_from_slice(&v.to_le_bytes());
                }
                for &v in &ser.c {
                    buf.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
    }
}

fn build_cheb_modern_bin(vsop_bytes: &[u8]) -> Vec<u8> {
    let header_len = 8 + 8 + 8 + 10 * 4 + 8 * 4;
    let mut out = vec![0u8; header_len];

    let mut cheb_offsets = [0u32; 10];
    let mut res_offsets = [0u32; 8];
    let mut res_tables: Vec<PlanetTable> = Vec::with_capacity(8);
    let mut total_res_terms = 0usize;

    for (idx, spec) in PLANET_SPECS.iter().enumerate() {
        let full = decode_vsop_planet(vsop_bytes, idx);
        let (slow, res, res_count) =
            split_vsop_table(&full, spec.span_days, spec.n_coeff, spec.eps_au);
        total_res_terms += res_count;
        let n_gran = (SPAN_TOTAL / spec.span_days).ceil() as usize;

        cheb_offsets[idx] = out.len() as u32;
        out.extend_from_slice(&MODERN_DT_START.to_le_bytes());
        out.extend_from_slice(&spec.span_days.to_le_bytes());
        out.extend_from_slice(&(n_gran as u32).to_le_bytes());
        out.extend_from_slice(&(spec.n_coeff as u16).to_le_bytes());
        out.extend_from_slice(&(spec.n_f64 as u16).to_le_bytes());

        let gran_stride = 3 * (spec.n_f64 * 8 + (spec.n_coeff - spec.n_f64) * 4);
        let mut max_au = 0.0_f64;
        for g in 0..n_gran {
            let g_dt0 = MODERN_DT_START + (g as f64) * spec.span_days;
            let coeffs = fit_granule(g_dt0, spec.span_days, spec.n_coeff, |dt| {
                eval_vsop_table(&slow, dt)
            });
            let gran_off = out.len();
            encode_hybrid_granule(&mut out, &coeffs, spec.n_f64);
            let err = verify_granule(
                &out,
                gran_off,
                g_dt0,
                spec.span_days,
                spec.n_coeff,
                spec.n_f64,
                |dt| eval_vsop_table(&slow, dt),
            );
            max_au = max_au.max(err);
            debug_assert_eq!(out.len() - gran_off, gran_stride);
        }

        let est_deg = (max_au / spec.min_geo_au).to_degrees();
        println!(
            "{:<8}: res_terms={:>3}, span={:>4.0}d, N={:>2}, f64={}, n_gran={:>4}, max_au={:.3e}, est_deg={:.3e}°",
            spec.name, res_count, spec.span_days, spec.n_coeff, spec.n_f64, n_gran, max_au, est_deg
        );
        assert!(
            est_deg < 2e-10,
            "{} error {:.3e}° exceeds 2e-10°",
            spec.name,
            est_deg
        );
        res_tables.push(res);
    }

    // Body 8: Pluto (Meeus Ch.37)
    {
        let n_gran = (SPAN_TOTAL / PLUTO_SPAN).ceil() as usize;
        cheb_offsets[8] = out.len() as u32;
        out.extend_from_slice(&MODERN_DT_START.to_le_bytes());
        out.extend_from_slice(&PLUTO_SPAN.to_le_bytes());
        out.extend_from_slice(&(n_gran as u32).to_le_bytes());
        out.extend_from_slice(&(PLUTO_N_COEFF as u16).to_le_bytes());
        out.extend_from_slice(&(PLUTO_N_F64 as u16).to_le_bytes());

        let mut max_au = 0.0_f64;
        for g in 0..n_gran {
            let g_dt0 = MODERN_DT_START + (g as f64) * PLUTO_SPAN;
            let coeffs = fit_granule(g_dt0, PLUTO_SPAN, PLUTO_N_COEFF, pluto_helio_cart);
            let gran_off = out.len();
            encode_hybrid_granule(&mut out, &coeffs, PLUTO_N_F64);
            let err = verify_granule(
                &out,
                gran_off,
                g_dt0,
                PLUTO_SPAN,
                PLUTO_N_COEFF,
                PLUTO_N_F64,
                pluto_helio_cart,
            );
            max_au = max_au.max(err);
        }
        let est_deg = (max_au / PLUTO_MIN_GEO_AU).to_degrees();
        println!(
            "{:<8}: res_terms=  -, span={:>4.0}d, N={:>2}, f64={}, n_gran={:>4}, max_au={:.3e}, est_deg={:.3e}°",
            "pluto", PLUTO_SPAN, PLUTO_N_COEFF, PLUTO_N_F64, n_gran, max_au, est_deg
        );
        assert!(est_deg < 2e-10, "pluto error {est_deg:.3e}° exceeds 2e-10°");
    }

    // Body 9: Chiron (10 knot segments x 16 sub-granules)
    {
        let n_knots = CHIRON_OSCULATING.len();
        cheb_offsets[9] = out.len() as u32;
        out.extend_from_slice(&(n_knots as u32).to_le_bytes());
        out.extend_from_slice(&(CHIRON_SUB_PER_SEG as u32).to_le_bytes());
        out.extend_from_slice(&(CHIRON_N_COEFF as u16).to_le_bytes());
        out.extend_from_slice(&(CHIRON_N_F64 as u16).to_le_bytes());
        for k in &CHIRON_OSCULATING {
            let knot_dt = k.jd - J2000_JD;
            out.extend_from_slice(&knot_dt.to_le_bytes());
        }

        let mut max_au = 0.0_f64;
        for seg in 0..(n_knots - 1) {
            let a_dt = CHIRON_OSCULATING[seg].jd - J2000_JD;
            let b_dt = CHIRON_OSCULATING[seg + 1].jd - J2000_JD;
            let sub_span = (b_dt - a_dt) / CHIRON_SUB_PER_SEG as f64;
            for sub in 0..CHIRON_SUB_PER_SEG {
                let g_dt0 = a_dt + (sub as f64) * sub_span;
                let coeffs = fit_granule(g_dt0, sub_span, CHIRON_N_COEFF, |dt| {
                    chiron_helio_rect_seg(seg, dt)
                });
                let gran_off = out.len();
                encode_hybrid_granule(&mut out, &coeffs, CHIRON_N_F64);
                let err = verify_granule(
                    &out,
                    gran_off,
                    g_dt0,
                    sub_span,
                    CHIRON_N_COEFF,
                    CHIRON_N_F64,
                    |dt| chiron_helio_rect_seg(seg, dt),
                );
                max_au = max_au.max(err);
            }
        }
        let est_deg = (max_au / CHIRON_MIN_GEO_AU).to_degrees();
        println!(
            "{:<8}: res_terms=  -, span=seg/16, N={:>2}, f64={}, n_gran={:>4}, max_au={:.3e}, est_deg={:.3e}°",
            "chiron",
            CHIRON_N_COEFF,
            CHIRON_N_F64,
            (n_knots - 1) * CHIRON_SUB_PER_SEG,
            max_au,
            est_deg
        );
        assert!(
            est_deg < 2e-10,
            "chiron error {est_deg:.3e}° exceeds 2e-10°"
        );
    }

    for (idx, res) in res_tables.iter().enumerate() {
        res_offsets[idx] = out.len() as u32;
        encode_residual_block(&mut out, res);
    }

    // Write 96-byte header
    out[..8].copy_from_slice(CHEB_MAGIC);
    out[8..16].copy_from_slice(&MODERN_DT_START.to_le_bytes());
    out[16..24].copy_from_slice(&MODERN_DT_END.to_le_bytes());
    for (i, &off) in cheb_offsets.iter().enumerate() {
        let pos = 24 + i * 4;
        out[pos..pos + 4].copy_from_slice(&off.to_le_bytes());
    }
    for (i, &off) in res_offsets.iter().enumerate() {
        let pos = 64 + i * 4;
        out[pos..pos + 4].copy_from_slice(&off.to_le_bytes());
    }

    println!(
        "Total residual terms across 8 VSOP87A planets: {total_res_terms}; total file size: {} bytes ({:.2} MiB)",
        out.len(),
        out.len() as f64 / (1024.0 * 1024.0)
    );
    out
}

fn main() {
    let check_only = std::env::args().skip(1).any(|a| a == "--check");
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    let vsop_path = data_dir.join("vsop87a.bin");
    let cheb_path = data_dir.join("cheb_modern.bin");

    let vsop_bytes = fs::read(&vsop_path).expect("failed to read data/vsop87a.bin");
    let generated = build_cheb_modern_bin(&vsop_bytes);

    if check_only {
        let existing = match fs::read(&cheb_path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("missing {}: {e}", cheb_path.display());
                process::exit(1);
            }
        };
        if existing != generated {
            eprintln!(
                "{} is out of date (disk {} bytes != generated {} bytes)",
                cheb_path.display(),
                existing.len(),
                generated.len()
            );
            process::exit(1);
        }
        println!(
            "OK: {} matches generated bytes ({} bytes)",
            cheb_path.display(),
            generated.len()
        );
    } else {
        fs::write(&cheb_path, &generated).expect("failed to write data/cheb_modern.bin");
        println!("Wrote {}", cheb_path.display());
    }
}
