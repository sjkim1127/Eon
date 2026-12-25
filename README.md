<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/eon-logo-dark.svg">
    <img src="assets/eon-logo.svg" alt="Eon logo" width="180">
  </picture>
</p>

# Eon

**Eon** is a high-performance, multi-dimensional destiny intelligence platform and metaphysical calculation engine written in 100% native Rust. It brings together 6 ancient and modern metaphysical systems through rigorous systems engineering, reproducible rule engines, and deterministic calculations.

Engineered specifically for **Large Language Models (LLMs) and autonomous AI Agents**, Eon provides an ultra-fast native CLI (`eon`), formatted context prompt generators, and a stdio **Model Context Protocol (MCP)** server.

[![CI](https://github.com/sjkim1127/Eon/actions/workflows/ci.yml/badge.svg)](https://github.com/sjkim1127/Eon/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

---

## Table of Contents

- [Key Capabilities](#key-capabilities)
- [Architecture](#architecture)
- [Workspace Crates](#workspace-crates)
- [Quick Start](#quick-start)
- [CLI Command Reference](#cli-command-reference)
- [AI Agent & LLM Integration](#ai-agent--llm-integration)
- [Model Context Protocol (MCP) Setup](#model-context-protocol-mcp-setup)
- [Rust SDK & Service Façade](#rust-sdk--service-façade)
- [Development & Verification](#development--verification)
- [Disclaimer & License](#disclaimer--license)

---

## Key Capabilities

- **6 Multi-Tradition Calculation Engines**:
  1. **Saju (Four Pillars of Destiny / BaZi)**: Stems, Branches, Hidden Stems, Strength diagnostics, Gyeokguk, Yongshin (including the 調候 table of 窮通寶鑑), 胎元 / 胎息, Daewun (10-year luck), 小運 (minor luck), Shinsal and 神煞 markers, 拱 / 夾 / 伏吟, and Five Elements throughput.
  2. **Vedic Astrology (Jyotish)**: Sidereal planetary positions, Varga charts (D1..D60), Shadbala, Ashtakavarga, Vimshottari Dasha, conditional nakshatra and sign Dashas, Sade Sati, and 138 catalogued classical Yogas with their sources.
  3. **Western Astrology**: Tropical positions, Placidus & Whole Sign houses, major and minor aspects, Arabian parts, and complex aspect patterns (Grand Trine, T-Square, Grand Cross, Yod, Kite, Mystic Rectangle, Stellium); exact transit and eclipse searches, planetary returns and an optional sidereal zodiac.
  4. **Zi Wei Dou Shu (Purple Star Astrology)**: 12 Palaces, 14 Major Stars, the 長生/博士/將前/歲前 twelve-god groups, Flying SiHua (Mutagenic Stars) with 大限四化, 小限 and 斗君, 三方四正 queries, and classic destiny configurations.
  5. **QiMen DunJia**: Yin/Yang Dun 18 Ju formations, 9 Palaces, 8 Doors, 9 Stars, and 8 Deities with Value Chief and Envoy Door tracking.
  6. **Numerology (Pythagorean / Chaldean)**: Core Numbers (Life Path, Expression, Soul Urge, Personality, Birthday, Maturity), karmic debts (13/14/16/19), hidden passion, balance, cornerstone/capstone, missing numbers, 4 Pinnacle Cycles, Personal Year / Month / Day vibrations, Universal Year / Month / Day, letter transits and essence by age, and the birth-date grid with its arrows.
- **Ultra-Fast Native Performance**: Full 6-engine analysis executes in **< 50 milliseconds**.
- **Agent-First Output Formats**:
  - `agent`: High-density markdown prompt context optimized for LLM reasoning.
  - `json`: Fully typed, structured JSON serialization of DTO contracts.
  - `markdown`: Clean human-readable reports with structured markdown tables.
  - `text`: Terminal summary view.
- **Native MCP Server**: Ready-to-use Model Context Protocol server over stdio for Claude Desktop, Cursor, Antigravity, and AI coding assistants.

---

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

---

## Workspace Crates

| Crate | Role | Description |
|---|---|---|
| [`crates/eon-cli`](crates/eon-cli) | User & Agent Interface | High-performance CLI binary (`eon`), prompt generator, and JSON-RPC 2.0 MCP server. |
| [`crates/eon-service`](crates/eon-service) | Service Façade (SSOT) | Unified DTOs, constructors, and façade methods integrating all 6 engines. |
| [`crates/eon-core`](crates/eon-core) | Primitives | Core types (`HeavenlyStem`, `EarthlyBranch`, `BirthInfo`, timezone, coordinates). |
| [`crates/eon-tz`](crates/eon-tz) | Time Zones | IANA tzdata 2026f (rearguard form) compiled in; `eon_core::tz` re-exports it. |
| [`crates/eon-data`](crates/eon-data) | Calendar & Cache | Binary manseryuk data and Korean or Chinese lunar-solar conversion. |
| [`crates/eon-astro`](crates/eon-astro) | Astronomical Engine | Pure-Rust VSOP87 / ELP2000 (`xalen-ephem`, Apache-2.0) planetary and house calculations, 3100 BCE–5999 CE (Chiron 1950–2050; Pluto from the Meeus series in 1885–2099 and from a fit of JPL DE441 elsewhere), and Sun/Moon rise, set, transit and twilight. |
| [`crates/eon-saju`](crates/eon-saju) | Saju Engine | Four pillars, strength analysis, Gyeokguk, Yongshin, and Shinsal. |
| [`crates/eon-vedic`](crates/eon-vedic) | Vedic Engine | Sidereal rasis, nakshatras, Shadbala, Ashtakavarga, and Yogas. |
| [`crates/eon-western`](crates/eon-western) | Western Engine | Tropical planets, houses (Placidus/Koch/Equal), and aspect configurations. |
| [`crates/eon-zwds`](crates/eon-zwds) | ZWDS Engine | Zi Wei Dou Shu 12 palaces, 14 major stars, SiHua, and destiny patterns. |
| [`crates/eon-qimen`](crates/eon-qimen) | QiMen Engine | 9 Palaces, 8 Doors, 9 Stars, 8 Deities, and Value Chief/Envoy. |
| [`crates/eon-liuren`](crates/eon-liuren) | Da Liu Ren Engine | 大六壬 plates, four lessons, three transmissions (九宗門), generals, 神煞 and pattern names. |
| [`crates/eon-numerology`](crates/eon-numerology) | Numerology Engine | Life Path, Expression, Soul Urge, Birthday, Maturity, karmic debts, name analysis (Pythagorean + Chaldean), Pinnacle cycles, personal and universal cycles, letter transits and essence, birth-date grid and a two-person number comparison. |
| [`crates/eon-iching`](crates/eon-iching) | I Ching Engine | Casting, derived hexagrams, 梅花易數 體用, 六爻 charts, 用神 candidates and the 周易 / Legge texts. |

---

## Quick Start

### Installation

Install the native `eon` binary locally via Cargo (Rust 1.88 or newer):

```bash
cargo install --path crates/eon-cli
```

Verify installation:
```bash
eon --version
eon --help
```

---

## CLI Command Reference

### 1. Full 6-Engine Analysis (`analyze`)
Runs all 6 engines together with the classical interpretation handbook.

```bash
# High-density LLM Agent prompt context (default)
eon analyze --birth "1990-05-15 10:30" --gender m -f agent

# Fully typed structured JSON output
eon analyze --birth "1990-05-15 10:30" --gender m -f json

# Clean Markdown report
eon analyze --birth "1990-05-15 10:30" --gender m -f markdown

# Plain-text context (`text` is an alias of `agent`)
eon analyze --birth "1990-05-15 10:30" --gender m -f text

# Calculated data only: without the handbook the report is less than half as long
eon analyze --birth "1990-05-15 10:30" --gender m --no-handbook
```

### 2. LLM System Prompt Generator (`prompt`)
Formats birth data into an optimized system/user prompt ready for immediate injection into AI chat completions (`--no-handbook` keeps the calculated data only, as does `no_handbook` on the `eon_analyze` MCP tool):

```bash
eon prompt --birth "1990-05-15 10:30" --gender m --system
```

### 3. Individual Engine Commands

```bash
# Four Pillars of Destiny (Saju)
eon saju --birth "1990-05-15 10:30" --gender m -f text
# Minor luck (小運) from 丙寅 / 壬申 instead of the hour pillar (also on `eon transit`)
eon saju --birth "1990-05-15 10:30" --gender m --minor-luck fixed

# Vedic Astrology (Jyotish)
eon vedic --birth "1990-05-15 10:30" -f text

# KP horary (prashna) by a number from 1 to 249, judged now or at --at
eon kp-horary --number 147 --at "2026-12-24 15:00" --city Seoul -f text

# Western Astrology
eon western --birth "1990-05-15 10:30" --house-system Placidus -f text
# ... the same birth instant cast for another place (relocated natal chart)
eon western --birth "1990-05-15 10:30" --relocate-city "New York" -f text

# Zi Wei Dou Shu
eon zwds --birth "1990-05-15 10:30" --gender m -f text

# QiMen DunJia: plate, void palaces, horse star, formations, per-palace scores
eon qimen --birth "1990-05-15 10:30" --gender m -f text
# ... a divination chart for any moment, read for a question
# (general | wealth | career | marriage | health | travel | lawsuit | study)
eon qimen --birth "1990-05-15 10:30" --gender m --at "2027-03-01 09:00" --question career -f text
# ... day, month or year plate; 置閏 instead of 拆補; 門地暗干
eon qimen --birth "1990-05-15 10:30" --gender m --scope day -f text
eon qimen --birth "1990-05-15 10:30" --gender m --ju-method zhirun --hidden-stems door -f text

# Da Liu Ren: plates, four lessons, three transmissions, generals and pattern names
eon liuren --birth "1990-05-15 10:30" -f text
# ... for any moment, or with a given hour branch / month general (hanzi or pinyin)
eon liuren --birth "1990-05-15 10:30" --at "2027-03-01 09:00" --hour-branch 子 --month-general hai
# School options: --nobleman auto|day|night, --nobleman-table standard|jia-yang,
# --shehai depth|meng-zhong-ji

# Numerology (Pythagorean by default; --system chaldean, --target-date for Personal Month/Day)
eon numerology --birth "1990-05-15" --name "Sujin Kim" -f text
eon numerology --birth "1990-05-15" --name "Sujin Kim" --system chaldean --target-date 2026-11-20 -f text
# ... letter transits and essence for ages 30-40; write the name 'First [Middle] Last',
# hyphenate multi-word first or last names and leave out suffixes such as Jr
eon numerology --birth "1990-05-15" --name "Mary-Jo Elizabeth Johnson" --essence-from-age 30 --essence-to-age 40 -f text

# I Ching / HeLuo: pre-natal and post-natal destiny hexagrams with lifetime cycles
eon iching --birth "1990-05-15 10:30" --gender m -f text

# I Ching: cast from six lines, three coins, a seed or numbers (never the clock)
eon cast --lines 789678 -f text
eon cast --coins 322,332,333,222,333,332        # 3 = 背 (reverse face), 2 = 字
eon cast --numbers 34,9                         # 梅花易數
eon cast --time --at "2024-03-15 10:00" -f text # lunar date and hour of a given moment
# ... with a 六爻 chart and the 用神 for a question
eon cast --lines 789678 --month-branch 卯 --day 戊寅 --topic career -f text
eon hexagram 恆 --texts both -f text
```

### 4. Options That Go Beyond The Natal Chart

```bash
# Vedic: choose the ayanamsa (Lahiri default, FaganBradley, Raman, Krishnamurti)
# and the year of the annual (Varshaphala / Tajika) chart
eon vedic --birth "1990-05-15 10:30" --ayanamsa Raman --target-year 2027 -f text
# Vedic: extra dashas. 'applicable' picks the conditional nakshatra dashas whose birth condition
# holds; also shodashottari ... shattrimsha, sthira, drig, sudasa, narayana, shoola, sudarshana, all
eon vedic --birth "1990-05-15 10:30" --dasha applicable,sudasa -f text
eon vedic --birth "1990-05-15 10:30" --dasha drig,sthira --drig-years chara --dasha-levels 1 -f text
# Vedic: gochara, Sarvatobhadra and Kota chakras of another moment than now
eon vedic --birth "1990-05-15 10:30" --transit-date "2027-01-01" -f text

# Western: any of 10 house systems
eon western --birth "1990-05-15 10:30" --house-system Porphyry -f text

# Western timing techniques (use at most one per run)
eon western --birth "1990-05-15 10:30" --progress-to 2027-03-01 -f text       # secondary progression
eon western --birth "1990-05-15 10:30" --transit-at 2027-03-01 -f text        # transits over the natal chart
eon western --birth "1990-05-15 10:30" --solar-arc-to 2027-03-01 -f text      # solar arc directions
eon western --birth "1990-05-15 10:30" --profection-at 2027-03-01 -f text     # annual profection, lord of the year
eon western --birth "1990-05-15 10:30" --solar-return 2027 -f text            # solar return chart
eon western --birth "1990-05-15 10:30" --solar-return 2027 --return-city "New York" -f text   # relocated
eon western --birth "1990-05-15 10:30" --lunar-return-after 2027-03-01 -f text
eon western --birth "1990-05-15 10:30" --planet-return saturn -f text          # every pass of the series
eon western --birth "1990-05-15 10:30" --planet-return venus --return-after 1993-01-01 -f text

# Exact transit hits and eclipses in a date range (--until is exclusive)
eon western --birth "1990-05-15 10:30" --search-transits 2027-01-01 --until 2028-01-01 \
            --bodies saturn,jupiter --points sun,moon,asc --aspects conjunction,square -f text
eon western --birth "1990-05-15 10:30" --search-eclipses 2027-01-01 --until 2029-01-01 -f text

# Sidereal zodiac (Fagan-Bradley by default), for the chart and every technique
eon western --birth "1990-05-15 10:30" --zodiac sidereal --ayanamsa Lahiri -f text

# Zi Wei Dou Shu: annual palace and four transformations of a chosen year
eon zwds --birth "1990-05-15 10:30" --target-year 2027 -f text
# Limit layers (大限 to 流時) with flow stars on a date, and the 中州派 school
eon zwds --birth "1990-05-15 10:30" --target-date "2027-03-01 10:00" -f text
eon zwds --birth "1990-05-15 10:30" --school zhongzhou -f text

# Saju luck cycles (yearly / monthly / daily / hourly) at a moment (default: now)
eon transit --birth "1990-05-15 10:30" --gender m --at "2027-03-01 10:00" -f text

# Sunrise, sunset, moonrise, moonset, meridian transits and twilight of one local day
# (default: today in Seoul; no birth data needed)
eon rise-set --date 2024-03-20 --city seoul -f text
eon rise-set --date 2024-06-21 --lat 69.6492 --lon 18.9553 --tz Europe/Oslo -f text   # polar day
eon rise-set --date 2024-03-20 --disc centre --horizon-height 1000 -f text

# Panchanga and muhurta windows of one day (default: today in Seoul)
eon panchanga --date 2024-05-15 --city "New Delhi" -f text
eon panchanga --at "2024-07-23 10:00" --city "New Delhi" --birth "1990-05-15 10:30" --birth-city busan -f text

# Daily almanac (黃曆) of a date or a range of up to 62 days (default: today in Asia/Seoul)
eon almanac --date 2026-12-23 --hours -f text
eon almanac --date 2026-12-01 --to 2026-12-07 --tz Asia/Shanghai -f text

# Date selection (擇日): dates of up to 1100 days that meet every condition; no ranking
eon select-dates --from 2026-12-01 --to 2026-12-31 --activity 嫁娶 --yellow --birth "1990-05-15 10:30" -f text
eon select-dates --from 2026-02-01 --to 2026-02-28 --activity open-business --weekday sat --weekday sun -f text
```

`panchanga` covers the day from sunrise to the next sunrise: tithi, nakshatra, yoga and karana
with end times, lunar month, samvatsara, ritu, moonrise and moonset, Rahu Kalam, Yamaganda,
Gulika, Abhijit, Brahma muhurta, Durmuhurta, Varjya, Amrit Kala, Choghadiya, Hora, Panchaka and
Panchaka Rahita (not defined at latitudes of 66 degrees and above). Tarabala and Chandrabala need
the natal Moon: `--birth` (with `--birth-city`/`--birth-lat`/`--birth-lon`/`--birth-tz`, and
`--lunar`/`--leap`/`--lunar-calendar` or `--julian` for the birth date's calendar) or
`--janma-nakshatra`/`--janma-rasi`. `--ayanamsa` defaults to Lahiri; `--rise-convention` is
`panchanga` (Sun upper limb, Moon centre, as Indian panchangas print it), `almanac` or `hindu`.
JSON times are UTC; the text output shows local times. A date without sunrise or sunset (polar day
or night) is an error. The Barhaspatya end time can differ from published almanacs by about a
quarter of an hour.

The almanac dates each solar term in `--tz`, and the whole date of a term already belongs to it.
Printed Chinese almanacs use UTC+8 (`--tz Asia/Shanghai`), so boundary days can differ from the
`Asia/Seoul` default. The 宜忌 lists are one compiler's table (6tail), not a derivation from the
classical 神煞 rules, and printed almanacs differ from each other. The Korean lunar date shown is
KST-based; the Chinese lunar calendar can differ by a day.

`eon saju` also reports the month pattern after 子平真詮 (成 / 敗 / 救應 and the special patterns),
next to the structure analysis of another school. The thresholds that turn the book's prose into
rules are Eon's own; every rule that fired is listed in the result.

`rise-set` times use the upper limb with 34' of refraction by default; `--disc centre` takes the
disc centre without refraction (about 4 minutes apart at mid-latitude). Twilight is the Sun's
centre at -6°, -12° and -18°. A day without a crossing is reported as `up all day` or
`down all day`. Near the polar circles, where a body only grazes the horizon, times are uncertain
by nature (a fraction of an arcminute of refraction moves them by minutes), and before about
1000 BCE clock times carry the uncertainty of ΔT.

### Searches and calendar conversion

```bash
# Which birth times in Seoul give these pillars? (the hour is optional)
eon saju-search --year 庚午 --month 辛巳 --day 庚辰 --hour 辛巳 --from-year 1900 --to-year 2100 -f text

# Which dates and double hours put 紫微 in a 命宮 at 子?
eon zwds-search --from-year 1990 --to-year 1990 --soul-branch 子 --star 紫微 -f text

# Places by name, and solar/lunar conversion with leap months
eon city-search "광주" --limit 5 -f text
eon calendar --solar 2023-03-22 -f text
eon calendar --lunar 2023-02-01 --leap --lunar-calendar chinese
```

Ranges are bounded (600 pillar years for Saju, 60 years for Zi Wei Dou Shu) and results are cut at
`--limit` with `truncated: true`. Rules: [docs/CALCULATION.md](docs/CALCULATION.md), sections 7c and 7d.

### 5. Two-Person Compatibility (`compat`)

```bash
# Saju + Vedic (Ashtakoota, 36 points) + Western (synastry & composite)
# + Zi Wei Dou Shu (合盤) + Numerology (number pairs)
eon compat --birth "1990-05-15 10:30" --gender m --city seoul \
           --partner-birth "1992-08-20 18:45" --partner-gender f --partner-city busan -f text

# One system only
eon compat --system vedic --birth "1990-05-15 10:30" --partner-birth "1992-08-20 18:45" -f text

# Zi Wei Dou Shu 合盤: cross-chart 四化 flights from each 命宮/夫妻宮 stem
eon compat --system zwds --birth "1990-05-15 10:30" --gender m --partner-birth "1992-08-20 18:45" -f text

# Numerology pairs (Life Path, plus Expression / Soul Urge when both names are given)
eon compat --system numerology --birth "1990-05-15" --name "Sujin Kim" \
           --partner-birth "1992-08-20" --partner-name "Minho Park" -f text
```

Only the Vedic Ashtakoota has a score (36 points). The other systems list what the two charts
show and give no score or verdict.

`--system numerology` classifies each pair by the temperament groups 1-5-7 / 2-4-8 / 3-6-9.
It is included in `--system all`; the
Expression and Soul Urge pairs need `--name` and `--partner-name`, otherwise only the Life Path pair is compared.

The partner takes the same options as the first person with a `--partner-` prefix
(`--partner-birth`, `--partner-gender`, `--partner-city`, `--partner-lat`, `--partner-lon`,
`--partner-tz`, `--partner-lunar`, `--partner-leap`, `--partner-julian`,
`--partner-lunar-calendar`, `--partner-name`). With `--system all` (default) a system that
cannot run, for example one that needs a birth time when only a date was given, is reported as
`skipped` instead of failing the whole command.

### Common Flags & Options
- `--birth <YYYY-MM-DD [HH:MM]>`: Birth date and optional time (default time: `12:00`).
- `-c, --city <NAME>`: Birth city, resolved offline to coordinates and timezone from 34,520 [GeoNames](https://www.geonames.org) places (every city over 15,000 people, and every South Korean place over 1,000 people plus every si/gun/gu). English or Korean names (`seoul`, `서울`, `목포`, `new york`, `뉴욕`); when names collide the most populous wins, and a country or region after a comma picks another (`'Gwangju, Gyeonggi'`, `'광주, 경기'`, `'Paris, US'`). An unknown name fails with suggestions.
- `--gender <m|f>`: Gender (`m` for male, `f` for female; default: `m`).
- `--lat <f64>` / `--lon <f64>`: Coordinates, given together (default: Seoul, `37.5665`, `126.9780`). With `--city` they refine it and must lie within 100 km of it.
- `--tz <STRING>`: IANA timezone. Default: the city's; for bare `--lat`/`--lon`, the nearest city's (or the nautical zone more than 300 km from any city), with a note on stderr; otherwise `Asia/Seoul`.
- `--lunar`: Interpret birth date using the Lunar calendar.
- `--leap`: Specify that the lunar month is a leap month.
- `--julian`: The birth date is a proleptic Julian calendar date (year starting 1 January); it cannot be combined with `--lunar`. See [Calendars and time zones](#calendars-and-time-zones).
- `--lunar-calendar <korean|chinese>`: Lunar calendar for `--lunar` input and for Zi Wei Dou Shu (default: `korean`).
- `-f, --format`: Output format. `analyze` accepts `agent` (default; `text` is an alias), `json` and `markdown`. Single-engine commands (`saju`, `vedic`, ...) accept `json` (default) and `text` (compact summary; `agent` and `markdown` are aliases of `text`).

### Calendars and time zones

```bash
# A date written in the Julian calendar (the Gregorian 4 January 1643)
eon saju --birth "1642-12-25 12:00" --julian --city London

# Zi Wei Dou Shu with the Chinese lunar calendar
eon zwds --birth "2012-06-21 10:00" --lunar-calendar chinese --city Shanghai --gender f
```

- **Julian input** is converted once to the Gregorian date that every engine uses. The year starts on 1 January and uses astronomical numbering, so a dual-dated "11 February 1731/2" is entered as `1732-02-11`. There is no automatic cutover: without `--julian` a date is proleptic Gregorian. For ancient dates, solar terms and positions carry Delta T uncertainty, and a civil time before standard time is the local mean time of the time zone's reference city, not of the birthplace.
- **Lunar calendars**: `korean` (default) reads new moons and solar terms on the UTC+9 clock. `chinese` applies the same modern astronomical rules on the Beijing meridian (UTC+8; Beijing mean time 1914-1928). It is not a reconstruction of historical dynastic calendars. The two give different lunar dates on 1,978 days from 1901 to 2050.
- **Time zones** are IANA names, resolved with the tzdata release compiled into `eon-tz` (2026f, rearguard form), not with the system's database. Zi Wei Dou Shu reads the standard (non-summer) clock of the zone; for `Africa/Casablanca` and `Africa/El_Aaiun` in 2018-2026 the rearguard form treats +01 as summer time, so that clock is +00.

---

## AI Agent & LLM Integration

Eon provides a ready-made pipeline for feeding rich astrological and metaphysical intelligence directly into LLM prompts.

```bash
# Example: Pipe Eon context directly into an LLM CLI or Python script
eon prompt --birth "1990-05-15 10:30" --system | llm -m gemini-2.0-pro "Synthesize the client's career prospects."
```

Sample output snippet from `eon prompt`:
```markdown
# [DESTINY INTELLIGENCE PROFILE FOR AI AGENT]

> **Birth**: 1990-05-15 10:30 (Asia/Seoul) | Location: Busan (Lat: 35.1796, Lon: 129.0756) | True Solar Time: 1990-05-15 10:06 (-24m)

## 1. Four Pillars of Destiny (Saju / BaZi)
- **Four Pillars**: Year: 庚午 (Geng-Wu) | Month: 辛巳 (Xin-Si) | Day: 庚辰 (Geng-Chen) | Hour: 辛巳 (Xin-Si)
- **Day Master Strength**: Strong (Score: 39.7)
- **Structure & Yongshin**: Structure: PianGuan, Primary Yongshin: Water
...
```

---

## Model Context Protocol (MCP) Setup

Eon includes a stdio MCP server implementing JSON-RPC 2.0. AI coding environments (Claude Desktop, Cursor, Antigravity) can call `eon_analyze` for the full synthesis, or any single-engine tool below.

### Claude Desktop Configuration
Add Eon to your `claude_desktop_config.json`:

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

### Available MCP Tools
- **`eon_analyze`**: all-engine synthesis across the six analysis engines.
  - Parameters:
    - `birth` (string, required): e.g. `"1990-05-15 10:30"`
    - `gender` (string, optional): `"m"` or `"f"` (default: `"m"`)
    - `name` (string, optional): English name for Numerology
    - `lunar`, `leap`, `julian`, `lunar_calendar`, `city`, `lat`, `lon`, `timezone` (optional): as for the tools below
    - `format` (string, optional): `"agent"` (default), `"json"`, or `"markdown"`

Single-engine and relationship tools. All tools in this table except `eon_cast`, `eon_hexagram` and `eon_kp_horary` take `birth` (plus the optional `gender`, `lunar`, `leap`,
`julian`, `lunar_calendar` (`"korean"` or `"chinese"`), `city`, `lat`, `lon`, `timezone`) and a `format` of `"text"` (default, compact) or `"json"` (full):

| Tool | What it returns | Extra parameters |
|---|---|---|
| `eon_saju` | Four Pillars, strength, structure, yongshin, 調候, 神煞, major and minor luck | `night_rat`, `eot`, `minor_luck` |
| `eon_saju_luck` | Current major and minor luck plus yearly/monthly/daily/hourly luck at a moment | `at`, `night_rat`, `minor_luck` |
| `eon_vedic` | Chart, dashas, yogas, Shadbala, Ashtakavarga, Bhava Bala, gochara, annual chart, mrityu bhaga, 64th navamsa, 22nd drekkana, Sarvatobhadra and Kota chakras | `ayanamsa`, `target_year`, `year_type`, `dashas`, `dasha_levels`, `drig_years`, `brahma_sign`, `transit_date` |
| `eon_kp_horary` | KP horary chart of a number (no `birth`): ascendant sub division with star and sub lords, Placidus cusps and planets of the moment, significators | `number` (required), `at`, `city`, `lat`, `lon`, `tz`, `ayanamsa` |
| `eon_western` | Planets, houses, aspects, patterns, dignities, antiscia, mutual receptions, midpoints; optionally one timing technique or date-range search | `house_system`, `zodiac`, `ayanamsa`, and at most one of `relocate_city` or `relocate_lat` + `relocate_lon`, `progress_to`, `transit_at`, `solar_arc_to`, `profection_at`, `solar_return` (+ `return_city`), `lunar_return_after`, `planet_return` (+ `return_after`, `return_city`), `search_transits` (+ `until`, `bodies`, `points`, `aspects`), `search_eclipses` (+ `until`, `points`, `eclipse_orb`) |
| `eon_zwds` | Palaces, stars, twelve gods, four transformations, current decade 四化, annual palace, 小限, 斗君, 童限, limit layers, destiny patterns | `target_year` or `target_date`, `school` (`standard`/`zhongzhou`), `leap_month_split`, `late_zi_day_shift` |
| `eon_qimen` | QiMen plate with void palaces, horse star, formations, palace scores, 旺相休囚 and 十二長生; optional divination moment and question | `at`, `question`, `scope`, `ju_method`, `hidden_stems` |
| `eon_liuren` | Da Liu Ren board: plates, four lessons, three transmissions, generals, 遁干, 旺衰, 神煞 and pattern names | `at`, `hour_branch`, `month_general`, `nobleman`, `nobleman_table`, `shehai` |
| `eon_numerology` | Core numbers, karmic debts, name analysis, pinnacles, personal and universal year/month/day, birth-date grid, letter transits and essence | `name`, `target_year`, `target_date`, `system` (`pythagorean`/`chaldean`), `essence_from_age`, `essence_to_age` |
| `eon_iching` | HeLuo hexagrams and lifetime cycles | |
| `eon_cast` | Cast hexagram with derived hexagrams, texts, 梅花易數 體用, 六爻 chart and 用神 candidates (no `birth`) | one of `lines`, `coins`, `seed`, `numbers`, `sound`, `time`; `add_hour`, `at`, `city`, `lat`, `lon`, `timezone`, `hour_branch`, `month_branch`, `day`, `night_rat`, `civil_time`, `liuyao`, `topic`, `use`, `gender`, `texts` |
| `eon_hexagram` | One hexagram: trigrams, 八宮, derived hexagrams and texts (no `birth`) | `query` (required), `texts` |
| `eon_compatibility` | Saju, Vedic, Western, Zi Wei Dou Shu (合盤) and Numerology (number pairs) comparison of two people | `partner_birth` (required) and the other `partner_*` fields (`partner_name`), `system`, `house_system`, `zodiac`, `ayanamsa` |

The calendar tools take no birth data. `eon_almanac` returns the daily almanac (`date`, `to`,
`timezone` or `tz`, `hours`, `format`). `eon_select_dates` returns the dates of a range that meet the
criteria (`from`, `to`, `timezone`, `activities`, `yellow`, `officers`, `exclude_officers`,
`avoid_clash`, `birth` with `lunar`/`leap`/`julian`/`lunar_calendar`, `weekdays`, `limit`, `format`).

The search and calendar tools take no birth data either. `eon_saju_search` (`year`, `month`, `day`,
`hour`, `from_year`, `to_year`, `city` or `lat`/`lon`/`timezone`, `night_rat`, `eot`, `limit`) lists the
birth windows of a set of Four Pillars. `eon_zwds_search` (`from_year`, `to_year`, `soul_branch`,
`body_branch`, `bureau`, `stars`, `timezone`, `lunar_calendar`, `leap_month_split`,
`late_zi_day_shift`, `limit`) lists the birth dates and hours of a chart feature. `eon_city_search`
(`query`, `limit`) searches the city database and `eon_calendar` (`solar`, or `lunar` with `leap`;
`lunar_calendar`) converts dates. All take `format`.

`eon_rise_set` needs no birth data: it returns the Sun and Moon rise, set, meridian transit and
twilight of one local day. All its arguments are optional: `date` (`YYYY-MM-DD`, default today),
`city`, `lat`, `lon`, `timezone`, `disc` (`upper-limb`/`centre`), `horizon_height_m` and `format`.

`eon_panchanga` returns the panchanga and muhurta windows of one day. All its arguments are
optional: `date` or `at`, `city`, `lat`, `lon`, `timezone`, `ayanamsa`, `rise_convention`,
`birth` (+ `birth_city`, `birth_lat`, `birth_lon`, `birth_timezone`) or `janma_nakshatra` and
`janma_rasi`, and `format`.

Date parameters (`at`, `transit_at`, `progress_to`) are `YYYY-MM-DD[ HH:MM]` in the birth timezone,
or an RFC 3339 timestamp.

Every tool rejects an argument name that its input schema does not list, so a misspelt name cannot
silently change the chart. `tz` is accepted for `timezone`.

### Protocol Revisions, Annotations and Structured Output

`eon mcp` serves both MCP eras on one connection, choosing request by request:

- the `initialize` revisions 2024-11-05, 2025-03-26, 2025-06-18 and 2025-11-25 (a client that asks
  for an unknown version is answered with 2025-11-25);
- the stateless revision 2026-07-28: `server/discover`, `tools/list` and `tools/call` with the
  protocol version and client capabilities in `params._meta`.

What a client sees depends on the revision it speaks:

| Revision | Tool definitions | Tool results |
|---|---|---|
| 2024-11-05, or no `initialize` | `name`, `description`, `inputSchema` | `content` |
| 2025-03-26 | adds `annotations` | `content` |
| 2025-06-18, 2025-11-25, 2026-07-28 | adds `title`, `outputSchema` | `content`, `structuredContent` |

Every tool is annotated as read-only, non-destructive, idempotent and closed-world: each one is a
pure calculator over embedded data.

`structuredContent` carries the same information as `content`: `{"format": "json", "data": {...}}`
for `format: "json"`, and `{"format": "text", "text": "..."}` (or `agent`, `markdown`) otherwise.
A failed call (`isError: true`) has none.

---

## Rust SDK & Service Façade

You can also use Eon as an in-process Rust library by importing `eon-service`:

```toml
[dependencies]
eon-service = { path = "crates/eon-service" }
```

```rust
use anyhow::Result;
use eon_service::dto::{AnalysisInput, SajuAnalysisInput};
use eon_service::facade::analyze_saju;

fn main() -> Result<()> {
    let base = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul".to_string(), 37.5665, 126.9780, true);
    let saju_in = SajuAnalysisInput::new(base, true, false, None);
    let output = analyze_saju(saju_in)?;

    println!("Four Pillars: {:?}", output.report.pillars);
    println!("Strength: {:?}", output.report.strength);
    Ok(())
}
```

### Embedding the engines in a simulation

Simulations that compute charts for many people can call the engine crates
directly and skip report construction. For Western natal geometry,
`eon_western::calculate_natal_geometry` returns body longitudes, signs,
houses, cusps, ASC/MC and day/night status, with no aspects, dignities or
strings. It produces exactly the same values `calculate_western` reports,
because the full chart is built on it. Pass `with_speed: false` to skip
speeds, which cuts the cost to about a third.

```rust
use chrono::{TimeZone, Utc};
use eon_western::{calculate_natal_geometry, NATAL_BODY_IDS};

let t = Utc.with_ymd_and_hms(1990, 5, 17, 12, 30, 0).unwrap();
let geo = calculate_natal_geometry(t, 40.7128, -74.0060, 'P', false)?;
let sun_house = geo.body(0).map(|b| b.house_number);
// Optional bodies outside their windows (Chiron 1950-2050, the asteroids)
// are listed in `geo.unavailable` instead of being reported at 0°.
```

The geometry path reads no clock, network or files: the same inputs always
give the same output.

---

## Development & Verification

Verify the entire workspace with formatting, clippy linter, and full test suite:

```bash
# Check code formatting
cargo fmt --all -- --check

# Run Clippy with zero tolerance for warnings
cargo clippy --locked --workspace --all-targets -- -D warnings

# Execute all workspace tests
cargo test --locked --workspace

# Check dependency licenses, sources and advisories (deny.toml)
cargo deny --locked check

# Validate version synchronization
python3 scripts/sync_release_version.py --check
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow and [CHANGELOG.md](CHANGELOG.md) for release history.

---

## Disclaimer & License

### Disclaimer
Eon is an experimental engineering platform designed to study and calculate symbolic and metaphysical rule systems. The calculations and reports generated by Eon are deterministic algorithmic evaluations of traditional rule systems and do not constitute scientific, medical, legal, psychological, or financial advice.

### License
Licensed under the [MIT License](LICENSE). Third-party components and their notices (such as the Apache-2.0 `xalen-ephem` ephemeris) are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Pluto outside 1885–2099 is fitted to the JPL DE441 ephemeris (Park et al., *The Astronomical Journal* 161:105, 2021, [doi:10.3847/1538-3881/abd414](https://doi.org/10.3847/1538-3881/abd414)).
