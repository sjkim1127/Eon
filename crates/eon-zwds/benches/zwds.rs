//! Micro-benchmarks for `eon-zwds` (Zi Wei Dou Shu chart and annual palace).
//!
//! Run with: `cargo bench -p eon-zwds`

use eon_core::{BirthInfo, Gender, Location};
use eon_zwds::annual::calculate_liunian;
use eon_zwds::chart::build_chart;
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
    println!("== eon-zwds micro-bench ==");
    let birth = BirthInfo::solar(1990, 5, 15, 10, 30)
        .with_korea_timezone()
        .with_location(Location::seoul())
        .with_gender(Gender::Male);

    bench("build_chart", 50, 2_000, || build_chart(black_box(&birth)));
    bench("calculate_liunian", 1000, 100_000, || {
        calculate_liunian(black_box(2026))
    });
}
