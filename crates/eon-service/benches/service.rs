//! Micro-benchmarks for `eon-service` facade calls.
//!
//! Run with: `cargo bench -p eon-service`

use chrono::{TimeZone, Utc};
use eon_service::dto::{AnalysisInput, SajuAnalysisInput};
use eon_service::facade;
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
    println!("== eon-service micro-bench ==");
    let input = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.9780);
    let saju_in = SajuAnalysisInput::new(input.clone(), true, false, None);
    let eval = Utc.with_ymd_and_hms(2026, 6, 1, 0, 0, 0).unwrap();

    bench("analyze_saju", 20, 500, || {
        facade::analyze_saju(black_box(saju_in.clone()))
    });
    bench("analyze_all_synthesized_at", 5, 50, || {
        facade::analyze_all_synthesized_at(
            black_box(input.clone()),
            true,
            Some("John Smith".to_string()),
            eval,
        )
    });
}
