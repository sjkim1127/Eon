//! Band-split modern Chebyshev ephemeris (`1899-12-01` .. `2101-02-01` TT).
//!
//! For the modern window [`MODERN_DT_START`]..=[`MODERN_DT_END`], each of the 8
//! VSOP87A planets is decomposed into a smooth slow component stored as hybrid
//! (`f64` + `f32`) Clenshaw Chebyshev polynomials in `data/cheb_modern.bin` plus
//! a tiny high-frequency residual VSOP87A series (~11–84 terms per planet). Pluto
//! and Chiron (within its full 1950–2050 element window) are represented directly
//! by Chebyshev polynomials in the same table.

use crate::vsop87a::{
    build_shift_table, decode_planet_block, eval_table_jet, eval_table_jet_triplet, eval_table_pos,
    eval_table_pos_triplet, Planet, PlanetJet, PlanetTable, ShiftTable, J2000_JD,
};
use std::sync::OnceLock;

static DATA: &[u8] = include_bytes!("../data/cheb_modern.bin");
const MAGIC: &[u8; 8] = b"CHEBMOD1";

const MODERN_DT_START: f64 = -36_555.5;
const MODERN_DT_END: f64 = 36_920.5;
const SAFETY_MARGIN_DAYS: f64 = 2.0;

static RES_TABLES: [OnceLock<PlanetTable>; 8] = [const { OnceLock::new() }; 8];
static RES_SHIFTS: [OnceLock<ShiftTable>; 8] = [const { OnceLock::new() }; 8];

#[inline(always)]
fn read_u16(pos: usize) -> u16 {
    let chunk: [u8; 2] = DATA[pos..pos + 2]
        .try_into()
        .expect("truncated cheb_modern u16");
    u16::from_le_bytes(chunk)
}

#[inline(always)]
fn read_u32(pos: usize) -> u32 {
    let chunk: [u8; 4] = DATA[pos..pos + 4]
        .try_into()
        .expect("truncated cheb_modern u32");
    u32::from_le_bytes(chunk)
}

#[inline(always)]
fn read_f32(pos: usize) -> f32 {
    let chunk: [u8; 4] = DATA[pos..pos + 4]
        .try_into()
        .expect("truncated cheb_modern f32");
    f32::from_le_bytes(chunk)
}

#[inline(always)]
fn read_f64(pos: usize) -> f64 {
    let chunk: [u8; 8] = DATA[pos..pos + 8]
        .try_into()
        .expect("truncated cheb_modern f64");
    f64::from_le_bytes(chunk)
}

#[inline(always)]
fn cheb_offset(body_idx: usize) -> usize {
    debug_assert!(&DATA[..8] == MAGIC);
    read_u32(24 + body_idx * 4) as usize
}

#[inline(always)]
fn res_offset(planet_idx: usize) -> usize {
    debug_assert!(&DATA[..8] == MAGIC);
    read_u32(64 + planet_idx * 4) as usize
}

fn res_table(planet: Planet) -> &'static PlanetTable {
    let idx = planet as usize;
    RES_TABLES[idx].get_or_init(|| decode_planet_block(DATA, res_offset(idx)))
}

fn res_shift(planet: Planet) -> &'static ShiftTable {
    let idx = planet as usize;
    RES_SHIFTS[idx].get_or_init(|| build_shift_table(res_table(planet)))
}

/// Returns `true` when `jd_tt` (and ±2 days margin for speed wings and
/// light-time) lies within the `cheb_modern.bin` coverage interval.
#[inline(always)]
pub(crate) fn is_modern_epoch(jd_tt: f64) -> bool {
    let dt = jde_dt(jd_tt);
    (MODERN_DT_START + SAFETY_MARGIN_DAYS..=MODERN_DT_END - SAFETY_MARGIN_DAYS).contains(&dt)
}

#[inline(always)]
fn jde_dt(jd_tt: f64) -> f64 {
    jd_tt - J2000_JD
}

#[inline(always)]
fn eval_clenshaw_granule(
    gran_offset: usize,
    n_coeff: usize,
    n_f64: usize,
    u: f64,
) -> (f64, f64, f64) {
    let f64_bytes = n_f64 * 8;
    let f32_bytes = (n_coeff - n_f64) * 4;
    let ax_stride = f64_bytes + f32_bytes;
    let two_u = 2.0 * u;
    let mut out = [0.0_f64; 3];

    for (ax, dst) in out.iter_mut().enumerate() {
        let base = gran_offset + ax * ax_stride;
        let f32_base = base + f64_bytes;

        let mut b1 = 0.0_f64;
        let mut b2 = 0.0_f64;

        for j in (n_f64..n_coeff).rev() {
            let c = f64::from(read_f32(f32_base + (j - n_f64) * 4));
            let tmp = two_u * b1 - b2 + c;
            b2 = b1;
            b1 = tmp;
        }
        for j in (1..n_f64).rev() {
            let c = read_f64(base + j * 8);
            let tmp = two_u * b1 - b2 + c;
            b2 = b1;
            b1 = tmp;
        }
        let c0 = read_f64(base);
        *dst = u * b1 - b2 + c0;
    }

    (out[0], out[1], out[2])
}

#[inline]
fn eval_uniform(body_idx: usize, jde: f64) -> (f64, f64, f64) {
    let base = cheb_offset(body_idx);
    let dt_start = read_f64(base);
    let span = read_f64(base + 8);
    let n_gran = read_u32(base + 16) as usize;
    let n_coeff = read_u16(base + 20) as usize;
    let n_f64 = read_u16(base + 22) as usize;

    let dt = jde - J2000_JD;
    let g = (((dt - dt_start) / span).floor() as isize).clamp(0, (n_gran - 1) as isize) as usize;
    let g_dt0 = dt_start + (g as f64) * span;
    let u = 2.0 * ((dt - g_dt0) / span) - 1.0;

    let gran_stride = 3 * (n_f64 * 8 + (n_coeff - n_f64) * 4);
    eval_clenshaw_granule(base + 24 + g * gran_stride, n_coeff, n_f64, u)
}

#[inline(always)]
fn add3(a: (f64, f64, f64), b: (f64, f64, f64)) -> (f64, f64, f64) {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}

/// Heliocentric J2000 rectangular Earth position `(x, y, z)` in AU inside the
/// modern Chebyshev window.
pub(crate) fn earth_pos(jde: f64) -> (f64, f64, f64) {
    add3(
        eval_uniform(0, jde),
        eval_table_pos(res_table(Planet::Earth), jde),
    )
}

/// Heliocentric J2000 Earth positions at `[jde - 0.5, jde, jde + 0.5]`.
/// `result[1]` is bit-identical to [`earth_pos(jde)`].
pub(crate) fn earth_pos_triplet(jde: f64) -> [(f64, f64, f64); 3] {
    let [rm, r0, rp] =
        eval_table_pos_triplet(res_table(Planet::Earth), res_shift(Planet::Earth), jde);
    [
        add3(eval_uniform(0, jde - 0.5), rm),
        add3(eval_uniform(0, jde), r0),
        add3(eval_uniform(0, jde + 0.5), rp),
    ]
}

/// Evaluates the Chebyshev slow-band heliocentric J2000 `(x, y, z)` in AU for a
/// VSOP87A planet at `jde`.
#[inline]
pub(crate) fn planet_eval_cheb(planet: Planet, jde: f64) -> (f64, f64, f64) {
    eval_uniform(planet as usize, jde)
}

/// Evaluates the residual high-frequency Taylor jet for `planet` at `jde`.
#[inline]
pub(crate) fn planet_residual_jet(planet: Planet, jde: f64) -> PlanetJet {
    eval_table_jet(res_table(planet), jde)
}

/// Evaluates the residual high-frequency Taylor jets at `[jde - 0.5, jde, jde + 0.5]`.
/// `result[1]` is bit-identical to [`planet_residual_jet(planet, jde)`].
#[inline]
pub(crate) fn planet_residual_jet_triplet(planet: Planet, jde: f64) -> [PlanetJet; 3] {
    eval_table_jet_triplet(res_table(planet), res_shift(planet), jde)
}

/// Heliocentric J2000 rectangular Pluto position `(x, y, z)` in AU inside the
/// modern Chebyshev window.
pub(crate) fn pluto_pos(jde: f64) -> (f64, f64, f64) {
    eval_uniform(8, jde)
}

/// Heliocentric J2000 rectangular Chiron position `(x, y, z)` in AU across its
/// full 1950–2050 element window.
pub(crate) fn chiron_pos(jde: f64) -> (f64, f64, f64) {
    let base = cheb_offset(9);
    let n_knots = read_u32(base) as usize;
    let sub_per_seg = read_u32(base + 4) as usize;
    let n_coeff = read_u16(base + 8) as usize;
    let n_f64 = read_u16(base + 10) as usize;
    let knots_off = base + 12;
    let granules_base = knots_off + n_knots * 8;

    let dt = jde - J2000_JD;
    let n_segs = n_knots - 1;
    let mut seg = n_segs - 1;
    for i in 0..n_segs {
        let next_dt = read_f64(knots_off + (i + 1) * 8);
        if dt < next_dt {
            seg = i;
            break;
        }
    }

    let a_dt = read_f64(knots_off + seg * 8);
    let b_dt = read_f64(knots_off + (seg + 1) * 8);
    let sub_span = (b_dt - a_dt) / (sub_per_seg as f64);
    let sub =
        (((dt - a_dt) / sub_span).floor() as isize).clamp(0, (sub_per_seg - 1) as isize) as usize;
    let sub_dt0 = a_dt + (sub as f64) * sub_span;
    let u = 2.0 * ((dt - sub_dt0) / sub_span) - 1.0;

    let gran_stride = 3 * (n_f64 * 8 + (n_coeff - n_f64) * 4);
    let gran_idx = seg * sub_per_seg + sub;
    eval_clenshaw_granule(granules_base + gran_idx * gran_stride, n_coeff, n_f64, u)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vsop87a::{
        earth_pos as full_earth_pos, planet_jet as full_planet_jet, Planet as VsopPlanet,
    };

    #[test]
    fn cheb_matches_full_vsop87a_pluto_chiron() {
        let test_jds = [
            2_415_020.5, // 1900-01-01
            2_433_282.5, // 1950-01-01 (Chiron knot 0)
            2_444_444.5, // 1980
            2_451_544.5, // Chiron knot 5
            2_451_545.0, // J2000
            2_460_000.5, // 2023
            2_469_806.5, // 2049-12-31
            2_488_070.5, // 2100
        ];
        let min_geo = [
            (VsopPlanet::Mercury, 0.50),
            (VsopPlanet::Venus, 0.25),
            (VsopPlanet::Mars, 0.35),
            (VsopPlanet::Jupiter, 3.90),
            (VsopPlanet::Saturn, 7.90),
            (VsopPlanet::Uranus, 17.2),
            (VsopPlanet::Neptune, 28.8),
        ];

        for &jd in &test_jds {
            assert!(is_modern_epoch(jd));

            let ce = earth_pos(jd);
            let fe = full_earth_pos(jd);
            let err_e = ((ce.0 - fe.0).powi(2) + (ce.1 - fe.1).powi(2) + (ce.2 - fe.2).powi(2))
                .sqrt()
                / 0.98;
            assert!(
                err_e.to_degrees() < 2e-10,
                "earth cheb err {}° at {jd}",
                err_e.to_degrees()
            );

            for &(planet, geo_au) in &min_geo {
                let res = planet_residual_jet(planet, jd);
                let cp = add3(planet_eval_cheb(planet, jd), res.pos());
                let full_j = full_planet_jet(planet, jd);
                let fp = full_j.pos();
                let err_deg =
                    ((cp.0 - fp.0).powi(2) + (cp.1 - fp.1).powi(2) + (cp.2 - fp.2).powi(2)).sqrt()
                        / geo_au;
                assert!(
                    err_deg.to_degrees() < 2e-10,
                    "{planet:?} center cheb err {}° at {jd}",
                    err_deg.to_degrees()
                );

                let jd_ret = jd - 0.03;
                let cp_ret = add3(planet_eval_cheb(planet, jd_ret), res.eval_at(jd_ret));
                let fp_ret = full_j.eval_at(jd_ret);
                let err_ret = ((cp_ret.0 - fp_ret.0).powi(2)
                    + (cp_ret.1 - fp_ret.1).powi(2)
                    + (cp_ret.2 - fp_ret.2).powi(2))
                .sqrt()
                    / geo_au;
                assert!(
                    err_ret.to_degrees() < 2e-10,
                    "{planet:?} retarded cheb err {}° at {jd}",
                    err_ret.to_degrees()
                );
            }

            let cp = pluto_pos(jd);
            let rp = crate::frame::pluto_helio_cart_ref(jd);
            let err_p = ((cp.0 - rp.x).powi(2) + (cp.1 - rp.y).powi(2) + (cp.2 - rp.z).powi(2))
                .sqrt()
                / 28.0;
            assert!(
                err_p.to_degrees() < 2e-10,
                "pluto cheb err {}° at {jd}",
                err_p.to_degrees()
            );
        }

        // Chiron across its 1950–2050 element knots + interior points
        for step in 0..=40 {
            let jd = 2_433_282.5 + (2_469_807.5 - 2_433_282.5) * (step as f64 / 40.0);
            let cc = chiron_pos(jd);
            let rc = crate::frame::chiron_helio_rect_ref(jd);
            let err_c = ((cc.0 - rc.0).powi(2) + (cc.1 - rc.1).powi(2) + (cc.2 - rc.2).powi(2))
                .sqrt()
                / 7.0;
            assert!(
                err_c.to_degrees() < 2e-10,
                "chiron cheb err {}° at {jd}",
                err_c.to_degrees()
            );
        }
    }

    #[test]
    fn cheb_triplet_center_is_bit_identical_to_single_epoch() {
        let planets = [
            Planet::Mercury,
            Planet::Venus,
            Planet::Mars,
            Planet::Jupiter,
            Planet::Saturn,
            Planet::Uranus,
            Planet::Neptune,
        ];
        for &jd in &[2_415_020.5, 2_451_545.0, 2_460_000.5, 2_488_000.5] {
            let e_single = earth_pos(jd);
            let [_, e_center, _] = earth_pos_triplet(jd);
            assert_eq!(
                [
                    e_single.0.to_bits(),
                    e_single.1.to_bits(),
                    e_single.2.to_bits()
                ],
                [
                    e_center.0.to_bits(),
                    e_center.1.to_bits(),
                    e_center.2.to_bits()
                ],
            );

            for &planet in &planets {
                let single = planet_residual_jet(planet, jd);
                let [_, center, _] = planet_residual_jet_triplet(planet, jd);
                assert_eq!(single.bits(), center.bits());
            }
        }
    }
}
