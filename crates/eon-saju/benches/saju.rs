//! Micro-benchmarks for `eon-saju` (pillars, report, major luck, compatibility).
//!
//! Run with: `cargo bench -p eon-saju`

use eon_core::Gender;
use eon_saju::analysis::compatibility::SajuCompatibilityAnalysis;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::report::SajuReport;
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
    println!("== eon-saju micro-bench ==");
    let input =
        SajuInput::new_solar_at(1990, 5, 15, 10, 30, 126.9780, 37.5665).with_gender(Gender::Male);
    let partner_in =
        SajuInput::new_solar_at(1992, 8, 20, 18, 45, 129.0756, 35.1796).with_gender(Gender::Female);
    let pillars = FourPillars::calculate(&input).unwrap();
    let partner = FourPillars::calculate(&partner_in).unwrap();

    bench("four_pillars_calculate", 50, 2_000, || {
        FourPillars::calculate(black_box(&input))
    });
    bench("four_pillars_calculate_eot", 50, 2_000, || {
        let eot_in = input.clone().with_equation_of_time(true);
        FourPillars::calculate(black_box(&eot_in))
    });
    bench("saju_report_new", 50, 2_000, || {
        SajuReport::new(black_box(pillars.clone()))
    });
    bench("major_luck", 50, 2_000, || {
        black_box(&pillars).major_luck(Gender::Male, 1990, 5, 15, 10, 30)
    });
    bench("saryeong", 50, 5_000, || black_box(&pillars).saryeong());
    bench("compatibility_analyze", 50, 5_000, || {
        SajuCompatibilityAnalysis::analyze(black_box(&pillars), black_box(&partner))
    });
}
