use crate::birth::prepare_birth_context;
use crate::context::{calculate_current_age, resolve_analysis_local_datetime};
use crate::dto::{AnalysisMeta, TransitAnalysisInput, TransitAnalysisOutput};
use crate::error::ServiceError;
use eon_core::Gender;
use eon_saju::analysis::major_luck::MajorLuckAnalysis;
use eon_saju::analysis::periodic_luck::{MonthlyLuck, YearlyLuck};
use eon_saju::core::pillars::{FourPillars, SajuInput};

pub fn analyze(input: TransitAnalysisInput) -> Result<TransitAnalysisOutput, ServiceError> {
    let gender = if input.base.is_male {
        Gender::Male
    } else {
        Gender::Female
    };

    let birth_ctx = prepare_birth_context(&input.base.base, Some(gender), true)?;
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
    .with_night_rat_hour(input.base.use_night_rat_hour);

    let pillars = FourPillars::calculate(&saju_input)
        .map_err(|e| ServiceError::Saju(format!("Four Pillars calculation failed: {}", e)))?;

    // Determine analysis local datetime
    let (cy, cm, cd, ch) = resolve_analysis_local_datetime(&input.current)?;

    // Calculate Yearly / Monthly Luck
    let yearly_luck = YearlyLuck::calculate(cy, &pillars);
    let monthly_luck = MonthlyLuck::calculate(cy, cm, &pillars);
    let monthly_lucks: Vec<MonthlyLuck> = (1..=12)
        .map(|m| MonthlyLuck::calculate(cy, m, &pillars))
        .collect();

    // Calculate Daily / Hourly Luck
    let daily_luck = eon_saju::analysis::periodic_luck::DailyLuck::calculate(cy, cm, cd, &pillars);
    let hourly_luck =
        eon_saju::analysis::periodic_luck::HourlyLuck::calculate(cy, cm, cd, ch, &pillars);

    // Calculate age
    let current_age = calculate_current_age(
        birth_ctx.corrected_year,
        birth_ctx.corrected_month,
        birth_ctx.corrected_day,
        &input.current,
    )?;

    // Current 10-year major luck cycle at the evaluation instant (None before the first cycle)
    let current_major_luck = MajorLuckAnalysis::calculate_astro(
        &pillars,
        gender,
        birth_ctx.corrected_year,
        birth_ctx.corrected_month,
        birth_ctx.corrected_day,
        birth_ctx.corrected_hour,
        birth_ctx.corrected_minute,
    )
    .ok()
    .and_then(|analysis| analysis.cycle_at(input.current.now_utc).cloned());

    Ok(TransitAnalysisOutput {
        meta: AnalysisMeta {
            precision: input.base.precision,
            input_time: birth_ctx.input_time_string,
            corrected_time: birth_ctx.corrected_time_string,
            is_dst: birth_ctx.is_dst,
            dst_offset_hours: birth_ctx.dst_offset_hours,
            analysis_timezone: input.base.base.timezone,
        },
        yearly_luck,
        monthly_luck,
        monthly_lucks,
        daily_luck,
        hourly_luck,
        current_age,
        current_major_luck,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{AnalysisInput, SajuAnalysisInput};
    use chrono::{TimeZone, Utc};
    use eon_saju::analysis::major_luck::MajorLuck;
    use eon_saju::core::branch::EarthlyBranch;
    use eon_saju::core::ganzi::GanZi;
    use eon_saju::core::stem::HeavenlyStem;

    fn saju_input(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> SajuAnalysisInput {
        SajuAnalysisInput::new(
            AnalysisInput::new(
                year,
                month,
                day,
                hour,
                minute,
                "Asia/Seoul",
                37.5665,
                126.9780,
            ),
            true,
            false,
            None,
        )
    }

    #[test]
    fn transit_reports_current_major_luck_cycle() {
        // Male 2004-11-27 22:00 KST: Ding-Chou runs 2017-12-27 .. 2027-12-27.
        let at = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
        let out = analyze(TransitAnalysisInput::new(
            saju_input(2004, 11, 27, 22, 0),
            Some(at),
        ))
        .expect("transit");

        let luck: &MajorLuck = out.current_major_luck.as_ref().expect("current major luck");
        assert_eq!(
            luck.ganzi,
            GanZi::new(HeavenlyStem::Ding, EarthlyBranch::Chou)
        );
        assert_eq!(out.current_age, 15);
    }

    #[test]
    fn transit_has_no_current_major_luck_before_first_cycle() {
        // Born 2024-01-01, evaluated immediately: before the first major luck starts.
        let at = Utc.with_ymd_and_hms(2024, 2, 1, 0, 0, 0).unwrap();
        let out = analyze(TransitAnalysisInput::new(
            saju_input(2024, 1, 1, 12, 0),
            Some(at),
        ))
        .expect("transit");
        assert!(out.current_major_luck.is_none());
    }
}
