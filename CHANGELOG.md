# Changelog

All notable changes to Eon are listed here. Versions follow
[Semantic Versioning](https://semver.org); every crate in the workspace is
released in lockstep with the same version. Engine result changes are also
recorded in [`crates/eon-bench/fixtures/CHANGELOG.md`](crates/eon-bench/fixtures/CHANGELOG.md).

## [Unreleased]

### Added

- `eon-western` now includes Hellenistic/modern extensions
  (`eon_western::hellenistic`: Zodiacal Releasing L1–L4 with Loosing of the
  Bond, Almuten Figuris, Dodecatemoria, Declinations/OOB, Planetary Hours,
  Chart Shapes, Dispositor Trees, Lunar Phase, Lunation/Station/Ingress finders)
  and Primary Directions (`eon_western::primary_directions`: Naibod, Ptolemy,
  Cardan keys, Direct/Converse).
- `eon-vedic` now includes Upagrahas (`calc::upagrahas`: 5 non-luminous + 6
  time-based), 8 Special Sphutas (`Bhrigu Bindu`, `Trisphuta`, `Kunda`, etc.),
  6 Special Lagnas (`Bhava`/`Hora`/`Ghati`/`Varnada`/`Indu`/`Shree`),
  `AshtottariDasha` (108-yr conditional), `Narayana`/`Shoola` Rasi Dashas
  (`prediction::rasi_dashas`), and South Indian `Dashakoota` 10-Kuta matching
  (`analysis::dashakoota`).
- `eon-western` now includes traditional Horary astrology rules
  (`eon_western::horary`: Lilly strictures, Void-of-Course Moon, solar
  conditions, and perfection checks) and Astrocartography/ACG lines
  (`eon_western::acg`: exact `MC`/`IC`/`ASC`/`DSC` curves via Meeus GMST,
  parans, and relocation proximity lookup).
- `eon-zwds` cross-check oracle against `iztro` 2.7.1
  (`scripts/gen_zwds_oracle.mjs`,
  `crates/eon-zwds/tests/fixtures/iztro_oracle.json`,
  `crates/eon-zwds/tests/iztro_oracle.rs`), verifying all 12 palaces and 14
  major stars across bureaus, leap-month rules, and late-Zi shift (including
  documented KST vs CST New Moon boundaries).
- Exposed `ZwdsOptions` (`--leap-month-split`, `--late-zi-day-shift`) in
  `ZwdsAnalysisInput`, `eon zwds`, and the `eon_zwds` MCP tool.
- `eon-zwds` now offers opt-in school options via `ZwdsOptions` and
  `build_chart_with_options` (`LeapMonthRule::SplitAtDay15` and
  `late_zi_day_shift`), plus `calculate_liuyue_from_doujun` for anchoring 流月 on
  the annual 斗君 palace.
- `eon-human-design` DreamRave (`dream_rave.rs`) now uses the canonical 15-gate,
  6-channel matrix across Light Field (`1, 8, 20, 57, 62`), Demon Realm
  (`19, 28, 38, 42, 53`), and Earth Plane (`5, 12, 15, 27, 50`).
- `eon-numerology` now computes the three Major Life Period Cycles
  (`LifePeriodCycle`: Formative, Productive, Harvest), `PlanesOfExpression`
  (Physical, Mental, Emotional, Intuitive), `BridgeNumbers`, and
  `NameInsights::subconscious_self`.
- `eon-qimen` now detects the remaining four of the nine escapes
  (`風遁`, `雲遁`, `龍遁`, `虎遁`), `三詐五假` (`真詐`/`重詐`/`休詐`,
  `天假`/`地假`/`人假`/`神假`/`鬼假`), and `天乙飛宮`/`天乙伏宮`.

### Removed

- Removed the heuristic Destiny Tier scoring layer (`eon tier` command,
  `services::tier`, `facade::analyze_destiny_tier*`, `TierResult`,
  `OmniDestinyTierInput`, `DestinyTierRequest`, `SynthesizedOmniAnalysis::tier`,
  the `destiny_tier` example, and `docs/TIER.md`). Eon now exposes the 7
  domain calculation engines directly without a composite tier score.

### Changed

- `eon_service::lexicon::synthesis::generate_synthesis` takes a `SynthesisInput`
  that says which engines ran, in place of seven positional arguments.
- Numerology converts a lunar birth date (`--lunar`, `--leap`) to the Gregorian
  date instead of rejecting it; `meta.inputTime` keeps the lunar date and
  `meta.correctedTime` holds the converted one.
- The `eon_human_design` MCP tool no longer advertises line fixation: the
  exaltation and detriment table is empty, so no chart carries it.
- `eon-vedic` `KalaChakraDasha` (`prediction::kalachakra`) now implements the
  canonical BPHS Ch. 46 12-pada Savya/Apasavya sequences (`100`/`85`/`83`/`86`
  year Paramayush totals), Deha/Jeeva assignments, Gati jump classification
  (Normal, Manduka, Markata, Simhavalokana), exact birth balance from the Moon's
  pada position, and proportional Antardasha sub-periods.
- `eon-vedic` Graha Yuddha (`analysis::strength`) tie-breaker now uses the
  canonical *Sūrya Siddhānta* 7.13 disc diameters (*bimba*: Venus 60.0 >
  Jupiter 52.5 > Mercury 45.0 > Saturn 37.5 > Mars 30.0) instead of the
  previous approximate ordering.
- Saju five-element and ten-god distribution (`analysis::balance`) now applies
  `RootConfig::saryeong_bonus` only to the currently commanding hidden stem
  (司令, from `SaryeongAnalysis`) in the month branch, matching `DeukJi` in
  `analysis::strength`, rather than multiplying every month-branch hidden stem.
- Restored English/Hanja doc comments across `eon-saju` (`structure`,
  `shinsal`, `spirit_markers`, `strength`, `yongshin`) where Korean terms had
  been left blank.

- Vedic Dasha now has a single implementation in `analysis::dasha`
  (`prediction::dasha` and the root `eon_vedic::dasha` re-export the same
  types). `DashaPeriod` uses `planet`/`start_date`/`end_date`/`duration_years`/
  `level`/`sub_periods` plus optional `interpretation`/`is_favorable`, and
  serializes in camelCase. `VimshottariDasha` and `YoginiDasha` remain as type
  aliases; `Vimshottari::calculate` keeps the exact 120-year coverage behavior.
- Minimum supported Rust version is now declared: 1.88 (`rust-version` in
  every crate). The development toolchain is pinned in `rust-toolchain.toml`.
- The published crates no longer ship debug examples. `eon-service` has two
  usage examples, `basic` and `destiny_tier`.
- Saju now exposes only classical Four Pillars analysis. The experimental
  `eon-saju` engine layer (life-path VM/emulator, fuzzer, linter, entropy,
  topology, load balancer, complexity, signatures, interprocess audit and trace
  tags) and its derived fields (`lints`, `entropy`, `qiTopology`,
  `loadDiagnostics`, `crashCount`, `vulnerabilityReport`, `complexity`,
  simulator timeline/frames, transit frame diagnostics and compatibility ESIL
  audit) were removed, together with the unused `analytics` golden-time helper.
- Saju two-person compatibility now reports classical stem/branch
  combinations, clashes, punishments, harms and destructions
  (`SajuCompatibilityAnalysis`) instead of the removed interprocess audit.
- Removed the remaining author-designed Saju additions: the 110-point
  weighting module (`analysis::power`), `analysis::themes` and
  `analysis::remedies`, their `SajuReport` fields (`power`, `themes`,
  `remedies`), and the configurable palace weights (`AnalysisConfig::weights`).
- Saju strength, structure and Yongshin now build their five-element and
  ten-god distribution from both visible stems and hidden stems (main/middle/
  remnant qi), with a month-command multiplier on the month branch hidden
  stems. Polarized thresholds were recalibrated to 60% / 30%, and two-criteria
  charts can now resolve to Balanced from the continuous strength score.
- Destiny Tier model version is now `7.1.0`: the four components tied to the
  removed Saju engine (`element_flow`, `luck_cycle`, `stability`, `golden_time`)
  were removed and the remaining 11 components are renormalised.
- The unused `rand` and `rayon` dependencies were removed from `eon-saju` (and
  the workspace where no longer used).
- Removed the synthetic themed report feature (`eon report` command,
  `eon_report` MCP tool, `ThemedReportInput`/`Output`, `ReportTheme` and
  `generate_themed_report*`). Use `eon analyze --format markdown` or
  `eon saju` structured output instead.
- Removed the approximate month-GanZi helpers (`calculate_month_ganzi`,
  `calculate_all_ganzi_from_datetime`, `calculate_day_ganzi_jdn`) and the
  `MonthlyLuck::month_ganzi_at` year-GanZi fallback. Callers use the precise
  solar-term `try_month_ganzi_at` / `try_day_ganzi` APIs instead.

### Added

- Western astrology (`eon-western`): full classical essential dignities
  (Dorothean Triplicity, Egyptian/Ptolemaic Terms/Bounds, Chaldean Faces/Decans),
  14 Hermetic/Arabic Lots (`calculate_extended_lots`), Harmonics
  (`calculate_harmonic`), Davison relationship charts (`calculate_davison`),
  75-year Firdaria time-lords (`calculate_firdaria`/`current_firdaria`),
  22 Royal/Behenian fixed stars with J2000.0 precession
  (`find_fixed_star_conjunctions`), and prenatal solar/lunar eclipse search
  (`find_prenatal_eclipses`).
- Opt-in solar Equation of Time (apparent minus mean solar time, Meeus Ch. 28)
  via `eon_core::equation_of_time_minutes`, `with_equation_of_time(true)` on
  `BirthInfo`/`SajuInput`/`SajuAnalysisInput`, `--eot` on `eon saju`, and `eot`
  on the `eon_saju` MCP tool. Defaults to `false` to preserve existing results.
- Saju compatibility now also reports cross-chart three-branch alliances (三合 / 三會),
  three-branch punishments (寅巳申 / 丑戌未) and hidden-stem combinations (暗合).
- Saju transit analysis now includes the current major luck cycle
  (`currentMajorLuck`) at the evaluation instant, and `eon transit` text output
  displays it.


### Fixed

- Saju `SaryeongAnalysis::from_pillars` now measures elapsed days from the
  preceding solar-term entry (`get_previous_solar_term_time`) instead of the
  upcoming term (`get_solar_term_time`), fixing a bug where every chart was
  clamped to day 1 (remnant qi).
- Vedic `KemadrumaCheck` now excludes the shadow planets `Rahu` and `Ketu`
  (alongside `Sun` and `Moon`) from both flanking-house and Kendra checks,
  matching classical BPHS rules.
- `eon-zwds` counts the year branch from 子 when placing 紅鸞, 天喜, 龍池, 鳳閣,
  天哭, 天虛, 天才 and 天壽; all eight were two palaces off in every chart.
- `eon-zwds` places 解神 two palaces on every two lunar months (months 3 to 12
  were wrong) and 天月 by the classical month verse (months 6, 7, 9, 11 and 12
  were wrong).
- He Luo (`eon_saju::analysis::heluo`): the King Wen numbers of 需 (5) and 訟
  (6) were swapped, and 世/應 were wrong for 同人, 賁, 大畜, 升 and 渙.
- Saju transit (`eon transit`): yearly and monthly luck follow the solar term in
  force at the instant, so the year changes at 立春 and the month at each 節.
  `yearlyLuck.year` is the solar-term year, `monthlyLucks` lists its twelve
  months 寅 to 丑 (February to the next January), and each month is labelled with
  the calendar month of its opening term. A solar year that starts before the
  ephemeris range is an error.
- Saju transit honours an unknown birth time and no longer reports relations
  with the noon placeholder hour pillar.
- Saju 命宮 and 身宮 follow the classical counting rules. Eon placed 命宮 three
  palaces off and 身宮 opposite, apart from eight hard-coded month and hour pairs
  (`supplementaryPillars.meta.formulaVersion` is now 2.0).
- The combined analysis lists every engine without a result in `skippedEngines`
  with its reason, and the agent and markdown outputs (`eon analyze`,
  `eon prompt`, `eon_analyze`) name those engines.
- The interpretation handbook no longer substitutes 1 for a missing numerology
  Life Path or Personal Year, which changed the persona and the timing advice.
- The interpretation handbook names only the engines that produced a result,
  claims Vedic Dhana/Raja Yogas only when one was found, and gives the Human
  Design decision directive only with a Human Design chart. The agent output no
  longer calls the decoder sources verified or lists sources of skipped engines.
- CLI and MCP birth dates keep a leading minus as a negative astronomical year
  (`-0500` is 501 BCE) instead of dropping it; dates with empty or extra parts
  are errors.
- MCP tools reject an argument of the wrong JSON type or out of range with an
  error that names it, instead of ignoring it (string coordinates silently
  produced a Seoul chart). `null` means the argument is not given.
- MCP tools reject an argument name that their input schema does not list, which
  was ignored (`latitude` for `lat` silently produced a Seoul chart). `tz` and
  `partner_tz` stay accepted, and `eon_compatibility` now lists `partner_name`.
- Lunar calendar: solar dates from 2051-01-13 to 2051-12-31 converted to invalid
  lunar days and 2051 lunar dates could not be converted back;
  `ManseryukCache::get_term_index_at` returns `None` before the first cached
  term instead of 立春.
- Numerology counts Latin letters with diacritics and ß, æ, œ, þ, ø, ł and đ in
  names, which were silently skipped.
- Vedic Bhava Lagna and Ghati Lagna advance at 0.25° and 1.25° per minute; both
  ran too fast.
- Vedic special lagnas start from the Sun at sunrise, as BPHS defines them,
  rather than from the Sun at birth, and count elapsed seconds instead of whole
  minutes (a shift of up to about one degree).
- Human Design circuit groups: 1-8, 2-14 and 20-57 are Knowing, 10-34 is
  Centering and 32-54 is Ego, which changes the circuitry group counts and the
  dominant group.
- Western composite charts compute elements, modalities and dominants from the
  composite positions instead of copying the first chart, and keep the house
  cusps and MC in zodiacal order.
- Western natal and composite charts no longer list the True Node opposite the
  South Node, and no aspect pattern rests on the South Node, which had produced
  T-Squares out of the node pair (fixtures entry `western-node-axis`). Contacts
  of other bodies with the South Node are still listed.

### Build and CI

- cargo-deny enforces the dependency policy: permissive licenses only,
  crates.io sources only, and RustSec advisories. It replaces cargo-audit.
- A CI job builds every target with the MSRV.
- Integration tests in eon-saju and eon-vedic are grouped by kind
  (`boundary`, `regression`, `differential`, `integration`, `determinism`).

## [2.3.0] - 2026-12-14

### Added

- Offline GeoNames city database (34,520 places) with Korean names and
  coordinate-to-time-zone inference (#84).
- Reproducible in-process benchmark suite with correctness checksums
  (`eon-bench`) (#79).

### Fixed

- Event searches verify convergence; their contracts are documented (#81).
- Vedic: the next sunrise is requested on the next local date (#82).
- Vedic: reports are evaluated at an explicit instant instead of the wall
  clock (#78).
- Astro: strict ayanamsa API and exact ephemeris pins (#76).
- Western: the South Node gets the North Node's speed and motion flag (#74).

### Performance

- Modern Chebyshev ephemeris, SIMD lunar and nutation series, and lazy shared
  frames (#86).
- Faster VSOP87A ephemeris, shared frames, and Vedic and Western chart paths
  (#83).
- Per-instant batch API over the shared frame (#77).
- Compact natal geometry API for Western charts (#75).

## [2.2.1] - 2026-12-14

### Performance

- Per-epoch VSOP87 terms are shared across bodies (#72).

## [2.2.0] - 2026-12-14

### Fixed

- Solar terms outside the ephemeris range return an error (#63).

### Performance

- Solar-term instants and the last Sun longitude are memoized (#62).

## [2.1.0] - 2026-12-13

### Added

- The ephemeris reaches back to 3100 BCE (#61).

## [2.0.1] - 2026-12-13

### Fixed

- Each crate ships an MIT `LICENSE` file (#60).

## [2.0.0] - 2026-12-13

### Changed

- **Breaking:** swisseph-rs is replaced with the MIT-compatible xalen-ephem
  ephemeris (#58).

### Fixed

- CI no longer uses the legacy WASM nightly toolchain configuration (#57).

## [1.0.0] - 2026-11-21

First stable release: eight engines (Saju, Vedic, Western, Zi Wei Dou Shu,
Human Design, QiMen DunJia, numerology and the Destiny Tier synthesis), the
`eon` CLI and the MCP server. See the
[release notes](https://github.com/sjkim1127/Eon/releases/tag/v1.0.0).

[Unreleased]: https://github.com/sjkim1127/Eon/compare/v2.3.0...HEAD
[2.3.0]: https://github.com/sjkim1127/Eon/compare/v2.2.1...v2.3.0
[2.2.1]: https://github.com/sjkim1127/Eon/compare/v2.2.0...v2.2.1
[2.2.0]: https://github.com/sjkim1127/Eon/compare/v2.1.0...v2.2.0
[2.1.0]: https://github.com/sjkim1127/Eon/compare/v2.0.1...v2.1.0
[2.0.1]: https://github.com/sjkim1127/Eon/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/sjkim1127/Eon/compare/v1.0.0...v2.0.0
[1.0.0]: https://github.com/sjkim1127/Eon/releases/tag/v1.0.0
