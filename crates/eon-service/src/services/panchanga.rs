//! Panchanga and muhurta windows of one day at a place.

use crate::birth::{prepare_birth_context, require_known_birth_time};
use crate::dto::{AnalysisInput, PanchangaInput, PanchangaOutput};
use crate::error::ServiceError;
use crate::services::sun_moon::{parse_timezone, start_of_day, YEARS};
use crate::services::vedic::parse_ayanamsa;
use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, Offset, Utc};
use eon_core::tz::Tz;
use eon_vedic::core::chart::VedicChartCalculator;
use eon_vedic::core::config::{AyanamsaSystem, VedicConfig};
use eon_vedic::core::planets::VedicPlanet;
use eon_vedic::day_panchanga::{DayPanchanga, DayPanchangaEngine, DayQuery, RiseConvention};
use eon_vedic::muhurta::{MuhurtaEngine, NatalMoon};

fn invalid(message: impl std::fmt::Display) -> ServiceError {
    ServiceError::InvalidInput(message.to_string())
}

fn vedic(error: impl std::fmt::Display) -> ServiceError {
    ServiceError::Vedic(error.to_string())
}

fn ayanamsa_of(value: Option<&str>) -> Result<AyanamsaSystem, ServiceError> {
    match value {
        None => Ok(AyanamsaSystem::Lahiri),
        Some(text) => parse_ayanamsa(text).ok_or_else(|| {
            invalid(format!(
                "Invalid Vedic ayanamsa: {text}. Expected Lahiri, FaganBradley, Raman, or Krishnamurti"
            ))
        }),
    }
}

fn rise_convention_of(value: Option<&str>) -> Result<(RiseConvention, &'static str), ServiceError> {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        None | Some("panchanga") => Ok((RiseConvention::Panchanga, "panchanga")),
        Some("almanac") => Ok((RiseConvention::Almanac, "almanac")),
        Some("hindu") => Ok((RiseConvention::Hindu, "hindu")),
        Some(other) => Err(invalid(format!(
            "Invalid rise convention: {other}. Expected panchanga, almanac or hindu"
        ))),
    }
}

/// Both values in range and, when both are given, sharing part of the zodiac.
fn check_janma(nakshatra: Option<u8>, rasi: Option<u8>) -> Result<(), ServiceError> {
    if let Some(n) = nakshatra.filter(|n| !(1..=27).contains(n)) {
        return Err(invalid(format!("janma nakshatra must be 1..27, got {n}")));
    }
    if let Some(r) = rasi.filter(|r| !(1..=12).contains(r)) {
        return Err(invalid(format!("janma rasi must be 1..12, got {r}")));
    }
    if let (Some(n), Some(r)) = (nakshatra, rasi) {
        // Arcminutes: a nakshatra spans 800', a rasi 1800'.
        let (n_start, r_start) = (u32::from(n - 1) * 800, u32::from(r - 1) * 1800);
        if n_start.max(r_start) >= (n_start + 800).min(r_start + 1800) {
            return Err(invalid(format!(
                "janma nakshatra {n} does not overlap janma rasi {r}"
            )));
        }
    }
    Ok(())
}

pub fn local_time_at(
    instant: DateTime<Utc>,
    timezone: &str,
) -> Result<DateTime<FixedOffset>, ServiceError> {
    let local = instant.with_timezone(&parse_timezone(timezone)?);
    Ok(local.with_timezone(&local.offset().fix()))
}

fn day_of(
    input: &PanchangaInput,
    tz: Tz,
    date: NaiveDate,
    ayanamsa: AyanamsaSystem,
    rise_convention: RiseConvention,
) -> Result<(DayQuery, DayPanchanga), ServiceError> {
    if !YEARS.contains(&date.year()) {
        return Err(invalid(format!("date {date} is out of range")));
    }
    let query = DayQuery {
        civil_date: date,
        day_start: start_of_day(tz, date)
            .ok_or_else(|| invalid(format!("{date} does not exist in {}", tz.name())))?,
        latitude: input.lat,
        longitude: input.lon,
        ayanamsa,
        rise_convention,
    };
    let day = DayPanchangaEngine::calculate(&query).map_err(vedic)?;
    Ok((query, day))
}

pub fn analyze(input: PanchangaInput) -> Result<PanchangaOutput, ServiceError> {
    let tz = parse_timezone(&input.timezone)?;
    let ayanamsa = ayanamsa_of(input.ayanamsa.as_deref())?;
    let (convention, convention_name) = rise_convention_of(input.rise_convention.as_deref())?;
    check_janma(input.janma_nakshatra, input.janma_rasi)?;

    let date = input
        .at
        .map_or(input.date, |at| at.with_timezone(&tz).date_naive());
    let (mut query, mut day) = day_of(&input, tz, date, ayanamsa, convention)?;
    if input.at.is_some_and(|at| at < day.sunrise) {
        let previous = date
            .pred_opt()
            .ok_or_else(|| invalid(format!("date {date} is out of range")))?;
        (query, day) = day_of(&input, tz, previous, ayanamsa, convention)?;
    }

    let natal = NatalMoon {
        nakshatra: input.janma_nakshatra,
        rasi: input.janma_rasi,
    };
    let muhurta = MuhurtaEngine::calculate(&day, &query, Some(&natal)).map_err(vedic)?;

    Ok(PanchangaOutput {
        date: query.civil_date,
        timezone: input.timezone,
        lat: input.lat,
        lon: input.lon,
        city: input.city,
        at: input.at,
        ayanamsa: format!("{ayanamsa:?}"),
        rise_convention: convention_name.to_string(),
        day,
        muhurta,
    })
}

pub fn natal_moon(birth: &AnalysisInput, ayanamsa: Option<&str>) -> Result<(u8, u8), ServiceError> {
    require_known_birth_time(birth, "Tarabala and Chandrabala")?;
    let ayanamsa = ayanamsa_of(ayanamsa)?;
    let instant = prepare_birth_context(birth, None, false)?
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::BirthInfo(e.to_string()))?;
    let chart = VedicChartCalculator::with_config(VedicConfig {
        ayanamsa,
        ..VedicConfig::default()
    })
    .calculate_natal(instant, birth.lat, birth.lon)
    .map_err(vedic)?;
    chart
        .planets
        .iter()
        .find(|p| p.planet == VedicPlanet::Moon)
        .map(|p| (p.nakshatra, p.rasi))
        .ok_or_else(|| vedic("the natal chart has no Moon"))
}
