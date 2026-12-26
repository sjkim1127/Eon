# CLI Reference

Commands and options of the `eon` binary. `eon <command> --help` lists every option.
For the MCP server see [MCP.md](MCP.md).

## 1. Full 6-Engine Analysis (`analyze`)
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

## 2. LLM System Prompt Generator (`prompt`)
Formats birth data into an optimized system/user prompt ready for immediate injection into AI chat completions (`--no-handbook` keeps the calculated data only, as does `no_handbook` on the `eon_analyze` MCP tool):

```bash
eon prompt --birth "1990-05-15 10:30" --gender m --system
```

## 3. Individual Engine Commands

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

## 4. Options That Go Beyond The Natal Chart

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

## Searches and calendar conversion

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
`--limit` with `truncated: true`. Rules: [CALCULATION.md](CALCULATION.md), sections 7c and 7d.

## 5. Two-Person Compatibility (`compat`)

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

## Common Flags & Options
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

## Calendars and time zones

```bash
# A date written in the Julian calendar (the Gregorian 4 January 1643)
eon saju --birth "1642-12-25 12:00" --julian --city London

# Zi Wei Dou Shu with the Chinese lunar calendar
eon zwds --birth "2012-06-21 10:00" --lunar-calendar chinese --city Shanghai --gender f
```

- **Julian input** is converted once to the Gregorian date that every engine uses. The year starts on 1 January and uses astronomical numbering, so a dual-dated "11 February 1731/2" is entered as `1732-02-11`. There is no automatic cutover: without `--julian` a date is proleptic Gregorian. For ancient dates, solar terms and positions carry Delta T uncertainty, and a civil time before standard time is the local mean time of the time zone's reference city, not of the birthplace.
- **Lunar calendars**: `korean` (default) reads new moons and solar terms on the UTC+9 clock. `chinese` applies the same modern astronomical rules on the Beijing meridian (UTC+8; Beijing mean time 1914-1928). It is not a reconstruction of historical dynastic calendars. The two give different lunar dates on 1,978 days from 1901 to 2050.
- **Time zones** are IANA names, resolved with the tzdata release compiled into `eon-tz` (2026f, rearguard form), not with the system's database. Zi Wei Dou Shu reads the standard (non-summer) clock of the zone; for `Africa/Casablanca` and `Africa/El_Aaiun` in 2018-2026 the rearguard form treats +01 as summer time, so that clock is +00.
