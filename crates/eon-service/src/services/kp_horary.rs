//! KP horary chart by number.

use crate::dto::{KpHoraryInput, KpHoraryOutput};
use crate::error::ServiceError;
use crate::services::sun_moon::{parse_timezone, YEARS};
use crate::services::vedic::parse_ayanamsa;
use chrono::{Datelike, SecondsFormat};
use eon_vedic::core::chart::VedicChartCalculator;
use eon_vedic::core::config::{AyanamsaSystem, VedicConfig};
use eon_vedic::kp_horary::KpHoraryChart;
use eon_vedic::VedicError;

pub fn analyze(input: KpHoraryInput) -> Result<KpHoraryOutput, ServiceError> {
    let tz = parse_timezone(&input.timezone)?;
    if !YEARS.contains(&input.moment.year()) {
        return Err(ServiceError::InvalidInput(format!(
            "moment {} is out of range",
            input.moment
        )));
    }
    let ayanamsa = match input.ayanamsa.as_deref() {
        None => AyanamsaSystem::Krishnamurti,
        Some(text) => parse_ayanamsa(text).ok_or_else(|| {
            ServiceError::InvalidInput(format!(
                "Invalid Vedic ayanamsa: {text}. Expected Lahiri, FaganBradley, Raman, or Krishnamurti"
            ))
        })?,
    };
    let calculator = VedicChartCalculator::with_config(VedicConfig {
        ayanamsa,
        ..VedicConfig::default()
    });
    let chart = KpHoraryChart::cast(
        &calculator,
        input.number,
        input.moment,
        input.lat,
        input.lon,
    )
    .map_err(|e| match e {
        VedicError::InvalidParameters(message) => ServiceError::InvalidInput(message),
        other => ServiceError::Vedic(other.to_string()),
    })?;
    Ok(KpHoraryOutput {
        moment: input.moment,
        local_time: input
            .moment
            .with_timezone(&tz)
            .to_rfc3339_opts(SecondsFormat::Secs, false),
        timezone: input.timezone,
        lat: input.lat,
        lon: input.lon,
        city: input.city,
        ayanamsa: format!("{ayanamsa:?}"),
        chart,
    })
}
