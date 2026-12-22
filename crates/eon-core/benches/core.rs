//! Micro-benchmarks for `eon-core` primitives (city lookup, timezone, EoT, TST).
//!
//! Run with: `cargo bench -p eon-core`

use chrono::NaiveDate;
use eon_core::{
    equation_of_time_minutes, resolve_city, timezone_for_coordinates, BirthInfo, Location,
};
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
    println!("== eon-core micro-bench ==");
    let dt = NaiveDate::from_ymd_opt(2026, 11, 3)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let birth = BirthInfo::solar(1990, 5, 15, 10, 30)
        .with_korea_timezone()
        .with_location(Location::seoul())
        .with_true_solar_time(true)
        .with_equation_of_time(true);

    bench("resolve_city (Seoul)", 100, 10_000, || {
        resolve_city(black_box("Seoul"))
    });
    bench("resolve_city (목포)", 100, 10_000, || {
        resolve_city(black_box("목포"))
    });
    bench("timezone_for_coordinates", 5, 200, || {
        timezone_for_coordinates(black_box(48.8566), black_box(2.3522))
    });
    bench("equation_of_time_minutes", 1000, 100_000, || {
        equation_of_time_minutes(black_box(dt))
    });
    bench("birth_corrected_datetime_eot", 1000, 50_000, || {
        black_box(&birth).corrected_datetime()
    });
}
