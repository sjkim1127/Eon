# eon-bench

In-process benchmark suite for the embedded Eon engines (issue #65). It
measures library calls the way a simulation such as ANANKE makes them: release
build, no CLI, MCP, report text or JSON serialization in the timed region. Every
case also checksums its results, so a speed-up that changes an answer shows up
in the same report.

The crate is not published (`publish = false`) and is not part of the release
version lockstep.

## Commands

```bash
# Full suite: every workload × input set, 1 thread and all logical CPUs.
cargo run --locked --release -p eon-bench -- --out result.json

# Smoke run (small sets, one warm pass) — what CI runs.
cargo run --locked --release -p eon-bench -- --quick --threads 1,2

# A subset.
cargo run --locked --release -p eon-bench -- --workloads western,saju --sets modern --threads 1

# The same harness against another revision (used for the committed baselines).
scripts/bench_at_ref.sh v2.2.0 crates/eon-bench/baselines/2.2.0-macos-aarch64-apple-m4-pro.json
```

A human-readable table goes to stderr; the JSON report goes to `--out` (or
stdout). `--dump DIR` also writes the canonical text of every result, one line
per input, for diffing two versions.

Close other heavy work (builds, tests, browsers) before measuring: parallel
compiles on the same machine move the numbers by tens of percent.

## Workloads

| name | timed call |
|---|---|
| `saju` | `FourPillars::calculate` + `major_luck` |
| `ephem_longitude` | `AstroEngine::get_planet_full(t, id, 0)` for 13 bodies (Sun, Moon, Mercury–Pluto, mean/true node, Chiron) |
| `ephem_full` | the same with `SEFLG_SPEED` (longitude and daily speed) |
| `western` | `eon_western::calculate_western(t, lat, lon, 'P')` |
| `vedic_chart` | `VedicChartCalculator::calculate` (full chart including analysis) |
| `vedic_dasha` | sidereal Moon (Lahiri) + two-level `Vimshottari::calculate` |

## Input sets

All inputs are fixed in `src/corpus.rs`; nothing reads the clock or the network.

| name | contents |
|---|---|
| `modern` | 384 births, 1900–2100, SplitMix64 with a fixed seed, 8 cities |
| `ancient` | 64 births, 3000 BCE – 1582 CE (proleptic Gregorian) |
| `boundary` | 20 hand-picked births: Ipchun 2024 ±1 min, Seoul rat-hour edge, year/century rollover, leap days (2000, 1900, 2024), Gregorian reform day, 2024 equinox ±1 min, solstices at 64°N and in the southern hemisphere, the −2999 range edge and the Chiron window edges |
| `same_instant` | one UTC instant (1990-05-15 01:30) seen from 32 coordinates |

`--quick` shrinks `modern`, `ancient` and `same_instant` to 48, 8 and 8 inputs;
`boundary` is always complete.

## What a case measures

Each (workload, set, threads) case runs in a **fresh child process**, so its
first pass starts with an empty solar-term table, empty per-thread ephemeris
frames and uninitialised lazy tables:

1. `first_call_us`: the very first call in the process.
2. `cold`: one pass over the set (each worker thread builds its own engine).
3. `warm`: `--warm-passes` (default 5) more passes over the same inputs.
4. `allocations` (single-thread cases only): one extra untimed pass with an
   allocation-counting global allocator; allocations and bytes per call.

Latency is per call (`Instant` around the call only; result formatting and
drops happen outside). Throughput is calls per wall-clock second over all
worker threads; `best_pass_throughput_per_s` is the fastest warm pass.

## Correctness checksums

After timing, each result is rendered as canonical text and hashed with 64-bit
FNV-1a; the per-input hashes are folded in input order.

- `discrete`: signs, houses, nakshatras/padas, navamsa, pillars, luck
  direction and start age, Major Luck cycles, aspect kinds, retrograde flags
  and day/night, dasha and sub-dasha lords.
- `float`: the discrete text plus every longitude, speed and cusp rounded to
  1e-6°, and the instants derived from continuous values (Major Luck start,
  dasha starts). Those instants are not in `discrete` because a last-bit change
  in a longitude can move them by a second.

`min_boundary_margin` is the smallest distance, over the set, from a value that
decides a discrete answer to the edge where it would flip (sign, 3°20′
pada/navamsa, house cusp, zero speed), in that value's unit. A tiny margin
means a discrete answer that another platform's last-bit rounding could flip.

A run fails (non-zero exit) if a warm pass does not reproduce its cold pass's
checksums, or if the checksums differ between thread counts. `failures` counts
inputs for which the engine returned an error (expected to be 0).

Only the discrete checksum is meant for comparing machines: a value lying on a
1e-6° rounding edge can print differently on another CPU. Cross-platform
fixtures are tracked separately (issue #71).

## Baselines

`baselines/` keeps full-suite reports, named
`<eon version>-<os>-<arch>-<cpu>.json`. Each records the Eon version and commit,
rustc, target, profile, CPU and logical CPU count, and (for older versions) a
`note` saying which harness commit measured it. Compare numbers only between
reports from the same machine; compare discrete checksums anywhere.

ANANKE's own `AnankeBench` measures the game's workloads and is kept separate.

## Cross-platform fixtures

`fixtures/eon-fixtures.jsonl` holds the canonical result of every workload for
every input of the `--quick` corpus (504 records): the discrete text, the raw
floats (degrees, degrees/day), the derived instants (Unix seconds) and the
boundary margin. The first line names the Eon version, the platform that
generated it and the tolerances.

```bash
cargo test --locked --release -p eon-bench --test fixtures
```

recomputes everything, compares, and writes
`target/tmp/eon-fixture-report.json`. Each record is classified:

| outcome | meaning | fails |
|---|---|---|
| `exact` | discrete text equal, every float bit-identical | no |
| `within_tolerance` | discrete equal, floats within 1e-9° and instants within 1 s | no |
| `boundary_flip` | discrete differs, but a deciding value was within 1e-6 of its flip edge | no (listed in the report) |
| `float_drift` | discrete equal, a float beyond tolerance | yes |
| `discrete_mismatch` | discrete differs away from any edge | yes |
| `missing` / `extra` | the corpus changed shape | yes |

A second test evaluates the corpus in reverse order on three threads and
requires bit-identical results.

CI runs the comparison on Linux x86_64 and aarch64, macOS (Apple silicon) and
Windows x86_64 and uploads each report. It also runs `cargo check` of the
library crates for `aarch64-linux-android`, `aarch64-apple-ios`, `wasm32-wasip1`
and `wasm32-unknown-unknown`. For `wasm32-unknown-unknown`, `eon-saju` must be
built with `default-features = false`: its default `parallel` feature uses
`rand`, whose `getrandom` backend does not support that target. The CLI is not
checked for embedded targets.

### What is and is not promised

- **Discrete answers** (pillars, signs, houses, nakshatras, aspects, dasha
  lords) are expected to be identical on every platform for the same Eon
  version, except for values that sit within 1e-6 of an edge. Those are
  reported as `boundary_flip` and are not promised.
- **Floats are not promised to be bit-identical.** `f64` math goes through each
  platform's libm, and the compiler's optimisation level changes rounding too:
  on the machine that generated the fixtures, a debug build reproduces 485 of
  504 records bit for bit and the other 19 within 1.9e-13°. Compare floats with
  a tolerance, or quantise them before hashing (as ANANKE does).
- Fixture floats are written in shortest round-trip form and parsed with
  `serde_json`'s `float_roundtrip` feature; without it, about 1 in 9 values
  comes back one ulp off and would look like a platform difference.
- **Fixtures never change silently.** A result change fails CI with the list of
  affected inputs. To accept a deliberate change, add a `## <entry-id>` section
  to `fixtures/CHANGELOG.md` saying what changed and whether it can alter a
  downstream replay, then regenerate:

  ```bash
  EON_BLESS_FIXTURES=<entry-id> cargo test --release -p eon-bench --test fixtures
  ```

  The test refuses to bless, or to pass, when the cited entry is missing.
