# Changelog

All notable changes to Eon are listed here. Versions follow
[Semantic Versioning](https://semver.org); every crate in the workspace is
released in lockstep with the same version. Engine result changes are also
recorded in [`crates/eon-bench/fixtures/CHANGELOG.md`](crates/eon-bench/fixtures/CHANGELOG.md).

## [Unreleased]

## [6.0.0] - 2026-12-25

Fixes for defects found by checking against classical sources and independent computation. Many of
them change results.

### Changed

Some library types changed in ways that can break code written against 5.1:

- `eon-vedic`: `VedicChart` has a new field, `midheaven_deg`. Harsha Bala scores range from 0 to 20
  (was 0 to 4), and saham `formula` strings changed.
- `eon-western`: `PerfectionKind` has a new variant, `LeavesSignBeforePerfection`; `Refranation` has
  a new field, `stationing`; `AcgParan` has a new field, `separation_deg`. New `analyze_horary_at`,
  which is needed to foresee a station.
- `eon-qimen`: `SAN_QI_ENTER_ENVOY` is renamed `SAN_QI_DE_SHI`; the old name remains, deprecated.
  Pattern ids are unchanged.

### Fixed

- Vedic Shadbala now follows BPHS ch. 27 and B. V. Raman. Drik Bala is a quarter of the drishti
  pinda, with the correct 180-300 degree curve, additive special aspects, no node aspects and no
  clamp. Saptavargaja is summed on the classical scale with moolatrikona. Ojayugma gives 15 each for
  rasi and navamsa, and Drekkana uses the occupied decanate. Dig Bala is measured by arc. The Sun's
  Ayana Bala is doubled, Mercury's declination always adds, and the Sun's Chesta Bala equals its
  undoubled Ayana Bala. The Mars-Saturn motion scores are corrected, Nathonnata varies with the time
  of day, and the year-lord and month-lord strengths are counted. Totals, Bhava Bala and some yoga
  gradings change.
- A graha's Shadbala `status` is `Strong` when its total reaches the BPHS requirement for that graha
  and `Weak` otherwise; it replaces fixed limits of 240 and 120.
- Sripati house placement: the cusps are where the houses start, and were treated as their middles.
- Vedic whole-sign house cusps are now the sidereal sign boundaries counted from the sidereal
  ascendant (they were tropical boundaries shifted by the ayanamsa), and the IC, descendant and
  midheaven rows of the varga nakshatra reports are read from the real angles.
- Tajika annual charts: the Muntha is no longer one sign early; Harsha Bala scores five points per
  place of joy (0-20), with the Moon's joy in the 3rd house, the male/female house groups and a
  night score for Mercury; the night triplicity rulers of Sagittarius to Pisces are corrected; the
  year lord is chosen by Pancha-vargiya Bala among candidates that aspect the annual ascendant, with
  the classical tie-breaks and Moon exception; and the Yash, Mitra, Mahatmya, Samartha, Bhratri,
  Gaurava, Putra, Karma, Roga, Bandhu, Mrityu, Paradesa, Vivaha, Labha, Karyasiddhi, Vanik, Preeti
  and Jadatha sahams follow Samjnatantra 3.5-3.22 (Labha: Hillajatajika). Each saham's `formula` now
  states the terms actually used for that chart, day or night.
- QiMen 玉女守門 is the value envoy door's palace with 丁 on the earth plate, and 三奇得使 is heaven 乙 over
  己/辛, 丙 over 戊/庚 or 丁 over 壬/癸, regardless of the envoy door. Palace patterns and scores change.
- Astrocartography and primary directions: sidereal time was wrong for years before -99. The paran
  search now honours `orb_deg` and no longer misses crossings in the last partial latitude step or
  near the circumpolar limit.
- Horary: prohibition names the planet that perfects first; collection of light requires both
  significators to receive the collector in an essential dignity; refranation now means the applying
  planet stationing before exactness, and leaving the sign first is reported separately.

## [5.1.0] - 2026-12-25

The readable outputs show the computed data, and reports can be cut to that data alone. No
calculation changes.

### Added

- `--no-handbook` for `analyze` and `prompt`, and `no_handbook` for the `eon_analyze` MCP tool,
  leave the interpretation handbook out of the agent and markdown reports, which makes them less
  than half as long. The JSON format refuses it.

The readable outputs now show data that was computed but only available as JSON. JSON output is
unchanged.

- `saju` text: ten gods of each pillar, five-element and ten-god percentages, void branches,
  relations between stems and branches, and the major luck cycles.
- `vedic` text: the position, house, retrogradation and combustion of every graha, the
  Vimshottari mahadashas and the current antardasha.
- `western` text: the major aspects, tightest first.
- `zwds` text: all twelve palaces with their stars, brightness, transformations and 大限 ages.
- `analyze` and `prompt` agent and markdown reports: all of the above, the saju spirit markers,
  the planets of the Western chart, the nine QiMen palaces and, for numerology, the
  personality, birthday and maturity numbers, karmic debts and pinnacle cycles. Reports are
  correspondingly longer.

### Changed

- Readable outputs are more compact: identical handbook decoders are listed once, and spirit
  markers, relations and major aspects are grouped by name.

## [5.0.1] - 2026-12-25

Fixes for defects found by a second audit. Several of them change results.

### Fixed

- **Tajika yogas** (changes results): Ithasala and Esharapha used two fixed speeds and compared
  longitudes, so only conjunctions could apply. Kamboola was reported whenever the Moon was not
  debilitated, and Khallasara only when no other yoga existed. All four now follow Charak's rules.
- **Pancha-Vargeeya Bala** (changes results): equal 6° Hadda steps, a wrong exaltation degree,
  a non-Tajika drekkana and no friendship grading are replaced by Charak's tables. Grade names
  are now Parakrami, Poorna Bali, Madhya and Alpa.
- **Mudda dasha** (changes results): the annual dasha started from the annual chart's Moon and
  ignored the age. It now starts from the natal Moon and the completed years, with the balance of
  the first period, so it has ten periods. `calculate_mudda_dasha` reads a natal chart;
  `calculate_mudda_dasha_for` is new.
- **專旺格 and 從旺** (changes results): formed in charts whose officer branches outweigh any
  complete set, such as 庚午 辛巳 庚辰 辛巳 (was 從革格, now 偏官格).
- **HeLuo 三元** (changes results): every year before 1924 counted as upper and every year from
  1984 as lower, and a birth before 立春 took the era of the new year.
- **Skipped and repeated local times** were resolved without notice. The CLI and MCP output now
  carries a warning (`warnings` in JSON).
- **Prenatal eclipses**: the kind was guessed from the node distance (2023-10-28 came out
  penumbral); it now follows the shadow geometry.
- **Behenian stars**: Antares was missing, and Zubenelgenubi and Denebola were counted.
- **Ephemeris flags** that ask for another frame or centre (J2000, topocentric and others) are
  rejected instead of ignored.
- `eon_kp_horary` rejected the `timezone` argument that every other MCP tool takes.
- The `eon iching` text output printed the Ti-Yong relation as a Rust structure.
- README: numerology pairs are compared, not scored, and `analyze -f text` is the agent format.

## [5.0.0] - 2026-12-24

The heuristic compatibility scores are gone. They were Eon's own weightings with no source to
check them against, and a number out of 100 read like a verdict. The facts they were computed
from are still reported. The Vedic Ashtakoota (36 points, a classical rule) is unchanged.

### Removed

- **Breaking:** `eon_zwds::compat::ZwdsCompatibility` no longer has `harmony_score`,
  `supportive` or `tense`, and `CrossSiHuaHit` no longer has `contribution`.
- **Breaking:** `eon_western::SynastryResult` no longer has `harmony_score`.
- **Breaking:** `eon_numerology::NumerologyCompatibility` no longer has `total_score`, and the
  pair type `NumberPairScore` is now `NumberPair`, without `score`.
- The same keys are gone from the JSON of `eon compat` and the `eon_compatibility` MCP tool
  (`harmony_score`, `supportive`, `tense`, `contribution`, `totalScore`, `score`).

### Changed

- The `summary` texts of the Zi Wei Dou Shu, Western synastry and numerology comparisons, and
  their `method_note` / `methodology`, state what was compared instead of a score. The Zi Wei
  Dou Shu summary now lists every flight into 命宮/夫妻宮, not the three with the largest weight.
- The text output of `eon compat` no longer prints the scores.

## [4.0.1] - 2026-12-24

Fixes found by comparing with published rules and other software. Several
results change for the same input.

### Fixed

- **Vedic Chara dasha:** antardashas start from the sign after the dasha sign
  and end with it (K.N. Rao); they started with the dasha sign.
- **Vedic Ashtottari dasha** (library): with the Moon in Saturn's group, each of
  its four nakshatras, Abhijit included, holds a quarter of the 10 years
  (BPHS 46.17-22).
- **Zi Wei Dou Shu patterns** following 紫微斗數全書: 雄宿朝元 needs 廉貞 at 未
  or 申 (was 寅 or 申); 泛水桃花 also applies at 亥; 梁馬飄蕩 needs a fallen 天梁;
  極居卯酉 needs a malefic; 祿衰馬困 needs 七殺 and has no `qisha` variant;
  日月夾財 also covers 武曲 in the life palace (variant `wu_qu_soul`).
- Zi Wei Dou Shu patterns following modern readings: 丹墀桂墀 needs 太陽 in a
  life palace at 辰 or 巳 or 太陰 in one at 酉 or 戌; 鈴昌陀武 needs a life palace
  at 辰 or 戌; 文桂文華 needs 文昌 and 文曲 in a life or body palace at 丑 or 未;
  祿馬交馳 and 祿馬佩印 are read from the life palace's four directions and the
  body palace. 文桂文華 was spelled 文貴文華.
- **Saju:** 天文 covers 戌 and 亥 (was 亥 only); 怨嗔 is also read from the day
  branch; 攀鞍 was written 潘鞍.
- Saju yearly luck names the 三災 years, and `eon saju` (`gwimunPairs`),
  `eon_saju` and the `agent` and `markdown` analyze reports list the natal 鬼門
  pairs. Neither was reported before.

## [4.0.0] - 2026-12-24

Major release: Human Design is removed and public library types changed
incompatibly. See "Removed" and the breaking notes below before upgrading from
3.0.0.

### Added

- `AstroEngine::find_previous_planet_sidereal_sign_entry_with` takes the
  ayanamsa as a function of time.
- Western accidental dignity of the seven classical planets after Lilly's
  table (house, direct or retrograde, speed, oriental or occidental, cazimi,
  combust and under the beams, partile aspects, besiegement, Regulus, Spica and
  Algol), with sect and hayz, and mutual receptions by any essential dignity.
  `eon western`, `eon_western` and `eon analyze` JSON carry
  `accidentalDignities` and `receptions`.
- Relocated natal chart: `eon western --relocate-city` or `--relocate-lat` with
  `--relocate-lon` (`relocate_city`, `relocate_lat`, `relocate_lon` in
  `eon_western`), and `facade::analyze_western_relocation`.
- Synastry house overlays (`a_in_b_houses`, `b_in_a_houses`) and contacts with
  the other's Ascendant and Midheaven (`angle_contacts`). The harmony score is
  unchanged.
- Vedic sensitive points: mrityu bhaga of the nine grahas and the ascendant,
  and the 64th navamsa and 22nd drekkana from the ascendant and the Moon
  (`sensitivePoints`).
- Sarvatobhadra chakra (9x9 grid, vedha by motion, natal nakshatras) and Kota
  chakra of the transit at the evaluation instant (`sarvatobhadra`, `kota`).
- KP horary by a number from 1 to 249: `eon kp-horary`, the `eon_kp_horary`
  MCP tool and `analyze_kp_horary` in `eon-service`.
- Saju reverse search (`eon saju-search`, `eon_saju_search`): the civil birth windows that give a
  set of Four Pillars at a place, by the same rules as the forward calculation.
- Zi Wei Dou Shu reverse search (`eon zwds-search`, `eon_zwds_search`): the birth dates and double
  hours with a given 命宮 or 身宮 branch, 五行局 or major stars in the 命宮.
- QiMen reports carry `strength`: 旺相休囚 of stars, doors and palaces and the 十二長生 of the plate
  stems (**breaking:** `QimenAnalysisReport` has a new field).
- City search (`eon city-search`, `eon_city_search`, `eon_core::search_cities`) and solar/lunar
  conversion under Korean or Chinese rules (`eon calendar`, `eon_calendar`).
- `eon vedic --transit-date` (`transit_date` in `eon_vedic`, `transit_time` in
  `VedicAnalysisInput`) sets the instant of the gochara and the Sarvatobhadra
  and Kota chakras; the default is still now.
- The `agent` and `markdown` formats of `eon analyze` and `eon prompt` show the
  Western accidental dignity scores and receptions, the Vedic sensitive points,
  Sarvatobhadra vedha and Kota transits, and the QiMen seasonal strength.

### Changed

- **Breaking:** `detect_triple_sihua_collisions` and
  `detect_triple_sihua_collisions_with` in `eon-zwds` take the decade in effect
  as `Option<&DaXian>` instead of the decade list.
- Sign entry instants (`eon-astro`) are whole seconds.
- **Breaking:** `SynastryResult` and `WesternAnalysisOutput` gain public
  fields, and `SynastryResult` is `#[non_exhaustive]`.
- The text output of `eon western` adds the angles, accidental dignities and
  receptions.
- **Breaking:** `VedicAnalysisOutput` has three new fields.
- **Breaking:** `AstroError` has a new `UndefinedAscendant` variant and
  `VedicAnalysisInput` a new public field.

### Removed

- **Breaking:** Human Design is gone: the `eon-human-design` crate, the
  `eon hd` and `eon penta` commands, `eon compat --system hd`, the
  `eon_human_design` and `eon_human_design_penta` MCP tools, and the Human
  Design types and functions of `eon-service`. With them go
  `ServiceError::HumanDesign`, `SynthesizedOmniAnalysis::human_design`,
  `SynthesisInput::hd_type` and one parameter of `lexicon::build_handbook`.
- `eon analyze` and `eon_analyze` combine six engines. Their JSON has no
  `humanDesign` key, and the handbook persona and synthesis text no longer use
  a Human Design type. Published `eon-human-design` versions stay on crates.io.

### Fixed

- **Vedic Narayana dasha** (`--dasha narayana`) now follows the progression of
  the sign it starts from (movable, fixed or dual, with the Saturn and Ketu
  exceptions); it listed the signs one by one for every chart.
- **Vedic Shoola dasha** always runs in zodiacal order; it ran backward for an
  even Lagna. Narayana and Shoola also compare the Lagna and 7th house by the
  textbook strength rules, which can change the starting sign.
- Saju 太極貴人 for a 戊 or 己 day stem includes 辰 and 戌.
- Saju 亡神 and 劫煞 are listed once per pillar; a second rule gave 劫煞
  branches as 亡神 for 巳酉丑 and 亥卯未 years.
- Saju luck pillars use the same 魁罡 and 白虎 pillars as the natal chart.
- The stated accuracy of Chiron and of transit times near a station matches
  what was measured against Swiss Ephemeris.
- Vedic `murtiEntryTime` no longer changes by milliseconds (or, for slow
  planets, by minutes) with the evaluation instant: the search returns a whole
  second and uses the ayanamsa of each sampled instant.
- Zi Wei Dou Shu 化祿/化忌 collisions use the 大限 in effect in the target year,
  not always the first. `build_chart`, which has no date, reports the natal
  collisions only.
- Western composite charts decide day or night from the composite Sun instead
  of always using the day formulas for the Arabian parts, and label aspects
  applying or separating instead of calling every one exact.
- The handbook no longer reads the Zi Wei Dou Shu star 天福 as 天府.
- README crate links are relative.
- Zi Wei Dou Shu collisions include the annual (流年) 四化 of the target year, so
  三化忌 (`Triple HuaJi`) can be reported.
- Western composite charts report their antiscia, midpoints and mutual
  receptions instead of empty lists.
- Horary solar conditions no longer call a planet combust across a sign
  boundary (Lilly, Christian Astrology p. 114); it is under the beams.
- At latitude ±90 the Western and Vedic engines report that the Ascendant is
  undefined instead of returning a meaningless one. `eon analyze` skips both
  there.

## [3.0.0] - 2026-12-24

Major release: the public API of the library crates changed incompatibly. See
the "Removed" and "Breaking" notes below before upgrading from 2.3.0.

### Fixed (input handling)

- Out-of-range years (solar return, Zi Wei Dou Shu target year, lunar birth year) are errors instead of crashing the CLI or the MCP server. Zi Wei Dou Shu rejects a target year before the lunar birth year and reports no 大限 past the twelfth decade.
- Options that had no effect are rejected: birth calendar options of date selection without a birth date, `year` without a Human Design return, `return_city` without a return chart, empty search lists, and Vedic dasha options without their dasha.
- Human Design connection centers serialize in a fixed order. Repeated spirit markers, the empty numerology transit header and sub-second Panchaka Rahita slots are gone.

### Added

- Numerology letter transits (physical, mental, spiritual) and essence by age,
  for the target date and, with `eon numerology --essence-from-age` /
  `--essence-to-age` (`essence_from_age` / `essence_to_age` in
  `eon_numerology`), as a table of ages.
- Numerology universal year, month and day.
- Numerology birth-date grid with the digit counts and its eight lines
  (arrows).
- `NumerologyResult` and `NumerologyAnalysisInput` gain public fields, which
  breaks code that builds them with a struct literal, and the JSON output of
  `eon numerology` and `eon analyze` grew.
- QiMen DunJia day, month and year plates (日家, 月家, 年家):
  `eon qimen --scope day|month|year`, the `scope` argument of `eon_qimen` and
  `QimenAnalysisInput::with_scope`. 用神 questions stay on the hour plate.
- QiMen 置閏 (超神, 接氣, 正授, 閏奇) beside 拆補 for the hour plate:
  `--ju-method zhirun` / `ju_method`; 拆補 stays the default.
- QiMen hidden stems (暗干) on every plate: `--hidden-stems zhishi|door` /
  `hidden_stems`.
- All 81 十干克應 stem pairs (names and auspice class only), reported per palace
  as `stemPairs`. They add no score; the 11 named formations are unchanged.
- `eon-qimen` gains public fields on `PalaceState`, `QimenPan`, `PalaceReading`
  and `QimenInsights`, and `eon-service` on `QimenAnalysisInput` and
  `QimenAnalysisRequest`, which breaks code that builds them with a struct
  literal.
- Western date-range searches: exact transit hits with retrograde pass numbers
  (`eon western --search-transits FROM --until TO`, filtered by `--bodies`,
  `--points` and `--aspects`) and solar and lunar eclipses with natal
  conjunctions and oppositions (`--search-eclipses`, `--eclipse-orb`, an Eon
  convention). Eclipses give no local visibility, central path or Saros number.
- Planetary returns of Mercury, Venus, Mars, Jupiter, Saturn and Chiron
  (`--planet-return`, `--return-after`), listing every pass of the series.
- Sidereal zodiac for Western charts and techniques (`--zodiac sidereal`,
  `--ayanamsa FaganBradley|Lahiri|Raman|Krishnamurti`, also on `eon compat`);
  sidereal returns are precession corrected.
- Grand Cross, Kite, Mystic Rectangle and Stellium aspect patterns. Charts
  list more patterns than before (a Grand Cross adds itself to its four
  T-Squares).
- The matching `eon_western` and `eon_compatibility` MCP arguments; the
  `result` of an `eon_western` eclipse search is an array.
- `eon-astro`: `find_longitude_crossings`, `series_ids`, `scan_profile`,
  `body_coverage`, `find_eclipses` and `Ayanamsa`.
- Breaking for downstream Rust code: `AspectPatternType` and `ReturnKind` gain
  variants, and `AspectPatternData` (`sign_index`, `house_number`),
  `WesternResult` (`sidereal`), `ReturnResult` (`pass`, `passes`) and
  `WesternAnalysisInput` (`zodiac`, `ayanamsa`) gain public fields. Tropical
  JSON gains fields only on Stellium patterns and planetary returns.
- Human Design line fixing: the exaltation and detriment planets of all 384
  lines (from gbevin/GatesOfHumanity, Apache-2.0) and, per activation, whether
  the chart leaves it exalted, in detriment or juxtaposed, harmonic gates
  included, with the activations that fix it.
- Human Design signature, gate names, channel names, channel energy types and
  Korean center names (`signature`, `gate_details`, `channel_details`). The
  text, agent and markdown outputs print the signature, the not-self theme and
  the names, and the `eon_human_design` MCP tool advertises line fixation.
- Da Liu Ren (大六壬), in the new `eon-liuren` crate, `facade::analyze_liuren`,
  the `eon liuren` command and the `eon_liuren` MCP tool: 天地盤, 四課, 三傳 by
  the nine methods (九宗門), 天將, 遁干, 旺衰, a basic set of 神煞 and structural
  課體 names, with options for the 貴人 table, day or night 貴人 and the 涉害
  rule. It is not part of `analyze`.
- I Ching casting, in the new `eon-iching` crate, `eon cast`, `eon hexagram`
  and the `eon_cast` / `eon_hexagram` MCP tools: lines, three coins, explicit
  seed and 梅花易數 number, sound and date-time casting with 體用; the changed,
  nuclear, opposite and reverse hexagrams; a 六爻 chart (納甲, 世應, 六親, 六神,
  伏神, 旬空, 旺衰, 月破, 暗動, 進退神) with 用神 candidates by topic; and the
  Chinese 周易 and Legge 1882 texts of all 64 hexagrams. Nothing uses the clock
  or randomness unless a moment or a seed is passed.
- `eon iching` names its hexagrams: the text output prints `#63 既濟`, and the
  JSON output (and the `eon_iching` tool) adds `hexagramNames`.
  `IChingAnalysisOutput` gains the public field `hexagram_names`, which breaks
  code that builds it with a struct literal.
- Day panchanga and muhurta windows for any date and place: tithi, nakshatra,
  yoga and karana with their start and end, amanta and purnimanta lunar month,
  samvatsara (southern, northern and Barhaspatya), ritu, ayana, moonrise and
  moonset, Rahu Kalam, Yamaganda, Gulika, Abhijit, Brahma muhurta,
  Durmuhurta, Varjya, Amrit Kala, Choghadiya, Hora, Panchaka, Panchaka Rahita,
  Tarabala and Chandrabala. Available as `eon_vedic::day_panchanga` and
  `eon_vedic::muhurta`, `facade::analyze_panchanga`, the `eon panchanga`
  command and the `eon_panchanga` MCP tool. The natal chart's panchanga is
  unchanged.
- Zi Wei Dou Shu natal stars 天德, 月德, 旬空, 截路, 空亡, 蜚廉, 破碎, 天使, 天傷 and
  年解.
- Zi Wei Dou Shu limit layers (`ZwdsChart::horoscope`): 童限 or 大限, 小限, 流年,
  流月, 流日 and 流時, each with its 命宮, ganzhi, 四化, twelve palace names and
  flow stars, plus the annual 歲前 / 將前 gods. `eon zwds --target-date`, the
  `target_date` argument of `eon_zwds`, and `tongXian` / `horoscope` in the
  output.
- 中州派 option (`ZwdsSchool::ZhongZhou`, `eon zwds --school zhongzhou`,
  `school` on `eon_zwds`): 截空, 龍德 and 大耗 replace 截路 and 空亡, 天使 / 天傷
  swap for 陰男 and 陽女, 歲前 大耗 is 歲破, 命主 follows the birth-year branch,
  and 四化 科 of 戊 / 庚 / 壬 differs. No printed primary table was read for it.
- 53 more destiny patterns (74 in total, two of them for limit layers only).
  Each hit has a `key`, the palace it is read from, an optional `variant`, a
  `broken` flag and the stars that satisfied it.
- Daily almanac (黃曆) and date selection (擇日): `eon almanac`,
  `eon select-dates`, the `eon_almanac` and `eon_select_dates` MCP tools,
  `facade::analyze_almanac` / `select_dates` and `eon_saju::almanac`. Day
  officer (建除), 黃道/黑道 deity, 二十八宿, 彭祖百忌, 沖煞, 紫白九星, 七十二候,
  宜忌 (one compiler's table, labelled `6tail`) and the twelve hours. A solar
  term counts for the whole civil date of its instant in the chosen timezone.
- 子平真詮 judgement of the month pattern (取格, 成/敗/救應 and 雜格):
  `PatternJudgement`, `FourPillars::pattern_judgement`, the
  `patternJudgement` field of the saju report and a line in the `saju` text and
  agent outputs. It is a different school from the existing structure analysis,
  which is unchanged. Code that builds `SajuReport` with a struct literal must
  add the field.
- `eon mcp` speaks MCP 2026-07-28 (`server/discover` and stateless requests
  with the `_meta` envelope) next to the `initialize` revisions 2024-11-05 to
  2025-11-25.
- MCP tools have titles and read-only annotations, declare an `outputSchema`,
  and return `structuredContent` that mirrors the text content.
- Pluto is now available over the whole planet window (about 3100 BCE to
  6000 CE). Outside the Meeus series' 1885-2099 it comes from a Chebyshev fit
  of JPL DE441 (`crates/eon-astro/data/pluto_de441.bin`, 136 KB, reproduced by
  `scripts/gen_pluto_chebyshev.py`, fit within 0.1"). Results inside 1885-2099
  are bit-identical; the two sources differ by at most 1.1" at 1885 and about
  3" at 2100, without blending. As a result, outside 1885-2099:
  - Human Design works (including transit, return, connection and penta
    charts) instead of failing;
  - Western charts include Pluto in planets, aspects, patterns and the element
    and modality balance, a Scorpio cusp is ruled by Pluto (so the chart ruler
    and dispositors can change) and `unavailable` no longer contains 9;
  - longitude and sign-ingress searches work for Pluto.
- Sun and Moon rise, set, meridian transit and civil/nautical/astronomical
  twilight: `AstroEngine::find_horizon_crossings`, `find_twilight_crossings`
  and `find_culminations` (`eon-astro`), `facade::analyze_sun_moon`
  (`eon-service`), the `eon rise-set` command and the `eon_rise_set` MCP tool.
  The Vedic natal sunrise is unchanged.
- Julian calendar birth input: `--julian` (`--partner-julian`), the `julian`
  argument of the MCP tools and `AnalysisInput::is_julian`. The date is a
  proleptic Julian date with the year starting on 1 January; it is converted
  once and every engine reads the Gregorian date. `eon_core::calendar` has the
  conversions.
- Chinese lunar calendar: `--lunar-calendar chinese`
  (`--partner-lunar-calendar`), the `lunar_calendar` MCP argument and
  `AnalysisInput::lunar_calendar`, for lunar input and Zi Wei Dou Shu
  (`LunarCalendar::from_solar_with` / `to_solar_with`,
  `ZwdsOptions::lunar_standard`). Korean stays the default. "Chinese" means the
  modern astronomical rules on the Beijing meridian, not a reconstruction of
  historical dynastic calendars.
- `AnalysisMeta` reports a non-Gregorian input calendar as `inputCalendar`, and
  the report headers name it next to the Gregorian date.
- New crate `eon-tz`: IANA tzdata 2026f in rearguard form, compiled in (vendored
  `chrono-tz` runtime and generator), re-exported as `eon_core::tz`, with
  `BirthInfo::time_zone`.
- `eon-vedic`: eight conditional nakshatra dashas
  (`prediction::conditional`: Shodashottari, Dwadashottari, Panchottari,
  Shatabdika, Chaturashiti, Dwisaptati, Shashtihayani, Shattrimsha) with their
  applicability conditions; the Sthira (with the Brahma graha), Drig and Sudasa
  sign dashas with antardashas; the Sudarshana Chakra year
  (`prediction::sudarshana`); and the Patyayini dasha of the annual chart
  (`TajikaReport::patyayini_dasha`).
- `eon-vedic`: a catalog of 138 classical yogas (`analysis::yoga_catalog`:
  Nabhasa, Moon, Sun, lagna, named, raja, dhana, daridra and the two sets of
  bhava yogas), each with a stable id, category and source verse.
  `YogaEngine::check_yogas_with` takes the native's gender for Mahabhagya.
- `eon vedic --dasha`, `--dasha-levels`, `--drig-years` and `--brahma-sign`, the
  matching `eon_vedic` MCP arguments (`dashas`, `dasha_levels`, `drig_years`,
  `brahma_sign`), and `conditionalDashaApplicability` in every Vedic result.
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
- Saju 胎息 (`SupplementaryPillars::taixi`; `formulaVersion` is now 2.1) and
  小運 (`analysis::minor_luck`, counted from the hour pillar by default or from
  丙寅 / 壬申), in the report, in `eon transit` (`minorLuck`) and as
  `--minor-luck <hour|fixed>` on `eon saju` / `eon transit` (`minor_luck` on the
  `eon_saju` and `eon_saju_luck` MCP tools).
- 36 more Saju spirit markers (神煞), from 天德合 and 國印 to 童子煞, 孤鸞 and
  九醜. Their 吉/凶 level is static and their `reasons` name the rule that
  matched.
- 拱 / 夾 (`impliedBranches`) and 伏吟 (`repetitions`) in the Saju relationship
  analysis, 伏吟 events in yearly, monthly, daily and hourly luck, and
  `luckRepetitions` for the current major and minor luck.
- 調候 from 窮通寶鑑 for all ten day stems and twelve months
  (`analysis::tiaohou`, `SajuReport::tiaohou`), with where each listed stem
  shows (透干) or hides (藏干) in the chart.

### Removed

- Removed the heuristic Destiny Tier scoring layer (`eon tier` command,
  `services::tier`, `facade::analyze_destiny_tier*`, `TierResult`,
  `OmniDestinyTierInput`, `DestinyTierRequest`, `SynthesizedOmniAnalysis::tier`,
  the `destiny_tier` example, and `docs/TIER.md`). Eon now exposes the 7
  domain calculation engines directly without a composite tier score.

### Changed

- Breaking for Rust users of `eon-human-design`:
  `ExaltationDetriment.exaltation_planet` and
  `LineFixation.exaltation_planet` are now `exaltation_planets`,
  `ExaltationDetriment` no longer implements `Deserialize`, and
  `LineFixation` and `HumanDesignResult` have new fields, so struct literals
  must be updated. JSON written by earlier versions still deserializes.
- `eon hd -f text` lists centers, channels and gates by name, one channel per
  line, and `Line Fixing` shows only fixed activations. Connection, overlay and
  `compat` text name channels and centers.
- Zi Wei Dou Shu output grows: ten more stars per chart (13 new `ZwdsStar`
  variants), more patterns, and the 身宮 is read by some of them. `機月同梁` can
  appear twice (with and without the `surround` variant), and `石中隱玉`,
  `馬頭帶劍` and `陽梁昌祿` now also cover the wider conditions.
- Breaking for struct literals and exhaustive matches: new fields on
  `ZwdsOptions` (`school`), `ZwdsChart` (`options`), `DestinyPattern`,
  `ZwdsAnalysisInput` (`school`, `target_time`) and `ZwdsAnalysisOutput`
  (`tong_xian`, `horoscope`); new variants in `ZwdsStar`, `SuiQian` and
  `ZwdsError`.
- In the 童限 (ages below the bureau number) `daxianSiHua` is now absent and
  `tongXian` is set; `currentDaxian` is still the first decade, not yet in
  effect.
- `eon mcp` answers a client that asks for 2025-03-26 or later with that
  revision (2025-11-25 for an unknown one) instead of 2024-11-05. The `content`
  of tool results is unchanged.
- Time zones now come from tzdata 2026f (rearguard form) instead of the 2025b
  data of `chrono-tz`. This changes results for births in the affected zones and
  can alter downstream replays (ANANKE):
  - 49 zone names give a different offset from 2025b for some instant:
    - from 20 September 2026: `Africa/Casablanca`, `Africa/El_Aaiun` (+1 to +0);
    - from 1 November 2026: `America/Edmonton`, `Canada/Mountain`,
      `America/Inuvik`, `America/Yellowknife` (-7 to -6), `America/Vancouver`,
      `Canada/Pacific` (-8 to -7), `America/Winnipeg`, `Canada/Central`,
      `America/Rainy_River` (-6 to -5), and `America/Havana`, `Cuba` (-5 to -4,
      to March 2027);
    - 1965-1966 summer time dates: `America/Araguaina`, `America/Bahia`,
      `America/Belem`, `America/Boa_Vista`, `America/Campo_Grande`,
      `America/Cuiaba`, `America/Eirunepe`, `America/Fortaleza`,
      `America/Maceio`, `America/Manaus`, `America/Noronha`,
      `America/Porto_Acre`, `America/Porto_Velho`, `America/Recife`,
      `America/Rio_Branco`, `America/Santarem`, `America/Sao_Paulo`,
      `Brazil/Acre`, `Brazil/DeNoronha`, `Brazil/East`, `Brazil/West`;
    - 1953-1975: `America/Tijuana`, `America/Ensenada`,
      `America/Santa_Isabel`, `Mexico/BajaNorte`;
    - other past dates: `America/Bogota` (May 1992), `Asia/Tehran`, `Iran`
      (May 1979), `Eire`, `Europe/Dublin` (autumn 1925), and `Europe/Chisinau`,
      `Europe/Tiraspol` (the hour of each change from 2022);
    - `CST6CDT`, `EST5EDT`, `MST7MDT` and `PST8PDT` lose their city history
      (local mean time and local summer time before 30 October 1966).
  - The rearguard form moves the split between standard and summer time (the
    total offset is the same) for `Europe/Dublin`, `Africa/Casablanca`,
    `Africa/El_Aaiun`, `Africa/Windhoek`, `Europe/Prague` and
    `Europe/Bratislava`. Zi Wei Dou Shu, which reads the standard clock, and
    `meta.isDst` change there: an Irish winter birth is no longer one hour
    off. For Casablanca and El Aaiun in 2018-2026 the rearguard form calls +01
    summer time, so that clock is +00, although Morocco calls +01 its standard
    time.
- `BirthInfo::parse_timezone` is deprecated in favour of `time_zone` and is
  behind the default feature `chrono-tz-compat` of `eon-core`; the workspace
  crates build without `chrono-tz`.
- A birth time skipped by a spring-forward change keeps the zone's own standard
  meridian. It used to fall back to 135° E, which moved true solar time by hours
  (`2024-03-10 02:30` in New York).
- A lunar birth takes the standard meridian of its Gregorian date, not of the
  lunar date's digits.
- `AnalysisInput`, `AnalysisRequest`, `AnalysisMeta`, `ZwdsOptions`, the CLI's
  `BirthArgs`/`PartnerArgs` and `PreparedBirthContext` have new public fields;
  struct literals of these types need them.
- Library breaking changes in `eon-vedic`: `YogaResult` has the new fields
  `id`, `category`, `source`, `superseded` and `afflicted`, and its `quality`
  and `strength_percentage` are `Option`s (catalog yogas are not scored);
  `YogaType` has the new variant `Classical`; the `YogaCondition` variants of
  the replaced rules are gone; `RasiDashaPeriod` has the new fields
  `balance_years` and `sub_periods`. `VedicAnalysisInput`,
  `VedicAnalysisOutput` and `TajikaReport` in `eon-service` / `eon-vedic` have
  new fields, so struct literals must be updated.
- `eon_service::lexicon::synthesis::generate_synthesis` takes a `SynthesisInput`
  that says which engines ran, in place of seven positional arguments.
- Numerology converts a lunar birth date (`--lunar`, `--leap`) to the Gregorian
  date instead of rejecting it; `meta.inputTime` keeps the lunar date and
  `meta.correctedTime` holds the converted one.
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
- The Saju 調候 (Johu) Yongshin now comes from the 窮通寶鑑 table and is always
  present, so the primary Yongshin element can differ for charts where Johu
  outranks the others (a thermal or humidity index of 30 or more).
- API: `SpiritMarker` has 36 more variants, which breaks exhaustive matches,
  and new public fields break struct literals of `SupplementaryPillars`,
  `RelationshipAnalysis`, `SajuReport`, `SajuAnalysisInput`,
  `SajuAnalysisRequest` and `TransitAnalysisOutput`.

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

- `eon-zwds` brightness in 酉: 太陽 is 平 (was 陷), 太陰 旺 (was 不) and 七殺 旺
  (was 廟).
- QiMen DunJia: the centre stem now travels with 天禽 and 天芮, which changes
  every plate. Palace 5 has no heaven stem or star any more; the palace holding
  天芮 carries `lodgedStar` and `lodgedHeavenStem`, and palace 2 of the earth
  plate carries `lodgedEarthStem`. Formations consider the lodged stems, so
  formations, palace scores and question readings can change.
- QiMen DunJia: when the 旬首 is in palace 5, the 值使 now counts from 5 instead
  of 2. This changes the door plate in 96 of the 1,080 ju and pillar
  combinations.
- The Grand Trine and Grand Cross interpretations of `eon analyze` were never
  shown, because the pattern names are spelled with a space.
- The agent format of `eon analyze` names the bodies of each aspect
  configuration instead of only its type.
- `eon mcp` no longer answers notifications or reads a JSON array as a request,
  answers a message that is not a request with -32600, and survives a line that
  is not UTF-8 (it used to stop reading).
- Vedic Chara Dasha years are now counted by the footedness of the sign, and
  the Scorpio and Aquarius co-lord is chosen by the full order of rules. Chara
  periods change for many charts.
- Vedic Narayana Dasha now applies the exaltation (+1) and debilitation (-1)
  adjustment and no longer clamps the result to 1..=12 years, so periods change.
- Vedic yoga corrections, which change the reported yogas: Nabhasa yogas count
  the seven grahas and Sankhya yogas apply only without another Nabhasa yoga;
  the Ashraya yogas are named Rajju, Musala and Nala; Parivartana is Dainya when
  a 6th, 8th or 12th lord is involved, else Khala with a 3rd lord, else Maha;
  Harsha, Sarala and Vimala accept any of the 6th, 8th and 12th houses;
  Vasumathi needs Mercury, Jupiter and Venus; Sakata is cancelled by a Moon in a
  kendra; Sunapha and Anapha are not reported together with Durudhara; and
  Kemadruma follows BPHS 37.11-13.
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
- Saju 天德 was wrong for the 卯, 午, 酉 and 子 months, whose 天德 is a branch
  (申, 亥, 寅, 巳).
- Saju 天乙貴人 of a 辛 day or year stem is 寅 and 午, not 丑 and 未.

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

[Unreleased]: https://github.com/sjkim1127/Eon/compare/v6.0.0...HEAD
[6.0.0]: https://github.com/sjkim1127/Eon/compare/v5.1.0...v6.0.0
[5.1.0]: https://github.com/sjkim1127/Eon/compare/v5.0.1...v5.1.0
[5.0.1]: https://github.com/sjkim1127/Eon/compare/v5.0.0...v5.0.1
[5.0.0]: https://github.com/sjkim1127/Eon/compare/v4.0.1...v5.0.0
[4.0.1]: https://github.com/sjkim1127/Eon/compare/v4.0.0...v4.0.1
[4.0.0]: https://github.com/sjkim1127/Eon/compare/v3.0.0...v4.0.0
[3.0.0]: https://github.com/sjkim1127/Eon/compare/v2.3.0...v3.0.0
[2.3.0]: https://github.com/sjkim1127/Eon/compare/v2.2.1...v2.3.0
[2.2.1]: https://github.com/sjkim1127/Eon/compare/v2.2.0...v2.2.1
[2.2.0]: https://github.com/sjkim1127/Eon/compare/v2.1.0...v2.2.0
[2.1.0]: https://github.com/sjkim1127/Eon/compare/v2.0.1...v2.1.0
[2.0.1]: https://github.com/sjkim1127/Eon/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/sjkim1127/Eon/compare/v1.0.0...v2.0.0
[1.0.0]: https://github.com/sjkim1127/Eon/releases/tag/v1.0.0
