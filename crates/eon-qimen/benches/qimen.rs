//! Micro-benchmarks for `eon-qimen` (ju selection, pan build, plate analysis).
//!
//! Run with: `cargo bench -p eon-qimen`

use chrono::{TimeZone, Utc};
use eon_qimen::analysis::insights::analyze_plate;
use eon_qimen::builder::ju::calculate_ju;
use eon_qimen::builder::pan::build_qimen_pan;
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem;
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
    println!("== eon-qimen micro-bench ==");
    let dt = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
    let year = GanZi::new(HeavenlyStem::Geng, EarthlyBranch::Wu);
    let month = GanZi::new(HeavenlyStem::Xin, EarthlyBranch::Si);
    let day = GanZi::new(HeavenlyStem::Geng, EarthlyBranch::Chen);
    let hour = GanZi::new(HeavenlyStem::Xin, EarthlyBranch::Si);
    let (is_yin_ju, ju_number) = calculate_ju(dt, day).unwrap();
    let pan = build_qimen_pan(dt, year, month, day, hour, is_yin_ju, ju_number);

    bench("calculate_ju", 50, 5_000, || {
        calculate_ju(black_box(dt), black_box(day))
    });
    bench("build_qimen_pan", 100, 20_000, || {
        build_qimen_pan(black_box(dt), year, month, day, hour, is_yin_ju, ju_number)
    });
    bench("analyze_plate", 100, 20_000, || {
        analyze_plate(black_box(&pan))
    });
}
