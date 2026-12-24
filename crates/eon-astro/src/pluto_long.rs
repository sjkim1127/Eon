//! Heliocentric Pluto-barycenter position fitted to JPL DE441 (Chebyshev).
//!
//! `data/pluto_de441.bin` holds the heliocentric position of the Pluto-system
//! barycentre (DE441 target 9 minus target 10; AU, rectangular, VSOP87
//! dynamical ecliptic and equinox J2000, the frame of `vsop87a.bin`): 812
//! granules of 4094 days with 10 Chebyshev coefficients per axis, from 3101 BCE
//! to 6001 CE. `scripts/gen_pluto_chebyshev.py` reproduces the file from the
//! public DE441 kernels; the fit is within 0.1" of them.
//!
//! Source: JPL DE441 (Park, Folkner, Williams and Boggs, "The JPL Planetary and
//! Lunar Ephemerides DE440 and DE441", The Astronomical Journal 161:105, 2021,
//! <https://doi.org/10.3847/1538-3881/abd414>).
//!
//! The table is used only where the released Meeus 37.A series yields nothing
//! (see `series_covers`), so results inside 1885-2099 are unchanged. There is no
//! blending: the two sources differ by at most 1.1" at 1885 and 3.1" at 2100.

use std::sync::OnceLock;

static DATA: &[u8] = include_bytes!("../data/pluto_de441.bin");
const J2000_JD: f64 = 2_451_545.0;

struct Header {
    /// First day of the table, days from J2000.
    start: f64,
    /// Days per granule.
    span: f64,
    n_gran: usize,
    n_coeff: usize,
    /// Leading coefficients stored as `f64`; the rest are `f32`.
    n_f64: usize,
}

fn header() -> &'static Header {
    static H: OnceLock<Header> = OnceLock::new();
    H.get_or_init(|| {
        assert_eq!(&DATA[..8], b"PLUTDE41");
        let f = |p: usize| f64::from_le_bytes(DATA[p..p + 8].try_into().unwrap());
        Header {
            start: f(8),
            span: f(16),
            n_gran: u32::from_le_bytes(DATA[24..28].try_into().unwrap()) as usize,
            n_coeff: u16::from_le_bytes(DATA[28..30].try_into().unwrap()) as usize,
            n_f64: u16::from_le_bytes(DATA[30..32].try_into().unwrap()) as usize,
        }
    })
}

/// Heliocentric VSOP87-ecliptic J2000 `(x, y, z)` in AU.
pub(crate) fn helio_pos(jd_tt: f64) -> (f64, f64, f64) {
    let h = header();
    let dt = jd_tt - J2000_JD;
    let g = (((dt - h.start) / h.span).floor() as isize).clamp(0, h.n_gran as isize - 1) as usize;
    let u = 2.0 * ((dt - (h.start + g as f64 * h.span)) / h.span) - 1.0;
    let axis_bytes = h.n_f64 * 8 + (h.n_coeff - h.n_f64) * 4;
    let mut out = [0.0_f64; 3];
    for (ax, dst) in out.iter_mut().enumerate() {
        let base = 32 + (g * 3 + ax) * axis_bytes;
        let coeff = |j: usize| -> f64 {
            if j < h.n_f64 {
                let p = base + j * 8;
                f64::from_le_bytes(DATA[p..p + 8].try_into().unwrap())
            } else {
                let p = base + h.n_f64 * 8 + (j - h.n_f64) * 4;
                f64::from(f32::from_le_bytes(DATA[p..p + 4].try_into().unwrap()))
            }
        };
        // Clenshaw sum; `c0` is already halved by the generator.
        let (mut b1, mut b2) = (0.0_f64, 0.0_f64);
        for j in (1..h.n_coeff).rev() {
            let t = 2.0 * u * b1 - b2 + coeff(j);
            b2 = b1;
            b1 = t;
        }
        *dst = u * b1 - b2 + coeff(0);
    }
    (out[0], out[1], out[2])
}

/// Whether the released (Meeus 37.A) path yields a position at `jd_tt`.
/// Exactly the instants at which earlier releases returned Pluto.
pub(crate) fn series_covers(jd_tt: f64) -> bool {
    let year = 2000.0 + (jd_tt - J2000_JD) / 365.25;
    if !(1885.0..2100.0).contains(&year) {
        return false;
    }
    if year >= 1885.01 {
        return true;
    }
    // The provider evaluates the series at the retarded time, so it still
    // refuses the first hours of 1885.
    use xalen_ephem::{Body, EphemerisProvider, Vsop87Provider};
    Vsop87Provider::new()
        .geocentric_ecliptic(Body::Pluto, xalen_time::JdTT(jd_tt))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DE441 read directly with jplephem 2.24 and rotated with the VSOP87
    /// matrix, without Eon.
    #[test]
    fn table_matches_de441() {
        for (jd, x, y, z) in [
            (625_863.0, -20.539478627, 32.976435484, 2.326693673),
            (1_721_425.5, -26.331642459, -11.433117831, 8.841071951),
            (2_407_850.5, 24.787974950, 40.533327411, -11.507595081),
            (2_440_432.5, -30.477345373, 2.637368471, 8.531624899),
            (2_488_220.5, 39.526360471, 25.190796949, -14.130757607),
            (3_547_272.5, 12.427965258, -31.516804043, -0.265074307),
        ] {
            let (gx, gy, gz) = helio_pos(jd);
            for (got, want) in [(gx, x), (gy, y), (gz, z)] {
                assert!((got - want).abs() < 2e-5, "JD {jd}: {got} vs {want}");
            }
        }
    }

    /// Light time and the speed samples of any served epoch stay inside.
    #[test]
    fn table_covers_the_planet_window_with_margin() {
        let h = header();
        assert_eq!(
            (h.start, h.span, h.n_gran, h.n_coeff, h.n_f64),
            (-1_862_800.0, 4094.0, 812, 10, 4)
        );
        assert_eq!(DATA.len(), 32 + 812 * 3 * 56);
        let first = J2000_JD + h.start;
        assert!(first + 20.0 < crate::ephemeris::EXTENDED_START_JD_TT);
        assert!(first + h.span * h.n_gran as f64 > crate::ephemeris::VSOP87_END_JD_TT + 500.0);
    }

    #[test]
    fn series_covers_exactly_the_released_window() {
        let at = |year: f64| J2000_JD + (year - 2000.0) * 365.25;
        assert!(!series_covers(at(1884.999)));
        // Just after 1885.0 the series is asked at the retarded time, which is
        // still before its window.
        assert!(!series_covers(at(1885.0) + 0.01));
        assert!(series_covers(at(1885.0) + 1.0));
        assert!(series_covers(at(1885.02)));
        assert!(series_covers(at(2000.0)));
        assert!(series_covers(at(2099.999)));
        assert!(!series_covers(at(2100.0)));
        assert!(!series_covers(at(-2999.0)));
        assert!(!series_covers(at(5000.0)));
    }
}
