//! Micro-benchmarks for `eon-western` (compact natal geometry and full chart).
//!
//! Run with: `cargo bench -p eon-western`

use chrono::{TimeZone, Utc};
use eon_western::{calculate_natal_geometry, calculate_western};
use std::hint::black_box;
use std::time::Instant;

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
    println!("== eon-western micro-bench ==");
    let dt = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();

    bench("natal_geometry_no_speed", 50, 2_000, || {
        calculate_natal_geometry(black_box(dt), 37.5665, 126.9780, 'P', false)
    });
    bench("natal_geometry_with_speed", 50, 2_000, || {
        calculate_natal_geometry(black_box(dt), 37.5665, 126.9780, 'P', true)
    });
    bench("calculate_western_placidus", 20, 500, || {
        calculate_western(black_box(dt), 37.5665, 126.9780, 'P')
    });
}
