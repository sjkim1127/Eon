//! Micro-benchmarks for `eon-vedic` (chart, dasha, ashtakavarga, yogas).
//!
//! Run with: `cargo bench -p eon-vedic`

use chrono::{TimeZone, Utc};
use eon_vedic::analysis::ashtakavarga::AshtakavargaEngine;
use eon_vedic::analysis::yogas::YogaEngine;
use eon_vedic::chart::VedicChartCalculator;
use eon_vedic::config::VedicYearType;
use eon_vedic::dasha::Vimshottari;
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
    println!("== eon-vedic micro-bench ==");
    let calc = VedicChartCalculator::new();
    let dt = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
    let chart = calc.calculate_at(dt, 37.5665, 126.9780, dt).unwrap();

    bench("vedic_chart_calculate_at", 10, 200, || {
        calc.calculate_at(black_box(dt), 37.5665, 126.9780, dt)
    });
    bench("vimshottari_2_levels", 50, 5_000, || {
        Vimshottari::calculate(black_box(274.2), black_box(dt), 2, VedicYearType::Gregorian)
    });
    bench("ashtakavarga_sav", 50, 5_000, || {
        AshtakavargaEngine::calculate_sav(black_box(&chart))
    });
    bench("yogas_check", 50, 2_000, || {
        YogaEngine::check_yogas(black_box(&chart))
    });
}
