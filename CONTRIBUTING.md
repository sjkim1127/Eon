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

Changes that can alter results must also pass the cross-platform fixtures
(`cargo test --locked --release -p eon-bench --test fixtures`); see
AGENTS.md §4-4 before blessing new fixtures. Performance changes need
before/after numbers from `eon-bench` (AGENTS.md §4-3).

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
