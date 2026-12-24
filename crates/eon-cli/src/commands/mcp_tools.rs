//! MCP tools that wrap the CLI commands one-to-one.
//!
//! Each tool builds the same command struct the CLI parses from flags, runs its `execute`
//! and returns the text summary (default) or the full JSON. `eon_analyze` (the all-engine
//! synthesis) lives in `mcp.rs`.
//!
//! Every tool declares a title, the read-only annotations and the schema of its structured
//! output. The `data` schema of a tool lists the top-level keys of its JSON result, and
//! requires only those that are always serialized, so that new keys never break a client.

use anyhow::{anyhow, Result};
use serde_json::{json, Map, Value};

use super::almanac::AlmanacCommand;
use super::compat::{CompatCommand, CompatSystem};
use super::hd::{HdCommand, HdReturn};
use super::iching::IchingCommand;
use super::liuren::{parse_branch, LiurenCommand, NoblemanArg, NoblemanTableArg, SheHaiArg};
use super::numerology::{NumerologyCommand, NumerologySystemArg};
use super::panchanga::{NatalArgs, PanchangaCommand};
use super::penta::PentaCommand;
use super::qimen::QimenCommand;
use super::rise_set::{DiscArg, RiseSetCommand};
use super::saju::{MinorLuckArg, SajuCommand};
use super::select_dates::SelectDatesCommand;
use super::transit::TransitCommand;
use super::vedic::VedicCommand;
use super::western::WesternCommand;
use super::zwds::{SchoolArg, ZwdsCommand};
use super::{BirthArgs, EngineFormat, LunarCalendarArg, PartnerArgs, Rendered};

mod casting;

/// Typed access to the `arguments` object of a `tools/call` request.
///
/// An absent argument and JSON `null` both mean "not given". A value of the wrong JSON
/// type or out of range is an error that names the argument; nothing is coerced.
pub(super) struct Args<'a>(pub(super) &'a Value);

fn wrong_type(key: &str, expected: &str, got: &Value) -> anyhow::Error {
    anyhow!("'{key}' must be {expected}, got {got}")
}

impl<'a> Args<'a> {
    fn get(&self, key: &str) -> Result<Option<&'a Value>> {
        match self.0 {
            Value::Null => Ok(None),
            Value::Object(map) => Ok(map.get(key).filter(|v| !v.is_null())),
            other => Err(wrong_type("arguments", "an object", other)),
        }
    }

    /// The string as sent, including an empty one.
    pub(super) fn raw_str(&self, key: &str) -> Result<Option<String>> {
        self.get(key)?
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| wrong_type(key, "a string", v))
            })
            .transpose()
    }

    /// The trimmed string; a blank one counts as not given.
    fn str(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .raw_str(key)?
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()))
    }

    fn require(&self, key: &str) -> Result<String> {
        self.str(key)?
            .ok_or_else(|| anyhow!("missing required argument '{key}'"))
    }

    pub(super) fn bool(&self, key: &str) -> Result<bool> {
        match self.get(key)? {
            Some(v) => v
                .as_bool()
                .ok_or_else(|| wrong_type(key, "a boolean (true or false)", v)),
            None => Ok(false),
        }
    }

    /// The lunar calendar, `korean` when not given.
    pub(super) fn lunar_calendar(&self, key: &str) -> Result<LunarCalendarArg> {
        match self.str(key)?.as_deref() {
            None | Some("korean") => Ok(LunarCalendarArg::Korean),
            Some("chinese") => Ok(LunarCalendarArg::Chinese),
            Some(other) => Err(anyhow!(
                "Invalid {key} '{other}'. Expected 'korean' or 'chinese'"
            )),
        }
    }

    /// A number of degrees between `-limit` and `limit`.
    fn degrees(&self, key: &str, limit: f64) -> Result<Option<f64>> {
        self.get(key)?
            .map(|v| {
                v.as_f64()
                    .filter(|x| (-limit..=limit).contains(x))
                    .ok_or_else(|| {
                        wrong_type(key, &format!("a number between -{limit} and {limit}"), v)
                    })
            })
            .transpose()
    }

    fn number(&self, key: &str) -> Result<Option<f64>> {
        self.get(key)?
            .map(|v| v.as_f64().ok_or_else(|| wrong_type(key, "a number", v)))
            .transpose()
    }

    pub(super) fn lat(&self, key: &str) -> Result<Option<f64>> {
        self.degrees(key, 90.0)
    }

    pub(super) fn lon(&self, key: &str) -> Result<Option<f64>> {
        self.degrees(key, 180.0)
    }

    /// An integer in `i32`. As in JSON Schema, `2027.0` is an integer and `2027.5` is not.
    fn i32(&self, key: &str) -> Result<Option<i32>> {
        self.get(key)?
            .map(|v| {
                let whole = |x: &f64| {
                    x.fract() == 0.0 && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(x)
                };
                v.as_f64()
                    .filter(whole)
                    .map(|x| x as i32)
                    .ok_or_else(|| wrong_type(key, "a 32-bit integer", v))
            })
            .transpose()
    }

    /// An array of strings; absent counts as empty.
    fn strings(&self, key: &str) -> Result<Vec<String>> {
        let Some(value) = self.get(key)? else {
            return Ok(Vec::new());
        };
        value
            .as_array()
            .and_then(|list| {
                list.iter()
                    .map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .ok_or_else(|| wrong_type(key, "an array of strings", value))
    }

    /// `timezone` (or `tz`) of a calendar tool, `Asia/Seoul` when not given.
    fn tz(&self) -> Result<String> {
        let (timezone, tz) = (self.str("timezone")?, self.str("tz")?);
        Ok(timezone.or(tz).unwrap_or_else(|| "Asia/Seoul".to_string()))
    }

    /// An integer between 1 and `max`.
    fn small(&self, key: &str, max: u8) -> Result<Option<u8>> {
        self.get(key)?
            .map(|v| {
                v.as_f64()
                    .filter(|x| x.fract() == 0.0 && (1.0..=f64::from(max)).contains(x))
                    .map(|x| x as u8)
                    .ok_or_else(|| wrong_type(key, &format!("an integer from 1 to {max}"), v))
            })
            .transpose()
    }

    /// Birth fields of one person; `prefix` is "" or "partner_".
    fn birth(&self, prefix: &str, default_gender: &str) -> Result<BirthArgs> {
        let k = |name: &str| format!("{prefix}{name}");
        // Read both spellings, so a wrong type is reported even when the other one wins.
        let (timezone, tz) = (self.str(&k("timezone"))?, self.str(&k("tz"))?);
        Ok(BirthArgs {
            birth: self.require(&k("birth"))?,
            gender: self
                .str(&k("gender"))?
                .unwrap_or_else(|| default_gender.to_string()),
            city: self.str(&k("city"))?,
            lat: self.lat(&k("lat"))?,
            lon: self.lon(&k("lon"))?,
            tz: timezone.or(tz),
            lunar: self.bool(&k("lunar"))?,
            leap: self.bool(&k("leap"))?,
            julian: self.bool(&k("julian"))?,
            lunar_calendar: self.lunar_calendar(&k("lunar_calendar"))?,
            name: self.str(&k("name"))?,
        })
    }

    fn partner(&self) -> Result<PartnerArgs> {
        let b = self.birth("partner_", "f")?;
        Ok(PartnerArgs {
            birth: b.birth,
            gender: b.gender,
            city: b.city,
            lat: b.lat,
            lon: b.lon,
            tz: b.tz,
            lunar: b.lunar,
            leap: b.leap,
            julian: b.julian,
            lunar_calendar: b.lunar_calendar,
            name: b.name,
        })
    }

    fn minor_luck(&self) -> Result<MinorLuckArg> {
        match self.str("minor_luck")? {
            None => Ok(MinorLuckArg::default()),
            Some(text) => MinorLuckArg::parse(&text)
                .ok_or_else(|| anyhow!("Invalid minor_luck '{text}'. Expected 'hour' or 'fixed'")),
        }
    }

    fn format(&self) -> Result<EngineFormat> {
        match self.str("format")?.as_deref() {
            None | Some("text") => Ok(EngineFormat::Text),
            Some("json") => Ok(EngineFormat::Json),
            Some(other) => Err(anyhow!(
                "Invalid format '{other}'. Expected 'text' or 'json'"
            )),
        }
    }
}

/// Fails on arguments that the input schema of `tool` does not list.
///
/// An ignored argument changes the result without notice: `latitude` for `lat` would cast the
/// chart for the default place. `tz` is accepted wherever `timezone` is listed, and `null`
/// still means "not given". Anything but an object is left to the argument readers.
pub(super) fn reject_unknown_arguments(tool: &Value, args: &Value) -> Result<()> {
    let listed = tool["inputSchema"]["properties"].as_object();
    let (Some(listed), Some(given)) = (listed, args.as_object()) else {
        return Ok(());
    };
    let accepted = |key: &str| {
        listed.contains_key(key)
            || key
                .strip_suffix("tz")
                .is_some_and(|prefix| listed.contains_key(&format!("{prefix}timezone")))
    };
    let unknown: Vec<String> = given
        .iter()
        .filter(|(key, value)| !value.is_null() && !accepted(key))
        .map(|(key, _)| format!("'{key}'"))
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = listed.keys().map(String::as_str).collect();
    Err(anyhow!(
        "unknown argument {}; this tool accepts {}",
        unknown.join(", "),
        names.join(", ")
    ))
}

// ───────────────────────────── schema helpers ─────────────────────────────

pub(super) fn julian_prop() -> Value {
    json!({ "type": "boolean", "description": "True if the birth date is a proleptic Julian calendar date; cannot be combined with lunar" })
}

pub(super) fn lunar_calendar_prop() -> Value {
    json!({ "type": "string", "enum": ["korean", "chinese"], "default": "korean", "description": "Lunar calendar for lunar input and Zi Wei Dou Shu: korean (UTC+9) or chinese (modern astronomical rules on the Beijing meridian, not a reconstruction of historical dynastic calendars)" })
}

fn birth_props(prefix: &str, who: &str, with_name: bool) -> Map<String, Value> {
    let mut m = Map::new();
    let mut put = |name: &str, schema: Value| {
        m.insert(format!("{prefix}{name}"), schema);
    };
    put(
        "birth",
        json!({
            "type": "string",
            "description": format!("{who} birth date and time as 'YYYY-MM-DD HH:MM' (e.g. '1990-05-15 10:30'). Years before 1 use astronomical numbering: '-0500-06-15 12:00' is 501 BCE. A solar date is proleptic Gregorian unless julian is true. A date alone means the birth time is unknown, which the time-dependent engines (Vedic, Western, Zi Wei Dou Shu, Human Design, QiMen) reject.")
        }),
    );
    put(
        "gender",
        json!({ "type": "string", "enum": ["m", "f"], "description": format!("{who} gender") }),
    );
    put(
        "lunar",
        json!({ "type": "boolean", "description": "True if the birth date is a lunar calendar date" }),
    );
    put(
        "leap",
        json!({ "type": "boolean", "description": "True if the lunar birth month is a leap month" }),
    );
    put("julian", julian_prop());
    put("lunar_calendar", lunar_calendar_prop());
    put(
        "city",
        json!({ "type": "string", "description": "Birth city in English or Korean (resolves coordinates and timezone from 34,520 GeoNames places), e.g. 'Seoul', '목포', 'New York'; add ', country' or ', region' when names collide, e.g. 'Gwangju, Gyeonggi', 'Paris, US'" }),
    );
    put(
        "lat",
        json!({ "type": "number", "description": "Latitude (-90 to 90)" }),
    );
    put(
        "lon",
        json!({ "type": "number", "description": "Longitude (-180 to 180)" }),
    );
    put(
        "timezone",
        json!({ "type": "string", "description": "IANA timezone, e.g. 'Asia/Seoul'" }),
    );
    if with_name {
        put(
            "name",
            json!({ "type": "string", "description": "Latin-letter name (Numerology Expression/Soul Urge)" }),
        );
    }
    m
}

fn format_prop() -> Value {
    json!({
        "type": "string",
        "enum": ["text", "json"],
        "default": "text",
        "description": "'text' for a compact summary, 'json' for the full structured result (large)"
    })
}

/// The `structuredContent` of a tool: the rendering it used, with its text or its data.
/// `formats` are the values of the tool's `format` argument.
fn output_schema(formats: &[&str], mut data: Value) -> Value {
    data["description"] = json!("The full structured result; present only when format is 'json'");
    json!({
        "type": "object",
        "properties": {
            "format": { "type": "string", "enum": formats, "description": "The rendering used, as selected by the 'format' argument" },
            "text": { "type": "string", "description": "The text rendering; absent when format is 'json'" },
            "data": data
        },
        "required": ["format"]
    })
}

/// Adds `title`, `annotations` and `outputSchema` to a `tools/list` entry.
///
/// The annotations hold for tools that write and fetch nothing: every one here is a pure
/// calculator over embedded data.
pub(super) fn describe(mut definition: Value, title: &str, formats: &[&str], data: Value) -> Value {
    definition["title"] = json!(title);
    definition["annotations"] = json!({
        "title": title,
        "readOnlyHint": true,
        "destructiveHint": false,
        "idempotentHint": true,
        "openWorldHint": false
    });
    definition["outputSchema"] = output_schema(formats, data);
    definition
}

/// The schema of `AnalysisMeta`, the `meta` member of most results.
pub(super) fn meta_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "precision": { "type": "string", "enum": ["exact", "unknownTimeNoonProxy"] },
            "inputTime": { "type": "string" },
            "correctedTime": { "type": "string" },
            "isDst": { "type": "boolean" },
            "dstOffsetHours": { "type": ["number", "null"] },
            "analysisTimezone": { "type": "string" }
        },
        "required": ["precision", "inputTime", "correctedTime", "isDst", "dstOffsetHours", "analysisTimezone"]
    })
}

/// The `data` schema of an engine result: `meta` and one `result` object.
fn meta_and_result() -> Value {
    json!({
        "type": "object",
        "properties": { "meta": meta_schema(), "result": { "type": "object" } },
        "required": ["meta", "result"]
    })
}

fn minor_luck_prop() -> Value {
    json!({
        "type": "string",
        "enum": ["hour", "fixed"],
        "default": "hour",
        "description": "Rule for 小運 (minor luck): 'hour' counts from the hour pillar, 'fixed' from 丙寅 (male) or 壬申 (female)"
    })
}

fn tool(
    name: &str,
    title: &str,
    description: &str,
    props: Map<String, Value>,
    required: &[&str],
    data: Value,
) -> Value {
    let mut props = props;
    props.insert("format".to_string(), format_prop());
    let definition = json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": props, "required": required }
    });
    describe(definition, title, &["text", "json"], data)
}

fn with(mut base: Map<String, Value>, extra: Vec<(&str, Value)>) -> Map<String, Value> {
    for (k, v) in extra {
        base.insert(k.to_string(), v);
    }
    base
}

/// Tool definitions for `tools/list` (everything except `eon_analyze`).
pub fn definitions() -> Vec<Value> {
    let single = || birth_props("", "Person's", true);
    let partnered = || {
        let mut m = birth_props("", "First person's", true);
        m.extend(birth_props("partner_", "Partner's", true));
        m
    };

    let object = json!({ "type": "object" });
    let array = json!({ "type": "array" });
    let nullable = json!({ "type": ["object", "null"] });

    let mut tools = vec![
        tool(
            "eon_saju",
            "Saju Four Pillars (BaZi) Chart",
            "Four Pillars of Destiny (Saju/BaZi): pillars, day master strength, structure, yongshin and major luck cycles.",
            with(single(), vec![
                ("night_rat", json!({ "type": "boolean", "description": "Split the Zi hour at midnight (night rat hour)" })),
                ("eot", json!({ "type": "boolean", "description": "Apply the solar Equation of Time (apparent minus mean solar time) to True Solar Time" })),
                ("minor_luck", minor_luck_prop()),
            ]),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "report": object,
                    "relationships": object,
                    "voidAnalysis": object
                },
                "required": ["meta", "report", "relationships", "voidAnalysis"]
            }),
        ),
        tool(
            "eon_saju_luck",
            "Saju Luck Cycles",
            "Saju luck cycles (current major luck, yearly, monthly, daily, hourly) at a moment, with ten gods and special events.",
            with(single(), vec![
                ("at", json!({ "type": "string", "description": "Moment to evaluate: 'YYYY-MM-DD[ HH:MM]' in the birth timezone, or RFC 3339 (default: now)" })),
                ("night_rat", json!({ "type": "boolean" })),
                ("minor_luck", minor_luck_prop()),
            ]),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "yearlyLuck": object,
                    "monthlyLuck": object,
                    "monthlyLucks": array,
                    "dailyLuck": object,
                    "hourlyLuck": object,
                    "currentAge": { "type": "integer" },
                    "currentMajorLuck": nullable,
                    "minorLuck": nullable,
                    "luckRepetitions": array
                },
                "required": ["meta", "yearlyLuck", "monthlyLuck", "monthlyLucks", "dailyLuck", "hourlyLuck", "currentAge", "currentMajorLuck", "minorLuck", "luckRepetitions"]
            }),
        ),
        tool(
            "eon_vedic",
            "Vedic (Jyotish) Chart",
            "Vedic astrology (Jyotish): sidereal chart, nakshatra, dashas, yogas, Shadbala, Ashtakavarga, Bhava Bala, gochara, Tajika annual chart, KP.",
            with(single(), vec![
                ("ayanamsa", json!({ "type": "string", "enum": ["Lahiri", "FaganBradley", "Raman", "Krishnamurti"], "description": "Default Lahiri" })),
                ("target_year", json!({ "type": "integer", "description": "Year of the annual (Varshaphala) chart; default the current year" })),
                ("year_type", json!({ "type": "string", "enum": ["Gregorian", "Savana", "Sidereal"] })),
                ("dashas", json!({ "type": "array", "items": { "type": "string", "enum": ["shodashottari", "dwadashottari", "panchottari", "shatabdika", "chaturashiti", "dwisaptati", "shashtihayani", "shattrimsha", "sthira", "drig", "sudasa", "narayana", "shoola", "sudarshana", "applicable", "all"] }, "description": "Extra dashas to calculate; 'applicable' picks the conditional systems whose birth condition holds" })),
                ("dasha_levels", json!({ "type": "integer", "minimum": 1, "maximum": 3, "description": "Depth of the extra dashas; default 2" })),
                ("drig_years", json!({ "type": "string", "enum": ["sthira", "chara"], "description": "Years of the Drig dasha; default sthira" })),
                ("brahma_sign", json!({ "type": "integer", "minimum": 1, "maximum": 12, "description": "Sign replacing the Brahma graha's sign in the Sthira dasha" })),
            ]),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "report": object,
                    "tajikaReport": nullable,
                    "chart": object,
                    "annualChart": nullable,
                    "gochara": object,
                    "vargaNakshatraReports": object,
                    "kpAnalysis": nullable,
                    "conditionalDashaApplicability": { "type": "array" },
                    "dashas": object
                },
                "required": ["meta", "report", "tajikaReport", "chart", "annualChart", "gochara", "vargaNakshatraReports", "kpAnalysis"]
            }),
        ),
        tool(
            "eon_western",
            "Western Astrology Chart",
            "Western astrology (tropical or sidereal): planets, houses, aspects, patterns, dignities, antiscia, mutual receptions, midpoints. Optionally one technique: secondary progression, transits, solar arc, annual profection, solar, lunar or planetary return, exact transit search over a date range, or eclipse search (pass at most one).",
            with(single(), vec![
                ("house_system", json!({ "type": "string", "enum": ["Placidus", "Koch", "WholeSign", "Equal", "Porphyry", "Regiomontanus", "Campanus", "Alcabitius", "Morinus", "Topocentric"], "description": "Default Placidus" })),
                ("progress_to", json!({ "type": "string", "description": "Secondary progression to this date: 'YYYY-MM-DD[ HH:MM]' in the birth timezone, or RFC 3339" })),
                ("transit_at", json!({ "type": "string", "description": "Transits: the sky at this date over the natal chart (same date format)" })),
                ("solar_arc_to", json!({ "type": "string", "description": "Solar arc directions to this date" })),
                ("profection_at", json!({ "type": "string", "description": "Annual profection (house and lord of the year) at this date" })),
                ("solar_return", json!({ "type": "integer", "description": "Solar return of this calendar year (after the birth year)" })),
                ("lunar_return_after", json!({ "type": "string", "description": "First lunar return on or after this date" })),
                ("return_city", json!({ "type": "string", "description": "Cast the return chart for this city (relocated return) instead of the birthplace" })),
                ("zodiac", json!({ "type": "string", "enum": ["tropical", "sidereal"], "description": "Default tropical; applies to every technique" })),
                ("ayanamsa", json!({ "type": "string", "enum": ["FaganBradley", "Lahiri", "Raman", "Krishnamurti"], "description": "Sidereal zodiac only; default FaganBradley" })),
                ("search_transits", json!({ "type": "string", "description": "Exact transit hits from this date to 'until', with retrograde pass numbers (at most 100 years, 2 with the Moon, and 5000 hits)" })),
                ("search_eclipses", json!({ "type": "string", "description": "Solar and lunar eclipses from this date to 'until' (at most 100 years), with natal contacts" })),
                ("until", json!({ "type": "string", "description": "End of the search range (exclusive)" })),
                ("bodies", json!({ "type": "string", "description": "Transit search: comma-separated transiting bodies, Sun to Pluto, Chiron or 'all' (all but the Moon); default Mars to Pluto" })),
                ("points", json!({ "type": "string", "description": "Searches: comma-separated natal points, e.g. 'Sun,Moon,ASC,MC'; default all" })),
                ("aspects", json!({ "type": "string", "description": "Transit search: comma-separated aspects, e.g. 'Conjunction,Square'; default the five major ones" })),
                ("eclipse_orb", json!({ "type": "number", "description": "Eclipse conjunction/opposition orb in degrees, 0 to 10, default 3 (an Eon convention)" })),
                ("planet_return", json!({ "type": "string", "enum": ["mercury", "venus", "mars", "jupiter", "saturn", "chiron"], "description": "Return of this planet to its natal longitude, with every retrograde pass" })),
                ("return_after", json!({ "type": "string", "description": "With planet_return: first pass at or after this date (default the birth)" })),
            ]),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    // An eclipse search returns a list.
                    "result": { "type": ["object", "array"] },
                    "targetTime": { "type": "string" }
                },
                "required": ["meta", "result"]
            }),
        ),
        tool(
            "eon_zwds",
            "Zi Wei Dou Shu Chart",
            "Zi Wei Dou Shu (Purple Star): 12 palaces, stars, twelve-god groups (長生/博士/將前/歲前), four transformations, current decade and its 四化, annual palace, 小限, 斗君, 三方四正, destiny patterns.",
            with(
                single(),
                vec![
                    ("target_year", json!({ "type": "integer", "description": "Year for the annual palace; default the current year" })),
                    ("leap_month_split", json!({ "type": "boolean", "description": "Advance leap-month days 16..=30 to the next lunar month (15-day split school)" })),
                    ("late_zi_day_shift", json!({ "type": "boolean", "description": "Shift late-Zi (23:00-23:59) births to the next solar day before lunar conversion" })),
                    ("school", json!({ "type": "string", "enum": ["standard", "zhongzhou"], "default": "standard", "description": "Lineage: zhongzhou (中州派) changes some stars, 命主 and the four transformations" })),
                    ("target_date", json!({ "type": "string", "description": "Return the limit layers (大限, 小限, 流年, 流月, 流日, 流時) at this date: 'YYYY-MM-DD[ HH:MM]' in the birth timezone, or RFC 3339; excludes target_year" })),
                ],
            ),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "chart": object,
                    "currentDaxian": object,
                    "currentLiuNian": object,
                    "minorLimit": nullable,
                    "douJun": nullable,
                    "daxianSiHua": nullable,
                    "soulSanFangSiZheng": nullable,
                    "tongXian": nullable,
                    "horoscope": nullable
                },
                "required": ["meta", "chart", "currentDaxian", "currentLiuNian", "minorLimit", "douJun", "daxianSiHua", "soulSanFangSiZheng", "tongXian", "horoscope"]
            }),
        ),
        tool(
            "eon_human_design",
            "Human Design Chart",
            "Human Design: type, strategy, signature, not-self theme, authority (incl. Lunar for Reflectors), profile, centers, gates and channels with their names, channel energy types, circuitry (Tribal/Individual/Collective and sub-circuit groups, dominant circuit), line fixation (exaltation, detriment, juxtaposition, including harmonic-gate fixing), incarnation cross; optionally overlay a transit date or a planetary return.",
            with(single(), vec![
                ("transit_at", json!({ "type": "string", "description": "Overlay the sky of this date on the natal chart: 'YYYY-MM-DD[ HH:MM]' in the birth timezone, or RFC 3339" })),
                ("return", json!({ "type": "string", "enum": ["solar", "saturn", "chiron"], "description": "Planetary return chart overlaid on the natal chart" })),
                ("year", json!({ "type": "integer", "description": "Year of the solar return (required for return=solar)" })),
            ]),
            &["birth"],
            // The natal chart, or a transit or return overlaid on it.
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "result": object,
                    "natal_chart": object,
                    "transit_chart": object,
                    "composite_connection": object,
                    "target_date": { "type": "string" },
                    "is_return": { "type": ["string", "null"] }
                },
                "anyOf": [
                    { "required": ["meta", "result"] },
                    { "required": ["natal_chart", "transit_chart", "composite_connection", "target_date", "is_return"] }
                ]
            }),
        ),
        tool(
            "eon_human_design_penta",
            "Human Design Penta",
            "Human Design Penta (group dynamics) for 3 to 5 people.",
            {
                let mut m = Map::new();
                m.insert("members".to_string(), json!({
                    "type": "array", "minItems": 3, "maxItems": 5,
                    "items": { "type": "string" },
                    "description": "Each member as 'YYYY-MM-DD HH:MM' or 'YYYY-MM-DD HH:MM@city'"
                }));
                m.insert("city".to_string(), json!({ "type": "string", "description": "Default city for members without '@city'" }));
                m
            },
            &["members"],
            json!({
                "type": "object",
                "properties": {
                    "participants": { "type": "integer" },
                    "channels": array,
                    "fully_defined_channels": { "type": "integer" },
                    "active_gates": object,
                    "gaps": array
                },
                "required": ["participants", "channels", "fully_defined_channels", "active_gates", "gaps"]
            }),
        ),
        tool(
            "eon_qimen",
            "QiMen DunJia Plate",
            "QiMen DunJia plate: Yin/Yang Dun, Ju, chief star, envoy door, nine palaces with void palaces, horse star, formations and per-palace scores. Cast it for the birth moment, or for any moment (divination chart) with 'at', and optionally read the palaces that stand for a question.",
            with(single(), vec![
                ("at", json!({ "type": "string", "description": "Cast the plate for this moment ('YYYY-MM-DD HH:MM', local time of the place) instead of the birth moment; place, timezone and gender still come from the birth fields" })),
                ("question", json!({ "type": "string", "enum": ["general", "wealth", "career", "marriage", "health", "travel", "lawsuit", "study"], "description": "Read the palaces that stand for this question (hour plate only)" })),
                ("scope", json!({ "type": "string", "enum": ["hour", "day", "month", "year"], "default": "hour", "description": "Which plate to cast: hour, day, month or year" })),
                ("ju_method", json!({ "type": "string", "enum": ["chaibu", "zhirun"], "default": "chaibu", "description": "How the ju of an hour plate is chosen: 拆補 or 置閏" })),
                ("hidden_stems", json!({ "type": "string", "enum": ["zhishi", "door"], "default": "zhishi", "description": "Hidden stem (暗干) placement: from the value envoy door, or the home palace of each door" })),
            ]),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "report": object,
                    "reading": object
                },
                "required": ["meta", "report"]
            }),
        ),
        tool(
            "eon_liuren",
            "Da Liu Ren Board",
            "Da Liu Ren (大六壬): heaven and earth plates, four lessons, three transmissions by the nine methods, twelve generals, hidden stems, seasonal strength, spirit stars and structural pattern names. Structure only, no judgment. Cast it for the birth moment, or for any moment with 'at'.",
            with(birth_props("", "Person's", false), vec![
                ("at", json!({ "type": "string", "description": "Cast the board for this moment ('YYYY-MM-DD HH:MM', local time of the place) instead of the birth moment; place and timezone still come from the birth fields" })),
                ("hour_branch", json!({ "type": "string", "description": "Cast with this hour branch instead of that of the moment (活時): 子..亥 or zi..hai" })),
                ("month_general", json!({ "type": "string", "description": "Month general (月將) instead of the one from the Sun: 子..亥 or zi..hai" })),
                ("nobleman", json!({ "type": "string", "enum": ["auto", "day", "night"], "default": "auto", "description": "Day or night 貴人; auto is day from the 卯 hour to the 申 hour" })),
                ("nobleman_table", json!({ "type": "string", "enum": ["standard", "jia-yang"], "default": "standard", "description": "貴人 table: standard (甲戊庚牛羊) or jia-yang (甲羊戊庚牛)" })),
                ("shehai", json!({ "type": "string", "enum": ["depth", "meng-zhong-ji"], "default": "depth", "description": "涉害 rule: count the harm met on the way home, or 孟仲季 without counting" })),
            ]),
            &["birth"],
            json!({
                "type": "object",
                "properties": { "meta": meta_schema(), "chart": object },
                "required": ["meta", "chart"]
            }),
        ),
        tool(
            "eon_numerology",
            "Numerology Profile",
            "Numerology (Pythagorean or Chaldean letters): life path, birthday, expression/soul urge/personality/maturity, hidden passion, balance, cornerstone/capstone, missing numbers (with a Latin name), karmic debts (13/14/16/19), pinnacles, personal year/month/day, universal year/month/day, birth-date grid with arrows, letter transits and essence by age (name written 'First [Middle] Last', hyphenate multi-word parts, no suffixes).",
            with(single(), vec![
                ("target_year", json!({ "type": "integer", "description": "Year for the Personal Year number (no Personal Month/Day); default today" })),
                ("target_date", json!({ "type": "string", "description": "'YYYY-MM-DD' date for the Personal Year, Month and Day; default today. Takes precedence over target_year" })),
                ("system", json!({ "type": "string", "enum": ["pythagorean", "chaldean"], "default": "pythagorean", "description": "Letter-to-number system for the name numbers" })),
                ("essence_from_age", json!({ "type": "integer", "minimum": 0, "maximum": 120, "description": "First age of a letter-transit and essence table (needs name and essence_to_age)" })),
                ("essence_to_age", json!({ "type": "integer", "minimum": 0, "maximum": 120, "description": "Last age of that table, inclusive" })),
            ]),
            &["birth"],
            meta_and_result(),
        ),
        tool(
            "eon_iching",
            "I Ching HeLuo Hexagrams",
            "I Ching / HeLuo hexagrams: pre-natal, post-natal, governing line and lifetime cycles.",
            single(),
            &["birth"],
            json!({
                "type": "object",
                "properties": {
                    "meta": meta_schema(),
                    "result": { "type": "object" },
                    "hexagramNames": { "type": "object" }
                },
                "required": ["meta", "result"]
            }),
        ),
        tool(
            "eon_compatibility",
            "Two-Person Compatibility",
            "Two-person compatibility across Saju (stems/branches), Vedic (Ashtakoota 36 points, Mangal dosha), Western (synastry + composite), Human Design (connection chart), Zi Wei Dou Shu (cross-chart 四化 flights, heuristic) and Numerology (Life Path / Expression / Soul Urge pairs, heuristic; give name and partner_name for the name pairs). Systems that cannot run (e.g. unknown birth time) are reported as skipped.",
            with(partnered(), vec![
                ("system", json!({ "type": "string", "enum": ["all", "saju", "vedic", "western", "hd", "zwds", "numerology"], "default": "all" })),
                ("house_system", json!({ "type": "string", "description": "House system for the Western charts (default Placidus)" })),
                ("zodiac", json!({ "type": "string", "enum": ["tropical", "sidereal"], "description": "Zodiac of the Western charts (default tropical)" })),
                ("ayanamsa", json!({ "type": "string", "enum": ["FaganBradley", "Lahiri", "Raman", "Krishnamurti"], "description": "Ayanamsa of sidereal Western charts (default FaganBradley)" })),
            ]),
            &["birth", "partner_birth"],
            // Only the systems asked for are present, and `skipped` only when one could not run.
            json!({
                "type": "object",
                "properties": {
                    "saju": object,
                    "vedic": object,
                    "western": object,
                    "hd": object,
                    "zwds": object,
                    "numerology": object,
                    "skipped": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": { "system": { "type": "string" }, "reason": { "type": "string" } },
                            "required": ["system", "reason"]
                        }
                    }
                },
                "minProperties": 1
            }),
        ),
        rise_set_definition(),
        panchanga_definition(),
        almanac_definition(),
        select_dates_definition(),
    ];
    tools.extend(casting::definitions());
    tools
}

fn rise_set_definition() -> Value {
    let mut props = Map::new();
    let mut put = |name: &str, schema: Value| {
        props.insert(name.to_string(), schema);
    };
    put(
        "date",
        json!({ "type": "string", "description": "Local civil date 'YYYY-MM-DD' (default: today in the timezone). Years before 1 use astronomical numbering: '-0500-06-15'" }),
    );
    put(
        "city",
        json!({ "type": "string", "description": "Place name in English or Korean (resolves coordinates and timezone), e.g. 'Seoul', 'Tromsø'" }),
    );
    put(
        "lat",
        json!({ "type": "number", "description": "Latitude (-90 to 90; default Seoul)" }),
    );
    put(
        "lon",
        json!({ "type": "number", "description": "Longitude (-180 to 180; default Seoul)" }),
    );
    put(
        "timezone",
        json!({ "type": "string", "description": "IANA timezone, e.g. 'Asia/Seoul'" }),
    );
    put(
        "disc",
        json!({ "type": "string", "enum": ["upper-limb", "centre"], "default": "upper-limb", "description": "What rising and setting refer to: the upper limb with 34' of refraction (almanac), or the disc centre without refraction" }),
    );
    put(
        "horizon_height_m",
        json!({ "type": "number", "default": 0, "description": "Height of the observer above the visible horizon in metres (0 to 100000)" }),
    );
    let object = json!({ "type": "object" });
    let string = json!({ "type": "string" });
    let number = json!({ "type": "number" });
    tool(
        "eon_rise_set",
        "Sun and Moon Rise, Set and Twilight",
        "Sunrise, sunset, moonrise, moonset, meridian transits and civil/nautical/astronomical twilight of one local day at a place. Polar days and nights are reported as such.",
        props,
        &[],
        json!({
            "type": "object",
            "properties": {
                "date": string,
                "timezone": string,
                "lat": number,
                "lon": number,
                "horizonHeightM": number,
                "disc": string,
                "windowStart": object,
                "windowEnd": object,
                "sun": object,
                "moon": object,
                "civilTwilight": object,
                "nauticalTwilight": object,
                "astronomicalTwilight": object
            },
            "required": ["date", "timezone", "lat", "lon", "horizonHeightM", "disc", "windowStart", "windowEnd", "sun", "moon", "civilTwilight", "nauticalTwilight", "astronomicalTwilight"]
        }),
    )
}

fn panchanga_definition() -> Value {
    let text = |description: &str| json!({ "type": "string", "description": description });
    let number = |description: &str| json!({ "type": "number", "description": description });
    let props: Map<String, Value> = [
        ("date", text("Civil date 'YYYY-MM-DD' at the place (default: today in the timezone). Not with 'at'")),
        ("at", text("Instant whose panchanga day is wanted: 'YYYY-MM-DD[ HH:MM]' in the timezone, or RFC 3339; before sunrise it belongs to the previous day")),
        ("city", text("Place name in English or Korean (resolves coordinates and timezone), e.g. 'New Delhi'")),
        ("lat", number("Latitude (-90 to 90; default Seoul)")),
        ("lon", number("Longitude (-180 to 180; default Seoul)")),
        ("timezone", text("IANA timezone, e.g. 'Asia/Kolkata'")),
        ("ayanamsa", json!({ "type": "string", "enum": ["Lahiri", "FaganBradley", "Raman", "Krishnamurti"], "description": "Default Lahiri" })),
        ("rise_convention", json!({ "type": "string", "enum": ["panchanga", "almanac", "hindu"], "default": "panchanga", "description": "panchanga: Sun upper limb, Moon centre; almanac: both upper limb; hindu: both centre without refraction" })),
        ("birth", text("Natal birth date and time 'YYYY-MM-DD HH:MM', for Tarabala and Chandrabala")),
        ("birth_city", text("Birth city")),
        ("birth_lat", number("Birth latitude")),
        ("birth_lon", number("Birth longitude")),
        ("birth_timezone", text("IANA timezone of the birth place")),
        ("lunar", json!({ "type": "boolean", "description": "True if the birth date is a lunar calendar date" })),
        ("leap", json!({ "type": "boolean", "description": "True if the lunar birth month is a leap month" })),
        ("julian", julian_prop()),
        ("lunar_calendar", lunar_calendar_prop()),
        ("janma_nakshatra", json!({ "type": "integer", "minimum": 1, "maximum": 27, "description": "Natal Moon nakshatra, instead of 'birth'" })),
        ("janma_rasi", json!({ "type": "integer", "minimum": 1, "maximum": 12, "description": "Natal Moon rasi (1 = Aries), instead of 'birth'" })),
    ]
    .into_iter()
    .map(|(name, schema)| (name.to_string(), schema))
    .collect();
    let object = json!({ "type": "object" });
    let string = json!({ "type": "string" });
    let number = json!({ "type": "number" });
    let nullable_string = json!({ "type": ["string", "null"] });
    tool(
        "eon_panchanga",
        "Panchanga and Muhurta",
        "Hindu panchanga of one day at a place (tithi, nakshatra, yoga, karana with end times, lunar month, samvatsara, ritu, sunrise to moonset) and its muhurta windows: Rahu Kalam, Yamaganda, Gulika, Abhijit, Brahma, Durmuhurta, Varjya, Amrit Kala, Choghadiya, Hora, Panchaka, and Tarabala/Chandrabala for a natal Moon. Times are UTC in JSON and local in text.",
        props,
        &[],
        json!({
            "type": "object",
            "properties": {
                "date": string,
                "timezone": string,
                "lat": number,
                "lon": number,
                "city": nullable_string,
                "at": nullable_string,
                "ayanamsa": string,
                "riseConvention": string,
                "day": object,
                "muhurta": object
            },
            "required": ["date", "timezone", "lat", "lon", "city", "at", "ayanamsa", "riseConvention", "day", "muhurta"]
        }),
    )
}

fn timezone_prop() -> Value {
    json!({ "type": "string", "default": "Asia/Seoul", "description": "IANA timezone that decides which date a solar term falls on; 'tz' is accepted too. Printed Chinese almanacs use UTC+8 ('Asia/Shanghai')" })
}

fn almanac_definition() -> Value {
    let mut props = Map::new();
    let mut put = |name: &str, schema: Value| {
        props.insert(name.to_string(), schema);
    };
    put(
        "date",
        json!({ "type": "string", "description": "Civil date 'YYYY-MM-DD' (default: today in the timezone)" }),
    );
    put(
        "to",
        json!({ "type": "string", "description": "Last date of a range, inclusive (at most 62 days)" }),
    );
    put("timezone", timezone_prop());
    put(
        "hours",
        json!({ "type": "boolean", "description": "Add the twelve double hours of each date" }),
    );
    tool(
        "eon_almanac",
        "Daily Almanac",
        "Daily almanac (黃曆) of one date or a range: pillars, solar term and pentad, day officer (建除), 黃道/黑道 deity, mansion, 宜忌 (one compiler's table), 彭祖百忌, 沖煞, nine stars and, on request, the hours.",
        props,
        &[],
        json!({
            "type": "object",
            "properties": {
                "timezone": { "type": "string" },
                "yiJiSource": { "type": "string" },
                "days": { "type": "array" }
            },
            "required": ["timezone", "yiJiSource", "days"]
        }),
    )
}

fn select_dates_definition() -> Value {
    let mut props = Map::new();
    let mut put = |name: &str, schema: Value| {
        props.insert(name.to_string(), schema);
    };
    let strings = |description: &str| json!({ "type": "array", "items": { "type": "string" }, "description": description });
    put(
        "from",
        json!({ "type": "string", "description": "First date 'YYYY-MM-DD'" }),
    );
    put(
        "to",
        json!({ "type": "string", "description": "Last date, inclusive (at most 1100 days)" }),
    );
    put("timezone", timezone_prop());
    put(
        "activities",
        strings("Each must be in 宜 and none in 忌: traditional or simplified Chinese, or an alias (marriage, engagement, move, move-in, open-business, contract, trade, travel, ground-breaking, renovation, burial, worship, prayer, medical, bed, planting, buy-vehicle, buy-property)"),
    );
    put(
        "yellow",
        json!({ "type": "boolean", "description": "Keep only 黃道 days" }),
    );
    put(
        "officers",
        strings("Day officers to keep: 建除滿平定執破危成收開閉 or pinyin"),
    );
    put("exclude_officers", strings("Day officers to reject"));
    put(
        "avoid_clash",
        strings("Branches (子..亥 or pinyin) a day must not clash with"),
    );
    put(
        "birth",
        json!({ "type": "string", "description": "Birth 'YYYY-MM-DD[ HH:MM]' in the timezone; rejects days clashing with its year branch (本命沖)" }),
    );
    put(
        "lunar",
        json!({ "type": "boolean", "description": "True if the birth date is a lunar calendar date" }),
    );
    put(
        "leap",
        json!({ "type": "boolean", "description": "True if the lunar birth month is a leap month" }),
    );
    put("julian", julian_prop());
    put("lunar_calendar", lunar_calendar_prop());
    put("weekdays", strings("Weekdays to keep: mon to sun"));
    put(
        "limit",
        json!({ "type": "integer", "minimum": 1, "default": 100, "description": "Most dates returned" }),
    );
    tool(
        "eon_select_dates",
        "Date Selection",
        "Date selection (擇日): the dates of a range that meet almanac criteria, with their facts. No ranking and no score.",
        props,
        &["from", "to"],
        json!({
            "type": "object",
            "properties": {
                "timezone": { "type": "string" },
                "yiJiSource": { "type": "string" },
                "scanned": { "type": "integer" },
                "truncated": { "type": "boolean" },
                "days": { "type": "array" }
            },
            "required": ["timezone", "yiJiSource", "scanned", "truncated", "days"]
        }),
    )
}

/// What a tool run produced.
pub(super) struct ToolOutput {
    /// The rendering used: `text` or `json`; `eon_analyze` has `agent`, `json` or `markdown`.
    pub format: &'static str,
    pub text: String,
}

fn render(r: Rendered, format: EngineFormat) -> Result<ToolOutput> {
    Ok(ToolOutput {
        format: match format {
            EngineFormat::Json => "json",
            EngineFormat::Text => "text",
        },
        text: r.render(format)?,
    })
}

/// Runs a tool. `None` means the tool name is not one of these tools.
pub(super) fn call(name: &str, args: &Value) -> Option<Result<ToolOutput, String>> {
    let a = Args(args);
    let result: Result<ToolOutput> = match name {
        "eon_saju" => (|| {
            let format = a.format()?;
            let cmd = SajuCommand {
                birth: a.birth("", "m")?,
                night_rat: a.bool("night_rat")?,
                eot: a.bool("eot")?,
                minor_luck: a.minor_luck()?,
                format,
            };
            render(super::saju::execute(&cmd)?, format)
        })(),
        "eon_saju_luck" => (|| {
            let format = a.format()?;
            let cmd = TransitCommand {
                birth: a.birth("", "m")?,
                at: a.str("at")?,
                night_rat: a.bool("night_rat")?,
                minor_luck: a.minor_luck()?,
                format,
            };
            render(super::transit::execute(&cmd)?, format)
        })(),
        "eon_vedic" => (|| {
            let format = a.format()?;
            let cmd = VedicCommand {
                birth: a.birth("", "m")?,
                ayanamsa: a.str("ayanamsa")?,
                target_year: a.i32("target_year")?,
                year_type: a.str("year_type")?,
                dashas: a.strings("dashas")?,
                dasha_levels: a.small("dasha_levels", 3)?,
                drig_years: a.str("drig_years")?,
                brahma_sign: a.small("brahma_sign", 12)?,
                format,
            };
            render(super::vedic::execute(&cmd)?, format)
        })(),
        "eon_western" => (|| {
            let format = a.format()?;
            let cmd = WesternCommand {
                birth: a.birth("", "m")?,
                house_system: a
                    .str("house_system")?
                    .unwrap_or_else(|| "Placidus".to_string()),
                progress_to: a.str("progress_to")?,
                transit_at: a.str("transit_at")?,
                solar_arc_to: a.str("solar_arc_to")?,
                profection_at: a.str("profection_at")?,
                solar_return: a.i32("solar_return")?,
                lunar_return_after: a.str("lunar_return_after")?,
                return_city: a.str("return_city")?,
                zodiac: a.str("zodiac")?,
                ayanamsa: a.str("ayanamsa")?,
                search_transits: a.str("search_transits")?,
                search_eclipses: a.str("search_eclipses")?,
                until: a.str("until")?,
                bodies: a.str("bodies")?,
                points: a.str("points")?,
                aspects: a.str("aspects")?,
                eclipse_orb: a.number("eclipse_orb")?,
                planet_return: a.str("planet_return")?,
                return_after: a.str("return_after")?,
                format,
            };
            let chosen = [
                cmd.search_transits.is_some(),
                cmd.search_eclipses.is_some(),
                cmd.planet_return.is_some(),
                cmd.progress_to.is_some(),
                cmd.transit_at.is_some(),
                cmd.solar_arc_to.is_some(),
                cmd.profection_at.is_some(),
                cmd.solar_return.is_some(),
                cmd.lunar_return_after.is_some(),
            ]
            .iter()
            .filter(|set| **set)
            .count();
            if chosen > 1 {
                return Err(anyhow!(
                    "Use only one of progress_to, transit_at, solar_arc_to, profection_at, solar_return, lunar_return_after, search_transits, search_eclipses, planet_return"
                ));
            }
            render(super::western::execute(&cmd)?, format)
        })(),
        "eon_zwds" => (|| {
            let format = a.format()?;
            let cmd = ZwdsCommand {
                birth: a.birth("", "m")?,
                target_year: a.i32("target_year")?,
                leap_month_split: a.bool("leap_month_split")?,
                late_zi_day_shift: a.bool("late_zi_day_shift")?,
                school: match a.str("school")?.as_deref() {
                    None | Some("standard") => SchoolArg::Standard,
                    Some("zhongzhou") => SchoolArg::ZhongZhou,
                    Some(other) => {
                        return Err(anyhow!(
                            "Invalid school '{other}'. Expected standard or zhongzhou"
                        ))
                    }
                },
                target_date: a.str("target_date")?,
                format,
            };
            render(super::zwds::execute(&cmd)?, format)
        })(),
        "eon_human_design" => (|| {
            let format = a.format()?;
            let return_type = match a.str("return")?.as_deref() {
                None => None,
                Some("solar") => Some(HdReturn::Solar),
                Some("saturn") => Some(HdReturn::Saturn),
                Some("chiron") => Some(HdReturn::Chiron),
                Some(other) => {
                    return Err(anyhow!(
                        "Invalid return '{other}'. Expected solar, saturn or chiron"
                    ))
                }
            };
            let cmd = HdCommand {
                birth: a.birth("", "m")?,
                transit_at: a.str("transit_at")?,
                return_type,
                year: a.i32("year")?,
                format,
            };
            if cmd.transit_at.is_some() && cmd.return_type.is_some() {
                return Err(anyhow!("Use either 'transit_at' or 'return', not both"));
            }
            render(super::hd::execute(&cmd)?, format)
        })(),
        "eon_human_design_penta" => (|| {
            let format = a.format()?;
            let members = a
                .get("members")?
                .ok_or_else(|| anyhow!("missing required argument 'members'"))?;
            let members = members
                .as_array()
                .and_then(|list| {
                    list.iter()
                        .map(|v| v.as_str().map(str::to_string))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| wrong_type("members", "an array of strings", members))?;
            let cmd = PentaCommand {
                members,
                city: a.str("city")?,
                format,
            };
            render(super::penta::execute(&cmd)?, format)
        })(),
        "eon_qimen" => (|| {
            let format = a.format()?;
            let question = match a.str("question")? {
                None => None,
                Some(text) => Some(super::qimen::QuestionArg::parse(&text).ok_or_else(|| {
                    anyhow!("Invalid question '{text}'. Expected general, wealth, career, marriage, health, travel, lawsuit or study")
                })?),
            };
            let scope = match a.str("scope")? {
                None => Default::default(),
                Some(text) => super::qimen::ScopeArg::parse(&text).ok_or_else(|| {
                    anyhow!("Invalid scope '{text}'. Expected hour, day, month or year")
                })?,
            };
            let ju_method = match a.str("ju_method")? {
                None => Default::default(),
                Some(text) => super::qimen::JuMethodArg::parse(&text).ok_or_else(|| {
                    anyhow!("Invalid ju_method '{text}'. Expected chaibu or zhirun")
                })?,
            };
            let hidden_stems = match a.str("hidden_stems")? {
                None => Default::default(),
                Some(text) => super::qimen::HiddenStemsArg::parse(&text).ok_or_else(|| {
                    anyhow!("Invalid hidden_stems '{text}'. Expected zhishi or door")
                })?,
            };
            let cmd = QimenCommand {
                birth: a.birth("", "m")?,
                at: a.str("at")?,
                question,
                scope,
                ju_method,
                hidden_stems,
                format,
            };
            render(super::qimen::execute(&cmd)?, format)
        })(),
        "eon_liuren" => (|| {
            let format = a.format()?;
            let branch = |key: &str| {
                a.str(key)?
                    .map(|text| parse_branch(&text).map_err(|e| anyhow!("Invalid {key}: {e}")))
                    .transpose()
            };
            let cmd = LiurenCommand {
                birth: a.birth("", "m")?,
                at: a.str("at")?,
                hour_branch: branch("hour_branch")?,
                month_general: branch("month_general")?,
                nobleman: match a.str("nobleman")? {
                    None => NoblemanArg::default(),
                    Some(text) => NoblemanArg::parse(&text).ok_or_else(|| {
                        anyhow!("Invalid nobleman '{text}'. Expected auto, day or night")
                    })?,
                },
                nobleman_table: match a.str("nobleman_table")? {
                    None => NoblemanTableArg::default(),
                    Some(text) => NoblemanTableArg::parse(&text).ok_or_else(|| {
                        anyhow!("Invalid nobleman_table '{text}'. Expected standard or jia-yang")
                    })?,
                },
                shehai: match a.str("shehai")? {
                    None => SheHaiArg::default(),
                    Some(text) => SheHaiArg::parse(&text).ok_or_else(|| {
                        anyhow!("Invalid shehai '{text}'. Expected depth or meng-zhong-ji")
                    })?,
                },
                format,
            };
            render(super::liuren::execute(&cmd)?, format)
        })(),
        "eon_numerology" => (|| {
            let format = a.format()?;
            let target_year =
                match a.i32("target_year")? {
                    Some(y) => Some(u32::try_from(y).ok().filter(|y| *y > 0).ok_or_else(|| {
                        anyhow!("'target_year' must be a positive integer, got {y}")
                    })?),
                    None => None,
                };
            let system = match a.str("system")?.as_deref() {
                None | Some("pythagorean") => NumerologySystemArg::Pythagorean,
                Some("chaldean") => NumerologySystemArg::Chaldean,
                Some(other) => {
                    return Err(anyhow!(
                        "Invalid system '{other}'. Expected pythagorean or chaldean"
                    ))
                }
            };
            let target_date = a.str("target_date")?;
            let essence_age = |key: &str| -> Result<Option<u32>> {
                a.i32(key)?
                    .map(|age| {
                        u32::try_from(age)
                            .ok()
                            .filter(|age| *age <= 120)
                            .ok_or_else(|| anyhow!("'{key}' must be between 0 and 120, got {age}"))
                    })
                    .transpose()
            };
            let cmd = NumerologyCommand {
                birth: a.birth("", "m")?,
                // A target date wins over a bare target year (the CLI flags conflict).
                target_year: if target_date.is_some() {
                    None
                } else {
                    target_year
                },
                target_date,
                system,
                essence_from_age: essence_age("essence_from_age")?,
                essence_to_age: essence_age("essence_to_age")?,
                format,
            };
            render(super::numerology::execute(&cmd)?, format)
        })(),
        "eon_iching" => (|| {
            let format = a.format()?;
            let cmd = IchingCommand {
                birth: a.birth("", "m")?,
                format,
            };
            render(super::iching::execute(&cmd)?, format)
        })(),
        "eon_cast" => casting::cast(&a),
        "eon_hexagram" => casting::hexagram(&a),
        "eon_compatibility" => (|| {
            let format = a.format()?;
            let system = match a.str("system")?.as_deref() {
                None | Some("all") => CompatSystem::All,
                Some("saju") => CompatSystem::Saju,
                Some("vedic") => CompatSystem::Vedic,
                Some("western") => CompatSystem::Western,
                Some("hd") => CompatSystem::Hd,
                Some("zwds") => CompatSystem::Zwds,
                Some("numerology") => CompatSystem::Numerology,
                Some(other) => {
                    return Err(anyhow!(
                        "Invalid system '{other}'. Expected all, saju, vedic, western, hd, zwds or numerology"
                    ))
                }
            };
            let cmd = CompatCommand {
                birth: a.birth("", "m")?,
                partner: a.partner()?,
                system,
                house_system: a
                    .str("house_system")?
                    .unwrap_or_else(|| "Placidus".to_string()),
                zodiac: a.str("zodiac")?,
                ayanamsa: a.str("ayanamsa")?,
                format,
            };
            render(super::compat::execute(&cmd)?, format)
        })(),
        "eon_almanac" => (|| {
            let format = a.format()?;
            let cmd = AlmanacCommand {
                date: a.str("date")?,
                to: a.str("to")?,
                tz: a.tz()?,
                hours: a.bool("hours")?,
                format,
            };
            render(super::almanac::execute(&cmd)?, format)
        })(),
        "eon_select_dates" => (|| {
            let format = a.format()?;
            let limit = a.i32("limit")?.unwrap_or(100);
            let cmd = SelectDatesCommand {
                from: a.require("from")?,
                to: a.require("to")?,
                tz: a.tz()?,
                activities: a.strings("activities")?,
                yellow: a.bool("yellow")?,
                officers: a.strings("officers")?,
                exclude_officers: a.strings("exclude_officers")?,
                avoid_clash: a.strings("avoid_clash")?,
                birth: a.str("birth")?,
                lunar: a.bool("lunar")?,
                leap: a.bool("leap")?,
                julian: a.bool("julian")?,
                lunar_calendar: a.lunar_calendar("lunar_calendar")?,
                weekdays: a.strings("weekdays")?,
                limit: usize::try_from(limit)
                    .ok()
                    .filter(|&n| n > 0)
                    .ok_or_else(|| anyhow!("'limit' must be at least 1, got {limit}"))?,
                format,
            };
            render(super::select_dates::execute(&cmd)?, format)
        })(),
        "eon_rise_set" => (|| {
            let format = a.format()?;
            let disc = match a.str("disc")?.as_deref() {
                None | Some("upper-limb") => DiscArg::UpperLimb,
                Some("centre" | "center") => DiscArg::Centre,
                Some(other) => {
                    return Err(anyhow!(
                        "Invalid disc '{other}'. Expected upper-limb or centre"
                    ))
                }
            };
            // Read both spellings, so a wrong type is reported even when the other one wins.
            let (timezone, tz) = (a.str("timezone")?, a.str("tz")?);
            let cmd = RiseSetCommand {
                date: a.str("date")?,
                city: a.str("city")?,
                lat: a.lat("lat")?,
                lon: a.lon("lon")?,
                tz: timezone.or(tz),
                disc,
                horizon_height: a.number("horizon_height_m")?.unwrap_or(0.0),
                format,
            };
            render(super::rise_set::execute(&cmd)?, format)
        })(),
        "eon_panchanga" => (|| {
            let format = a.format()?;
            let index = |key: &str, max: i32| -> Result<Option<u8>> {
                match a.i32(key)? {
                    Some(v) if (1..=max).contains(&v) => Ok(Some(v as u8)),
                    Some(v) => Err(anyhow!("'{key}' must be 1..{max}, got {v}")),
                    None => Ok(None),
                }
            };
            // Read both spellings, so a wrong type is reported even when the other one wins.
            let (timezone, tz) = (a.str("timezone")?, a.str("tz")?);
            let (birth_timezone, birth_tz) = (a.str("birth_timezone")?, a.str("birth_tz")?);
            let cmd = PanchangaCommand {
                date: a.str("date")?,
                at: a.str("at")?,
                city: a.str("city")?,
                lat: a.lat("lat")?,
                lon: a.lon("lon")?,
                tz: timezone.or(tz),
                ayanamsa: a.str("ayanamsa")?,
                rise_convention: a.str("rise_convention")?,
                natal: NatalArgs {
                    birth: a.str("birth")?,
                    city: a.str("birth_city")?,
                    lat: a.lat("birth_lat")?,
                    lon: a.lon("birth_lon")?,
                    tz: birth_timezone.or(birth_tz),
                    lunar: a.bool("lunar")?,
                    leap: a.bool("leap")?,
                    julian: a.bool("julian")?,
                    lunar_calendar: a.lunar_calendar("lunar_calendar")?,
                },
                janma_nakshatra: index("janma_nakshatra", 27)?,
                janma_rasi: index("janma_rasi", 12)?,
                format,
            };
            render(super::panchanga::execute(&cmd)?, format)
        })(),
        _ => return None,
    };

    Some(result.map_err(|e| format!("{e}")))
}
