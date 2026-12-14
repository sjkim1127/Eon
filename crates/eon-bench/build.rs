//! Records the toolchain and build profile so every result file says how it was built.

use std::process::Command;

fn main() {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let version = Command::new(rustc)
        .arg("-V")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .unwrap_or_default();
    let env = |key: &str| std::env::var(key).unwrap_or_default();

    println!("cargo:rustc-env=EON_BENCH_RUSTC={}", version.trim());
    println!("cargo:rustc-env=EON_BENCH_TARGET={}", env("TARGET"));
    println!("cargo:rustc-env=EON_BENCH_PROFILE={}", env("PROFILE"));
    println!("cargo:rustc-env=EON_BENCH_OPT_LEVEL={}", env("OPT_LEVEL"));
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTC");
}
