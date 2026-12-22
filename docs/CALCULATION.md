# Calculation Specifications (Calculation Details)

This document describes the temporal calibration, true solar time adjustments, and astronomical rules implemented to derive exact Four Pillars GanZi.

## 1. True Solar Time (Local Meridian) Correction

Adjusts for the longitudinal deviation between standard time zones (e.g. Korea Standard Time UTC+9, 135.0°E) and the subject's actual birthplace longitude.

- **Formula**: `Standard Time - (Standard Meridian - Birth Longitude) * 4 minutes`
- **Optional Equation of Time (EoT)**: opt-in via `--eot` (CLI), `eot` (MCP `eon_saju`),
  `BirthInfo::with_equation_of_time(true)`, `SajuInput::with_equation_of_time(true)`, or
  `SajuAnalysisInput::with_equation_of_time(true)`. When enabled, Meeus's analytical EoT
  (`eon_core::equation_of_time_minutes`, apparent minus mean solar time, roughly −14 min in
  mid-February to +16 min in early November) is rounded to the nearest minute and added to
  the longitude-corrected clock time. Off by default to preserve existing pillar boundaries.
- **Example (Ansan, 126.8°E)**:
  - `(135.0 - 126.8) * 4 = 32.8 minutes` (~33 min difference)
  - Solar noon occurs 33 minutes later than standard meridian noon; hence **33 minutes are subtracted** from local clock time before pillar derivation.

## 2. Year Pillar Solar Transition on Li Chun (立春)

The year boundary is determined astronomically by Li Chun (solar ecliptic longitude exactly 315°), rather than Gregorian January 1 or Lunar New Year.

- Birth before exact Li Chun timestamp: preceding year GanZi.
- Birth at or after exact Li Chun timestamp: current year GanZi.

## 3. Rat Hour (子時) Handling

The engine supports the standard Early Rat Hour system (and configurable Night Rat Hour):

- **Early Rat Window**: 23:00 to 01:00 (after true solar time adjustment).
- **Day Pillar**: At 23:00, the Day Pillar advances to the next day.
- **Hour Pillar**: The corresponding Zi hour GanZi (Jia-Zi, Bing-Zi, etc.) is sequentially applied.

## 4. Month Pillar Solar Term Boundaries

Each seasonal month begins at the entry of the corresponding major solar term (e.g. JingZhi for Mao month, QingMing for Chen month).

- The engine calculates exact minute-level solar term crossings from the VSOP87 solar longitude of `eon-astro` to assign the Month branch.

## 5. Daylight Saving Time

True solar time is derived from the *standard* (non-DST) clock. The engine removes the DST shift in
effect at the local birth time (`BirthInfo::dst_offset_minutes`) before applying the longitude
correction, so e.g. Seoul 1988-07-01 12:00 (UTC+10) is 11:00 standard time and about 10:28 true solar
time. Year and Month pillars use the absolute UTC instant and are unaffected. Zi Wei Dou Shu uses the
standard clock without the longitude shift. Local times that do not exist (the spring-forward gap) are
moved forward by one hour.

## 6. Unknown Birth Time

When only a date is supplied (`AnalysisInput.unknown_time`, set by the CLI/MCP for date-only input):

- Saju runs on three pillars (the Hour pillar, 得時, 命宮 and 身宮 are omitted; the strength score is
  rescaled to the remaining criteria). The Day pillar is computed from a noon placeholder and never
  rolls over at 23:00. Major Luck start age assumes a noon birth and may move by a few months.
- Vedic, Western, Zi Wei Dou Shu, Human Design, QiMen and I Ching (HeLuo) need the ascendant, houses
  or an hour-based chart and return `BirthTimeRequired`; the omni analysis lists them in
  `skippedEngines`.

## 6a. Major Luck (大運) in Yearly Lookups

Major luck cycles begin on an exact instant (`MajorLuck.start_date`: 3 days = 1 year from birth to
the next/previous solar term, then every 10 × 365.2425 days). That instant usually falls in the
middle of a calendar year, so `MajorLuckAnalysis::cycle_for_year` assigns each saju year the cycle
that governs **the majority of that year**: the cycle in force at ~Aug 4, the midpoint between two
Ipchun.

Example: a cycle starting 2027-12-27 first governs 2028; 2027 still belongs to the previous cycle.
Years before the first cycle use the natal month pillar.

`MajorLuckAnalysis::cycle_at` answers the exact-instant question, and `at_age` remains for callers
that really have an integer age, such as `LuckAnalysis::current_major_luck`;
`LuckAnalysis::major_luck_for_year` is the year-based counterpart.

## 7. QiMen DunJia Conventions (轉盤 時家奇門, 拆補)

Verified by hand-derived reference pans in `crates/eon-qimen/src/builder/tests.rs`:

- Ju table: the standard 24-term table (陽遁 冬至–芒種, 陰遁 夏至–大雪), upper/middle/lower yuan from
  the 15-day 符頭 cycle (甲子, 己卯, 甲午, 己酉).
- Earth plate: 戊己庚辛壬癸丁丙乙 laid forward (陽遁) or backward (陰遁) from the Ju palace in 洛書 order.
- 值符/值使 from the 旬首 stem's palace; the star plate and door plate rotate on the ring
  坎1–艮8–震3–巽4–離9–坤2–兌7–乾6; deities start at the 值符 star's palace (clockwise for 陽遁,
  counter-clockwise for 陰遁).

School-dependent choices the engine currently makes (not verified against a single authority):

- The solar term is taken at the birth instant, not at the 符頭 day (a strict 拆補 reading may differ
  during the days between a term and the next 符頭).
- The centre palace 5 is entrusted to 坤2 (天禽 stays in the centre; the 值使 count starts from 2
  when the 旬首 is in the centre).
- The hour pillar comes from true solar time, whereas many QiMen tools use the standard clock.

## 7a. QiMen Reading (空亡, 馬星, 格局, 用神)

Computed by `eon_qimen::analysis` on top of the plate of section 7. Everything is a heuristic over
classical tables (《煙波釣叟歌》, 《奇門遁甲統宗》 as summarised in modern manuals); schools disagree on
details, so the scores rank the palaces of one plate against each other and are not a prediction.

- **空亡 (void)**: the two branches after the last branch of the ten-day 旬 of the hour and of the day
  pillar (甲子旬 戌亥, 甲戌旬 申酉, 甲申旬 午未, 甲午旬 辰巳, 甲辰旬 寅卯, 甲寅旬 子丑). Branches map to
  palaces by the Later Heaven arrangement (子 Kan1, 丑寅 Gen8, 卯 Zhen3, 辰巳 Xun4, 午 Li9, 未申 Kun2,
  酉 Dui7, 戌亥 Qian6). A void palace keeps half of its door, star and deity score (integer division).
- **馬星 (horse star)**: of the hour branch: 申子辰 寅, 寅午戌 申, 巳酉丑 亥, 亥卯未 巳.
- **Palace score** = door + star + deity (halved in a void palace) - 2 when the door's element
  controls the palace's element (門迫) + 2 per auspicious and - 2 per inauspicious formation in the
  palace. Doors: 開休生 +2, 景杜 0, 傷驚 -2, 死 -3. Stars: 輔心 +2, 禽任沖 +1, 英柱 -1, 蓬芮 -2.
  Deities: 值符 +2, 九天九地太陰六合 +1, 螣蛇玄武 -1, 白虎 -2. Verdict: >=3 very auspicious,
  >=1 auspicious, > -1 neutral, > -3 inauspicious, otherwise very inauspicious.
- **Formations**: heaven stem over earth stem (青龍返首 戊/丙, 飛鳥跌穴 丙/戊, 太白入熒 庚/丙,
  熒入太白 丙/庚, 青龍逃走 乙/辛, 白虎猖狂 辛/乙, 螣蛇夭矯 癸/丁, 朱雀投江 丁/癸, 大格 庚/癸,
  小格 庚/壬, 刑格 庚/己); 三奇升殿 (乙 in 震, 丙 in 離, 丁 in 兌); 三奇入墓 (乙 in 坤, 丙 in 乾,
  丁 in 艮); 六儀擊刑 (戊 in 震, 己 in 坤, 庚 in 艮, 辛 in 離, 壬癸 in 巽); 三奇得使 and 玉女守門 (a wonder
  stem in the palace of the value envoy door; 丁 is the jade maiden); all nine escapes
  (天遁 丙/丁+生門, 地遁 乙/己+開門, 人遁 丁+太陰+休門, 神遁 丙+九天+生門, 鬼遁 丁+九地+杜門,
  風遁 乙+開/休/生門 in 巽4, 雲遁 乙/辛+開/休/生門, 龍遁 乙+開/休/生門 in 坎1 or over 癸,
  虎遁 乙/辛+休/生門 in 艮8 or 庚+開門 in 兌7); 三詐 (真詐/重詐/休詐: wonder+開/休/生門+太陰/九地/六合);
  五假 (天假 wonder+景門+九天, 地假 丁/己/癸+杜門+九地/太陰/六合, 人假 壬+驚門+九天,
  神假 丁/己/癸+傷門+九地, 鬼假 丁/己/癸+死門+九地); 天乙飛宮 (值符 over earth 庚) and
  天乙伏宮 (heaven 庚 over the earth-plate position of the hour xun head);
  年格/月格/日格/時格 (heaven 庚 over the earth-plate position of that pillar's stem; 甲 uses the xun
  head); 伏吟/反吟 of the stars and of the doors (every one at home / every one opposite); and
  五不遇時 (the hour stem is the same-polarity controller of the day stem). The centre palace is
  skipped.
- **用神**: the querent is the palace of the day stem (日干宮) and the matter of the hour the palace
  of the hour stem (時干宮); 甲 hides under its xun head and a stem in the centre is entrusted to Kun 2.
  Per question: wealth 生門 and heaven 戊; career 開門 and the 值符 deity; marriage heaven 乙 for a man
  or 庚 for a woman and 六合; health 天心; travel the envoy door and the horse palace; lawsuit the
  opponent's (hour stem) palace; study 景門, 天輔 and heaven 丁; general the envoy door and the hour
  stem palace. The overall score is half the querent's plus half the mean 用神 score (a lawsuit: the
  querent's score minus the opponent's). A 用神 that is not on the plate (or only in the centre) is
  left out.
- **Divination chart**: `--at` casts the same plate for any moment with the true-solar-time
  convention used for births; there is no separate query-time rule set.

## 8. Other School-Dependent Choices

- Zi Wei Dou Shu: by default, leap-month births use the lunar month number only and late-Zi
  (晚子時, 23:00–23:59) does not shift the day. Both school rules are available as opt-in fields on
  `eon_zwds::chart::ZwdsOptions` via `build_chart_with_options` (`LeapMonthRule::SplitAtDay15`
  advances days 16+ to the next month; `late_zi_day_shift` advances 23:00–23:59 to the next day).
- Zi Wei Dou Shu palace names run counter-clockwise from 命宮 (命宮 in 子 puts 兄弟 in 亥, 夫妻 in 戌,
  ..., 父母 in 丑), whereas 大限 and the 十二神 run along the branch order for 陽男·陰女 (順行).
  (Earlier versions mirrored the palace names; 財帛 and 官祿 were swapped.)
- Zi Wei Dou Shu twelve-god groups (`PalaceData::twelve_gods`): 長生 starts at 申 for 水二局/土五局,
  亥 for 木三局, 巳 for 金四局, 寅 for 火六局; 博士 starts at 祿存; both run 順行 for 陽男·陰女 and 逆行 for
  陰男·陽女 (year-stem polarity × gender). 將前 starts at 將星 (寅午戌 → 午, 申子辰 → 子, 巳酉丑 → 酉,
  亥卯未 → 卯) and 歲前 at 歲建 in the birth-year palace; both always run 順行. These are the natal
  placements; the groups are an annotation and do not enter pattern or 合盤 logic. Some schools
  (中州派) call the 歲前 大耗 "歲破"; the engine uses 大耗.
- Zi Wei Dou Shu 小限: age 1 (虛歲, counted from the **lunar** birth year, so a January/February birth
  before the lunar new year is already age 2 in the following Gregorian year) starts at 辰 for 寅午戌, 戌
  for 申子辰, 未 for 巳酉丑, 丑 for 亥卯未; males advance along the branch order, females go backwards.
  The same nominal age now selects the current 大限 (previously the Gregorian year difference).
- Zi Wei Dou Shu 斗君: start at the 太歲 (target-year branch) palace as month 1, count backwards to the
  lunar birth month, then forwards to the birth-hour branch (子 = 0). Leap months use their month number.
  The engine does not re-anchor 流月 on the 斗君 by default (流月 starts from the 流年 palace);
  `eon_zwds::monthly_daily::calculate_liuyue_from_doujun` provides the 斗君-anchored school option.
- Zi Wei Dou Shu 大限四化 = the four transformations of the current 大限 palace stem, landing on the
  palaces that hold the transformed stars in the natal chart (`ZwdsChart::daxian_si_hua`).
- Vedic D6 (Shashtamsa): odd signs start from the sign itself, even signs from the 6th sign from it.

## 9. Two-Person Comparisons

- **Western synastry harmony (`SynastryResult::harmony_score`)**: 0-100 balance between supportive
  (trine, sextile, conjunction) and tense (square, opposition, conjunction involving Mars, Saturn or
  Pluto) inter-chart aspects. Each aspect is weighted by orb tightness and by the importance of the
  two bodies (Sun/Moon 3, Mercury/Venus/Mars/Ascendant 2, Jupiter/Saturn 1.5, others 1); the score is
  `50 + 50 * (supportive - tense) / (supportive + tense)`, or 50 with no aspects. It is a heuristic
  balance, not a verdict. (Earlier versions added a flat +4/-3 per aspect and saturated at 0 or 100.)
- **Vedic Ashtakoota**: scored as groom (male) versus bride (female). `compat` uses the stated
  genders when they differ, otherwise the first person is the groom.
- **Zi Wei Dou Shu 合盤 (`eon_zwds::compat`)**: heuristic, no canonical score exists. The stems of each
  person's 命宮 and 夫妻宮 fly their 四化 into the other person's chart (each star lands in the palace
  that holds it there). Every flight scores `type × palace`: 化祿 +1.0, 化科 +0.75, 化權 +0.5 (supportive),
  化忌 −1.5 (tense); landing in 命宮/夫妻宮 ×3, 福德宮 ×2, any other palace ×1. The score is
  `50 + 50 × (supportive − tense) / (supportive + tense)` (50 when nothing lands). Stars shared by the
  two 命宮/夫妻宮 pairs are listed but not scored.
- **Saju compatibility (`SajuCompatibilityAnalysis`)**: lists the classical stem and branch
  relations found between the two charts: stem/six combinations, stem/branch clashes, self and
  three-branch punishments (cross-chart 寅巳申 / 丑戌未), harms, destructions, cross-chart
  three-branch alliances (三合 / 三會, reported only when both charts contribute a required
  branch), and hidden-stem combinations (暗合). It reports the interactions without inventing a
  numeric score.
- **House systems**: names are matched exactly (Placidus, Koch, WholeSign, Equal, Porphyry,
  Regiomontanus, Campanus, Alcabitius, Morinus, Topocentric, or the Swiss Ephemeris letter). Unknown
  names are rejected rather than mapped to another system.

## 10. Western Timing Techniques and Natal Extras

All techniques are tropical and use the VSOP87 / ELP2000 positions of `eon-astro`.

- **Transits**: the sky at the target instant over the *natal* chart (houses stay natal). Orbs
  are school-dependent: Moon 1°, Sun/Mercury/Venus/Mars 2°, Jupiter to Pluto 3°, nodes/Lilith/Chiron
  1.5°, sextiles 25% tighter. Only the five major aspects are used; the targets are the natal planets
  (without the derived South Node), the Ascendant and the Midheaven.
- **Solar / lunar return**: the instant the Sun (Moon) is back on its natal longitude, found by Newton
  iteration. The solar return belongs to the calendar year given (the one that contains the birthday).
  The lunar return is the first one on or after the date. The return chart can be cast for a
  different place (relocation); the aspects to the natal chart use 5° orbs (4° sextile) because the
  two charts are compared as static pictures.
- **Solar arc**: arc = secondary-progressed Sun minus natal Sun, added to every natal point and to
  the Ascendant and Midheaven. Aspects between directed and natal points use a 1° orb.
- **Annual profection**: the Ascendant advances one sign (and one house) per completed year of life
  (age = elapsed time / 365.2425 days). The lord of the year is the *traditional* ruler of the
  profected sign (Mars for Scorpio, Saturn for Aquarius, Jupiter for Pisces).
- **Antiscia**: mirror across the Cancer/Capricorn axis (180° - longitude); contra-antiscia across the
  Aries/Libra axis (360° - longitude). Contacts within 1°, each pair listed once.
- **Mutual reception**: two of the seven classical planets in each other's domicile signs
  (traditional rulerships). Exaltation-based receptions are not reported.
- **Midpoints**: the shorter-arc midpoint of every pair among Sun to Pluto, True Node, Ascendant and
  Midheaven; a third body on it on the 90° dial (which merges the 0/45/90/135/180° contacts) within
  1° is reported, tightest first, at most 40.
- **Full essential dignities (`eon_western::dignities`)**: Domicile (+5), Exaltation (+4),
  Dorothean Triplicity (+3 day/night + participating ruler), Egyptian and Ptolemaic Terms/Bounds
  (+2), Chaldean Faces/Decans (+1), Detriment (−5), Fall (−4), and peregrine status.
- **Extended lots (`eon_western::dignities::calculate_extended_lots`)**: 7 Hermetic Lots plus 7
  classical Arabic Lots (14 total) with day/night reversals.
- **Harmonics, Davison, Firdaria, Fixed Stars, Prenatal Eclipses (`eon_western::classical`)**:
  `n`-th harmonic charts, midpoint time/location Davison charts (antimeridian-safe), 75-year
  day/night Firdaria with 7-planet sub-periods, 22 Royal/Behenian fixed stars with IAU J2000.0
  precession, and backward search for prenatal solar/lunar eclipses.
- **Horary Astrology (`eon_western::horary`)**: William Lilly considerations before judgment
  (early/late Ascendant, Saturn in 1st/7th, Via Combusta, Void-of-Course Moon), solar conditions
  (Cazimi 17′, Combust 8.5°, Under the Beams 17°), significator assignment, and perfection analysis
  (Direct Application, Prohibition, Refranation, Translation of Light, Collection of Light, Mutual
  Reception).
- **Astrocartography / ACG (`eon_western::acg`)**: exact equatorial `(RA, Dec)` meridian (`MC`/`IC`)
  and horizon (`ASC`/`DSC`) lines using Meeus Ch. 12 GMST, paran latitude crossings, and nearest-line
  relocation proximity lookup.
- **Hellenistic & Modern Extensions (`eon_western::hellenistic`)**: Zodiacal Releasing (Valens L1–L4
  with *Loosing of the Bond*), Almuten Figuris (5 Hylegic points + house/day/hour rulers),
  Dodecatemoria (12th/13th parts), Declinations (Parallel/Contra-Parallel & OOB), Chaldean Planetary
  Hours, Marc Edmund Jones Chart Shapes, Dispositor Trees, 8-fold Lunar Phase, and Lunation /
  Station / Ingress event finders.
- **Primary Directions (`eon_western::primary_directions`)**: Placidus/semi-arc equatorial Direct
  and Converse directions to MC and ASC with Naibod, Ptolemy, and Cardan keys.
