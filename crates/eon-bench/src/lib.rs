//! Reproducible in-process benchmarks for the embedded Eon engines (issue #65).
//!
//! The suite measures Eon the way a simulation embeds it: library calls in a
//! release build, no CLI, MCP or report serialization. Every case also produces
//! correctness checksums over the results, so a speed-up that changes an answer
//! is visible in the same report. Timings are never asserted: they are recorded
//! for comparison on one machine, not gated on shared CI runners.
//!
//! See `crates/eon-bench/README.md` for the commands and the result format.

pub mod corpus;
pub mod fixtures;
pub mod workloads;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use corpus::{Birth, InputSet};
use serde_json::{json, Value};
use workloads::{Canonical, Context, Workload};

/// Version of the JSON result layout; bump it when fields change meaning.
pub const SCHEMA_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// Allocation counting
// ---------------------------------------------------------------------------

static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static ALLOCATED_BYTES: AtomicU64 = AtomicU64::new(0);

/// System allocator that counts allocations while [`count_allocations`] runs.
///
/// Counting is off by default and only switched on for a dedicated
/// single-threaded pass, so the timed passes pay one relaxed load per
/// allocation and nothing else.
pub struct CountingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator; the
// counters are plain atomics and never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
        }
        System.realloc(ptr, layout, new_size)
    }
}

/// Runs `f` with allocation counting on; returns (allocations, bytes).
/// Only meaningful when [`CountingAllocator`] is the global allocator.
fn count_allocations(f: impl FnOnce()) -> (u64, u64) {
    let (a0, b0) = (
        ALLOCATIONS.load(Ordering::Relaxed),
        ALLOCATED_BYTES.load(Ordering::Relaxed),
    );
    COUNTING.store(true, Ordering::SeqCst);
    f();
    COUNTING.store(false, Ordering::SeqCst);
    (
        ALLOCATIONS.load(Ordering::Relaxed) - a0,
        ALLOCATED_BYTES.load(Ordering::Relaxed) - b0,
    )
}

// ---------------------------------------------------------------------------
// Checksums
// ---------------------------------------------------------------------------

/// 64-bit FNV-1a: stable across platforms, builds and Rust versions
/// (unlike `std`'s `DefaultHasher`).
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checksums {
    pub discrete: u64,
    pub float: u64,
    pub failures: usize,
}

/// Folds per-item checksums in corpus order, so the result does not depend on
/// how the items were split across threads.
fn fold(items: &[(u64, u64, bool)]) -> Checksums {
    let mut discrete = Vec::with_capacity(items.len() * 8);
    let mut float = Vec::with_capacity(items.len() * 8);
    for (d, f, _) in items {
        discrete.extend_from_slice(&d.to_le_bytes());
        float.extend_from_slice(&f.to_le_bytes());
    }
    Checksums {
        discrete: fnv1a(&discrete),
        float: fnv1a(&float),
        failures: items.iter().filter(|(_, _, failed)| *failed).count(),
    }
}

fn item_checksums(c: &Canonical) -> (u64, u64, bool) {
    (
        fnv1a(c.discrete.as_bytes()),
        fnv1a(c.float.as_bytes()),
        c.failed,
    )
}

// ---------------------------------------------------------------------------
// Timing
// ---------------------------------------------------------------------------

/// One pass over the input set.
struct Pass {
    wall: Duration,
    /// Per-call latencies in corpus order.
    latencies: Vec<Duration>,
    items: Vec<(u64, u64, bool)>,
    canonical: Vec<Canonical>,
}

fn run_pass(workload: Workload, births: &[Birth], threads: usize, keep_text: bool) -> Pass {
    let threads = threads.clamp(1, births.len().max(1));
    let chunk = births.len().div_ceil(threads);
    let start = Instant::now();
    let parts: Vec<Vec<(Duration, Canonical)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = births
            .chunks(chunk.max(1))
            .map(|part| {
                scope.spawn(move || {
                    let ctx = Context::new();
                    let mut timed = Vec::with_capacity(part.len());
                    for birth in part {
                        let t0 = Instant::now();
                        let output = workload.compute(&ctx, birth);
                        let elapsed = t0.elapsed();
                        timed.push((elapsed, output));
                    }
                    // Canonicalise after the whole part is timed so the
                    // formatting work never sits between two timed calls.
                    timed
                        .into_iter()
                        .map(|(elapsed, output)| (elapsed, output.canonical()))
                        .collect()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("benchmark worker panicked"))
            .collect()
    });
    let wall = start.elapsed();

    let mut latencies = Vec::with_capacity(births.len());
    let mut items = Vec::with_capacity(births.len());
    let mut canonical = Vec::new();
    for (elapsed, text) in parts.into_iter().flatten() {
        latencies.push(elapsed);
        items.push(item_checksums(&text));
        if keep_text {
            canonical.push(text);
        }
    }
    Pass {
        wall,
        latencies,
        items,
        canonical,
    }
}

fn micros(d: Duration) -> f64 {
    (d.as_secs_f64() * 1e7).round() / 10.0
}

/// Latency distribution and throughput of a group of passes.
fn summary(passes: &[Pass]) -> Value {
    let mut all: Vec<Duration> = passes
        .iter()
        .flat_map(|p| p.latencies.iter().copied())
        .collect();
    all.sort_unstable();
    let calls = all.len();
    let pct = |q: f64| -> f64 {
        if all.is_empty() {
            return 0.0;
        }
        let rank = ((q * calls as f64).ceil() as usize).clamp(1, calls) - 1;
        micros(all[rank])
    };
    let total: Duration = all.iter().sum();
    let wall: Duration = passes.iter().map(|p| p.wall).sum();
    let best_wall = passes.iter().map(|p| p.wall).min().unwrap_or_default();
    let per_pass = passes.first().map_or(0, |p| p.latencies.len());
    json!({
        "passes": passes.len(),
        "calls": calls,
        "latency_us": {
            "mean": if calls == 0 { 0.0 } else { micros(total / calls as u32) },
            "p50": pct(0.50),
            "p90": pct(0.90),
            "p99": pct(0.99),
            "min": all.first().map_or(0.0, |d| micros(*d)),
            "max": all.last().map_or(0.0, |d| micros(*d)),
        },
        "wall_ms": (wall.as_secs_f64() * 1e4).round() / 10.0,
        "throughput_per_s": if wall.is_zero() { 0.0 } else { (calls as f64 / wall.as_secs_f64()).round() },
        "best_pass_throughput_per_s": if best_wall.is_zero() { 0.0 } else { (per_pass as f64 / best_wall.as_secs_f64()).round() },
    })
}

/// Options for one case.
#[derive(Debug, Clone)]
pub struct CaseOptions {
    pub workload: Workload,
    pub set: InputSet,
    pub threads: usize,
    pub warm_passes: usize,
    pub quick: bool,
    /// Count allocations in an extra untimed single-threaded pass.
    pub count_allocations: bool,
}

/// Result of one case: JSON for the report plus the canonical text of the
/// first pass (for `--dump`).
pub struct CaseResult {
    pub json: Value,
    pub checksums: Checksums,
    pub canonical: Vec<Canonical>,
}

/// Runs one case in the current process: a cold pass (the first calls this
/// process makes, so lazy tables and caches start empty when the process is
/// fresh), then `warm_passes` timed passes over the same inputs.
///
/// Every warm pass must reproduce the cold pass's checksums exactly; a
/// mismatch is returned as an error because it means a result depended on
/// cache state or thread scheduling.
pub fn run_case(opts: &CaseOptions) -> Result<CaseResult, String> {
    let births = opts.set.births(opts.quick);
    let first_call = {
        let ctx = Context::new();
        let t0 = Instant::now();
        let out = opts.workload.compute(&ctx, &births[0]);
        let elapsed = t0.elapsed();
        drop(out);
        elapsed
    };
    let cold = run_pass(opts.workload, &births, opts.threads, true);
    let checksums = fold(&cold.items);
    let canonical = cold.canonical;
    let min_margin = canonical.iter().filter_map(|c| c.margin).reduce(f64::min);
    let cold = Pass {
        canonical: Vec::new(),
        ..cold
    };

    let mut warm = Vec::with_capacity(opts.warm_passes);
    for pass in 0..opts.warm_passes {
        let p = run_pass(opts.workload, &births, opts.threads, false);
        let again = fold(&p.items);
        if again != checksums {
            return Err(format!(
                "{} / {}: warm pass {} checksums {:016x}/{:016x} differ from the cold pass {:016x}/{:016x}",
                opts.workload.name(),
                opts.set.name(),
                pass + 1,
                again.discrete,
                again.float,
                checksums.discrete,
                checksums.float
            ));
        }
        warm.push(p);
    }

    let allocations = if opts.count_allocations && opts.threads == 1 {
        let ctx = Context::new();
        let mut outputs = Vec::with_capacity(births.len());
        let (count, bytes) = count_allocations(|| {
            for birth in &births {
                outputs.push(opts.workload.compute(&ctx, birth));
            }
        });
        drop(outputs);
        json!({
            "per_call": (count as f64 / births.len() as f64 * 10.0).round() / 10.0,
            "bytes_per_call": (bytes as f64 / births.len() as f64).round(),
        })
    } else {
        Value::Null
    };

    let json = json!({
        "workload": opts.workload.name(),
        "set": opts.set.name(),
        "threads": opts.threads,
        "inputs": births.len(),
        "first_call_us": micros(first_call),
        "cold": summary(std::slice::from_ref(&cold)),
        "warm": summary(&warm),
        "allocations": allocations,
        "checksum": {
            "discrete": format!("{:016x}", checksums.discrete),
            "float": format!("{:016x}", checksums.float),
            "failures": checksums.failures,
            "min_boundary_margin": min_margin,
        },
    });
    Ok(CaseResult {
        json,
        checksums,
        canonical,
    })
}

// ---------------------------------------------------------------------------
// Environment
// ---------------------------------------------------------------------------

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn cpu_model() -> String {
    if cfg!(target_os = "macos") {
        if let Some(model) = command_output("sysctl", &["-n", "machdep.cpu.brand_string"]) {
            return model;
        }
    }
    if let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") {
        if let Some(line) = info.lines().find(|l| l.starts_with("model name")) {
            if let Some((_, model)) = line.split_once(':') {
                return model.trim().to_string();
            }
        }
    }
    std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".to_string())
}

/// Build, toolchain and hardware facts recorded with every report.
/// No host name, user name or path is included.
pub fn environment() -> Value {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let commit = command_output("git", &["-C", manifest, "rev-parse", "HEAD"]);
    let dirty = command_output(
        "git",
        &[
            "-C",
            manifest,
            "status",
            "--porcelain",
            "--untracked-files=no",
        ],
    )
    .is_some();
    json!({
        "eon_version": env!("CARGO_PKG_VERSION"),
        "git_commit": commit,
        "git_dirty": commit.is_some() && dirty,
        "rustc": env!("EON_BENCH_RUSTC"),
        "target": env!("EON_BENCH_TARGET"),
        "profile": env!("EON_BENCH_PROFILE"),
        "opt_level": env!("EON_BENCH_OPT_LEVEL"),
        "debug_assertions": cfg!(debug_assertions),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "cpu": cpu_model(),
        "logical_cpus": std::thread::available_parallelism().map_or(1, |n| n.get()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quick(workload: Workload, set: InputSet, threads: usize) -> Checksums {
        run_case(&CaseOptions {
            workload,
            set,
            threads,
            warm_passes: 1,
            quick: true,
            count_allocations: false,
        })
        .expect("case runs")
        .checksums
    }

    #[test]
    fn fnv1a_matches_the_reference_vectors() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn checksums_do_not_depend_on_thread_count() {
        for workload in [Workload::Saju, Workload::EphemFull, Workload::Western] {
            let one = quick(workload, InputSet::Boundary, 1);
            let many = quick(workload, InputSet::Boundary, 4);
            assert_eq!(one, many, "{}", workload.name());
            assert_eq!(
                one.failures,
                0,
                "{} failed on a boundary input",
                workload.name()
            );
        }
    }
}
