use anyhow::{anyhow, Result};
use clap::{Args, ValueEnum};
use eon_service::dto::{AnalysisInput, LunarStandard};

pub mod almanac;
pub mod analyze;
pub mod cast;
pub mod compat;
pub mod hexagram;
pub mod iching;
pub mod kp_horary;
pub mod liuren;
pub mod mcp;
mod mcp_protocol;
pub mod mcp_tools;
pub mod numerology;
pub mod panchanga;
pub mod prompt;
pub mod qimen;
pub mod rise_set;
pub mod saju;
pub mod search;
pub mod select_dates;
pub mod transit;
pub mod vedic;
pub mod western;
pub mod zwds;

/// Output formats of the multi-engine commands (`analyze`).
///
/// - `agent`: high-density context block for LLM prompts (`text` is accepted as an alias)
/// - `json`: full typed engine DTOs
/// - `markdown`: human-readable report with tables
/// Items sharing a key, keeping the order in which each key first appears.
pub(crate) fn group_by<T, K: PartialEq>(
    items: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
) -> Vec<(K, Vec<T>)> {
    let mut groups: Vec<(K, Vec<T>)> = Vec::new();
    for item in items {
        let k = key(&item);
        match groups.iter_mut().find(|(existing, _)| *existing == k) {
            Some((_, group)) => group.push(item),
            None => groups.push((k, vec![item])),
        }
    }
    groups
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    #[value(alias = "text")]
    Agent,
    Json,
    Markdown,
}

/// Output formats of the single-engine commands (`saju`, `vedic`, ...).
///
/// - `json`: full typed engine DTO
/// - `text`: compact summary (`agent` and `markdown` are accepted as aliases)
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EngineFormat {
    #[default]
    Json,
    #[value(alias = "agent", alias = "markdown")]
    Text,
}

/// Lunar calendar of `--lunar` input and of Zi Wei Dou Shu (`--lunar-calendar`).
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LunarCalendarArg {
    /// Korean calendar (UTC+9)
    #[default]
    Korean,
    /// Modern astronomical rules on the Beijing meridian, not a reconstruction of historical dynastic calendars
    Chinese,
}

impl From<LunarCalendarArg> for LunarStandard {
    fn from(arg: LunarCalendarArg) -> Self {
        match arg {
            LunarCalendarArg::Korean => LunarStandard::Korean,
            LunarCalendarArg::Chinese => LunarStandard::Chinese,
        }
    }
}

/// A command result that can be shown as a compact text summary or as the full JSON.
///
/// The CLI prints it; the MCP server returns it as tool output.
pub struct Rendered {
    json: serde_json::Value,
    text: String,
}

impl Rendered {
    pub fn new<T: serde::Serialize>(value: &T, text: String) -> Result<Self> {
        Ok(Self {
            json: serde_json::to_value(value)?,
            text,
        })
    }

    pub fn from_parts(json: serde_json::Value, text: String) -> Self {
        Self { json, text }
    }

    /// Adds `warnings` about the input: a `warnings` array in JSON and lines before the text.
    /// Without warnings the output is unchanged.
    pub fn warned(mut self, warnings: Vec<String>) -> Self {
        if warnings.is_empty() {
            return self;
        }
        let lines: String = warnings.iter().map(|w| format!("Warning: {w}\n")).collect();
        self.text.insert_str(0, &lines);
        if let Some(object) = self.json.as_object_mut() {
            object.insert("warnings".to_string(), warnings.into());
        }
        self
    }

    pub fn render(&self, format: EngineFormat) -> Result<String> {
        match format {
            EngineFormat::Json => Ok(serde_json::to_string_pretty(&self.json)?),
            EngineFormat::Text => Ok(self.text.trim_end().to_string()),
        }
    }
}

/// Second person of a two-person command (`--partner-*` flags).
#[derive(Args, Debug, Clone)]
pub struct PartnerArgs {
    /// Partner birth datetime: 'YYYY-MM-DD HH:MM' or 'YYYY-MM-DD'
    #[arg(id = "partner_birth", long = "partner-birth")]
    pub birth: String,

    /// Partner gender: 'm' or 'f' (default: female)
    #[arg(id = "partner_gender", long = "partner-gender", default_value = "f")]
    pub gender: String,

    /// Partner birth city (resolves latitude, longitude and timezone)
    #[arg(id = "partner_city", long = "partner-city")]
    pub city: Option<String>,

    #[arg(
        id = "partner_lat",
        long = "partner-lat",
        allow_negative_numbers = true
    )]
    pub lat: Option<f64>,

    #[arg(
        id = "partner_lon",
        long = "partner-lon",
        allow_negative_numbers = true
    )]
    pub lon: Option<f64>,

    #[arg(id = "partner_tz", long = "partner-tz")]
    pub tz: Option<String>,

    /// Whether the partner birth date is a lunar calendar date
    #[arg(id = "partner_lunar", long = "partner-lunar")]
    pub lunar: bool,

    /// Whether the partner lunar birth month is a leap month
    #[arg(id = "partner_leap", long = "partner-leap")]
    pub leap: bool,

    /// The partner birth date is a proleptic Julian calendar date (year starting 1 January)
    #[arg(
        id = "partner_julian",
        long = "partner-julian",
        conflicts_with = "partner_lunar"
    )]
    pub julian: bool,

    /// Lunar calendar for --partner-lunar input and the partner's Zi Wei Dou Shu chart: korean (UTC+9) or chinese (Beijing)
    #[arg(
        id = "partner_lunar_calendar",
        long = "partner-lunar-calendar",
        value_enum,
        default_value = "korean"
    )]
    pub lunar_calendar: LunarCalendarArg,

    /// Partner full name in English/Latin letters (Numerology compatibility)
    #[arg(id = "partner_name", long = "partner-name")]
    pub name: Option<String>,
}

impl PartnerArgs {
    pub fn to_birth_args(&self) -> BirthArgs {
        BirthArgs {
            birth: self.birth.clone(),
            gender: self.gender.clone(),
            city: self.city.clone(),
            lat: self.lat,
            lon: self.lon,
            tz: self.tz.clone(),
            lunar: self.lunar,
            leap: self.leap,
            julian: self.julian,
            lunar_calendar: self.lunar_calendar,
            name: self.name.clone(),
        }
    }
}

#[derive(Args, Debug, Clone)]
pub struct BirthArgs {
    /// Birth datetime: 'YYYY-MM-DD HH:MM' or 'YYYY-MM-DD' (e.g. '1990-05-15 10:30').
    /// Years before 1 use astronomical numbering (0 is 1 BCE, -500 is 501 BCE) and need
    /// the '=' form: --birth='-0500-06-15 12:00'
    #[arg(short, long)]
    pub birth: String,

    /// Gender: 'm', 'male', 'f', 'female' (default: male)
    #[arg(short, long, default_value = "m")]
    pub gender: String,

    /// Birth city, in English or Korean (e.g. 'seoul', '목포', 'new york', 'Gwangju, Gyeonggi').
    /// Resolves latitude, longitude and timezone from 34,520 GeoNames places;
    /// add ', country' or ', region' to pick between places with the same name.
    #[arg(short, long)]
    pub city: Option<String>,

    /// Latitude (default: 37.5665 for Seoul, or automatically resolved from --city)
    #[arg(long, allow_negative_numbers = true)]
    pub lat: Option<f64>,

    /// Longitude (default: 126.9780 for Seoul, or automatically resolved from --city)
    #[arg(long, allow_negative_numbers = true)]
    pub lon: Option<f64>,

    /// IANA timezone (default: from --city, else the nearest city to --lat/--lon, else Asia/Seoul)
    #[arg(long)]
    pub tz: Option<String>,

    /// Whether the birth date is Lunar calendar
    #[arg(long)]
    pub lunar: bool,

    /// Whether the lunar birth month is a leap month
    #[arg(long)]
    pub leap: bool,

    /// The birth date is a proleptic Julian calendar date (year starting 1 January)
    ///
    /// Only the birth date is converted; every other date of the command stays Gregorian.
    /// A dual-dated year such as "1731/2" is the one that starts on 1 January: Washington's
    /// "11 February 1731/2" is entered as 1732-02-11.
    #[arg(long, conflicts_with = "lunar")]
    pub julian: bool,

    /// Lunar calendar for --lunar input and Zi Wei Dou Shu: korean (UTC+9) or chinese (Beijing)
    #[arg(long = "lunar-calendar", value_enum, default_value = "korean")]
    pub lunar_calendar: LunarCalendarArg,

    /// Full name in English/Latin letters for Numerology
    #[arg(long)]
    pub name: Option<String>,
}

impl BirthArgs {
    pub fn parse_gender(&self) -> Result<eon_core::Gender> {
        let g = self.gender.trim().to_lowercase();
        match g.as_str() {
            "m" | "male" | "1" | "3" => Ok(eon_core::Gender::Male),
            "f" | "female" | "2" | "4" => Ok(eon_core::Gender::Female),
            _ => Err(anyhow!(
                "Invalid gender: '{}'. Expected 'm', 'male', 'f', or 'female'",
                self.gender
            )),
        }
    }

    pub fn is_male(&self) -> Result<bool> {
        self.parse_gender().map(|g| g == eon_core::Gender::Male)
    }

    /// True when the birth string carries a time of day (not just a date).
    pub fn has_explicit_time(&self) -> bool {
        let raw = self.birth.trim();
        raw.contains(' ') || raw.contains('T')
    }

    /// Problems with the local birth time that do not stop the calculation.
    pub fn time_warnings(&self) -> Vec<String> {
        self.to_analysis_input()
            .ok()
            .and_then(|input| eon_service::birth::local_time_warning(&input))
            .into_iter()
            .collect()
    }

    pub fn to_analysis_input(&self) -> Result<AnalysisInput> {
        // Validate gender strictly
        let _ = self.parse_gender()?;

        let raw = self.birth.trim();
        let (date_part, time_part) = if let Some((d, t)) = raw.split_once(' ') {
            (d, t)
        } else if let Some((d, t)) = raw.split_once('T') {
            (d, t)
        } else {
            (raw, "12:00")
        };

        let (year, month, day) = parse_date(date_part, &self.birth)?;

        if !(1..=12).contains(&month) {
            return Err(anyhow!("Invalid month: {}. Month must be 1-12", month));
        }
        if !(1..=31).contains(&day) {
            return Err(anyhow!("Invalid day: {}. Day must be 1-31", day));
        }

        let time_parts: Vec<&str> = time_part.split(':').collect();
        if time_parts.is_empty() || time_parts.len() > 3 {
            return Err(anyhow!(
                "Invalid time format: '{}'. Expected 'HH:MM'",
                time_part
            ));
        }
        let hour: u32 = time_parts[0].parse().map_err(|_| {
            anyhow!(
                "Invalid hour '{}' in birth time '{}'",
                time_parts[0],
                self.birth
            )
        })?;
        let minute: u32 = if time_parts.len() >= 2 {
            time_parts[1].parse().map_err(|_| {
                anyhow!(
                    "Invalid minute '{}' in birth time '{}'",
                    time_parts[1],
                    self.birth
                )
            })?
        } else {
            0
        };

        if hour > 23 || minute > 59 {
            return Err(anyhow!(
                "Birth time out of range: '{:02}:{:02}'. Hour must be 0-23, minute 0-59",
                hour,
                minute
            ));
        }

        let place = resolve_place(self.city.as_deref(), self.lat, self.lon, self.tz.as_deref())?;
        for note in &place.notes {
            eprintln!("note: {note}");
        }
        let Place {
            lat,
            lon,
            tz,
            city: resolved_city,
            ..
        } = place;

        Ok(AnalysisInput {
            year,
            month,
            day,
            hour,
            minute,
            is_lunar: self.lunar,
            is_leap_month: self.leap,
            lat,
            lon,
            timezone: tz,
            city: resolved_city,
            unknown_time: !self.has_explicit_time(),
            is_julian: self.julian,
            lunar_calendar: self.lunar_calendar.into(),
        })
    }
}

/// Splits `[-]YYYY-MM-DD` (separators `-`, `.` or `/`) into year, month and day.
///
/// A leading minus belongs to the year, which uses astronomical numbering in the
/// proleptic Gregorian calendar like every engine: 0 is 1 BCE and -500 is 501 BCE.
/// Empty or extra parts are errors. `birth` is the whole input, for the message.
fn parse_date(date: &str, birth: &str) -> Result<(i32, u32, u32)> {
    let (sign, digits) = match date.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", date),
    };
    let parts: Vec<&str> = digits.split(['-', '.', '/']).collect();
    let [year, month, day] = parts[..] else {
        return Err(invalid_date(birth));
    };
    if [year, month, day].iter().any(|part| part.is_empty()) {
        return Err(invalid_date(birth));
    }
    let year = format!("{sign}{year}");
    Ok((
        year.parse().map_err(|_| anyhow!("Invalid year: {year}"))?,
        month
            .parse()
            .map_err(|_| anyhow!("Invalid month: {month}"))?,
        day.parse().map_err(|_| anyhow!("Invalid day: {day}"))?,
    ))
}

fn invalid_date(birth: &str) -> anyhow::Error {
    anyhow!("Invalid date format: '{birth}'. Expected 'YYYY-MM-DD [HH:MM]'")
}

/// Explicit coordinates further than this from the named city are treated as
/// a conflict rather than a refinement.
const CITY_COORDINATE_MAX_KM: f64 = 100.0;

/// Birthplace resolved from `--city`, `--lat`/`--lon` and `--tz`.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub lat: f64,
    pub lon: f64,
    pub tz: String,
    pub city: Option<String>,
    /// How the timezone or place was inferred, for stderr.
    pub notes: Vec<String>,
}

/// Resolve the birthplace.
///
/// - `--city` alone: the city's coordinates and timezone.
/// - `--city` with `--lat`/`--lon`: the coordinates refine the city and must
///   lie within 100 km of it; an unknown city name is kept as a label.
/// - `--lat`/`--lon` alone: the timezone of the nearest city in the database
///   (or the nautical zone at sea) unless `--tz` is given.
/// - Nothing: Seoul.
///
/// `--tz` always wins. One of `--lat`/`--lon` without the other is an error.
pub fn resolve_place(
    city: Option<&str>,
    lat: Option<f64>,
    lon: Option<f64>,
    tz: Option<&str>,
) -> Result<Place> {
    let coords = match (lat, lon) {
        (Some(la), Some(lo)) => {
            if !(-90.0..=90.0).contains(&la) || !(-180.0..=180.0).contains(&lo) {
                return Err(anyhow!(
                    "Coordinates out of range: --lat {la} --lon {lo} (latitude -90..90, longitude -180..180)"
                ));
            }
            Some((la, lo))
        }
        (None, None) => None,
        _ => {
            return Err(anyhow!(
                "Give both --lat and --lon (or neither, with --city)"
            ))
        }
    };
    let mut notes = Vec::new();
    let infer_tz = |la: f64, lo: f64, notes: &mut Vec<String>| -> String {
        if let Some(tz) = tz {
            return tz.to_string();
        }
        let (zone, source) = eon_core::timezone_for_coordinates(la, lo);
        match source {
            eon_core::TimezoneSource::NearestCity(c, d) => notes.push(format!(
                "timezone {zone} taken from the nearest city, {} ({d:.0} km); pass --tz to override",
                eon_core::describe_city(c)
            )),
            eon_core::TimezoneSource::NauticalZone => notes.push(format!(
                "no city within 300 km: using the nautical timezone {zone}; pass --tz to override"
            )),
        }
        zone
    };

    let Some(query) = city else {
        return Ok(match coords {
            Some((la, lo)) => Place {
                lat: la,
                lon: lo,
                tz: infer_tz(la, lo, &mut notes),
                city: None,
                notes,
            },
            None => Place {
                lat: 37.5665,
                lon: 126.9780,
                tz: tz.unwrap_or("Asia/Seoul").to_string(),
                city: None,
                notes,
            },
        });
    };

    match (eon_core::resolve_city(query), coords) {
        (Ok(info), None) => Ok(Place {
            lat: info.latitude,
            lon: info.longitude,
            tz: tz.unwrap_or(info.timezone).to_string(),
            city: Some(info.name.to_string()),
            notes,
        }),
        (Ok(info), Some((la, lo))) => {
            let d = eon_core::distance_km(la, lo, info.latitude, info.longitude);
            if d > CITY_COORDINATE_MAX_KM {
                return Err(anyhow!(
                    "--lat {la} --lon {lo} is {d:.0} km from {}. Drop --city, or fix the coordinates.",
                    eon_core::describe_city(info)
                ));
            }
            Ok(Place {
                lat: la,
                lon: lo,
                tz: tz.unwrap_or(info.timezone).to_string(),
                city: Some(info.name.to_string()),
                notes,
            })
        }
        (Err(_), Some((la, lo))) => Ok(Place {
            lat: la,
            lon: lo,
            tz: infer_tz(la, lo, &mut notes),
            city: Some(query.trim().to_string()),
            notes,
        }),
        (Err(e), None) => Err(anyhow!("{e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_resolution_rules() {
        // City alone (Korean name).
        let p = resolve_place(Some("목포"), None, None, None).unwrap();
        assert_eq!(
            (p.tz.as_str(), p.city.as_deref()),
            ("Asia/Seoul", Some("Mokpo"))
        );
        // Legacy city keeps its coordinates.
        let p = resolve_place(Some("seoul"), None, None, None).unwrap();
        assert_eq!((p.lat, p.lon), (37.5665, 126.9780));
        // Bare coordinates take the nearest city's timezone, not Seoul's.
        let p = resolve_place(None, Some(48.85), Some(2.35), None).unwrap();
        assert_eq!(p.tz, "Europe/Paris");
        assert_eq!(p.notes.len(), 1);
        // --tz wins and adds no note.
        let p = resolve_place(None, Some(48.85), Some(2.35), Some("UTC")).unwrap();
        assert_eq!((p.tz.as_str(), p.notes.len()), ("UTC", 0));
        // City and far-away coordinates conflict.
        assert!(resolve_place(Some("london"), Some(37.5), Some(127.0), None).is_err());
        // Nearby coordinates refine the city.
        let p = resolve_place(Some("london"), Some(51.48), Some(0.0), None).unwrap();
        assert_eq!((p.lat, p.tz.as_str()), (51.48, "Europe/London"));
        // Unknown name with coordinates is a label.
        let p = resolve_place(Some("Nowhere Village"), Some(34.81), Some(126.39), None).unwrap();
        assert_eq!(
            (p.tz.as_str(), p.city.as_deref()),
            ("Asia/Seoul", Some("Nowhere Village"))
        );
        // Unknown name alone fails with suggestions.
        let e = resolve_place(Some("Seou"), None, None, None)
            .unwrap_err()
            .to_string();
        assert!(e.contains("Did you mean: Seoul"), "{e}");
        // Half a coordinate is an error; nothing at all is Seoul.
        assert!(resolve_place(None, Some(37.0), None, None).is_err());
        let p = resolve_place(None, None, None, None).unwrap();
        assert_eq!(
            (p.lat, p.lon, p.tz.as_str()),
            (37.5665, 126.9780, "Asia/Seoul")
        );
    }

    #[test]
    fn test_valid_birth_args() {
        let args = BirthArgs {
            birth: "1990-05-15 10:30".to_string(),
            gender: "m".to_string(),
            city: Some("Seoul".to_string()),
            lat: None,
            lon: None,
            tz: None,
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        };
        let input = args.to_analysis_input().unwrap();
        assert_eq!(input.year, 1990);
        assert_eq!(input.month, 5);
        assert_eq!(input.day, 15);
        assert_eq!(input.hour, 10);
        assert_eq!(input.minute, 30);
        assert!(args.is_male().unwrap());
    }

    #[test]
    fn test_invalid_birth_time_fails() {
        let args = BirthArgs {
            birth: "1990-05-15 xx:yy".to_string(),
            gender: "m".to_string(),
            city: None,
            lat: None,
            lon: None,
            tz: None,
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        };
        assert!(args.to_analysis_input().is_err());
    }

    #[test]
    fn test_out_of_range_time_fails() {
        let args = BirthArgs {
            birth: "1990-05-15 25:99".to_string(),
            gender: "m".to_string(),
            city: None,
            lat: None,
            lon: None,
            tz: None,
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        };
        assert!(args.to_analysis_input().is_err());
    }

    #[test]
    fn test_invalid_gender_fails() {
        let args = BirthArgs {
            birth: "1990-05-15 10:30".to_string(),
            gender: "alien".to_string(),
            city: None,
            lat: None,
            lon: None,
            tz: None,
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        };
        assert!(args.parse_gender().is_err());
        assert!(args.to_analysis_input().is_err());
    }

    #[test]
    fn date_only_birth_marks_unknown_time() {
        let mk = |birth: &str| BirthArgs {
            birth: birth.to_string(),
            gender: "m".to_string(),
            city: None,
            lat: None,
            lon: None,
            tz: None,
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        };
        assert!(mk("1990-05-15").to_analysis_input().unwrap().unknown_time);
        assert!(
            !mk("1990-05-15 10:30")
                .to_analysis_input()
                .unwrap()
                .unknown_time
        );
        assert!(
            !mk("1990-05-15T10:30")
                .to_analysis_input()
                .unwrap()
                .unknown_time
        );
    }

    fn birth(text: &str) -> BirthArgs {
        BirthArgs {
            birth: text.to_string(),
            gender: "m".to_string(),
            city: None,
            lat: None,
            lon: None,
            tz: None,
            lunar: false,
            leap: false,
            julian: false,
            lunar_calendar: LunarCalendarArg::Korean,
            name: None,
        }
    }

    #[test]
    fn leading_minus_is_a_negative_astronomical_year() {
        for (text, expected) in [
            ("-0500-01-02 12:00", (-500, 1, 2)),
            ("-500-01-02", (-500, 1, 2)),
            ("  -2999/06/15T08:30 ", (-2999, 6, 15)),
            ("-0001.12.31", (-1, 12, 31)),
            // Year 0 exists in astronomical numbering (1 BCE).
            ("0000-06-15", (0, 6, 15)),
            ("0500-01-02", (500, 1, 2)),
        ] {
            let input = birth(text)
                .to_analysis_input()
                .unwrap_or_else(|e| panic!("{text}: {e}"));
            assert_eq!((input.year, input.month, input.day), expected, "{text}");
        }
    }

    #[test]
    fn malformed_dates_are_rejected_instead_of_reinterpreted() {
        for text in [
            "1990--05-15",
            "1990-05--15",
            "1990-05-15-",
            "--0500-01-02",
            "/1990/05/15",
            "1990-05-15-01",
            "-0500-01",
            "-+500-01-02",
            "-05-15 10:30",
            "-",
            "",
        ] {
            let result = birth(text).to_analysis_input();
            assert!(
                result.is_err(),
                "{text:?} was read as {:?}",
                result.map(|i| (i.year, i.month, i.day))
            );
        }
    }
}
