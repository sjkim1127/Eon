//! Micro-benchmarks for `eon-astro` (ephemeris and solar-term search).
//!
//! Run with: `cargo bench -p eon-astro`

use chrono::{TimeZone, Utc};
use eon_astro::AstroEngine;
use std::hint::black_box;
use std::time::Instant;

const BODIES: [i32; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 15];
const SEFLG_SPEED: i32 = 256;

fn bench<T>(name: &str, warmup: u32, iters: u32, mut f: impl FnMut() -> T) {
    for _ in 0..warmup {
        black_box(f());
    }
    let start = Instant::now();
    for _ in 0..iters {
        black_box(f());
    }
    let elapsed = start.elapsed();
    let ns_per_iter = elapsed.as_nanos() as f64 / iters as f64;
    let ops_per_s = 1e9 / ns_per_iter;
    println!(
        "{name:<32} {ns_per_iter:>10.1} ns/iter  ({:>8.3} us)  {ops_per_s:>12.0} ops/s",
        ns_per_iter / 1_000.0
    );
}

fn main() {
    println!("== eon-astro micro-bench ==");
    let engine = AstroEngine::new();
    let dt = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();

    bench("get_sun_longitude", 100, 10_000, || {
        engine.get_sun_longitude(black_box(dt))
    });
    bench("get_planet_full_13_lon_only", 50, 2_000, || {
        let mut out = [0.0f64; 13];
        for (slot, id) in out.iter_mut().zip(BODIES) {
            *slot = engine
                .get_planet_full(black_box(dt), id, 0)
                .map(|(l, _)| l)
                .unwrap_or(0.0);
        }
        out
    });
    bench("get_planet_full_13_with_speed", 50, 2_000, || {
        let mut out = [0.0f64; 13];
        for (slot, id) in out.iter_mut().zip(BODIES) {
            *slot = engine
                .get_planet_full(black_box(dt), id, SEFLG_SPEED)
                .map(|(l, _)| l)
                .unwrap_or(0.0);
        }
        out
    });
    bench("find_solar_term_time_lichun", 20, 2_000, || {
        engine.find_solar_term_time(black_box(dt), black_box(0))
    });
}
