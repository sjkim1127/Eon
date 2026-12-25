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
moved forward by one hour when converted to UTC, and a time that occurs twice (the fall-back overlap)
is read as the earlier one. The CLI and MCP tools report both with a `warnings` entry
(`eon_service::birth::local_time_warning`).

## 6. Unknown Birth Time

When only a date is supplied (`AnalysisInput.unknown_time`, set by the CLI/MCP for date-only input):

- Saju runs on three pillars (the Hour pillar, 得時, 命宮 and 身宮 are omitted; the strength score is
  rescaled to the remaining criteria). The Day pillar is computed from a noon placeholder and never
  rolls over at 23:00. Major Luck start age assumes a noon birth and may move by a few months.
  小運 counted from the hour pillar is left out, and the 調候 cells that change at 夏至 or 秋分
  are read for noon.
- Vedic, Western, Zi Wei Dou Shu, QiMen and I Ching (HeLuo) need the ascendant, houses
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

## 7. QiMen DunJia Conventions (轉盤)

Verified by reference plates in `crates/eon-qimen/src/builder/` and
`crates/eon-service/src/tests/qimen_scopes.rs`:

- Ju table: the standard 24-term table (陽遁 冬至–芒種, 陰遁 夏至–大雪), upper/middle/lower yuan from
  the 15-day 符頭 cycle (甲子, 己卯, 甲午, 己酉).
- Earth plate: 戊己庚辛壬癸丁丙乙 laid forward (陽遁) or backward (陰遁) from the Ju palace in 洛書 order.
- The plate is led by the pillar of its scope (hour by default). 值符/值使 come from the palace of
  that pillar's 旬首儀; the star plate and door plate rotate on the ring
  坎1–艮8–震3–巽4–離9–坤2–兌7–乾6; deities start at the 值符 star's palace (clockwise for 陽遁,
  counter-clockwise for 陰遁).
- Centre palace 5: 天禽 has no place on the ring and rides with 天芮, so that palace has two heaven
  stems (its own and the lodged centre stem); palace 2 of the earth plate likewise holds two stems.
  Palace 5 keeps its own earth stem and has no heaven stem, star, door or deity. The centre always
  lodges in 坤2. The 值使 counts palace numbers from the actual 旬首 palace, 5 included, and only a
  landing on 5 moves to 2.

Ju of the hour plate:

- **拆補** (default): the solar term in force at the instant and the yuan of the day pillar.
- **置閏** (`--ju-method zhirun`): yuan cycles of 15 days headed by an 上元符頭 are assigned to the
  terms in order, anchored at the latest term that fell on such a day (正授). The cycle of 芒種 or
  大雪 is repeated (閏奇) when the next term is at least eight days past the would-be 上元. Term days
  use the clock and day boundary of the day pillar (true solar time; 23:00 unless night rat hour).

Other scopes (`--scope`):

- **年家**: 陰遁; the 立春 year; ju 1, 4 or 7 for 上, 中 and 下元 of 60 years (1864 is 上元 甲子).
- **月家** (演義): 陰遁; a yuan of five years headed by a 甲/己 year, ju 7, 1, 4 from 甲子.
- **日家** (統宗 又法): yuan of 60 days starting at the 甲子 nearest to the solstice; 陽遁 1/7/4 after
  冬至, 陰遁 9/3/6 after 夏至. A fourth 60-day block repeats the 下元.

暗干 (`--hidden-stems`), both modern practice:

- **zhishi** (default, 值使門起): the lead stem (or 旬首儀 for 甲) starts in the palace of the 值使
  door, or in palace 5 when that palace already has it as earth stem, and runs on through the nine
  palaces in the direction of the dun.
- **door** (門地暗干): each outer palace takes the earth stem of the home palace of the door in it.

School-dependent choices (not verified against a single authority):

- Under 拆補 the solar term is taken at the birth instant, not at the 符頭 day.
- The printed 「陰遁二局」 of the day method is read as 三, and the repeated 下元 in a long half-year is
  our reading.
- The hour pillar comes from true solar time, whereas many QiMen tools use the standard clock.
- 置閏 applies the rules to modern true solar terms; almanacs before 1645 used mean terms.

## 7a. QiMen Reading (空亡, 馬星, 格局, 用神)

Computed by `eon_qimen::analysis` on top of the plate of section 7. Everything is a heuristic over
classical tables (《煙波釣叟歌》, 《奇門遁甲統宗》 as summarised in modern manuals); schools disagree on
details, so the scores rank the palaces of one plate against each other and are not a prediction.

- **Lead pillar**: the pillar of the plate's scope. It sets the lead void, the horse star, the
  event palace and 天乙伏宮. Only 庚格 of pillars at or above the scope apply, and 五不遇時 is read on
  hour plates only.
- **Stem pairs (十干克應)**: every heaven-over-earth pair of a palace, lodged stems included, is listed
  in `stemPairs` with its name and, where common sources agree, an auspice class. They add no score.
  Stem-based formations also consider lodged stems, one hit per rule and palace.
- **空亡 (void)**: the two branches after the last branch of the ten-day 旬 of the hour and of the day
  pillar (甲子旬 戌亥, 甲戌旬 申酉, 甲申旬 午未, 甲午旬 辰巳, 甲辰旬 寅卯, 甲寅旬 子丑). Branches map to
  palaces by the Later Heaven arrangement (子 Kan1, 丑寅 Gen8, 卯 Zhen3, 辰巳 Xun4, 午 Li9, 未申 Kun2,
  酉 Dui7, 戌亥 Qian6). A palace void for the lead pillar (on an hour plate also for the day pillar) keeps half of its
  door, star and deity score (integer division).
- **馬星 (horse star)**: of the lead branch: 申子辰 寅, 寅午戌 申, 巳酉丑 亥, 亥卯未 巳.
- **Palace score** = door + star + deity (halved in a void palace) - 2 when the door's element
  controls the palace's element (門迫) + 2 per auspicious and - 2 per inauspicious formation in the
  palace. Doors: 開休生 +2, 景杜 0, 傷驚 -2, 死 -3. Stars: 輔心 +2, 禽任沖 +1, 英柱 -1, 蓬芮 -2.
  Deities: 值符 +2, 九天九地太陰六合 +1, 螣蛇玄武 -1, 白虎 -2. Verdict: >=3 very auspicious,
  >=1 auspicious, > -1 neutral, > -3 inauspicious, otherwise very inauspicious.
- **Formations**: heaven stem over earth stem (青龍返首 戊/丙, 飛鳥跌穴 丙/戊, 太白入熒 庚/丙,
  熒入太白 丙/庚, 青龍逃走 乙/辛, 白虎猖狂 辛/乙, 螣蛇夭矯 癸/丁, 朱雀投江 丁/癸, 大格 庚/癸,
  小格 庚/壬, 刑格 庚/己); 三奇升殿 (乙 in 震, 丙 in 離, 丁 in 兌); 三奇入墓 (乙 in 坤, 丙 in 乾,
  丁 in 艮); 六儀擊刑 (戊 in 震, 己 in 坤, 庚 in 艮, 辛 in 離, 壬癸 in 巽); 三奇得使 (heaven 乙 over
  earth 己 or 辛, 丙 over 戊 or 庚, 丁 over 壬 or 癸: 乙逢犬馬, 丙鼠猴, 六丁玉女騎龍虎); 玉女守門
  (the palace of the value envoy door has 丁 on the earth plate); all nine escapes
  (天遁 丙/丁+生門, 地遁 乙/己+開門, 人遁 丁+太陰+休門, 神遁 丙+九天+生門, 鬼遁 丁+九地+杜門,
  風遁 乙+開/休/生門 in 巽4, 雲遁 乙/辛+開/休/生門, 龍遁 乙+開/休/生門 in 坎1 or over 癸,
  虎遁 乙/辛+休/生門 in 艮8 or 庚+開門 in 兌7); 三詐 (真詐/重詐/休詐: wonder+開/休/生門+太陰/九地/六合);
  五假 (天假 wonder+景門+九天, 地假 丁/己/癸+杜門+九地/太陰/六合, 人假 壬+驚門+九天,
  神假 丁/己/癸+傷門+九地, 鬼假 丁/己/癸+死門+九地); 天乙飛宮 (值符 over earth 庚) and
  天乙伏宮 (heaven 庚 over the earth-plate position of the lead pillar's xun head);
  年格/月格/日格/時格 (heaven 庚 over the earth-plate position of that pillar's stem; 甲 uses the xun
  head); 伏吟/反吟 of the stars and of the doors (every one at home / every one opposite); and
  五不遇時 (the hour stem is the same-polarity controller of the day stem). The centre palace is
  skipped.
- **三奇得使 and 玉女守門 sources**: 三奇得使 is the reading of 《煙波釣叟歌》, 《遁甲演義》 and 《奇門遁甲
  統宗》 and does not depend on the value envoy door; 《奇門寶鑑御定》 reads it differently, as a
  wonder together with an auspicious value envoy door (開休生). Some of its pairs are also other
  formations (乙 over 辛 is 青龍逃走, 丁 over 癸 is 朱雀投江); both are reported. 玉女守門 follows
  御定 (地盤六丁守直使之門), 《遁甲演義》 and 《煙波釣叟歌》. Lodged stems count for both.
- **用神**: the querent is the palace of the day stem (日干宮) and the matter of the hour the palace
  of the hour stem (時干宮); 甲 hides under its xun head and a stem in the centre is entrusted to Kun 2.
  Per question: wealth 生門 and heaven 戊; career 開門 and the 值符 deity; marriage heaven 乙 for a man
  or 庚 for a woman and 六合; health 天心; travel the envoy door and the horse palace; lawsuit the
  opponent's (hour stem) palace; study 景門, 天輔 and heaven 丁; general the envoy door and the hour
  stem palace. The overall score is half the querent's plus half the mean 用神 score (a lawsuit: the
  querent's score minus the opponent's). Lodged stems and 天禽 are found in the palace of 天芮. A 用神
  that is not on the plate (or only in the centre) is left out. 用神 are read on hour plates only.
- **Divination chart**: `--at` casts the same plate for any moment with the true-solar-time
  convention used for births; there is no separate query-time rule set.

## 7b. QiMen Seasonal Strength (旺相休囚) and 十二長生

Every plate reports, against the element of its month branch (`report.strength`):

| What | Rule | Phases | Source |
|---|---|---|---|
| Nine stars | a star is 相 in a month of its own element, 旺 in a month it generates, 廢 in a month that generates it, 休 in a month it controls, 囚 in a month that controls it | 旺相休囚廢 | 《煙波釣叟歌》: 與我同行即為相 (some copies read 我), 我生之月誠為旺, 廢於父母休於財, 囚於鬼兮 |
| Eight doors and nine palaces | the element of the month is 旺, the one it generates 相, the one that generates it 休, the one that controls it 囚, the one it controls 死 | 旺相休囚死 | 《淮南子·墜形訓》; 蕭吉《五行大義》 論四時休王 |
| Heaven and earth plate stems | twelve life stages on each branch of the palace; yang stems forward, yin stems backward, 火土同宮 | 長生 to 養 | the table of the Saju engine (`eon-saju`) |

Element of a star: 蓬 water; 芮, 任 and 禽 earth; 沖 and 輔 wood; 心 and 柱 metal; 英 fire. Doors take
the element of their home palace. Palace branches: 坎 子, 坤 未申, 震 卯, 巽 辰巳, 乾 戌亥, 兌 酉,
艮 丑寅, 離 午; the centre has none, and its lodged stem is read in Kun 2. The months 辰未戌丑 count as
earth throughout; the "earth rules the last 18 days of a season" variant is not applied, and neither
is the rating of the doors by the eight 節 that some lineages use. These phases do not change the
palace scores of 7a.

## 7c. Reverse Searches

Both searches apply the forward rules; their limits keep a request bounded, and `truncated` says
when more results exist than `limit` (default 100, at most 1000).

**Saju** (`eon saju-search`, `eon_saju_search`). Input: the year, month and day pillars, an optional
hour pillar, a place and a range of *pillar years* (a pillar year runs from 立春 to 立春 and is named
after the year of its 立春, so the last one reaches into the next January). Output: windows of local
civil minutes, both ends inclusive.

- The month stem must fit the year stem (五虎遁) and the hour stem the day stem (五鼠遁); otherwise
  the request is an error.
- The year and month pillars turn at the instant of the solar term; the day and hour pillars follow
  true solar time (and the equation of time if asked for) as in sections 1 to 5, so daylight saving
  time and historical offsets are honoured. Times skipped by daylight saving are never listed, and a
  repeated time means its first occurrence.
- Without an hour pillar a window is the day as a birth with a known time sees it (23:00 to 23:00
  on the true solar clock, or midnight to midnight with the night rat hour). A date without a time
  is calculated with a noon placeholder and no 23:00 rule.
- Range: years -2999 to 5999, at most 600 years per request.

**Zi Wei Dou Shu** (`eon zwds-search`, `eon_zwds_search`). Features: 命宮 branch, 身宮 branch, 五行局
and major stars in the 命宮; every given feature must hold. These depend on the lunar year, month,
day and hour only, not on gender or school. Each result is one date and double hour on the
standard (non daylight saving) clock that the chart uses, with the same range on the civil clock of
the timezone. 子時 gives two results per date (00:00 to 00:59 and 23:00 to 23:59); with
`late_zi_day_shift` the second reads the next lunar date. Range: at most 60 Gregorian years of
birth dates per request.

## 7d. City Search and Calendar Conversion

- `eon city-search` / `eon_city_search` lists places of the offline database whose English or Korean
  name equals or starts with the query, exact names first, then by population; `limit` is 1 to 100.
- `eon calendar` / `eon_calendar` converts a Gregorian date to the lunar calendar or back under the
  Korean (UTC+9) or Chinese (Beijing) rules of the `eon-data` calendar, with the length of the
  month, the leap month of that lunar year and the day pillar. A lunar date that does not exist
  (a 30th day of a 29-day month, a leap month the year does not have) is an error. Years -2999 to
  5999.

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
  placements; the groups are an annotation and do not enter 合盤 logic (only 祿衰馬困 reads the 博士
  ring). The 中州 school calls the 歲前 大耗 "歲破".
- Zi Wei Dou Shu 小限: age 1 (虛歲, counted from the **lunar** birth year, so a January/February birth
  before the lunar new year is already age 2 in the following Gregorian year) starts at 辰 for 寅午戌, 戌
  for 申子辰, 未 for 巳酉丑, 丑 for 亥卯未; males advance along the branch order, females go backwards.
  The same nominal age now selects the current 大限 (previously the Gregorian year difference).
- Zi Wei Dou Shu 斗君: start at the 太歲 (target-year branch) palace as month 1, count backwards to the
  lunar birth month, then forwards to the birth-hour branch (子 = 0). Leap months use their month number.
  The limit layers (below) start 流月 on the 斗君; the older
  `eon_zwds::monthly_daily::calculate_liuyue` still starts from the 流年 palace.
- Zi Wei Dou Shu 大限四化 = the four transformations of the current 大限 palace stem, landing on the
  palaces that hold the transformed stars in the natal chart (`ZwdsChart::daxian_si_hua`).
- Zi Wei Dou Shu stars placed by the year: 天德 = 酉 + year branch, 月德 = 巳 + year branch (the
  Wikisource 《全書》 reads "子上起" here, taken as a transcription error), 蜚廉 and 破碎 by table
  (no classical verse confirmed), 年解 = 戌 − year branch, 截路 / 空亡 by year stem (yang and yin
  member of the pair), 旬空 the empty branch of the year's 旬 with the parity of the year branch, 天傷
  in the 奴僕 palace and 天使 in the 疾厄 palace.
- Zi Wei Dou Shu 中州 option: the star set, 命主 and 四化 changes listed on `ZwdsSchool::ZhongZhou`.
  Its 四化 rows (戊 科 太陽, 庚 科 天府, 壬 科 天府) rest on three open-source implementations, not
  on a printed primary table; some students of the school disagree on 戊 / 壬. The lineage's own
  brightness table is not applied.
- Zi Wei Dou Shu limit layers (`ZwdsChart::horoscope`, civil time without DST): 虛歲 changes at
  lunar new year. 童限 (age below the bureau number) walks 命 財帛 疾厄 夫妻 福德 官祿; 大限 and 小限 use
  their palace ganzhi; 流年 the lunar year; 流月 = 斗君 + (month − 1) with the 五虎遁 stem; 流日 =
  流月 + (lunar day − 1) with the day ganzhi; 流時 = 流日 + hour branch with the 五鼠遁 stem. A leap
  month keeps its number unless the chart splits at day 15. 天馬 of a layer is read from its
  calendar branch (some implementations use the branch of its 命宮). No layer exists past the
  twelfth decade. The target date is converted in the same lunar calendar as the birth date
  (`ZwdsOptions::lunar_standard`).
- Zi Wei Dou Shu patterns: conditions differ widely between books. The 53 added natal and limit
  patterns are the readings of `x-iztro` 0.10.0; where an original Eon rule is wider, the union is
  reported and the `hua_lu` variant or the `broken` flag marks the extra part. A limit view reads the
  layer's 命宮 and 四化 and counts flow 祿羊陀馬昌曲魁鉞鸞喜 as their natal counterparts (大限: 運;
  流年: 運 and 流). 小限, 流月, 流日 and 流時 carry no patterns.
- Vedic D6 (Shashtamsa): odd signs start from the sign itself, even signs from the 6th sign from it.

- **Narayana dasha** follows P.V.R. Narasimha Rao, "Vedic Astrology: An
  Integrated Approach", chapter 18: a movable start runs sign by sign, a fixed
  one every 6th and a dual one by trines, with the Saturn and Ketu exceptions
  (Saturn first when both are there). The second cycle and antardashas are not
  listed.
- **Shoola dasha** (chapter 23 of the same book) always runs in zodiacal order.
- Both start from the stronger of Lagna and 7th house by the rules of section
  15.5.2 of the book. The Sthira and Drig antardashas compare signs by a shorter
  list without the aspect and oddity rules.

## 8a. Vedic Sensitive Points, Chakras and KP Horary

Editions cited below are V. Subrahmanya Sastri's Jataka Parijata (1932) and
Phaladeepika (2nd ed., 1950), and the Narapatijayacharya (Khemaraja, 1946).

**Mrityu bhaga.** A value `n` is the n-th degree of the sign, from `n-1` up to
but excluding `n`; no further orb is applied. The books disagree; Eon uses:
Moon from Phaladeepika 13.10; ascendant from Phaladeepika 13.11; the other
eight grahas from the table Sastri compiled from other works in his notes to
Jataka Parijata 1.57. Jataka Parijata 1.57 itself gives different Moon degrees,
and the same notes table differs for the ascendant in Aries (1), Virgo (2) and
Aquarius (24). Mandi is not checked.

**64th navamsa and 22nd drekkana.** Both start 210° ahead of the reference
point: the navamsa of the same number in the 8th sign (Parashara D9) and the
drekkana of the same number in the 8th sign (Parashara D3), with the lord of
that sign. Jataka Parijata 5.56 counts the 22nd drekkana (khara) from the
ascendant and the 64th navamsa from the Moon; Eon reports both from both.

**Sarvatobhadra chakra** (Phaladeepika 26.48, translator's notes, which quote
Horaratna and Rajavijaya). The 9x9 grid holds 28 nakshatras (Abhijit from
276°40' to 280°53'20"), the vowels, consonants, signs, tithi groups and
weekdays. Left and right are those of a planet facing into the square.
Retrograde planets pierce to the right, fast ones to the left, mean ones to the
front; the Sun and Moon always to the left, Rahu and Ketu always to the right.
The text sets no speed limit, so Eon calls a direct planet "fast" above its
mean daily motion (Mars 0.524033°, Mercury and Venus 0.985647°, Jupiter
0.083091°, Saturn 0.033460°) and "mean" otherwise. A side vedha runs along the
diagonal; the front vedha is the opposite nakshatra only, as in the worked
examples (some practitioners carry it across every square). The paired letters,
the letter triplets of Ardra, Hasta, Purva Ashadha and Uttara Bhadrapada, and
the corner rule (four vowels and Purna tithi) are listed as `alsoHit`. The nine
natal stars are counted from the janma nakshatra over 28. No benefic or malefic
judgment is made.

**Kota chakra** (Narapatijayacharya, square fort, verses 19-24). Counted from 1
in groups of seven: entry stars 1-3 (outside, rampart, court), pillar 4, exit
stars 5-7 (rampart, outside, outside), giving 12 outer, 8 rampart, 4 court and
4 pillar stars. A retrograde planet (always the nodes) travels the road the
other way. The text counts from the name star of a fort; for a person Eon
counts from the janma nakshatra, the modern natal practice. Another modern
layout with 8 stars in each of the outer rings is not used. Kota Swami and Kota
Pala are not reported: no primary source for them was verified.

**KP horary** (K.S. Krishnamurti's method). The 27 nakshatras are split into
nine subs in Vimshottari proportion from the star lord; subs crossing a sign
boundary are cut, which gives 249 divisions (computed in whole arcseconds). The
ascendant of a number is the start of its division. The other cusps are the
Placidus cusps of the time within a sidereal day of the judgment moment at
which that ascendant rises at the place; planets are those of the moment. The
default ayanamsa is Krishnamurti. Latitudes beyond ±66° are rejected, and no
judgment is made.

## 8b. Annual Chart (Tajika), 專旺格 and HeLuo Eras

The Tajika rules follow K. S. Charak, *A Textbook of Varshaphala*.

- **Ithasala / Esharapha**: the faster planet is fixed by rank (Moon, Mercury, Venus, Sun, Mars,
  Jupiter, Saturn). The signs must aspect (3/11, 5/9, 1/7, 4/10); the degrees within the signs
  decide, within half the sum of the two Deeptamsha orbs (15, 12, 8, 7, 9, 7, 9 for Sun to Saturn).
  A retrograde faster planet forms neither. From 29° the faster planet acts from the next sign.
- **Kamboola / Khallasara**: judged on an Ithasala of the annual lagna lord. The other Tajika yogas
  are not computed.
- **Pancha-Vargeeya Bala**: Charak's Hadda table and drekkana lords; friendship is positional.
- **Mudda dasha**: starts from the natal Moon's nakshatra plus the completed years.
- **專旺格 and 從旺**: not formed with an officer (官殺) in the stems, or with an officer branch when
  no 三合 or 三會 set of the day master's element is complete. A complete set is not otherwise
  required.
- **HeLuo 三元**: 1864-1923 upper, 1924-1983 middle, 1984-2043 lower, repeating every 180 years,
  counted by the year of the year pillar. The sources do not state the boundary day.

## 9. Two-Person Comparisons

- **Scores**: only the Vedic Ashtakoota has one. The other comparisons list what the two charts
  show and give no score or verdict.
- **Western synastry**: the major inter-chart aspects, house overlays in both directions and
  contacts with the other person's Ascendant and Midheaven, plus a composite chart.
- **Vedic Ashtakoota**: scored as groom (male) versus bride (female). `compat` uses the stated
  genders when they differ, otherwise the first person is the groom.
- **Zi Wei Dou Shu 合盤 (`eon_zwds::compat`)**: the stems of each person's 命宮 and 夫妻宮 fly their
  四化 into the other person's chart (each star lands in the palace that holds it there). Stars
  shared by the two 命宮/夫妻宮 pairs are listed.
- **Numerology (`eon_numerology::compare_numerology`)**: the Life Path, Expression and Soul Urge
  pairs, each classified by the temperament groups 1-5-7 / 2-4-8 / 3-6-9 (master numbers by their
  base digit). The grouping is a modern convention, not a canonical table.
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
  (Direct Application, Prohibition, Refranation, Leaving the Sign, Translation of Light, Collection
  of Light, Mutual Reception). Prohibition names the interferer that perfects first. Collection of
  light needs both significators to receive the collector in an essential dignity (Lilly's table).
  Refranation is the applying (swifter) significator stationing, in either direction, before the
  aspect is exact: `analyze_horary_at` follows the ephemeris from the instant of the chart, while
  `analyze_horary` extrapolates the chart's speeds linearly and cannot report it.
- **Astrocartography / ACG (`eon_western::acg`)**: exact equatorial `(RA, Dec)` meridian (`MC`/`IC`)
  and horizon (`ASC`/`DSC`) lines using Meeus Ch. 12 GMST, paran latitudes (crossings, and
  approaches within the orb that do not cross, up to the circumpolar limit), and nearest-line
  relocation proximity lookup.
- **Hellenistic & Modern Extensions (`eon_western::hellenistic`)**: Zodiacal Releasing (Valens L1–L4
  with *Loosing of the Bond*), Almuten Figuris (5 Hylegic points + house/day/hour rulers),
  Dodecatemoria (12th/13th parts), Declinations (Parallel/Contra-Parallel & OOB), Chaldean Planetary
  Hours, Marc Edmund Jones Chart Shapes, Dispositor Trees, 8-fold Lunar Phase, and Lunation /
  Station / Ingress event finders.
- **Primary Directions (`eon_western::primary_directions`)**: Placidus/semi-arc equatorial Direct
  and Converse directions to MC and ASC with Naibod, Ptolemy, and Cardan keys.

## 10a. Accidental Dignity, Reception, House Overlays and Relocation

`eon_western::accidental` covers the seven classical planets of a natal (or relocated) chart. The
source is William Lilly, *Christian Astrology* (1647): the table of essential dignities (p. 104),
the definitions on pp. 106-114, the table of fortitudes and debilities (p. 115) and the mean daily
motions in the planet chapters. Each testimony carries the points of the p. 115 table, and `score`
is their sum. Essential dignities are not part of it.

| Testimony | Points | Rule |
| --- | --- | --- |
| House 1 or 10 / 4, 7, 11 / 2, 5 / 9 / 3 | +5 / +4 / +3 / +2 / +1 | House within 5° before a cusp counts as that house |
| House 12 / 6, 8 | -5 / -2 | |
| Direct / retrograde | +4 / -5 | Not for the Sun and Moon |
| Swift / slow | +2 / -2 | Absolute daily motion against the mean: Saturn 2′01″, Jupiter 4′59″, Mars 31′27″, Sun, Venus, Mercury 59′08″, Moon 13°10′36″ |
| Saturn, Jupiter, Mars oriental / occidental | +2 / -2 | Oriental: rises before the Sun (behind it in longitude by under 180°) |
| Venus, Mercury occidental / oriental | +2 / -2 | |
| Moon waxing (occidental) / waning | +2 / -2 | |
| Cazimi | +5 | Within 17′ of the Sun |
| Combust | -5 | Within 8°30′ *and in the Sun's sign* (p. 114) |
| Under the beams | -4 | Within 17°, neither of the above |
| Free from combustion and beams | +5 | Beyond 17° |
| Partile conjunction with Jupiter or Venus / North Node | +5 / +4 | |
| Partile trine / sextile to Jupiter or Venus | +4 / +3 | |
| Partile conjunction with Saturn or Mars / South Node | -5 / -4 | |
| Partile opposition / square of Saturn or Mars | -4 / -3 | |
| Besieged | -5 | See below |
| Regulus / Spica | +6 / +5 | See below |
| Algol | -5 | Within 5° |

- **Partile** (p. 106): both points in the same whole degree of their signs, the signs forming the
  aspect (Lilly: 9° Aries and 9° Leo make a partile trine).
- **Besieged** (p. 114): Lilly places the planet "betwixt the bodies" of Saturn and Mars and gives
  an example within one sign. Eon requires all three in one sign, the planet's longitude between.
- **Fixed stars**: precessed to the birth date (and shifted with a sidereal zodiac). The table
  names no orb for Regulus and Spica; Eon takes them as partile.
- **Cusp allowance**: not applied when every cusp is a sign boundary (Whole Sign).
- **Sect** follows Ptolemy, *Tetrabiblos* I.7: Sun, Jupiter, Saturn diurnal; Moon, Venus, Mars
  nocturnal; Mercury diurnal as a morning star and nocturnal as an evening star. A chart is a day
  chart when the Sun is above the horizon, taken as the half of the zodiac behind the Ascendant.
- **Hayz** (p. 113): a masculine diurnal planet (Sun, Jupiter, Saturn) by day above the earth in a
  masculine sign, or a feminine nocturnal one (Moon, Venus) by night under the earth in a feminine
  sign. Lilly's definition covers neither Mars nor Mercury, which report no value. It has no points.
- **Reception** (p. 112): two planets each in a dignity of the other, by domicile, exaltation
  (whole sign), Lilly's triplicity of the chart's day or night (Sun/Jupiter, Venus/Moon,
  Saturn/Mercury, Mars/Mars), Ptolemaic term or Chaldean face. Mixed receptions are listed with the
  dignity on each side. `mutualReceptions` of the chart stays the domicile-only list.
- **Synastry overlay and angle contacts**: each person's planets are placed between the other's
  house cusps (no 5° allowance), and the five major aspects with their standard orbs are listed
  between one person's planets and the other's Ascendant and Midheaven. Neither enters the harmony
  score. In a sidereal comparison each chart keeps the ayanamsa of its own birth.
- **Relocated chart**: the birth instant is unchanged; houses, angles, day or night and everything
  derived from them are cast for the other latitude and longitude. The birth timezone still reads
  the birth time.

## I Ching casting (`eon-iching`)

- **Lines** are numbered 1 to 6 from the bottom. Three coins: a 背 counts 3 and a 字 counts 2.
- **Seeded casting**: three SplitMix64 outputs per line, line 1 first; a coin is 背 when the top
  bit is set. This mapping is part of the output contract.
- **梅花易數** (卷一): trigrams from the sums modulo 8 (Former Heaven numbers), the moving line from
  the sum modulo 6. Date casting uses the lunar year branch (changing at lunar New Year, not 立春),
  the lunar month (a leap month keeps its number), the lunar day and the hour branch.
- **Calendar**: true solar time and a day change at 23:00 by default (`--civil-time`,
  `--night-rat`); the lunar calendar is KST based.
- **六爻** (增删卜易, 卜筮正宗): relatives follow the palace of the primary hexagram, changed lines
  included. A static line clashed by the day is 暗動 when it is 旺 or 相, has 餘氣, shares the day
  branch's element or is generated by a moving line, and is not month-broken; otherwise 日破.
  This rule is a reconstruction from the book's examples; the output lists its basis.
- **用神**: every candidate is listed. No line is chosen among several and nothing is scored.

## Da Liu Ren (`eon-liuren`)

Rules follow 《六壬大全》 (卷一 起例, 卷二 天將, 卷七 to 卷十 課經). All 720 day boards are pinned by
tables in `crates/eon-liuren/tests/conformance/data`. The engine reports structure, never a judgment.

- **Time**: true solar time and a day change at 23:00, as in QiMen. The day ganzhi, hour branch and
  month branch come from the four pillars.
- **月將**: the tropical sign of the Sun, `(10 - floor(longitude / 30)) mod 12`, changing at each 中氣.
  The month branch changes at 節; neither is derived from the other. The "change at 節" convention
  is not offered.
- **涉害**: by default, the harm met walking from a candidate's ground to its home, both ends
  excluded, as in the chapter's worked counts. `--shehai meng-zhong-ji` takes 孟 before 仲 before 季
  without counting (the practice of 《六壬指南》; it changes 17 of the 720 boards). Software that
  counts the start position differs on 6 boards.
- **貴人**: the standard table (甲戊庚牛羊) by default, `--nobleman-table jia-yang` (甲羊戊庚牛) as the
  alternative. Day runs from the 卯 hour to the 申 hour; some schools split by real sunset, and
  `--nobleman day|night` covers them. Many classical 酉 hour boards use the day 貴人.
- **昴星, 別責, 八專, 伏吟, 返吟**: 八專 days do not look for 遙剋; on a self-punishing 伏吟 initial
  transmission the middle one is the other of 干上 and 支上 (杜傳).
- **旺相休囚死**: by the element of the month branch; the "土 rules the last 18 days of a season"
  variant is not included.
- **神煞**: a curated set of position facts. 地網 is the branch opposite 天羅 (the variant "one past
  the day branch" is not used).
- **課體**: only predicates that need no judgment of strength. 元胎 and 三交 allow repeated branches
  (《六壬指南》 requires three different ones), and 游子 accepts 丁神 or 天馬 as the initial one.
- **Not covered**: 行年 and 本命, 龍德, 時泰, 官爵, 富貴, 三光, 三陽, 九丑, 畢法賦 and all interpretation.
