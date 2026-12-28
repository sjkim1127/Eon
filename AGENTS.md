# AGENTS.md — AI Agent Guide for the Eon Repository

This guide instructs AI agents (Antigravity, Cursor, GitHub Copilot, Claude Code, etc.) on how to accurately understand, safely modify, and effectively contribute to the Eon repository.

---

## 1. Project Overview

Eon is a next-generation multi-dimensional destiny intelligence and metaphysical calculation platform that reverse-engineers ancient and modern systems engineering traditions:
- **Saju (Four Pillars of Destiny / BaZi)**
- **Vedic Astrology (Jyotish)**
- **Western Astrology (Tropical / Placidus & Whole Sign)**
- **Zi Wei Dou Shu (Purple Star Astrology)**
- **QiMen DunJia (Eight Gates & Nine Palaces)**
- **Pythagorean Numerology**

All legacy web UI frontend code (Dioxus/React) has been decommissioned. Eon is now a **100% Native Rust CLI & Model Context Protocol (MCP) server (`crates/eon-cli`)** engineered specifically for direct invocation, interpretation, and synthesis by LLMs and autonomous AI agents.

- **Primary Binary (CLI & MCP)**: `eon` (`crates/eon-cli`)
- **Core Domain Façade & Contract**: `crates/eon-service` (Single Source of Truth / SSOT for all engine DTOs and calculations)
- **6 Domain Analysis Engines**:
  1. Four Pillars of Destiny (`eon-saju`)
  2. Vedic Astrology (`eon-vedic`)
  3. Western Astrology (`eon-western`)
  4. Zi Wei Dou Shu (`eon-zwds`)
  5. QiMen DunJia (`eon-qimen`)
  6. Pythagorean Numerology (`eon-numerology`)

- **Casting engines outside the synthesis**: Da Liu Ren (`eon-liuren`), I Ching (`eon-iching`)

---

## 2. Directory Map

```text
Eon/
├── Cargo.toml                   # Workspace manifest
├── Cargo.lock
├── README.md                    # Overview; translated in README.{ko,zh-CN,ja}.md
├── AGENTS.md                    # AI agent instructions (this document)
├── CHANGELOG.md                 # Release history; add user-visible changes under [Unreleased]
├── CONTRIBUTING.md              # Workflow, quality gates, test layout, commit style
├── SECURITY.md                  # Vulnerability reporting
├── rust-toolchain.toml          # Pinned development/CI toolchain (MSRV is `rust-version` in Cargo.toml)
├── deny.toml                    # cargo-deny policy: permissive licenses, crates.io only, advisories
├── crates/
│   ├── eon-cli/                 # Native CLI, LLM Prompt Generator, and JSON-RPC 2.0 MCP server
│   │   ├── src/
│   │   │   ├── commands/        # analyze, prompt, mcp, saju, vedic, western, zwds, hd, qimen, etc.
│   │   │   ├── format/          # agent (LLM prompt markdown), json, markdown, text formatters
│   │   │   └── main.rs          # Clap entrypoint
│   │   └── Cargo.toml
│   ├── eon-core/                # Shared primitives (HeavenlyStem, EarthlyBranch, BirthInfo)
│   ├── eon-data/                # Manseryuk calendar binary data, cache and Korean/Chinese lunar rules
│   ├── eon-tz/                  # IANA time zones: vendored chrono-tz runtime and tzdata (tz/, scripts/update_tzdata.sh)
│   ├── eon-astro/               # Pure-Rust VSOP87 / ELP2000 ephemeris (xalen-ephem)
│   ├── eon-saju/                # Four Pillars engine (Pillars, Shinsal, Gyeokguk, Yongshin, Daewun)
│   ├── eon-vedic/               # Vedic engine (Shadbala, Ashtakavarga, Dasha, Yogas)
│   ├── eon-western/             # Western astrology (Planets, Houses, Aspects, Patterns)
│   ├── eon-zwds/                # Zi Wei Dou Shu (12 Palaces, 14 Major Stars, SiHua, Destiny Patterns)
│   ├── eon-qimen/               # QiMen DunJia (9 Palaces, 8 Doors, 9 Stars, 8 Deities)
│   ├── eon-liuren/              # Da Liu Ren (天地盤, 四課, 三傳 by 九宗門, 天將, 神煞, 課體)
│   ├── eon-numerology/          # Pythagorean Numerology (Life Path, Expression, Soul Urge, Pinnacles)
│   ├── eon-iching/              # I Ching casting, derived hexagrams, 梅花易數, 六爻, 周易 and Legge texts
│   ├── eon-service/             # Unified façade and DTO contract boundary (SSOT)
│   │   ├── src/dto.rs           # AnalysisInput and engine output structures
│   │   └── src/facade.rs        # analyze_saju, analyze_all_synthesized, etc.
│   └── eon-bench/               # Unpublished in-process benchmark suite with correctness checksums
│
├── .github/workflows/           # CI/CD (formatting, clippy, tests, MSRV, fixtures, cargo-deny, release)
├── scripts/                     # Release packaging and version synchronization scripts
└── docs/                        # CLI, MCP and library reference; domain and calculation documents
```

---

## 3. Core Architectural Principles

### 3-1. Input Construction via `new()` Constructors
Always construct engine inputs using the explicit constructor functions provided in `eon_service::dto`. Avoid direct struct literal initialization where constructors exist:

```rust
let input = AnalysisInput::new(
    birth.year,
    birth.month,
    birth.day,
    birth.hour,
    birth.minute,
    birth.timezone,
    birth.lat,
    birth.lon,
    birth.gender,
);
```

### 3-2. AI Agent Optimized Formats
The CLI natively supports high-density outputs tailored for LLM reasoning and agent tool pipelines:
- `--format agent` (or `eon prompt`): High-density markdown context ready for injection into an LLM's system or user prompt (`analyze` only; `text` is an alias).
- `--format json`: Fully typed, structured JSON serialization of engine DTOs.
- `--format markdown`: Clean human-readable report with formatted tables and bullet points (`analyze` only).
- `--format text`: Compact summary for single-engine commands (`saju`, `vedic`, ...); `agent` and `markdown` are accepted there as aliases.

### 3-3. Model Context Protocol (MCP) Standard
The `eon mcp` command runs an MCP server over stdio using JSON-RPC 2.0. Any MCP-compatible host (Claude Desktop, Cursor, Antigravity, etc.) can discover and call `eon_analyze` (all-engine synthesis) and the per-engine tools (`eon_saju`, `eon_vedic`, `eon_western`, `eon_zwds`, `eon_qimen`, `eon_liuren`, `eon_numerology`, `eon_iching`, `eon_saju_luck`, `eon_compatibility`, `eon_rise_set`, `eon_panchanga`, `eon_almanac`, `eon_select_dates`, `eon_kp_horary`, `eon_saju_search`, `eon_zwds_search`, `eon_city_search`, `eon_calendar`) and the I Ching casting tools (`eon_cast`, `eon_hexagram`) directly as native agent tools. Each tool wraps the matching CLI command's `execute` function (`crates/eon-cli/src/commands/mcp_tools.rs`), so a new CLI option should be added to the MCP tool as well. The server speaks the `initialize` revisions 2024-11-05 to 2025-11-25 and the stateless revision 2026-07-28, chosen request by request (`mcp_protocol.rs`). Every tool declares a title, read-only annotations and an `outputSchema`: a new tool passes its title and the schema of its JSON result (`data`) to `tool()`, requires only keys that are always serialized, and gets a variant in `tests/mcp_protocol/structured_output.rs`. A tool that writes or fetches anything must not carry these annotations.

### 3-4. Ephemeris Dependency Pins
`xalen-ephem`, `xalen-coords`, `xalen-time` and `vsop87` are pinned to exact versions in the workspace `Cargo.toml`. `crates/eon-astro/src/vsop87a.rs` (backed by `crates/eon-astro/data/vsop87a.bin`, verified by `python3 scripts/extract_vsop87a.py --check`), `crates/eon-astro/src/cheb.rs` (modern 1900–2100 band-split Chebyshev + minimal residuals in `crates/eon-astro/data/cheb_modern.bin`, verified by `cargo run --release -p eon-astro --example gen_cheb_modern -- --check`), `crates/eon-astro/src/lunar.rs`, `crates/eon-astro/src/nutation.rs`, and `crates/eon-astro/src/frame.rs` re-run xalen's apparent-place pipeline with single-pass evaluation, vectorized trigonometric kernels, and lazy shared per-epoch frames for speed. `frame_tests` (`shared_frame_matches_the_provider_within_tolerance` and `positions_with_and_without_speed_are_bit_identical`) verify that every frame body agrees with xalen within `< 1e-9°` and stays bit-identical across speed flags. To bump these crates, regenerate/verify `vsop87a.bin` and `cheb_modern.bin` if needed, update them together, and run that test in release mode (`cargo test -p eon-astro --release frame_tests`). If it fails, fix the astro modules before you merge.

`crates/eon-astro/data/pluto_de441.bin` (read by `crates/eon-astro/src/pluto_long.rs`) holds Pluto outside the Meeus series' 1885–2099 window. It is fitted to JPL DE441 and does not depend on the xalen crates; `python3 scripts/gen_pluto_chebyshev.py --kernels <dir> --out crates/eon-astro/data/pluto_de441.bin --check` reproduces it (numpy and jplephem 2.24; `--fetch <dir>` downloads about 75 MB of kernel excerpts from NAIF first). The committed file is the reference: do not run the check in CI.

---

## 4. Build, Verification & Testing Guide

### 4-1. Local Installation and Execution
```bash
# Build and install the eon binary locally
cargo install --path crates/eon-cli

# Run development build directly
cargo run --bin eon -- --help
cargo run --bin eon -- analyze --birth "1990-05-15 10:30" --gender m
cargo run --bin eon -- prompt --birth "1990-05-15 10:30" --system
```

### 4-2. Workspace Quality Checks
Before submitting any changes, verify all quality gates:
```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo deny --locked check
python3 scripts/sync_release_version.py --check
```
For a faster loop, `cargo nextest run --locked --workspace` plus `cargo test --locked --workspace --doc` covers the same tests as `cargo test` (CI uses this pair). Do not use Rust features newer than the MSRV (`rust-version` in the root `Cargo.toml`, checked by the `msrv` CI job). Integration tests are grouped by kind as `tests/<kind>/main.rs` binaries with one module per topic; add a module to an existing group instead of a new top-level test file. Everything in the repository is written in English (see CONTRIBUTING.md); localized API output such as the `*_ko` fields is data.

### 4-3. Performance Changes
A change made for speed must come with before/after numbers from the benchmark suite, run on the same machine, and its discrete checksums must not change unless the change is meant to alter results (say so in the PR):
```bash
cargo run --locked --release -p eon-bench -- --out after.json
scripts/bench_at_ref.sh main before.json
```
See `crates/eon-bench/README.md`. Never add timing assertions to tests or CI; shared runners are too noisy.

### 4-4. Cross-Platform Fixtures
`cargo test --release -p eon-bench --test fixtures` compares every engine's results with `crates/eon-bench/fixtures/eon-fixtures.jsonl` (CI runs it on Linux, macOS and Windows without fat LTO; the release workflow runs it with the shipping profile). Never regenerate the fixtures to make a failure go away: a change in results must be intended, explained in a new `crates/eon-bench/fixtures/CHANGELOG.md` entry (including whether it can alter downstream replays), and blessed with `EON_BLESS_FIXTURES=<entry-id>`.

---

## 5. Strict Prohibitions for AI Agents

1. **Never Revert to Web or GUI Stacks**: Do NOT re-introduce Dioxus, React, Tauri, Wasm web bundles, `package.json`, `app/`, `dx.toml`, or npm dependencies. Eon is strictly a native CLI and agent tool.
2. **Never Add Unsanctioned Heavy Runtimes**: Keep the codebase 100% pure Rust (utilizing `xalen-ephem` in-memory analytical ephemeris). Do not add AGPL/GPL dependencies such as `swisseph-rs`; the workspace is MIT. Do not introduce extraneous C/C++ runtimes or heavy unvetted dynamic libraries.
3. **Preserve Deterministic Calculation Purity**: All metaphysical calculations must remain completely pure and deterministic. Given identical birth input parameters, every engine must consistently return identical results.
