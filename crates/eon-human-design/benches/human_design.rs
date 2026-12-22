//! Micro-benchmarks for `eon-human-design` (full chart and gate/line mapping).
//!
//! Run with: `cargo bench -p eon-human-design`

use chrono::{TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_human_design::{calculate_human_design, degree_to_gate_line};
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
    println!("== eon-human-design micro-bench ==");
    let engine = AstroEngine::new();
    let dt = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();

    bench("calculate_human_design", 20, 500, || {
        calculate_human_design(black_box(&engine), black_box(dt))
    });
    bench("degree_to_gate_line", 1000, 200_000, || {
        degree_to_gate_line(black_box(54.321))
    });
}
