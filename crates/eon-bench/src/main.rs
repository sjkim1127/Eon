//! `eon-bench`: runs the embedded-engine benchmark suite and writes a JSON report.
//!
//! ```text
//! cargo run --locked --release -p eon-bench -- [options]
//!
//!   --quick               small generated sets and one warm pass (smoke run)
//!   --threads 1,8         worker counts to run (default: 1 and all logical CPUs)
//!   --workloads a,b       subset of: saju ephem_longitude ephem_full western vedic_chart vedic_dasha
//!   --sets a,b            subset of: modern ancient boundary same_instant
//!   --warm-passes N       timed passes after the cold pass (default 5)
//!   --out FILE            write the JSON report to FILE (default: stdout)
//!   --dump DIR            write each result's canonical text to DIR/<workload>-<set>.txt
//!   --in-process          run every case in this process (cold numbers are then not cold)
//!   --note TEXT           free-form note stored in the report (e.g. how a baseline was built)
//! ```
//!
//! Each case normally runs in a fresh child process so its first pass is a real
//! cold start: empty solar-term table, empty per-thread ephemeris frames and
//! uninitialised lazy tables.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use eon_bench::corpus::InputSet;
use eon_bench::workloads::Workload;
use eon_bench::{environment, run_case, CaseOptions, CountingAllocator, SCHEMA_VERSION};
use serde_json::{json, Value};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

struct Options {
    quick: bool,
    threads: Vec<usize>,
    workloads: Vec<Workload>,
    sets: Vec<InputSet>,
    warm_passes: usize,
    out: Option<PathBuf>,
    dump: Option<PathBuf>,
    in_process: bool,
    note: Option<String>,
    case: Option<(Workload, InputSet, usize)>,
}

fn list<T>(value: &str, parse: impl Fn(&str) -> Option<T>, what: &str) -> Result<Vec<T>, String> {
    value
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| parse(s).ok_or_else(|| format!("unknown {what}: {s}")))
        .collect()
}

fn parse_args() -> Result<Options, String> {
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut opts = Options {
        quick: false,
        threads: if cpus > 1 { vec![1, cpus] } else { vec![1] },
        workloads: Workload::ALL.to_vec(),
        sets: InputSet::ALL.to_vec(),
        warm_passes: 5,
        out: None,
        dump: None,
        in_process: false,
        note: None,
        case: None,
    };
    let mut args = std::env::args().skip(1);
    let value = |args: &mut dyn Iterator<Item = String>, flag: &str| {
        args.next().ok_or_else(|| format!("{flag} needs a value"))
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => opts.quick = true,
            "--in-process" => opts.in_process = true,
            "--threads" => {
                opts.threads = list(&value(&mut args, "--threads")?, |s| s.parse().ok().filter(|&n| n > 0), "thread count")?
            }
            "--workloads" => opts.workloads = list(&value(&mut args, "--workloads")?, Workload::parse, "workload")?,
            "--sets" => opts.sets = list(&value(&mut args, "--sets")?, InputSet::parse, "set")?,
            "--warm-passes" => {
                opts.warm_passes = value(&mut args, "--warm-passes")?
                    .parse()
                    .map_err(|_| "--warm-passes needs a number".to_string())?
            }
            "--out" => opts.out = Some(value(&mut args, "--out")?.into()),
            "--dump" => opts.dump = Some(value(&mut args, "--dump")?.into()),
            "--note" => opts.note = Some(value(&mut args, "--note")?),
            "--case" => {
                let w = value(&mut args, "--case")?;
                let s = value(&mut args, "--case")?;
                let t = value(&mut args, "--case")?;
                opts.case = Some((
                    Workload::parse(&w).ok_or_else(|| format!("unknown workload: {w}"))?,
                    InputSet::parse(&s).ok_or_else(|| format!("unknown set: {s}"))?,
                    t.parse().map_err(|_| format!("bad thread count: {t}"))?,
                ));
            }
            "-h" | "--help" => {
                return Err("usage: eon-bench [--quick] [--threads 1,8] [--workloads a,b] [--sets a,b] \
                            [--warm-passes N] [--out FILE] [--dump DIR] [--in-process] [--note TEXT]"
                    .to_string())
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    if opts.quick {
        opts.warm_passes = opts.warm_passes.min(1);
    }
    opts.threads.dedup();
    Ok(opts)
}

/// Runs one case here and returns its JSON (used directly and by `--case`).
fn case_here(
    opts: &Options,
    workload: Workload,
    set: InputSet,
    threads: usize,
) -> Result<Value, String> {
    let result = run_case(&CaseOptions {
        workload,
        set,
        threads,
        warm_passes: opts.warm_passes,
        quick: opts.quick,
        count_allocations: true,
    })?;
    if let (Some(dir), 1) = (&opts.dump, threads) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut text = String::new();
        for (i, c) in result.canonical.iter().enumerate() {
            text.push_str(&format!("{i}\t{}\t{}\n", c.discrete, c.float));
        }
        let path = dir.join(format!("{}-{}.txt", workload.name(), set.name()));
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(result.json)
}

/// Runs one case in a fresh child process.
fn case_in_child(
    opts: &Options,
    workload: Workload,
    set: InputSet,
    threads: usize,
) -> Result<Value, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    cmd.args(["--case", workload.name(), set.name(), &threads.to_string()])
        .args(["--warm-passes", &opts.warm_passes.to_string()]);
    if opts.quick {
        cmd.arg("--quick");
    }
    if let Some(dir) = &opts.dump {
        cmd.arg("--dump").arg(dir);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("child output: {e}"))
}

fn print_row(case: &Value) {
    let f = |path: &[&str]| -> String {
        let mut v = case;
        for key in path {
            v = &v[*key];
        }
        match v {
            Value::Null => "-".to_string(),
            Value::String(s) => s.clone(),
            other => other.to_string(),
        }
    };
    eprintln!(
        "{:<16} {:<13} {:>3}  {:>10} {:>10} {:>10} {:>12} {:>8}  {}",
        f(&["workload"]),
        f(&["set"]),
        f(&["threads"]),
        f(&["cold", "latency_us", "p50"]),
        f(&["warm", "latency_us", "p50"]),
        f(&["warm", "latency_us", "p99"]),
        f(&["warm", "best_pass_throughput_per_s"]),
        f(&["allocations", "per_call"]),
        f(&["checksum", "discrete"]),
    );
}

fn run() -> Result<bool, String> {
    let opts = parse_args()?;

    if let Some((workload, set, threads)) = opts.case {
        let json = case_here(&opts, workload, set, threads)?;
        println!("{json}");
        return Ok(true);
    }

    eprintln!(
        "{:<16} {:<13} {:>3}  {:>10} {:>10} {:>10} {:>12} {:>8}  discrete checksum",
        "workload", "set", "thr", "cold p50µs", "warm p50µs", "warm p99µs", "calls/s", "allocs"
    );
    let mut cases = Vec::new();
    let mut by_input: BTreeMap<(String, String), Vec<(usize, Value)>> = BTreeMap::new();
    for &workload in &opts.workloads {
        for &set in &opts.sets {
            for &threads in &opts.threads {
                let case = if opts.in_process {
                    case_here(&opts, workload, set, threads)?
                } else {
                    case_in_child(&opts, workload, set, threads)?
                };
                print_row(&case);
                by_input
                    .entry((workload.name().to_string(), set.name().to_string()))
                    .or_default()
                    .push((threads, case["checksum"].clone()));
                cases.push(case);
            }
        }
    }

    // The same inputs must give the same answers whatever the thread count.
    let mut consistent = true;
    let consistency: Vec<Value> = by_input
        .into_iter()
        .map(|((workload, set), runs)| {
            let same = runs.windows(2).all(|w| w[0].1 == w[1].1);
            consistent &= same;
            if !same {
                eprintln!("checksum mismatch across thread counts: {workload} / {set}: {runs:?}");
            }
            json!({ "workload": workload, "set": set, "consistent_across_threads": same })
        })
        .collect();

    let report = json!({
        "schema": SCHEMA_VERSION,
        "generated_by": "eon-bench",
        "generated_at": chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "environment": environment(),
        "note": opts.note,
        "options": {
            "quick": opts.quick,
            "warm_passes": opts.warm_passes,
            "threads": opts.threads,
            "isolated_processes": !opts.in_process,
        },
        "cases": cases,
        "consistency": consistency,
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    match &opts.out {
        Some(path) => {
            std::fs::write(path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))?
        }
        None => println!("{text}"),
    }
    Ok(consistent)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("eon-bench: {message}");
            ExitCode::FAILURE
        }
    }
}
