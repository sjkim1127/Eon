//! Micro-benchmarks for `eon-numerology` (core calculation and compatibility).
//!
//! Run with: `cargo bench -p eon-numerology`

use eon_numerology::{calculate_numerology, compare_numerology};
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
    println!("== eon-numerology micro-bench ==");
    let a = calculate_numerology(1990, 5, 15, Some("Sujin Kim"), 2026);
    let b = calculate_numerology(1992, 8, 20, Some("Minho Park"), 2026);

    bench("calculate_numerology", 200, 50_000, || {
        calculate_numerology(
            black_box(1990),
            black_box(5),
            black_box(15),
            black_box(Some("Sujin Kim")),
            black_box(2026),
        )
    });
    bench("calculate_numerology_no_name", 200, 50_000, || {
        calculate_numerology(
            black_box(1990),
            black_box(5),
            black_box(15),
            black_box(None),
            black_box(2026),
        )
    });
    bench("compare_numerology", 200, 50_000, || {
        compare_numerology(black_box(&a), black_box(&b))
    });
}
