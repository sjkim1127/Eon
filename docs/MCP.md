# MCP Server

Eon includes a stdio MCP server implementing JSON-RPC 2.0. AI coding environments (Claude Desktop, Cursor, Antigravity) can call `eon_analyze` for the full synthesis, or any single-engine tool below.

## Claude Desktop Configuration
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

## Available MCP Tools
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

## Protocol Revisions, Annotations and Structured Output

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

The CLI options behind these tools are described in [CLI.md](CLI.md).
