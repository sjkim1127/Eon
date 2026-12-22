//! Micro-benchmarks for `eon-data` (manseryuk day GanZi and lunar conversions).
//!
//! Run with: `cargo bench -p eon-data`

use chrono::NaiveDate;
use eon_data::manseryuk::get_day_ganzi_index;
use eon_data::LunarCalendar;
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
    println!("== eon-data micro-bench ==");
    let date = NaiveDate::from_ymd_opt(2024, 5, 15).unwrap();
    // Warm up the lazy cache once outside timed loops.
    let _ = LunarCalendar::from_solar(date);

    bench("get_day_ganzi_index", 1000, 200_000, || {
        get_day_ganzi_index(black_box(date))
    });
    bench("lunar_from_solar", 200, 50_000, || {
        LunarCalendar::from_solar(black_box(date))
    });
    bench("lunar_to_solar", 200, 20_000, || {
        LunarCalendar::to_solar(
            black_box(2024),
            black_box(4),
            black_box(8),
            black_box(false),
        )
    });
    bench("lunar_to_solar_leap", 200, 20_000, || {
        LunarCalendar::to_solar(
            black_box(2023),
            black_box(2),
            black_box(15),
            black_box(true),
        )
    });
}
