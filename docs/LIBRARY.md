# Library Guide

## Architecture

Eon uses a modular Rust monorepo where all analysis engines feed into a single unified façade (`eon-service`) that serves the native CLI and MCP layer (`eon-cli`):

```text
eon-tz (IANA time zone data)
  │
eon-core (Shared Primitives, Birth Info, Locations)
  ├── eon-data (Calendar Data & Binary Manseryuk Cache)
  └── eon-astro (Pure-Rust VSOP87 / ELP2000 Ephemeris)
        │
        ├── eon-saju (Four Pillars of Destiny Engine)
        ├── eon-vedic (Vedic Astrology / Jyotish Engine)
        ├── eon-western (Western Astrology Engine)
        ├── eon-zwds (Zi Wei Dou Shu Engine)
        ├── eon-qimen (QiMen DunJia Engine)
        ├── eon-liuren (Da Liu Ren Engine; uses eon-saju)
        ├── eon-numerology (Pythagorean Numerology Engine)
        └── eon-iching (I Ching Casting, 梅花易數, 六爻 and Texts; uses eon-saju)
              │
              ▼
          eon-service (Unified Façade & Contract DTO Boundary)
              │
              ▼
          eon-cli (Native CLI `eon`, LLM Prompts, stdio MCP Server)
```

## Workspace Crates

| Crate | Role | Description |
|---|---|---|
| [`crates/eon-cli`](../crates/eon-cli) | User & Agent Interface | High-performance CLI binary (`eon`), prompt generator, and JSON-RPC 2.0 MCP server. |
| [`crates/eon-service`](../crates/eon-service) | Service Façade (SSOT) | Unified DTOs, constructors, and façade methods integrating all 6 engines. |
| [`crates/eon-core`](../crates/eon-core) | Primitives | Core types (`HeavenlyStem`, `EarthlyBranch`, `BirthInfo`, timezone, coordinates). |
| [`crates/eon-tz`](../crates/eon-tz) | Time Zones | IANA tzdata 2026f (rearguard form) compiled in; `eon_core::tz` re-exports it. |
| [`crates/eon-data`](../crates/eon-data) | Calendar & Cache | Binary manseryuk data and Korean or Chinese lunar-solar conversion. |
| [`crates/eon-astro`](../crates/eon-astro) | Astronomical Engine | Pure-Rust VSOP87 / ELP2000 (`xalen-ephem`, Apache-2.0) planetary and house calculations, 3100 BCE–5999 CE (Chiron 1950–2050; Pluto from the Meeus series in 1885–2099 and from a fit of JPL DE441 elsewhere), and Sun/Moon rise, set, transit and twilight. |
| [`crates/eon-saju`](../crates/eon-saju) | Saju Engine | Four pillars, strength analysis, Gyeokguk, Yongshin, and Shinsal. |
| [`crates/eon-vedic`](../crates/eon-vedic) | Vedic Engine | Sidereal rasis, nakshatras, Shadbala, Ashtakavarga, and Yogas. |
| [`crates/eon-western`](../crates/eon-western) | Western Engine | Tropical planets, houses (Placidus/Koch/Equal), and aspect configurations. |
| [`crates/eon-zwds`](../crates/eon-zwds) | ZWDS Engine | Zi Wei Dou Shu 12 palaces, 14 major stars, SiHua, and destiny patterns. |
| [`crates/eon-qimen`](../crates/eon-qimen) | QiMen Engine | 9 Palaces, 8 Doors, 9 Stars, 8 Deities, and Value Chief/Envoy. |
| [`crates/eon-liuren`](../crates/eon-liuren) | Da Liu Ren Engine | 大六壬 plates, four lessons, three transmissions (九宗門), generals, 神煞 and pattern names. |
| [`crates/eon-numerology`](../crates/eon-numerology) | Numerology Engine | Life Path, Expression, Soul Urge, Birthday, Maturity, karmic debts, name analysis (Pythagorean + Chaldean), Pinnacle cycles, personal and universal cycles, letter transits and essence, birth-date grid and a two-person number comparison. |
| [`crates/eon-iching`](../crates/eon-iching) | I Ching Engine | Casting, derived hexagrams, 梅花易數 體用, 六爻 charts, 用神 candidates and the 周易 / Legge texts. |

## Service Façade

You can also use Eon as an in-process Rust library by importing `eon-service`:

```toml
[dependencies]
eon-service = "6"
anyhow = "1"
```

```rust
use anyhow::Result;
use eon_service::dto::{AnalysisInput, SajuAnalysisInput};
use eon_service::facade::analyze_saju;

fn main() -> Result<()> {
    let base = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul".to_string(), 37.5665, 126.9780);
    let saju_in = SajuAnalysisInput::new(base, true, false, None);
    let output = analyze_saju(saju_in)?;

    println!("Four Pillars: {:?}", output.report.pillars);
    println!("Strength: {:?}", output.report.strength);
    Ok(())
}
```

## Embedding the Engines in a Simulation

Simulations that compute charts for many people can call the engine crates
directly and skip report construction. For Western natal geometry,
`eon_western::calculate_natal_geometry` returns body longitudes, signs,
houses, cusps, ASC/MC and day/night status, with no aspects, dignities or
strings. It produces exactly the same values `calculate_western` reports,
because the full chart is built on it. Pass `with_speed: false` to skip
speeds, which cuts the cost to about a third.

```rust
use chrono::{TimeZone, Utc};
use eon_western::calculate_natal_geometry;

let t = Utc.with_ymd_and_hms(1990, 5, 17, 12, 30, 0).unwrap();
let geo = calculate_natal_geometry(t, 40.7128, -74.0060, 'P', false)?;
let sun_house = geo.body(0).map(|b| b.house_number);
// Optional bodies outside their windows (Chiron 1950-2050, the asteroids)
// are listed in `geo.unavailable` instead of being reported at 0°.
```

The geometry path reads no clock, network or files: the same inputs always
give the same output.
