//! The reverse search, city search and calendar tools.

use anyhow::{anyhow, Result};
use serde_json::{json, Map, Value};

use super::super::mcp_tools::{lunar_calendar_prop, tool};
use super::super::search::{
    CalendarCommand, CitySearchCommand, SajuSearchCommand, ZwdsSearchCommand,
};
use super::{render, Args, ToolOutput};

fn props(entries: Vec<(&str, Value)>) -> Map<String, Value> {
    entries
        .into_iter()
        .map(|(name, schema)| (name.to_string(), schema))
        .collect()
}

/// Schema of a JSON result whose keys are all always present.
fn result_schema(keys: &[(&str, &str)]) -> Value {
    let properties: Map<String, Value> = keys
        .iter()
        .map(|(key, kind)| {
            let schema = match *kind {
                "nullable" => json!({ "type": ["integer", "null"] }),
                kind => json!({ "type": kind }),
            };
            ((*key).to_string(), schema)
        })
        .collect();
    let required: Vec<&str> = keys.iter().map(|(key, _)| *key).collect();
    json!({ "type": "object", "properties": properties, "required": required })
}

pub(super) fn definitions() -> Vec<Value> {
    let text = |d: &str| json!({ "type": "string", "description": d });
    let boolean = |d: &str| json!({ "type": "boolean", "description": d });
    let integer = |d: &str| json!({ "type": "integer", "description": d });
    let number = |d: &str| json!({ "type": "number", "description": d });
    let limit = |max: u32, default: u32| json!({ "type": "integer", "minimum": 1, "maximum": max, "default": default, "description": "Most results returned; 'truncated' tells whether more exist" });
    vec![
        tool(
            "eon_saju_search",
            "Saju Reverse Search",
            "Find the birth date and time windows that give a set of Four Pillars at a place, in civil time, with the same solar-term, day boundary, true solar time and time zone rules as eon_saju.",
            props(vec![
                ("year", text("Year pillar: 甲子, 갑자 or JiaZi")),
                ("month", text("Month pillar")),
                ("day", text("Day pillar")),
                ("hour", text("Hour pillar; without it the windows are whole days")),
                ("from_year", integer("First pillar year (the year of its 立春)")),
                ("to_year", integer("Last pillar year, at most 600 years from the first")),
                ("city", text("Birth city (resolves coordinates and timezone; default Seoul)")),
                ("lat", number("Latitude (-90 to 90)")),
                ("lon", number("Longitude (-180 to 180)")),
                ("timezone", text("IANA timezone")),
                ("night_rat", boolean("Keep 23:00-24:00 on the current day (夜子時)")),
                ("eot", boolean("Add the equation of time to true solar time")),
                ("limit", limit(1000, 100)),
            ]),
            &["year", "month", "day", "from_year", "to_year"],
            result_schema(&[
                ("pillars", "array"),
                ("fromYear", "integer"),
                ("toYear", "integer"),
                ("timezone", "string"),
                ("lat", "number"),
                ("lon", "number"),
                ("useNightRatHour", "boolean"),
                ("useEquationOfTime", "boolean"),
                ("windows", "array"),
                ("truncated", "boolean"),
            ]),
        ),
        tool(
            "eon_zwds_search",
            "Zi Wei Dou Shu Reverse Search",
            "List the birth dates and double hours whose Zi Wei Dou Shu chart has the wanted 命宮 or 身宮 branch, 五行局 or major stars in the 命宮. Give at least one feature.",
            props(vec![
                ("from_year", integer("First Gregorian year of birth dates")),
                ("to_year", integer("Last year, at most 60 years from the first")),
                ("soul_branch", text("命宮 branch: 子..亥 or zi..hai")),
                ("body_branch", text("身宮 branch")),
                ("bureau", text("五行局: water2, wood3, metal4, earth5 or fire6")),
                ("stars", json!({ "type": "array", "items": { "type": "string" }, "description": "Major stars that must all be in the 命宮 (紫微 or ZiWei)" })),
                ("timezone", text("IANA timezone of the civil times; default Asia/Seoul")),
                ("lunar_calendar", lunar_calendar_prop()),
                ("leap_month_split", boolean("Advance leap-month days 16..=30 to the next lunar month")),
                ("late_zi_day_shift", boolean("Read 23:00-23:59 with the next day's lunar date")),
                ("limit", limit(1000, 100)),
            ]),
            &["from_year", "to_year"],
            result_schema(&[
                ("fromYear", "integer"),
                ("toYear", "integer"),
                ("timezone", "string"),
                ("slots", "array"),
                ("truncated", "boolean"),
            ]),
        ),
        tool(
            "eon_city_search",
            "City Search",
            "Find places in the offline city database by name or name prefix (English or Korean), with coordinates and timezone.",
            props(vec![
                ("query", text("Name or its beginning; 'name, country-or-region' narrows it")),
                ("limit", limit(100, 10)),
            ]),
            &["query"],
            result_schema(&[
                ("query", "string"),
                ("cities", "array"),
                ("truncated", "boolean"),
            ]),
        ),
        tool(
            "eon_calendar",
            "Solar and Lunar Calendar Conversion",
            "Convert a Gregorian date to the lunar calendar or back, under Korean or Chinese rules, including leap months. Give exactly one of 'solar' or 'lunar'.",
            props(vec![
                ("solar", text("Gregorian date 'YYYY-MM-DD'")),
                ("lunar", text("Lunar date 'YYYY-MM-DD'")),
                ("leap", boolean("The lunar month is the leap month")),
                ("lunar_calendar", lunar_calendar_prop()),
            ]),
            &[],
            result_schema(&[
                ("calendar", "string"),
                ("solar", "string"),
                ("lunar", "object"),
                ("monthDays", "integer"),
                ("leapMonthOfYear", "nullable"),
                ("dayPillar", "string"),
                ("weekday", "string"),
            ]),
        ),
    ]
}

fn year(a: &Args, key: &str) -> Result<i32> {
    a.i32(key)?
        .ok_or_else(|| anyhow!("missing required argument '{key}'"))
}

/// `limit` as given, `default` when absent; the service checks the upper bound.
fn limit(a: &Args, default: i32) -> Result<usize> {
    let limit = a.i32("limit")?.unwrap_or(default);
    usize::try_from(limit).map_err(|_| anyhow!("'limit' must be at least 1, got {limit}"))
}

pub(super) fn saju(a: &Args) -> Result<ToolOutput> {
    let format = a.format()?;
    let (timezone, tz) = (a.str("timezone")?, a.str("tz")?);
    let cmd = SajuSearchCommand {
        year: a.require("year")?,
        month: a.require("month")?,
        day: a.require("day")?,
        hour: a.str("hour")?,
        from_year: year(a, "from_year")?,
        to_year: year(a, "to_year")?,
        city: a.str("city")?,
        lat: a.lat("lat")?,
        lon: a.lon("lon")?,
        tz: timezone.or(tz),
        night_rat: a.bool("night_rat")?,
        eot: a.bool("eot")?,
        limit: limit(a, 100)?,
        format,
    };
    render(super::super::search::saju_search(&cmd)?, format)
}

pub(super) fn zwds(a: &Args) -> Result<ToolOutput> {
    let format = a.format()?;
    let cmd = ZwdsSearchCommand {
        from_year: year(a, "from_year")?,
        to_year: year(a, "to_year")?,
        soul_branch: a.str("soul_branch")?,
        body_branch: a.str("body_branch")?,
        bureau: a.str("bureau")?,
        stars: a.strings("stars")?,
        tz: a.tz()?,
        lunar_calendar: a.lunar_calendar("lunar_calendar")?,
        leap_month_split: a.bool("leap_month_split")?,
        late_zi_day_shift: a.bool("late_zi_day_shift")?,
        limit: limit(a, 100)?,
        format,
    };
    render(super::super::search::zwds_search(&cmd)?, format)
}

pub(super) fn city(a: &Args) -> Result<ToolOutput> {
    let format = a.format()?;
    let cmd = CitySearchCommand {
        query: a.require("query")?,
        limit: limit(a, 10)?,
        format,
    };
    render(super::super::search::city_search(&cmd)?, format)
}

pub(super) fn calendar(a: &Args) -> Result<ToolOutput> {
    let format = a.format()?;
    let cmd = CalendarCommand {
        solar: a.str("solar")?,
        lunar: a.str("lunar")?,
        leap: a.bool("leap")?,
        lunar_calendar: a.lunar_calendar("lunar_calendar")?,
        format,
    };
    render(super::super::search::calendar(&cmd)?, format)
}
