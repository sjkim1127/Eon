use crate::birth::{prepare_birth_context_with_options, PreparedBirthContext};
use crate::dto::{
    AnalysisMeta, BirthTimePrecision, SajuAnalysisInput, SajuAnalysisOutput,
    SajuCompatibilityOutput,
};
use crate::error::ServiceError;
use eon_core::Gender;
use eon_saju::analysis::compatibility::SajuCompatibilityAnalysis;
use eon_saju::analysis::major_luck::MajorLuckAnalysis;
use eon_saju::analysis::minor_luck::MinorLuckAnalysis;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::report::SajuReport;

/// Birth context and Four Pillars of one person, shared by the single and two-person analyses.
struct NatalSaju {
    gender: Gender,
    birth_ctx: PreparedBirthContext,
    pillars: FourPillars,
}

fn build_natal(input: &SajuAnalysisInput) -> Result<NatalSaju, ServiceError> {
    let gender = if input.is_male {
        Gender::Male
    } else {
        Gender::Female
    };

    let birth_ctx = prepare_birth_context_with_options(
        &input.base,
        Some(gender),
        true,
        input.use_equation_of_time,
    )?;
    let birth_utc = birth_ctx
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
    .with_birth_utc(birth_utc)
    .with_gender(gender)
    .with_night_rat_hour(input.use_night_rat_hour)
    .with_unknown_time(matches!(
        input.precision,
        BirthTimePrecision::UnknownTimeNoonProxy
    ));

    let pillars = FourPillars::calculate(&saju_input)
        .map_err(|e| ServiceError::Saju(format!("Four Pillars calculation failed: {}", e)))?;

    Ok(NatalSaju {
        gender,
        birth_ctx,
        pillars,
    })
}

/// The pillars of the forward calculation, for the reverse search to check against.
pub(crate) fn pillars(input: &SajuAnalysisInput) -> Result<FourPillars, ServiceError> {
    build_natal(input).map(|natal| natal.pillars)
}

/// Two-person compatibility from classical stem and branch relations.
pub fn analyze_compatibility(
    a: SajuAnalysisInput,
    b: SajuAnalysisInput,
) -> Result<SajuCompatibilityOutput, ServiceError> {
    let natal_a = build_natal(&a)?;
    let natal_b = build_natal(&b)?;

    let compatibility = SajuCompatibilityAnalysis::analyze(&natal_a.pillars, &natal_b.pillars);

    let meta = |ctx: PreparedBirthContext, input: &SajuAnalysisInput| AnalysisMeta {
        precision: input.precision,
        input_time: ctx.input_time_string,
        corrected_time: ctx.corrected_time_string,
        is_dst: ctx.is_dst,
        dst_offset_hours: ctx.dst_offset_hours,
        analysis_timezone: input.base.timezone.clone(),
        input_calendar: ctx.input_calendar,
    };

    Ok(SajuCompatibilityOutput {
        meta_a: meta(natal_a.birth_ctx, &a),
        meta_b: meta(natal_b.birth_ctx, &b),
        compatibility,
    })
}

pub fn analyze(input: SajuAnalysisInput) -> Result<SajuAnalysisOutput, ServiceError> {
    let NatalSaju {
        gender,
        birth_ctx,
        pillars,
    } = build_natal(&input)?;

    let relationships = pillars.relationships();
    let void_analysis = pillars.void_analysis();

    let mut report = SajuReport::new(pillars.clone());
    if let Ok(major_luck) = MajorLuckAnalysis::calculate_astro(
        &pillars,
        gender,
        birth_ctx.corrected_year,
        birth_ctx.corrected_month,
        birth_ctx.corrected_day,
        birth_ctx.corrected_hour,
        birth_ctx.corrected_minute,
    ) {
        report = report.with_major_luck(major_luck);
    }
    report = report.with_minor_luck(MinorLuckAnalysis::calculate(
        &pillars,
        input.minor_luck_method,
    ));

    Ok(SajuAnalysisOutput {
        meta: AnalysisMeta {
            precision: input.precision,
            input_time: birth_ctx.input_time_string,
            corrected_time: birth_ctx.corrected_time_string,
            is_dst: birth_ctx.is_dst,
            dst_offset_hours: birth_ctx.dst_offset_hours,
            analysis_timezone: input.base.timezone,
            input_calendar: birth_ctx.input_calendar,
        },
        report,
        relationships,
        void_analysis,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::AnalysisInput;

    #[test]
    fn test_solar_term_boundary_after_lichun_2024_02_04() {
        // 2024-02-04 17:45 KST in Seoul. Actual Lichun was at 17:27 KST.
        // Longitude correction for Seoul is ~ -32 min (17:13).
        // Year pillar must be Jia-Chen (甲辰) and Month pillar must be Bing-Yin (丙寅).
        let input = SajuAnalysisInput::new(
            AnalysisInput::new(2024, 2, 4, 17, 45, "Asia/Seoul", 37.5665, 126.9780)
                .with_city("Seoul".to_string()),
            true,
            false,
            None,
        );

        let output = analyze(input).expect("Saju analysis should succeed");
        let pillars = output.report.pillars;

        assert_eq!(pillars.year.to_string(), "甲辰");
        assert_eq!(pillars.month.to_string(), "丙寅");
        assert_eq!(pillars.day.to_string(), "戊戌");
        assert_eq!(pillars.hour.unwrap().to_string(), "辛酉");
    }
}
