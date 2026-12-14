//! Vectorized pure-Rust VSOP87A evaluator over embedded little-endian tables.
//!
//! Each planet's terms are decoded lazily from `data/vsop87a.bin` into
//! 4-aligned SoA buffers so LLVM auto-vectorizes the trigonometric loop without
//! `unsafe` or target-specific intrinsics.
//!
//! Single-pass evaluation also yields 0th–3rd derivatives (`PlanetJet`) for
//! light-time iteration and optional ±0.5 day shifted samples (`*_triplet`) for
//! speed, keeping the center epoch bit-identical to the single-epoch call.

use std::f64::consts::{FRAC_2_PI, PI};
use std::sync::OnceLock;

static DATA: &[u8] = include_bytes!("../data/vsop87a.bin");
const MAGIC: &[u8; 8] = b"VSOP87A\0";

/// Days per Julian millennium in VSOP87.
pub(crate) const DAYS_PER_MILLENNIUM: f64 = 365_250.0;
/// J2000.0 epoch (JD).
pub(crate) const J2000_JD: f64 = 2_451_545.0;
/// ±0.5 day offset in Julian millennia, used by speed triplet evaluation.
const DH: f64 = 0.5 / DAYS_PER_MILLENNIUM;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Planet {
    Earth = 0,
    Mercury = 1,
    Venus = 2,
    Mars = 3,
    Jupiter = 4,
    Saturn = 5,
    Uranus = 6,
    Neptune = 7,
}

impl Planet {
    pub(crate) fn from_se_id(planet_id: i32) -> Option<Self> {
        Some(match planet_id {
            2 => Self::Mercury,
            3 => Self::Venus,
            4 => Self::Mars,
            5 => Self::Jupiter,
            6 => Self::Saturn,
            7 => Self::Uranus,
            8 => Self::Neptune,
            _ => return None,
        })
    }
}

pub(crate) struct Series {
    pub(crate) a: Vec<f64>,
    pub(crate) b: Vec<f64>,
    pub(crate) c: Vec<f64>,
}

pub(crate) struct PlanetTable {
    pub(crate) axes: [[Series; 6]; 3],
}

pub(crate) struct ShiftSeries {
    pub(crate) cos_dh: Vec<f64>,
    pub(crate) sin_dh: Vec<f64>,
}

pub(crate) struct ShiftTable {
    pub(crate) axes: [[ShiftSeries; 6]; 3],
}

static EARTH_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static MERCURY_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static VENUS_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static MARS_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static JUPITER_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static SATURN_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static URANUS_TABLE: OnceLock<PlanetTable> = OnceLock::new();
static NEPTUNE_TABLE: OnceLock<PlanetTable> = OnceLock::new();

static EARTH_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static MERCURY_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static VENUS_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static MARS_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static JUPITER_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static SATURN_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static URANUS_SHIFT: OnceLock<ShiftTable> = OnceLock::new();
static NEPTUNE_SHIFT: OnceLock<ShiftTable> = OnceLock::new();

fn planet_table(planet: Planet) -> &'static PlanetTable {
    let cell = match planet {
        Planet::Earth => &EARTH_TABLE,
        Planet::Mercury => &MERCURY_TABLE,
        Planet::Venus => &VENUS_TABLE,
        Planet::Mars => &MARS_TABLE,
        Planet::Jupiter => &JUPITER_TABLE,
        Planet::Saturn => &SATURN_TABLE,
        Planet::Uranus => &URANUS_TABLE,
        Planet::Neptune => &NEPTUNE_TABLE,
    };
    cell.get_or_init(|| decode_planet(planet))
}

fn shift_table(planet: Planet) -> &'static ShiftTable {
    let cell = match planet {
        Planet::Earth => &EARTH_SHIFT,
        Planet::Mercury => &MERCURY_SHIFT,
        Planet::Venus => &VENUS_SHIFT,
        Planet::Mars => &MARS_SHIFT,
        Planet::Jupiter => &JUPITER_SHIFT,
        Planet::Saturn => &SATURN_SHIFT,
        Planet::Uranus => &URANUS_SHIFT,
        Planet::Neptune => &NEPTUNE_SHIFT,
    };
    cell.get_or_init(|| build_shift_table(planet_table(planet)))
}

fn read_u32(bytes: &[u8], cursor: &mut usize) -> u32 {
    let chunk: [u8; 4] = bytes[*cursor..*cursor + 4]
        .try_into()
        .expect("truncated vsop87a header");
    *cursor += 4;
    u32::from_le_bytes(chunk)
}

fn read_f64_vec(bytes: &[u8], cursor: &mut usize, count: usize, padded: usize) -> Vec<f64> {
    let mut out = vec![0.0_f64; padded];
    for slot in &mut out[..count] {
        let chunk: [u8; 8] = bytes[*cursor..*cursor + 8]
            .try_into()
            .expect("truncated vsop87a float array");
        *cursor += 8;
        *slot = f64::from_le_bytes(chunk);
    }
    out
}

/// Decodes one planet's `3 x 6` VSOP87A `(a, b, c)` series block starting at `cursor`.
pub(crate) fn decode_planet_block(bytes: &[u8], mut cursor: usize) -> PlanetTable {
    let axes = std::array::from_fn(|_| {
        std::array::from_fn(|_| {
            let count = read_u32(bytes, &mut cursor) as usize;
            if count == 0 {
                return Series {
                    a: Vec::new(),
                    b: Vec::new(),
                    c: Vec::new(),
                };
            }
            let padded = count.next_multiple_of(4);
            let a = read_f64_vec(bytes, &mut cursor, count, padded);
            let b = read_f64_vec(bytes, &mut cursor, count, padded);
            let c = read_f64_vec(bytes, &mut cursor, count, padded);
            Series { a, b, c }
        })
    });

    PlanetTable { axes }
}

fn decode_planet(planet: Planet) -> PlanetTable {
    assert!(&DATA[..8] == MAGIC, "invalid vsop87a magic");
    let offset_pos = 8 + (planet as usize) * 4;
    let cursor = u32::from_le_bytes(
        DATA[offset_pos..offset_pos + 4]
            .try_into()
            .expect("missing vsop87a offset"),
    ) as usize;
    decode_planet_block(DATA, cursor)
}

pub(crate) fn build_shift_table(table: &PlanetTable) -> ShiftTable {
    let axes = std::array::from_fn(|ax| {
        std::array::from_fn(|deg| {
            let c = &table.axes[ax][deg].c;
            if c.is_empty() {
                return ShiftSeries {
                    cos_dh: Vec::new(),
                    sin_dh: Vec::new(),
                };
            }
            let mut cos_dh = Vec::with_capacity(c.len());
            let mut sin_dh = Vec::with_capacity(c.len());
            for cc in c.as_chunks::<4>().0 {
                let (s, cs) = sincos_x4([cc[0] * DH, cc[1] * DH, cc[2] * DH, cc[3] * DH]);
                sin_dh.extend_from_slice(&s);
                cos_dh.extend_from_slice(&cs);
            }
            ShiftSeries { cos_dh, sin_dh }
        })
    });
    ShiftTable { axes }
}

/// Branchless 4-wide `(sin(x), cos(x))` using 3-part Cody–Waite range reduction
/// and FDLIBM degree-13/14 minimax polynomials on `[-π/4, π/4]`.
///
/// Accurate to ≤ 2 ULP (~1.1e-16) for `|x| <= 2_500_000.0` (which covers the
/// entire VSOP87A ephemeris span 3100 BCE–6000 CE with margin). Uses pure
/// IEEE-754 arithmetic without `libm` calls or `f64::mul_add`.
#[inline(always)]
pub(crate) fn sincos_x4(x: [f64; 4]) -> ([f64; 4], [f64; 4]) {
    // 1.5 * 2^52: adding this rounds |y| < 2^51 to nearest integer in the low
    // bits without SSE4.1 `roundpd` / scalar `rint` calls.
    const SHIFT: f64 = 6_755_399_441_055_744.0;
    const INV_PIO2: f64 = FRAC_2_PI;
    // 3-part π/2 split with ≥23 trailing zero bits in the first two parts, so
    // `nf * PIO2_1` and `nf * PIO2_2` are exact for |nf| <= 2^21.
    const PIO2_1: f64 = 1.570796325802803; // 0x1.921fb54000000p+0
    const PIO2_2: f64 = 9.920935791635221e-10; // 0x1.10b4611800000p-30
    const PIO2_3: f64 = 5.170182981794105e-19; // 0x1.313198a2e0370p-61

    const S1: f64 = -1.666_666_666_666_663_2e-1;
    const S2: f64 = 8.333_333_333_322_49e-3;
    const S3: f64 = -1.984_126_982_985_795e-4;
    const S4: f64 = 2.755_731_370_707_006_8e-6;
    const S5: f64 = -2.505_076_025_340_686_3e-8;
    const S6: f64 = 1.589_690_995_211_55e-10;

    const C1: f64 = 4.166_666_666_666_66e-2;
    const C2: f64 = -1.388_888_888_887_411e-3;
    const C3: f64 = 2.480_158_728_947_673e-5;
    const C4: f64 = -2.755_731_435_139_066_3e-7;
    const C5: f64 = 2.087_572_321_298_175e-9;
    const C6: f64 = -1.135_964_755_778_819_5e-11;

    let mut sin_out = [0.0_f64; 4];
    let mut cos_out = [0.0_f64; 4];

    for i in 0..4 {
        let xi = x[i];
        let y = xi * INV_PIO2;
        let z = y + SHIFT;
        let nf = z - SHIFT;
        let q = z.to_bits();

        let r = ((xi - nf * PIO2_1) - nf * PIO2_2) - nf * PIO2_3;
        let r2 = r * r;
        let s = r + r * r2 * (S1 + r2 * (S2 + r2 * (S3 + r2 * (S4 + r2 * (S5 + r2 * S6)))));
        let c = 1.0 - 0.5 * r2
            + r2 * r2 * (C1 + r2 * (C2 + r2 * (C3 + r2 * (C4 + r2 * (C5 + r2 * C6)))));

        let sb = s.to_bits();
        let cb = c.to_bits();
        let swap_mask = (q & 1).wrapping_neg();
        let sin_sign = (q & 2) << 62;
        let cos_sign = ((q ^ (q >> 1)) & 1) << 63;

        sin_out[i] = f64::from_bits(((sb & !swap_mask) | (cb & swap_mask)) ^ sin_sign);
        cos_out[i] = f64::from_bits(((cb & !swap_mask) | (sb & swap_mask)) ^ cos_sign);
    }

    (sin_out, cos_out)
}

#[inline(always)]
fn t_millennia(jde: f64) -> f64 {
    (jde - J2000_JD) / DAYS_PER_MILLENNIUM
}

#[inline(always)]
fn t_powers(t: f64) -> [f64; 6] {
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t2 * t2;
    let t5 = t2 * t3;
    [1.0, t, t2, t3, t4, t5]
}

#[inline(always)]
fn sum_cos_series(s: &Series, t: f64) -> f64 {
    let mut acc = [0.0_f64; 4];
    for ((ac, bc), cc) in
        s.a.as_chunks::<4>()
            .0
            .iter()
            .zip(s.b.as_chunks::<4>().0)
            .zip(s.c.as_chunks::<4>().0)
    {
        let x = [
            bc[0] + cc[0] * t,
            bc[1] + cc[1] * t,
            bc[2] + cc[2] * t,
            bc[3] + cc[3] * t,
        ];
        let (_, cos_x) = sincos_x4(x);
        for i in 0..4 {
            acc[i] += ac[i] * cos_x[i];
        }
    }
    (acc[0] + acc[1]) + (acc[2] + acc[3])
}

#[inline(always)]
fn sum_cos_series_triplet(s: &Series, sh: &ShiftSeries, t: f64) -> [f64; 3] {
    let mut acc_m = [0.0_f64; 4];
    let mut acc_0 = [0.0_f64; 4];
    let mut acc_p = [0.0_f64; 4];
    for ((((ac, bc), cc), cdh), sdh) in
        s.a.as_chunks::<4>()
            .0
            .iter()
            .zip(s.b.as_chunks::<4>().0)
            .zip(s.c.as_chunks::<4>().0)
            .zip(sh.cos_dh.as_chunks::<4>().0)
            .zip(sh.sin_dh.as_chunks::<4>().0)
    {
        let x = [
            bc[0] + cc[0] * t,
            bc[1] + cc[1] * t,
            bc[2] + cc[2] * t,
            bc[3] + cc[3] * t,
        ];
        let (sin_x, cos_x) = sincos_x4(x);
        for i in 0..4 {
            let a_val = ac[i];
            let cx = cos_x[i];
            let sx = sin_x[i];
            let c_dh = cdh[i];
            let s_dh = sdh[i];
            let c_m = cx * c_dh + sx * s_dh;
            let c_p = cx * c_dh - sx * s_dh;
            acc_0[i] += a_val * cx;
            acc_m[i] += a_val * c_m;
            acc_p[i] += a_val * c_p;
        }
    }
    [
        (acc_m[0] + acc_m[1]) + (acc_m[2] + acc_m[3]),
        (acc_0[0] + acc_0[1]) + (acc_0[2] + acc_0[3]),
        (acc_p[0] + acc_p[1]) + (acc_p[2] + acc_p[3]),
    ]
}

#[inline(always)]
pub(crate) fn eval_table_pos(table: &PlanetTable, jde: f64) -> (f64, f64, f64) {
    let t = t_millennia(jde);
    let tp = t_powers(t);
    let mut xyz = [0.0_f64; 3];
    for ax in 0..3 {
        let mut sum = 0.0;
        for deg in 0..6 {
            let s = &table.axes[ax][deg];
            if !s.a.is_empty() {
                sum += sum_cos_series(s, t) * tp[deg];
            }
        }
        xyz[ax] = sum;
    }
    (xyz[0], xyz[1], xyz[2])
}

#[inline(always)]
pub(crate) fn eval_table_pos_triplet(
    table: &PlanetTable,
    shift: &ShiftTable,
    jde: f64,
) -> [(f64, f64, f64); 3] {
    let t0 = t_millennia(jde);
    let tm = t_millennia(jde - 0.5);
    let tp = t_millennia(jde + 0.5);
    let p_m = t_powers(tm);
    let p_0 = t_powers(t0);
    let p_p = t_powers(tp);

    let mut m = [0.0_f64; 3];
    let mut z = [0.0_f64; 3];
    let mut p = [0.0_f64; 3];
    for ax in 0..3 {
        let mut sm = 0.0;
        let mut s0 = 0.0;
        let mut sp = 0.0;
        for deg in 0..6 {
            let ser = &table.axes[ax][deg];
            if !ser.a.is_empty() {
                let [vm, v0, vp] = sum_cos_series_triplet(ser, &shift.axes[ax][deg], t0);
                sm += vm * p_m[deg];
                s0 += v0 * p_0[deg];
                sp += vp * p_p[deg];
            }
        }
        m[ax] = sm;
        z[ax] = s0;
        p[ax] = sp;
    }
    [(m[0], m[1], m[2]), (z[0], z[1], z[2]), (p[0], p[1], p[2])]
}

/// Heliocentric J2000 rectangular Earth position `(x, y, z)` in AU at `jde` (TT).
pub(crate) fn earth_pos(jde: f64) -> (f64, f64, f64) {
    eval_table_pos(planet_table(Planet::Earth), jde)
}

/// Heliocentric J2000 Earth positions at `[jde - 0.5, jde, jde + 0.5]` in a
/// single trigonometric pass. `result[1]` is bit-identical to [`earth_pos(jde)`].
pub(crate) fn earth_pos_triplet(jde: f64) -> [(f64, f64, f64); 3] {
    eval_table_pos_triplet(planet_table(Planet::Earth), shift_table(Planet::Earth), jde)
}

/// Heliocentric J2000 Taylor jet (values and 1st–3rd derivatives with respect
/// to Julian millennia `t`) at an epoch `t_epoch`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlanetJet {
    pub(crate) t_epoch: f64,
    r: [f64; 3],
    v1: [f64; 3],
    v2: [f64; 3],
    v3: [f64; 3],
}

impl PlanetJet {
    /// Evaluates the Taylor series at retarded epoch `jde_ret` (TT).
    #[inline(always)]
    pub(crate) fn eval_at(&self, jde_ret: f64) -> (f64, f64, f64) {
        let dt = t_millennia(jde_ret) - self.t_epoch;
        (
            self.r[0] + dt * (self.v1[0] + dt * (0.5 * self.v2[0] + (dt / 6.0) * self.v3[0])),
            self.r[1] + dt * (self.v1[1] + dt * (0.5 * self.v2[1] + (dt / 6.0) * self.v3[1])),
            self.r[2] + dt * (self.v1[2] + dt * (0.5 * self.v2[2] + (dt / 6.0) * self.v3[2])),
        )
    }

    #[inline(always)]
    pub(crate) fn pos(&self) -> (f64, f64, f64) {
        (self.r[0], self.r[1], self.r[2])
    }

    #[cfg(test)]
    pub(crate) fn bits(&self) -> ([u64; 3], [u64; 3], [u64; 3], [u64; 3], u64) {
        (
            self.r.map(f64::to_bits),
            self.v1.map(f64::to_bits),
            self.v2.map(f64::to_bits),
            self.v3.map(f64::to_bits),
            self.t_epoch.to_bits(),
        )
    }
}

#[inline(always)]
fn accumulate_degree(
    r: &mut f64,
    v1: &mut f64,
    v2: &mut f64,
    v3: &mut f64,
    deg: usize,
    tp: &[f64; 6],
    s0: f64,
    s1: f64,
    s2: f64,
    s3: f64,
) {
    let p0 = tp[deg];
    *r += s0 * p0;
    if deg == 0 {
        *v1 += s1;
        *v2 += s2;
        *v3 += s3;
        return;
    }
    let df = deg as f64;
    let p1 = tp[deg - 1];
    *v1 += s1 * p0 + df * s0 * p1;
    if deg == 1 {
        *v2 += s2 * p0 + 2.0 * s1;
        *v3 += s3 * p0 + 3.0 * s2;
        return;
    }
    let d1 = (deg * (deg - 1)) as f64;
    let p2 = tp[deg - 2];
    *v2 += s2 * p0 + (2.0 * df) * s1 * p1 + d1 * s0 * p2;
    let d2_term = if deg >= 3 {
        (deg * (deg - 1) * (deg - 2)) as f64 * s0 * tp[deg - 3]
    } else {
        0.0
    };
    *v3 += s3 * p0 + (3.0 * df) * s2 * p1 + (3.0 * d1) * s1 * p2 + d2_term;
}

#[inline(always)]
fn sum_jet_series(s: &Series, t: f64) -> [f64; 4] {
    let mut acc0 = [0.0_f64; 4];
    let mut acc1 = [0.0_f64; 4];
    let mut acc2 = [0.0_f64; 4];
    let mut acc3 = [0.0_f64; 4];
    for ((ac, bc), cc) in
        s.a.as_chunks::<4>()
            .0
            .iter()
            .zip(s.b.as_chunks::<4>().0)
            .zip(s.c.as_chunks::<4>().0)
    {
        let x = [
            bc[0] + cc[0] * t,
            bc[1] + cc[1] * t,
            bc[2] + cc[2] * t,
            bc[3] + cc[3] * t,
        ];
        let (sin_x, cos_x) = sincos_x4(x);
        for i in 0..4 {
            let a_val = ac[i];
            let c_val = cc[i];
            let a_c = a_val * c_val;
            let a_c2 = a_c * c_val;
            let a_c3 = a_c2 * c_val;
            acc0[i] += a_val * cos_x[i];
            acc1[i] -= a_c * sin_x[i];
            acc2[i] -= a_c2 * cos_x[i];
            acc3[i] += a_c3 * sin_x[i];
        }
    }
    [
        (acc0[0] + acc0[1]) + (acc0[2] + acc0[3]),
        (acc1[0] + acc1[1]) + (acc1[2] + acc1[3]),
        (acc2[0] + acc2[1]) + (acc2[2] + acc2[3]),
        (acc3[0] + acc3[1]) + (acc3[2] + acc3[3]),
    ]
}

#[inline(always)]
fn sum_jet_series_triplet(s: &Series, sh: &ShiftSeries, t: f64) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let mut m0 = [0.0_f64; 4];
    let mut m1 = [0.0_f64; 4];
    let mut m2 = [0.0_f64; 4];
    let mut m3 = [0.0_f64; 4];

    let mut z0 = [0.0_f64; 4];
    let mut z1 = [0.0_f64; 4];
    let mut z2 = [0.0_f64; 4];
    let mut z3 = [0.0_f64; 4];

    let mut p0 = [0.0_f64; 4];
    let mut p1 = [0.0_f64; 4];
    let mut p2 = [0.0_f64; 4];
    let mut p3 = [0.0_f64; 4];

    for ((((ac, bc), cc), cdh), sdh) in
        s.a.as_chunks::<4>()
            .0
            .iter()
            .zip(s.b.as_chunks::<4>().0)
            .zip(s.c.as_chunks::<4>().0)
            .zip(sh.cos_dh.as_chunks::<4>().0)
            .zip(sh.sin_dh.as_chunks::<4>().0)
    {
        let x = [
            bc[0] + cc[0] * t,
            bc[1] + cc[1] * t,
            bc[2] + cc[2] * t,
            bc[3] + cc[3] * t,
        ];
        let (sin_x, cos_x) = sincos_x4(x);
        for i in 0..4 {
            let a_val = ac[i];
            let c_val = cc[i];
            let a_c = a_val * c_val;
            let a_c2 = a_c * c_val;
            let a_c3 = a_c2 * c_val;

            let sx = sin_x[i];
            let cx = cos_x[i];

            z0[i] += a_val * cx;
            z1[i] -= a_c * sx;
            z2[i] -= a_c2 * cx;
            z3[i] += a_c3 * sx;

            let c_dh = cdh[i];
            let s_dh = sdh[i];

            let cm = cx * c_dh + sx * s_dh;
            let sm = sx * c_dh - cx * s_dh;
            m0[i] += a_val * cm;
            m1[i] -= a_c * sm;
            m2[i] -= a_c2 * cm;
            m3[i] += a_c3 * sm;

            let cp = cx * c_dh - sx * s_dh;
            let sp = sx * c_dh + cx * s_dh;
            p0[i] += a_val * cp;
            p1[i] -= a_c * sp;
            p2[i] -= a_c2 * cp;
            p3[i] += a_c3 * sp;
        }
    }

    let jm = [
        (m0[0] + m0[1]) + (m0[2] + m0[3]),
        (m1[0] + m1[1]) + (m1[2] + m1[3]),
        (m2[0] + m2[1]) + (m2[2] + m2[3]),
        (m3[0] + m3[1]) + (m3[2] + m3[3]),
    ];
    let j0 = [
        (z0[0] + z0[1]) + (z0[2] + z0[3]),
        (z1[0] + z1[1]) + (z1[2] + z1[3]),
        (z2[0] + z2[1]) + (z2[2] + z2[3]),
        (z3[0] + z3[1]) + (z3[2] + z3[3]),
    ];
    let jp = [
        (p0[0] + p0[1]) + (p0[2] + p0[3]),
        (p1[0] + p1[1]) + (p1[2] + p1[3]),
        (p2[0] + p2[1]) + (p2[2] + p2[3]),
        (p3[0] + p3[1]) + (p3[2] + p3[3]),
    ];
    (jm, j0, jp)
}

#[inline(always)]
pub(crate) fn eval_table_jet(table: &PlanetTable, jde: f64) -> PlanetJet {
    let t = t_millennia(jde);
    let tp = t_powers(t);
    let mut jet = PlanetJet {
        t_epoch: t,
        r: [0.0; 3],
        v1: [0.0; 3],
        v2: [0.0; 3],
        v3: [0.0; 3],
    };
    for ax in 0..3 {
        let mut r = 0.0;
        let mut v1 = 0.0;
        let mut v2 = 0.0;
        let mut v3 = 0.0;
        for deg in 0..6 {
            let s = &table.axes[ax][deg];
            if !s.a.is_empty() {
                let [s0, s1, s2, s3] = sum_jet_series(s, t);
                accumulate_degree(&mut r, &mut v1, &mut v2, &mut v3, deg, &tp, s0, s1, s2, s3);
            }
        }
        jet.r[ax] = r;
        jet.v1[ax] = v1;
        jet.v2[ax] = v2;
        jet.v3[ax] = v3;
    }
    jet
}

#[inline(always)]
pub(crate) fn eval_table_jet_triplet(
    table: &PlanetTable,
    shift: &ShiftTable,
    jde: f64,
) -> [PlanetJet; 3] {
    let tm = t_millennia(jde - 0.5);
    let t0 = t_millennia(jde);
    let tp = t_millennia(jde + 0.5);
    let pm = t_powers(tm);
    let p0 = t_powers(t0);
    let pp = t_powers(tp);

    let mut jm = PlanetJet {
        t_epoch: tm,
        r: [0.0; 3],
        v1: [0.0; 3],
        v2: [0.0; 3],
        v3: [0.0; 3],
    };
    let mut j0 = PlanetJet {
        t_epoch: t0,
        r: [0.0; 3],
        v1: [0.0; 3],
        v2: [0.0; 3],
        v3: [0.0; 3],
    };
    let mut jp = PlanetJet {
        t_epoch: tp,
        r: [0.0; 3],
        v1: [0.0; 3],
        v2: [0.0; 3],
        v3: [0.0; 3],
    };

    for ax in 0..3 {
        let (mut rm, mut v1m, mut v2m, mut v3m) = (0.0, 0.0, 0.0, 0.0);
        let (mut r0, mut v10, mut v20, mut v30) = (0.0, 0.0, 0.0, 0.0);
        let (mut rp, mut v1p, mut v2p, mut v3p) = (0.0, 0.0, 0.0, 0.0);

        for deg in 0..6 {
            let ser = &table.axes[ax][deg];
            if !ser.a.is_empty() {
                let (sm, s0, sp) = sum_jet_series_triplet(ser, &shift.axes[ax][deg], t0);
                accumulate_degree(
                    &mut rm, &mut v1m, &mut v2m, &mut v3m, deg, &pm, sm[0], sm[1], sm[2], sm[3],
                );
                accumulate_degree(
                    &mut r0, &mut v10, &mut v20, &mut v30, deg, &p0, s0[0], s0[1], s0[2], s0[3],
                );
                accumulate_degree(
                    &mut rp, &mut v1p, &mut v2p, &mut v3p, deg, &pp, sp[0], sp[1], sp[2], sp[3],
                );
            }
        }
        jm.r[ax] = rm;
        jm.v1[ax] = v1m;
        jm.v2[ax] = v2m;
        jm.v3[ax] = v3m;

        j0.r[ax] = r0;
        j0.v1[ax] = v10;
        j0.v2[ax] = v20;
        j0.v3[ax] = v30;

        jp.r[ax] = rp;
        jp.v1[ax] = v1p;
        jp.v2[ax] = v2p;
        jp.v3[ax] = v3p;
    }

    [jm, j0, jp]
}

/// Computes `planet`'s heliocentric J2000 Taylor jet at `jde` (TT) in one pass.
pub(crate) fn planet_jet(planet: Planet, jde: f64) -> PlanetJet {
    eval_table_jet(planet_table(planet), jde)
}

/// Computes `planet`'s heliocentric J2000 Taylor jets at `[jde - 0.5, jde, jde + 0.5]`
/// in a single trigonometric pass. `result[1]` is bit-identical to [`planet_jet(planet, jde)`].
pub(crate) fn planet_jet_triplet(planet: Planet, jde: f64) -> [PlanetJet; 3] {
    eval_table_jet_triplet(planet_table(planet), shift_table(planet), jde)
}

/// Ensures `PI` stays referenced cleanly if constants change.
const _: f64 = PI;

#[cfg(test)]
mod tests {
    use super::*;

    fn jet_bits(j: &PlanetJet) -> ([u64; 3], [u64; 3], [u64; 3], [u64; 3], u64) {
        (
            j.r.map(f64::to_bits),
            j.v1.map(f64::to_bits),
            j.v2.map(f64::to_bits),
            j.v3.map(f64::to_bits),
            j.t_epoch.to_bits(),
        )
    }

    #[test]
    fn sincos_x4_matches_libm_across_range() {
        let mut state = 0x1234_5678_9ABC_DEF0_u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut max_err = 0.0_f64;
        let special = [
            0.0,
            -0.0,
            PI / 4.0,
            -PI / 4.0,
            PI / 2.0,
            -PI / 2.0,
            PI,
            -PI,
            2_400_000.123,
            -2_400_000.123,
            1_995_730.87,
            -1_995_730.87,
        ];
        for &x in special.as_chunks::<4>().0 {
            let (s, c) = sincos_x4(x);
            for i in 0..4 {
                max_err = max_err.max((s[i] - x[i].sin()).abs());
                max_err = max_err.max((c[i] - x[i].cos()).abs());
            }
        }
        for _ in 0..5000 {
            let x = [
                (next() * 2.0 - 1.0) * 10.0,
                (next() * 2.0 - 1.0) * 1_000.0,
                (next() * 2.0 - 1.0) * 2_400_000.0,
                next() * 2_000_000.0,
            ];
            let (s, c) = sincos_x4(x);
            for i in 0..4 {
                max_err = max_err.max((s[i] - x[i].sin()).abs());
                max_err = max_err.max((c[i] - x[i].cos()).abs());
            }
        }
        assert!(max_err < 5e-16, "max sincos_x4 error: {max_err:e}");
    }

    #[test]
    fn vsop87a_positions_match_upstream_crate() {
        let epochs = [
            588_974.0,   // ~3101 BCE
            1_721_425.5, // 1 CE
            2_415_020.5, // 1900
            2_451_545.0, // J2000
            3_912_545.0, // ~6000 CE
        ];
        let mut max_err = 0.0_f64;
        for jde in epochs {
            let e = earth_pos(jde);
            let er = vsop87::vsop87a::earth(jde);
            max_err = max_err
                .max((e.0 - er.x).abs())
                .max((e.1 - er.y).abs())
                .max((e.2 - er.z).abs());

            type RefFn = fn(f64) -> vsop87::RectangularCoordinates;
            let cases: [(Planet, RefFn); 7] = [
                (Planet::Mercury, vsop87::vsop87a::mercury),
                (Planet::Venus, vsop87::vsop87a::venus),
                (Planet::Mars, vsop87::vsop87a::mars),
                (Planet::Jupiter, vsop87::vsop87a::jupiter),
                (Planet::Saturn, vsop87::vsop87a::saturn),
                (Planet::Uranus, vsop87::vsop87a::uranus),
                (Planet::Neptune, vsop87::vsop87a::neptune),
            ];
            for (p, ref_fn) in cases {
                let got = planet_jet(p, jde).pos();
                let want = ref_fn(jde);
                max_err = max_err
                    .max((got.0 - want.x).abs())
                    .max((got.1 - want.y).abs())
                    .max((got.2 - want.z).abs());
            }
        }
        assert!(max_err < 1e-12, "max vsop87a error: {max_err:e} AU");
    }

    #[test]
    fn triplet_center_is_bit_identical_to_single_epoch() {
        for jde in [
            588_974.0,
            2_415_020.5,
            2_447_892.5,
            2_451_545.0,
            3_912_545.0,
        ] {
            let e_single = earth_pos(jde);
            let e_trip = earth_pos_triplet(jde);
            assert_eq!(e_trip[1].0.to_bits(), e_single.0.to_bits());
            assert_eq!(e_trip[1].1.to_bits(), e_single.1.to_bits());
            assert_eq!(e_trip[1].2.to_bits(), e_single.2.to_bits());

            // Wings must also match direct earth_pos(jde ± 0.5) to < 1e-11 AU.
            let em = earth_pos(jde - 0.5);
            let ep = earth_pos(jde + 0.5);
            assert!((e_trip[0].0 - em.0).abs() < 1e-11);
            assert!((e_trip[2].0 - ep.0).abs() < 1e-11);

            for p in [
                Planet::Mercury,
                Planet::Venus,
                Planet::Mars,
                Planet::Jupiter,
                Planet::Saturn,
                Planet::Uranus,
                Planet::Neptune,
            ] {
                let single = planet_jet(p, jde);
                let trip = planet_jet_triplet(p, jde);
                assert_eq!(jet_bits(&trip[1]), jet_bits(&single), "{p:?} at {jde}");
            }
        }
    }
}
