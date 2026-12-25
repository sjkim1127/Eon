use crate::birth::prepare_birth_context;
use crate::dto::{AnalysisMeta, VedicAnalysisInput, VedicAnalysisOutput};
use crate::error::ServiceError;
use crate::services::vedic_dashas::{self, DashaRequest};
use chrono::Datelike;
use eon_vedic::analysis::report::VedicAnalysisReport;
use eon_vedic::chakra::kota::KotaChakra;
use eon_vedic::chakra::sarvatobhadra::SarvatobhadraChakra;
use eon_vedic::core::chart::VedicChartCalculator;
use eon_vedic::core::config::{AyanamsaSystem, VedicConfig, VedicYearType};
use eon_vedic::core::planets::VedicPlanet;
use eon_vedic::sensitive_points::SensitivePoints;
use eon_vedic::yogas::YogaContext;

/// Vedic analysis evaluated at `input.current.now_utc`.
///
/// The natal chart, report, transit (gochara) and solar return all use that
/// instant, so the same input always gives the same output.
pub fn analyze(input: VedicAnalysisInput) -> Result<VedicAnalysisOutput, ServiceError> {
    crate::birth::require_known_birth_time(&input.base, "Vedic astrology")?;
    let birth_ctx = prepare_birth_context(&input.base, None, false)?;

    let dt = birth_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::BirthInfo(e.to_string()))?;

    let year_type = match input.year_type.as_deref() {
        Some(value) => Some(parse_year_type(value).ok_or_else(|| {
            ServiceError::InvalidInput(format!(
                "Invalid Vedic year_type: {value}. Expected Savana, Sidereal, or Gregorian"
            ))
        })?),
        None => None,
    };
    let ayanamsa = match input.ayanamsa.as_deref() {
        Some(value) => Some(parse_ayanamsa(value).ok_or_else(|| {
            ServiceError::InvalidInput(format!(
                "Invalid Vedic ayanamsa: {value}. Expected Lahiri, FaganBradley, Raman, or Krishnamurti"
            ))
        })?),
        None => None,
    };
    let dasha_request = DashaRequest::parse(&input)?;
    let dasha_year_type = year_type.unwrap_or(VedicConfig::default().year_type);
    let calculator = if year_type.is_some() || ayanamsa.is_some() {
        let defaults = VedicConfig::default();
        VedicChartCalculator::with_config(VedicConfig {
            year_type: year_type.unwrap_or(defaults.year_type),
            ayanamsa: ayanamsa.unwrap_or(defaults.ayanamsa),
            ..defaults
        })
    } else {
        VedicChartCalculator::new()
    };
    let evaluation_time = input.current.now_utc;
    let mut chart = calculator
        .calculate_at(dt, input.base.lat, input.base.lon, evaluation_time)
        .map_err(|e| ServiceError::Vedic(e.to_string()))?;

    let transit_time = input.transit_time.unwrap_or(evaluation_time);
    let transit_chart = calculator
        .calculate_natal(transit_time, input.base.lat, input.base.lon)
        .map_err(|e| ServiceError::Vedic(e.to_string()))?;
    let mut gochara = eon_vedic::analysis::gochara::GocharaEngine::analyze(&chart, &transit_chart);
    apply_sign_entry_murti(
        &calculator,
        chart
            .planets
            .iter()
            .find(|position| position.planet == VedicPlanet::Moon)
            .map(|position| position.rasi)
            .unwrap_or(0),
        ayanamsa.unwrap_or(VedicConfig::default().ayanamsa),
        &mut gochara,
        transit_time,
        input.base.lat,
        input.base.lon,
    )?;

    let mut report = {
        let mut r =
            VedicAnalysisReport::generate_at(&chart, dt, chart.ascendant.rasi, evaluation_time);
        // Unify Sade Sati for text summary
        r.sade_sati = gochara.sade_sati.clone();
        r
    };
    if input.gender.is_some() {
        // The chart knows nothing of the native, so re-read the yogas with it.
        let context = YogaContext {
            gender: input.gender,
        };
        report.apply_yoga_context(&chart, dt, context);
        if let Some(mut natal_report) = chart.analysis_report.take() {
            natal_report.apply_yoga_context(&chart, dt, context);
            chart.analysis_report = Some(natal_report);
        }
    }

    // Calculate Annual Chart & Tajika Report
    let target_year = input.target_year.unwrap_or_else(|| evaluation_time.year());
    let annual_chart = calculator
        .calculate_solar_return_at(
            dt,
            input.base.lat,
            input.base.lon,
            target_year,
            evaluation_time,
        )
        .map_err(|e| ServiceError::Vedic(e.to_string()))?;

    let age_years = (i64::from(target_year) - i64::from(dt.year())).unsigned_abs() as u32;
    let tajika_report = Some(
        eon_vedic::analysis::report::TajikaReport::generate_with_year_days(
            &annual_chart,
            chart.ascendant.rasi,
            age_years,
            dasha_year_type.days(),
        )
        // The Mudda dasha runs from the natal Moon, not the annual one.
        .with_natal_moon(
            chart
                .planets
                .iter()
                .find(|position| position.planet == VedicPlanet::Moon)
                .map_or(0.0, |position| position.sidereal_deg),
            age_years,
            dasha_year_type.days(),
        ),
    );

    let varga_nakshatra_reports =
        eon_vedic::analysis::varga_nakshatra_report::build_varga_nakshatra_reports(&chart);

    let kp_analysis = Some(
        eon_vedic::analysis::kp::KpAnalysis::calculate(
            dt,
            input.base.lat,
            input.base.lon,
            chart.ayanamsa,
            &chart.planets,
            calculator.engine(),
        )
        .map_err(ServiceError::Vedic)?,
    );

    let conditional_dasha_applicability = vedic_dashas::applicability(&chart);
    let dashas = dasha_request.calculate(&chart, dt, evaluation_time, dasha_year_type);

    let sensitive_points = SensitivePoints::calculate(&chart);
    let sarvatobhadra = SarvatobhadraChakra::calculate(&chart, &transit_chart);
    let kota = KotaChakra::calculate(&chart, &transit_chart);

    Ok(VedicAnalysisOutput {
        meta: AnalysisMeta {
            precision: input.precision,
            input_time: birth_ctx.input_time_string,
            corrected_time: birth_ctx.corrected_time_string,
            is_dst: birth_ctx.is_dst,
            dst_offset_hours: birth_ctx.dst_offset_hours,
            analysis_timezone: input.current.analysis_timezone,
            input_calendar: birth_ctx.input_calendar,
        },
        report,
        tajika_report,
        chart,
        annual_chart: Some(annual_chart),
        gochara,
        varga_nakshatra_reports,
        kp_analysis,
        conditional_dasha_applicability,
        dashas,
        sensitive_points,
        sarvatobhadra,
        kota,
    })
}

pub(crate) fn parse_ayanamsa(value: &str) -> Option<AyanamsaSystem> {
    match value.trim().to_ascii_lowercase().as_str() {
        "lahiri" | "chitrapaksha" => Some(AyanamsaSystem::Lahiri),
        "faganbradley" | "fagan-bradley" | "fagan_bradley" | "fagan" => {
            Some(AyanamsaSystem::FaganBradley)
        }
        "raman" => Some(AyanamsaSystem::Raman),
        "krishnamurti" | "kp" => Some(AyanamsaSystem::Krishnamurti),
        _ => None,
    }
}

fn parse_year_type(value: &str) -> Option<VedicYearType> {
    match value {
        "Savana" | "savana" => Some(VedicYearType::Savana),
        "Sidereal" | "sidereal" => Some(VedicYearType::Sidereal),
        "Gregorian" | "gregorian" => Some(VedicYearType::Gregorian),
        _ => None,
    }
}

fn apply_sign_entry_murti(
    calculator: &VedicChartCalculator,
    natal_moon_rasi: u8,
    ayanamsa: AyanamsaSystem,
    gochara: &mut eon_vedic::analysis::gochara::GocharaSummary,
    now: chrono::DateTime<chrono::Utc>,
    latitude: f64,
    longitude: f64,
) -> Result<(), ServiceError> {
    for transit in &mut gochara.transits {
        // Swiss Ephemeris exposes the node pair through Rahu's body id.
        // Ketu is exactly opposite Rahu, so both cross sign boundaries at
        // the same instant and can share the entry search.
        let entry_planet_id = if matches!(transit.planet, VedicPlanet::Rahu | VedicPlanet::Ketu) {
            VedicPlanet::Rahu.se_id()
        } else {
            transit.planet.se_id()
        };

        let entry = calculator
            .engine()
            .find_previous_planet_sidereal_sign_entry_with(now, entry_planet_id, |at| {
                eon_vedic::calc::ayanamsa::try_get_ayanamsa(calculator.engine(), at, ayanamsa)
            })
            .map_err(|e| ServiceError::Vedic(e.to_string()))?;
        transit.murti_entry_time = Some(entry);
        let entry_chart = calculator
            .calculate_natal(entry, latitude, longitude)
            .map_err(|e| ServiceError::Vedic(e.to_string()))?;
        if let Some(entry_moon) = entry_chart
            .planets
            .iter()
            .find(|position| position.planet == VedicPlanet::Moon)
        {
            transit.set_murti(
                eon_vedic::analysis::gochara::GocharaEngine::calculate_murti(
                    natal_moon_rasi,
                    entry_moon.rasi,
                ),
            );
        }
    }
    Ok(())
}

pub fn analyze_compatibility(
    input: crate::dto::VedicCompatibilityInput,
) -> Result<crate::dto::VedicCompatibilityOutput, ServiceError> {
    let male_ctx = prepare_birth_context(&input.male, None, false)?;
    let male_dt = male_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::BirthInfo(e.to_string()))?;

    let female_ctx = prepare_birth_context(&input.female, None, false)?;
    let female_dt = female_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::BirthInfo(e.to_string()))?;

    let calculator = VedicChartCalculator::new();
    // Matching reads only the natal geometry, never the time-dependent report.
    let male_chart = calculator
        .calculate_natal(male_dt, input.male.lat, input.male.lon)
        .map_err(|e| ServiceError::Vedic(e.to_string()))?;
    let female_chart = calculator
        .calculate_natal(female_dt, input.female.lat, input.female.lon)
        .map_err(|e| ServiceError::Vedic(e.to_string()))?;

    let report = eon_vedic::analysis::matching::MatchingEngine::calculate_compatibility(
        &male_chart,
        &female_chart,
    );

    Ok(crate::dto::VedicCompatibilityOutput {
        meta: AnalysisMeta {
            precision: crate::dto::BirthTimePrecision::Exact,
            input_time: male_ctx.input_time_string,
            corrected_time: male_ctx.corrected_time_string,
            is_dst: male_ctx.is_dst,
            dst_offset_hours: male_ctx.dst_offset_hours,
            analysis_timezone: input.male.timezone,
            input_calendar: male_ctx.input_calendar,
        },
        report,
    })
}
