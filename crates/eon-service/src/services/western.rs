use crate::birth::prepare_birth_context;
use crate::dto::{
    AnalysisMeta, BirthTimePrecision, WesternAnalysisInput, WesternAnalysisOutput,
    WesternProfectionOutput, WesternProgressionOutput, WesternRelocationOutput,
    WesternReturnOutput, WesternSolarArcOutput, WesternSynastryOutput, WesternTransitOutput,
};
use crate::error::ServiceError;
use chrono::{DateTime, Utc};
use eon_astro::Ayanamsa;
use eon_vedic::core::config::AyanamsaSystem;
use eon_western::{ChartFrame, Zodiac};

/// House systems accepted by the Western engine (full name or Swiss Ephemeris letter).
pub const HOUSE_SYSTEMS: &str =
    "Placidus, Koch, WholeSign, Equal, Porphyry, Regiomontanus, Campanus, Alcabitius, Morinus, Topocentric";

/// Maps a house system name (case-insensitive) or a single Swiss Ephemeris letter to its letter.
///
/// Unknown names are rejected instead of silently falling back to another system.
pub fn parse_house_system(value: &str) -> Result<char, ServiceError> {
    let v = value.trim();
    let normalized: String = v
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '_'))
        .collect::<String>()
        .to_ascii_lowercase();

    let letter = match normalized.as_str() {
        "placidus" | "p" => 'P',
        "koch" | "k" => 'K',
        "wholesign" | "whole" | "w" => 'W',
        "equal" | "e" => 'E',
        "porphyry" | "porphyrius" | "o" => 'O',
        "regiomontanus" | "r" => 'R',
        "campanus" | "c" => 'C',
        "alcabitius" | "b" => 'B',
        "morinus" | "m" => 'M',
        "topocentric" | "polichpage" | "t" => 'T',
        _ => {
            return Err(ServiceError::InvalidInput(format!(
                "Unknown house system '{value}'. Expected one of: {HOUSE_SYSTEMS}"
            )))
        }
    };
    Ok(letter)
}

/// The zodiac named by the input; an ayanamsa belongs to the sidereal one only.
fn parse_zodiac(input: &WesternAnalysisInput) -> Result<Zodiac, ServiceError> {
    const AYANAMSAS: &str = "FaganBradley (default), Lahiri, Raman, Krishnamurti";
    let zodiac = input.zodiac.as_deref().map(str::trim).unwrap_or("tropical");
    match zodiac.to_ascii_lowercase().as_str() {
        "tropical" if input.ayanamsa.is_none() => Ok(Zodiac::Tropical),
        "tropical" => Err(ServiceError::InvalidInput(
            "an ayanamsa applies to the sidereal zodiac only".to_string(),
        )),
        "sidereal" => {
            let ayanamsa = match input.ayanamsa.as_deref() {
                None => Ayanamsa::FaganBradley,
                Some(name) => match crate::services::vedic::parse_ayanamsa(name) {
                    Some(AyanamsaSystem::FaganBradley) => Ayanamsa::FaganBradley,
                    Some(AyanamsaSystem::Lahiri) => Ayanamsa::Lahiri,
                    Some(AyanamsaSystem::Raman) => Ayanamsa::Raman,
                    Some(AyanamsaSystem::Krishnamurti) => Ayanamsa::Krishnamurti,
                    None => {
                        return Err(ServiceError::InvalidInput(format!(
                            "Unknown ayanamsa '{name}'. Expected one of: {AYANAMSAS}"
                        )))
                    }
                },
            };
            Ok(Zodiac::Sidereal(ayanamsa))
        }
        _ => Err(ServiceError::InvalidInput(format!(
            "Unknown zodiac '{zodiac}'. Expected one of: tropical, sidereal"
        ))),
    }
}

fn parse_frame(input: &WesternAnalysisInput) -> Result<ChartFrame, ServiceError> {
    Ok(ChartFrame {
        house_system: parse_house_system(&input.house_system)?,
        zodiac: parse_zodiac(input)?,
    })
}

pub fn analyze(input: WesternAnalysisInput) -> Result<WesternAnalysisOutput, ServiceError> {
    crate::birth::require_known_birth_time(&input.base, "Western astrology")?;
    let frame = parse_frame(&input)?;
    let birth_ctx = prepare_birth_context(&input.base, None, false)?;

    let dt = birth_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::BirthInfo(e.to_string()))?;

    let result = eon_western::calculate_western_in(dt, input.base.lat, input.base.lon, frame)
        .map_err(|e| ServiceError::Western(e.to_string()))?;

    let accidental_dignities = eon_western::calculate_accidental_dignities(&result, dt);
    let receptions = eon_western::calculate_receptions(&result);

    Ok(WesternAnalysisOutput {
        accidental_dignities,
        receptions,
        meta: AnalysisMeta {
            precision: BirthTimePrecision::Exact,
            input_time: birth_ctx.input_time_string,
            corrected_time: birth_ctx.corrected_time_string,
            is_dst: birth_ctx.is_dst,
            dst_offset_hours: birth_ctx.dst_offset_hours,
            analysis_timezone: input.base.timezone.clone(),
            input_calendar: birth_ctx.input_calendar,
        },
        result,
    })
}

/// The chart of the birth instant for another latitude and longitude.
pub fn analyze_relocation(
    input: WesternAnalysisInput,
    latitude: f64,
    longitude: f64,
) -> Result<WesternRelocationOutput, ServiceError> {
    // `contains` is false for NaN.
    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
        return Err(ServiceError::InvalidInput(format!(
            "relocation needs a latitude in -90..=90 and a longitude in -180..=180, \
             got {latitude}, {longitude}"
        )));
    }
    let natal = prepare_natal(&input)?;
    let result =
        eon_western::calculate_western_in(natal.birth_utc, latitude, longitude, natal.frame)
            .map_err(western_err)?;
    let accidental_dignities =
        eon_western::calculate_accidental_dignities(&result, natal.birth_utc);
    let receptions = eon_western::calculate_receptions(&result);

    Ok(WesternRelocationOutput {
        meta: natal.meta,
        latitude,
        longitude,
        result,
        accidental_dignities,
        receptions,
    })
}

/// Synastry (inter-chart aspects) and composite chart of two people.
pub fn analyze_synastry(
    a: WesternAnalysisInput,
    b: WesternAnalysisInput,
    name_a: &str,
    name_b: &str,
) -> Result<WesternSynastryOutput, ServiceError> {
    let chart_a = analyze(a)?;
    let chart_b = analyze(b)?;

    let synastry =
        eon_western::calculate_synastry(&chart_a.result, &chart_b.result, name_a, name_b);
    let composite =
        eon_western::calculate_composite(&chart_a.result, &chart_b.result).map_err(western_err)?;

    Ok(WesternSynastryOutput {
        meta_a: chart_a.meta,
        meta_b: chart_b.meta,
        synastry,
        composite,
    })
}

/// Birth moment, meta and chart frame shared by the timing techniques.
pub(crate) struct Natal {
    pub meta: AnalysisMeta,
    pub birth_utc: DateTime<Utc>,
    pub frame: ChartFrame,
}

pub(crate) fn prepare_natal(input: &WesternAnalysisInput) -> Result<Natal, ServiceError> {
    crate::birth::require_known_birth_time(&input.base, "Western astrology")?;
    prepare_instant(input)
}

/// [`prepare_natal`] without the requirement of a known birth time.
pub(crate) fn prepare_instant(input: &WesternAnalysisInput) -> Result<Natal, ServiceError> {
    let frame = parse_frame(input)?;
    let birth_ctx = prepare_birth_context(&input.base, None, false)?;
    let birth_utc = birth_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::BirthInfo(e.to_string()))?;

    Ok(Natal {
        meta: AnalysisMeta {
            precision: if input.base.unknown_time {
                BirthTimePrecision::UnknownTimeNoonProxy
            } else {
                BirthTimePrecision::Exact
            },
            input_time: birth_ctx.input_time_string,
            corrected_time: birth_ctx.corrected_time_string,
            is_dst: birth_ctx.is_dst,
            dst_offset_hours: birth_ctx.dst_offset_hours,
            analysis_timezone: input.base.timezone.clone(),
            input_calendar: birth_ctx.input_calendar,
        },
        birth_utc,
        frame,
    })
}

pub(crate) fn western_err(e: eon_western::WesternError) -> ServiceError {
    match e {
        eon_western::WesternError::InvalidInput(msg) => ServiceError::InvalidInput(msg),
        other => ServiceError::Western(other.to_string()),
    }
}

fn require_after_birth(
    natal: &Natal,
    target_time: DateTime<Utc>,
    what: &str,
) -> Result<(), ServiceError> {
    if target_time < natal.birth_utc {
        return Err(ServiceError::InvalidInput(format!(
            "{what} target time must not be before the birth time"
        )));
    }
    Ok(())
}

/// Secondary progression (one day = one year) of the natal chart to `target_time`.
pub fn analyze_progression(
    input: WesternAnalysisInput,
    target_time: DateTime<Utc>,
) -> Result<WesternProgressionOutput, ServiceError> {
    let natal = prepare_natal(&input)?;
    require_after_birth(&natal, target_time, "Progression")?;

    let result = eon_western::calculate_secondary_progression_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        target_time,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternProgressionOutput {
        meta: natal.meta,
        target_time,
        result,
    })
}

/// The sky at `target_time` laid over the natal chart.
pub fn analyze_transit(
    input: WesternAnalysisInput,
    target_time: DateTime<Utc>,
) -> Result<WesternTransitOutput, ServiceError> {
    let natal = prepare_natal(&input)?;
    let result = eon_western::calculate_transits_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        target_time,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternTransitOutput {
        meta: natal.meta,
        result,
    })
}

/// Solar return of calendar `year`; `relocation` casts the chart for another place.
pub fn analyze_solar_return(
    input: WesternAnalysisInput,
    year: i32,
    relocation: Option<(f64, f64)>,
) -> Result<WesternReturnOutput, ServiceError> {
    let natal = prepare_natal(&input)?;
    let (lat, lon) = relocation.unwrap_or((input.base.lat, input.base.lon));
    let result = eon_western::calculate_solar_return_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        year,
        lat,
        lon,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternReturnOutput {
        meta: natal.meta,
        result,
    })
}

/// First lunar return on or after `after`.
pub fn analyze_lunar_return(
    input: WesternAnalysisInput,
    after: DateTime<Utc>,
    relocation: Option<(f64, f64)>,
) -> Result<WesternReturnOutput, ServiceError> {
    let natal = prepare_natal(&input)?;
    require_after_birth(&natal, after, "Lunar return")?;
    let (lat, lon) = relocation.unwrap_or((input.base.lat, input.base.lon));
    let result = eon_western::calculate_lunar_return_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        after,
        lat,
        lon,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternReturnOutput {
        meta: natal.meta,
        result,
    })
}

/// Solar arc directions to `target_time`.
pub fn analyze_solar_arc(
    input: WesternAnalysisInput,
    target_time: DateTime<Utc>,
) -> Result<WesternSolarArcOutput, ServiceError> {
    let natal = prepare_natal(&input)?;
    require_after_birth(&natal, target_time, "Solar arc")?;
    let result = eon_western::calculate_solar_arc_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        target_time,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternSolarArcOutput {
        meta: natal.meta,
        result,
    })
}

/// Annual profection at `target_time`.
pub fn analyze_profection(
    input: WesternAnalysisInput,
    target_time: DateTime<Utc>,
) -> Result<WesternProfectionOutput, ServiceError> {
    let natal = prepare_natal(&input)?;
    let result = eon_western::calculate_profection_in(
        natal.birth_utc,
        input.base.lat,
        input.base.lon,
        target_time,
        natal.frame,
    )
    .map_err(western_err)?;

    Ok(WesternProfectionOutput {
        meta: natal.meta,
        result,
    })
}
