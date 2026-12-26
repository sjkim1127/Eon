<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/eon-logo-dark.svg">
    <img src="assets/eon-logo.svg" alt="Eon logo" width="180">
  </picture>
</p>

<h1 align="center">Eon</h1>

<p align="center">
  <b>English</b> | <a href="README.ko.md">한국어</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <a href="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml"><img src="https://github.com/sjkim1127/Eon/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/eon-cli"><img src="https://img.shields.io/crates/v/eon-cli.svg" alt="crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License"></a>
</p>

**Eon** is a deterministic calculation engine for traditional destiny systems, written in pure Rust.
It ships as a command-line tool (`eon`) and a **Model Context Protocol (MCP)** server, so that LLMs
and AI agents can interpret computed charts instead of guessing them.

## What It Calculates

| System | Highlights |
|---|---|
| **Saju (Four Pillars / BaZi)** | Pillars, hidden stems, strength, 格局, 用神 and 調候, major and minor luck, 神煞 |
| **Vedic Astrology (Jyotish)** | Varga charts, Shadbala, Ashtakavarga, dashas, yogas, Tajika, KP, panchanga |
| **Western Astrology** | Tropical and sidereal charts, 10 house systems, aspects and patterns, transits, returns, eclipses |
| **Zi Wei Dou Shu (紫微斗數)** | 12 palaces, 14 major stars, four transformations, limit layers |
| **QiMen DunJia (奇門遁甲)** | Hour, day, month and year plates, doors, stars, deities, formations |
| **Numerology** | Pythagorean and Chaldean numbers, cycles, pinnacles, letter transits |

Also: **Da Liu Ren (大六壬)**, **I Ching (周易)** casting with 梅花易數 and 六爻, two-person
comparison, date selection (擇日), sunrise and moonrise, and Korean or Chinese lunar calendar
conversion.

- **Deterministic**: the same input always gives the same result.
- **Offline**: ephemeris, time zone data and a database of 34,520 places are built in.
- **Calculation, not fortune telling**: comparisons list what two charts show; apart from the Vedic
  Ashtakoota (36 points) they give no score or verdict.

## Quick Start

```bash
cargo install eon-cli   # Rust 1.88 or newer
```

```bash
# All six systems in one report, ready to hand to an LLM
eon analyze --birth "1990-05-15 10:30" --gender m --city seoul

# The same as JSON or a Markdown report
eon analyze --birth "1990-05-15 10:30" --gender m -f json
eon analyze --birth "1990-05-15 10:30" --gender m -f markdown

# One system at a time
eon saju --birth "1990-05-15 10:30" --gender m -f text
eon western --birth "1990-05-15 10:30" --city "New York" -f text

# Two people
eon compat --birth "1990-05-15 10:30" --gender m \
           --partner-birth "1992-08-20 18:45" --partner-gender f -f text
```

Times are local to the birthplace (default: Seoul). `--lunar` takes a lunar date.
`--no-handbook` leaves the interpretation notes out of `analyze` and `prompt`, which makes the report
much shorter.

## Use It From an AI Agent

Add Eon to the MCP configuration of your client (for example `claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "eon": {
      "command": "eon",
      "args": ["mcp"]
    }
  }
}
```

Or generate a prompt and pipe it into any LLM tool:

```bash
eon prompt --birth "1990-05-15 10:30" --system
```

## Documentation

| Document | Contents |
|---|---|
| [CLI Reference](docs/CLI.md) | Every command and option, calendars and time zones |
| [MCP Server](docs/MCP.md) | Tools, parameters and protocol revisions |
| [Library Guide](docs/LIBRARY.md) | Architecture, crates and use from Rust |
| [Calculation Rules](docs/CALCULATION.md) | Methods, sources and known limits |
| [Changelog](CHANGELOG.md) | Release history; major versions can change results |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the workflow and quality gates, and
[SECURITY.md](SECURITY.md) to report a vulnerability.

## Disclaimer & License

Eon is an experimental engineering platform for studying symbolic rule systems. Its output is the
deterministic evaluation of traditional rules and is not scientific, medical, legal, psychological or
financial advice.

Licensed under the [MIT License](LICENSE). Third-party components and their notices (such as the
Apache-2.0 `xalen-ephem` ephemeris) are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Pluto outside 1885–2099 is fitted to the JPL DE441 ephemeris (Park et al., *The Astronomical Journal*
161:105, 2021, [doi:10.3847/1538-3881/abd414](https://doi.org/10.3847/1538-3881/abd414)).
