//! `eon_cast` and `eon_hexagram`: wrappers of the `cast` and `hexagram` commands.

use anyhow::{anyhow, Result};
use clap::ValueEnum;
use serde_json::{json, Map, Value};

use super::{render, tool, wrong_type, Args, ToolOutput};
use crate::commands::cast::{CastCommand, TextsArg};
use crate::commands::hexagram::HexagramCommand;

fn texts_prop() -> Value {
    json!({ "type": "string", "enum": ["zh", "en", "both", "none"], "default": "zh", "description": "Texts to include: the Chinese 周易, Legge's 1882 English, both or none" })
}

pub(super) fn definitions() -> [Value; 2] {
    let string = |description: &str| json!({ "type": "string", "description": description });
    let boolean = |description: &str| json!({ "type": "boolean", "description": description });
    let integer =
        |description: &str| json!({ "type": "integer", "minimum": 0, "description": description });
    let cast: Map<String, Value> = [
        ("lines", string("Method: six line values from 6789, line 1 (bottom) first, e.g. '789678'")),
        ("coins", string("Method: six tosses of three coins, line 1 first, e.g. '322,332,333,222,333,332' (3 = 背, the reverse face; 2 = 字, the inscribed face)")),
        ("seed", integer("Method: virtual three-coin cast from this explicit seed")),
        ("numbers", json!({ "type": "array", "minItems": 1, "maxItems": 2, "items": { "type": "integer", "minimum": 1 }, "description": "Method: 梅花易數 with one number (needs the hour) or two numbers" })),
        ("sound", integer("Method: 梅花易數 with a count of sounds (needs the hour)")),
        ("time", boolean("Method: 梅花易數 from the lunar date and hour of 'at'")),
        ("add_hour", boolean("Add the hour to the moving line of a two-number cast")),
        ("at", string("Local civil time of the cast, 'YYYY-MM-DD HH:MM'")),
        ("city", string("Place of the cast (default Seoul)")),
        ("lat", json!({ "type": "number", "description": "Latitude (-90 to 90)" })),
        ("lon", json!({ "type": "number", "description": "Longitude (-180 to 180)" })),
        ("timezone", string("IANA timezone of the place")),
        ("hour_branch", string("Hour branch in place of 'at' (number and sound methods), e.g. '子' or 'zi'")),
        ("month_branch", string("Month branch for Liu Yao in place of 'at' (with 'day'), e.g. '卯'")),
        ("day", string("Day for Liu Yao in place of 'at' (with 'month_branch'), e.g. '戊寅'")),
        ("night_rat", boolean("Keep the day until midnight instead of changing it at 23:00")),
        ("civil_time", boolean("Use clock time (without daylight saving) instead of true solar time")),
        ("liuyao", boolean("Build the Liu Yao (六爻) chart")),
        ("topic", json!({ "type": "string", "enum": ["oneself", "parents", "siblings", "children", "spouse", "wealth", "lostProperty", "career", "exam", "documents", "residence", "travel", "illness", "medicine", "pregnancy", "litigation"], "description": "Select the 用神 for this kind of question (implies liuyao)" })),
        ("use", json!({ "type": "string", "enum": ["parent", "sibling", "offspring", "wealth", "officer", "subject", "object"], "description": "Select this 用神 instead of the topic's (implies liuyao)" })),
        ("gender", json!({ "type": "string", "enum": ["m", "f"], "description": "Querent's gender, for topic 'spouse' only" })),
        ("texts", texts_prop()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();

    let hexagram: Map<String, Value> = [
        (
            "query",
            string("King Wen number (1-64), Chinese name or hexagram symbol"),
        ),
        ("texts", texts_prop()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();

    let object = json!({ "type": "object" });
    let array = json!({ "type": "array" });
    let nullable = json!({ "type": ["object", "null"] });
    [
        tool(
            "eon_cast",
            "I Ching Casting",
            "Cast an I Ching hexagram: exactly one of lines, coins, seed, numbers, sound or time. Returns the primary, changed, nuclear, opposite and reverse hexagrams, the texts, 梅花易數 體用 for number methods, and on request the 六爻 chart with 用神 candidates. Nothing is interpreted or scored. Casting never uses the current time or randomness: a moment or a seed is used only when passed as 'at' or 'seed'.",
            cast,
            &[],
            json!({
                "type": "object",
                "properties": {
                    "meta": nullable,
                    "calendar": nullable,
                    "method": { "type": "string" },
                    "lines": array,
                    "primary": object,
                    "movingLines": array,
                    "changed": nullable,
                    "nuclear": object,
                    "opposite": object,
                    "reverse": object,
                    "meihua": nullable,
                    "liuyao": nullable,
                    "selection": nullable,
                    "texts": array
                },
                "required": ["meta", "calendar", "method", "lines", "primary", "movingLines", "changed", "nuclear", "opposite", "reverse", "meihua", "liuyao", "selection", "texts"]
            }),
        ),
        tool(
            "eon_hexagram",
            "I Ching Hexagram Reference",
            "Look up one of the 64 hexagrams: names, trigrams, 八宮 and 世應, nuclear, opposite and reverse hexagrams and the texts.",
            hexagram,
            &["query"],
            json!({
                "type": "object",
                "properties": {
                    "hexagram": object,
                    "palace": { "type": "string" },
                    "generation": { "type": "string" },
                    "shi": { "type": "integer" },
                    "ying": { "type": "integer" },
                    "nuclear": object,
                    "opposite": object,
                    "reverse": object,
                    "text": nullable
                },
                "required": ["hexagram", "palace", "generation", "shi", "ying", "nuclear", "opposite", "reverse", "text"]
            }),
        ),
    ]
}

fn integer(key: &str, value: &Value) -> Result<u64> {
    value
        .as_u64()
        .ok_or_else(|| wrong_type(key, "a non-negative integer", value))
}

/// The value of an enumerated argument, spelled as the CLI option spells it.
fn choice<T: ValueEnum>(args: &Args, key: &str) -> Result<Option<T>> {
    args.str(key)?
        .map(|text| T::from_str(&text, false).map_err(|_| anyhow!("Invalid {key} '{text}'")))
        .transpose()
}

pub(super) fn cast(a: &Args) -> Result<ToolOutput> {
    let format = a.format()?;
    // Read both spellings, so a wrong type is reported even when the other one wins.
    let (timezone, tz) = (a.str("timezone")?, a.str("tz")?);
    let numbers = a
        .get("numbers")?
        .map(|v| {
            v.as_array()
                .ok_or_else(|| wrong_type("numbers", "an array of integers", v))?
                .iter()
                .map(|n| integer("numbers", n))
                .collect::<Result<Vec<_>>>()
        })
        .transpose()?;
    let cmd = CastCommand {
        lines: a.str("lines")?,
        coins: a.str("coins")?,
        seed: a.get("seed")?.map(|v| integer("seed", v)).transpose()?,
        numbers,
        add_hour: a.bool("add_hour")?,
        sound: a.get("sound")?.map(|v| integer("sound", v)).transpose()?,
        time: a.bool("time")?,
        at: a.str("at")?,
        city: a.str("city")?,
        lat: a.lat("lat")?,
        lon: a.lon("lon")?,
        tz: timezone.or(tz),
        hour_branch: a.str("hour_branch")?,
        month_branch: a.str("month_branch")?,
        day: a.str("day")?,
        night_rat: a.bool("night_rat")?,
        civil_time: a.bool("civil_time")?,
        liuyao: a.bool("liuyao")?,
        topic: choice(a, "topic")?,
        use_target: choice(a, "use")?,
        gender: a.str("gender")?,
        texts: choice::<TextsArg>(a, "texts")?.unwrap_or_default(),
        format,
    };
    render(crate::commands::cast::execute(&cmd)?, format)
}

pub(super) fn hexagram(a: &Args) -> Result<ToolOutput> {
    let format = a.format()?;
    let cmd = HexagramCommand {
        query: a.require("query")?,
        texts: choice::<TextsArg>(a, "texts")?.unwrap_or_default(),
        format,
    };
    render(crate::commands::hexagram::execute(&cmd)?, format)
}
