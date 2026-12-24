use crate::birth::prepare_birth_context;
use crate::dto::{AnalysisMeta, BirthTimePrecision, LiurenAnalysisInput, LiurenAnalysisOutput};
use crate::error::ServiceError;
use eon_liuren::{cast, month_general_at, CastInput};
use eon_saju::core::pillars::{FourPillars, SajuInput};

pub fn analyze_liuren(input: LiurenAnalysisInput) -> Result<LiurenAnalysisOutput, ServiceError> {
    crate::birth::require_known_birth_time(&input.base, "Da Liu Ren")?;

    // The same True Solar Time correction as QiMen.
    let birth_ctx = prepare_birth_context(&input.base, None, true)?;
    let dt = birth_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::InvalidInput(e.to_string()))?;

    let saju_input = SajuInput::new_solar(
        birth_ctx.corrected_year,
        birth_ctx.corrected_month,
        birth_ctx.corrected_day,
        birth_ctx.corrected_hour,
        birth_ctx.corrected_minute,
    )
    .with_birth_utc(dt)
    .with_night_rat_hour(input.use_night_rat_hour);

    let pillars = FourPillars::calculate(&saju_input)
        .map_err(|e| ServiceError::Saju(format!("Four Pillars calculation failed: {}", e)))?;
    let hour = match input.hour_branch {
        Some(branch) => branch,
        None => pillars
            .hour
            .map(|h| h.branch)
            .ok_or_else(|| ServiceError::BirthTimeRequired("Da Liu Ren".to_string()))?,
    };

    // The month general changes at 中氣 and the month branch at 節: neither follows the other.
    let month_general = match input.month_general {
        Some(branch) => branch,
        None => month_general_at(dt).map_err(|e| {
            ServiceError::InvalidInput(format!("Month general calculation failed: {}", e))
        })?,
    };

    let cast_input = CastInput::new(pillars.day, hour, month_general, pillars.month.branch)
        .ok_or_else(|| ServiceError::Saju("Day pillar is outside the sixty cycle".to_string()))?
        .with_options(input.options);

    let meta = AnalysisMeta {
        precision: BirthTimePrecision::Exact,
        input_time: birth_ctx.input_time_string,
        corrected_time: birth_ctx.corrected_time_string,
        is_dst: birth_ctx.is_dst,
        dst_offset_hours: birth_ctx.dst_offset_hours,
        analysis_timezone: input.base.timezone,
        input_calendar: birth_ctx.input_calendar,
    };

    Ok(LiurenAnalysisOutput {
        meta,
        chart: cast(&cast_input),
    })
}
