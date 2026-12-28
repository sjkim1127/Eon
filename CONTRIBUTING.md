# Contributing to Eon

Thanks for helping. This file covers the workflow; the architecture,
domain rules and prohibitions are in [AGENTS.md](AGENTS.md), which applies to
human contributors as well as AI agents.

## Language

Everything in the repository is written in English: code, comments,
documentation, error messages, CLI output, commit messages, pull requests
and issues. Localized output that is part of the API (the `*_ko` fields,
Korean city names) is data, not prose, and stays as it is.

## Toolchain

`rust-toolchain.toml` pins the compiler used for development and CI; rustup
installs it automatically. The minimum supported Rust version is the
workspace `rust-version` in `Cargo.toml` (1.88), checked by the `msrv` CI
job. Do not use language or library features newer than the MSRV.

## Quality gates

Every pull request must pass:

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo deny --locked check                      # licenses, sources, advisories
python3 scripts/sync_release_version.py --check
```

[cargo-nextest](https://nexte.st) runs the tests in parallel and takes about
half as long as `cargo test`. It skips doctests, so run both commands:

```bash
cargo nextest run --locked --workspace
cargo test --locked --workspace --doc
```

The ephemeris crates are built with optimizations in dev and test builds too
(see `Cargo.toml`), because unoptimized they dominate the test time.

Changes that can alter results must also pass the cross-platform fixtures
(`cargo test --locked --release -p eon-bench --test fixtures`); see
AGENTS.md §4-4 before blessing new fixtures. Performance changes need
before/after numbers from `eon-bench` (AGENTS.md §4-3).

## Time zone data

`crates/eon-tz/tz` holds the IANA files of one tzdata release in rearguard form;
do not edit them by hand. Before a release, check for a newer release at
<https://www.iana.org/time-zones>. To move to it:

1. Read the `ziguard.awk` of the new archive: the script runs it on the data.
2. `scripts/update_tzdata.sh <version> <sha256>` (needs network access).
3. Update the version test in `crates/eon-tz`, `docs/CLI.md`, `docs/LIBRARY.md`, the notices and the
   CHANGELOG (list the zones whose results change).

`scripts/update_tzdata.sh --check <version> <sha256>` verifies that the vendored
files match the release. The current one is 2026f,
`01b4a91cec5167ed48c11e8ab78f2048cead78ce94b0cafcad0ae8c5a3044d3d`.

## Tests

- Unit tests live next to the code in `#[cfg(test)] mod tests`.
- Integration tests are grouped by kind, one binary each:
  `tests/<kind>/main.rs` with one module per topic (for example
  `crates/eon-vedic/tests/differential/`). Add a module to an existing group
  rather than a new top-level test file; shared helpers live in
  `tests/common/mod.rs`.
- Every fixed defect gets a regression test that fails without the fix.
- Tests must be deterministic: no wall clock, no system time zone, fixed
  inputs.

## Commits and pull requests

- Use [Conventional Commits](https://www.conventionalcommits.org):
  `feat(saju): ...`, `fix(astro): ...`, `perf: ...`, `docs: ...`.
  A breaking change gets `!` (`feat(astro)!: ...`).
- Add user-visible changes to the `[Unreleased]` section of
  [CHANGELOG.md](CHANGELOG.md).
- Keep one logical change per pull request.

## Dependencies

New dependencies must be pure Rust and permissively licensed (no GPL or
AGPL); `cargo deny check` enforces the license list in `deny.toml`. Declare
shared versions once in `[workspace.dependencies]` and use
`dep.workspace = true` in member crates.

## Security

Report vulnerabilities privately; see [SECURITY.md](SECURITY.md).
