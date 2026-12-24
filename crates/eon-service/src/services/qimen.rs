use crate::birth::prepare_birth_context;
use crate::dto::{AnalysisMeta, BirthTimePrecision, QimenAnalysisInput, QimenAnalysisOutput};
use crate::error::ServiceError;
use chrono::{DateTime, NaiveDate, Utc};
use eon_core::Gender;
use eon_qimen::analysis::report::QimenAnalysisReport;
use eon_qimen::builder::ju::{
    calculate_day_ju, calculate_ju, calculate_ju_zhirun, get_24_solar_term_index, get_yuan_index,
    month_ju, year_ju, DayClock,
};
use eon_qimen::builder::pan::build_plate;
use eon_qimen::core::{JuDetail, JuMethod, PlateScope};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};

pub fn analyze_qimen(input: QimenAnalysisInput) -> Result<QimenAnalysisOutput, ServiceError> {
    crate::birth::require_known_birth_time(&input.base, "QiMen DunJia")?;
    if input.scope != PlateScope::Hour && input.ju_method == JuMethod::ZhiRun {
        return Err(ServiceError::InvalidInput(
            "置閏 (zhirun) applies to the hour plate only".to_string(),
        ));
    }
    let gender = if input.is_male {
        Gender::Male
    } else {
        Gender::Female
    };

    // 1. Prepare birth context (True Solar Time correction, etc.)
    let birth_ctx = prepare_birth_context(&input.base, Some(gender), true)?;
    let dt = birth_ctx
        .birth_info
        .to_utc()
        .map_err(|e| ServiceError::InvalidInput(e.to_string()))?;

    // 2. Calculate Four Pillars
    let saju_input = SajuInput::new_solar(
        birth_ctx.corrected_year,
        birth_ctx.corrected_month,
        birth_ctx.corrected_day,
        birth_ctx.corrected_hour,
        birth_ctx.corrected_minute,
    )
    .with_birth_utc(dt)
    .with_gender(gender)
    .with_night_rat_hour(input.use_night_rat_hour);

    let pillars = FourPillars::calculate(&saju_input)
        .map_err(|e| ServiceError::Saju(format!("Four Pillars calculation failed: {}", e)))?;

    let hour_pillar = pillars
        .hour
        .ok_or_else(|| ServiceError::BirthTimeRequired("QiMen DunJia".to_string()))?;

    // 3. Determine QiMen Ju number and Yin/Yang Dun mode. Solar terms fall on days by the clock
    // and day boundary of the day pillar.
    let corrected = NaiveDate::from_ymd_opt(
        birth_ctx.corrected_year,
        birth_ctx.corrected_month,
        birth_ctx.corrected_day,
    )
    .and_then(|d| d.and_hms_opt(birth_ctx.corrected_hour, birth_ctx.corrected_minute, 0))
    .ok_or_else(|| ServiceError::InvalidInput("Invalid corrected birth time".to_string()))?;
    // Zone offsets can carry seconds (local mean time); round up so that a birth on the day
    // boundary stays on the day of its pillar.
    let offset_seconds = corrected.and_utc().timestamp() - dt.timestamp();
    let clock = DayClock {
        offset_minutes: (offset_seconds + 59).div_euclid(60) as i32,
        day_starts_at_23: !input.use_night_rat_hour,
    };
    let (is_yin_ju, ju_number, ju_detail) = match (input.scope, input.ju_method) {
        (PlateScope::Hour, JuMethod::ChaiBu) => chai_bu(dt, pillars.day)?,
        (PlateScope::Hour, JuMethod::ZhiRun) => with_detail(calculate_ju_zhirun(dt, clock))?,
        (PlateScope::Day, _) => with_detail(calculate_day_ju(dt, clock))?,
        (PlateScope::Month, _) => (true, month_ju(pillars.year), None),
        (PlateScope::Year, _) => {
            // The solar year starts at 立春.
            let mut solar_year = birth_ctx.corrected_year;
            if (solar_year - 4).rem_euclid(60) != i32::from(pillars.year.index()) {
                solar_year -= 1;
            }
            (true, year_ju(solar_year), None)
        }
    };

    // 4. Execute QiMen Pan building algorithm
    let mut pan = build_plate(
        dt,
        [pillars.year, pillars.month, pillars.day, hour_pillar],
        input.scope,
        is_yin_ju,
        ju_number,
        input.hidden_stem_method,
    );
    pan.ju_method = input.ju_method;
    pan.ju_detail = ju_detail;

    // 5. Generate analysis report
    let report = QimenAnalysisReport::generate(pan);

    let meta = AnalysisMeta {
        precision: BirthTimePrecision::Exact,
        input_time: birth_ctx.input_time_string,
        corrected_time: birth_ctx.corrected_time_string,
        is_dst: birth_ctx.is_dst,
        dst_offset_hours: birth_ctx.dst_offset_hours,
        analysis_timezone: input.base.timezone,
        input_calendar: birth_ctx.input_calendar,
    };

    Ok(QimenAnalysisOutput { meta, report })
}

type Ju = (bool, u8, Option<JuDetail>);

fn ju_error(e: impl std::fmt::Display) -> ServiceError {
    ServiceError::InvalidInput(format!("QiMen Ju calculation failed: {e}"))
}

fn with_detail(
    ju: Result<(bool, u8, JuDetail), eon_qimen::builder::ju::JuError>,
) -> Result<Ju, ServiceError> {
    let (is_yin_ju, ju_number, detail) = ju.map_err(ju_error)?;
    Ok((is_yin_ju, ju_number, Some(detail)))
}

/// 拆補: the term in force at the instant and the yuan of the day pillar.
fn chai_bu(dt: DateTime<Utc>, day: GanZi) -> Result<Ju, ServiceError> {
    let (is_yin_ju, ju_number) = calculate_ju(dt, day).map_err(ju_error)?;
    let index = i32::from(day.index());
    let detail = JuDetail {
        solar_term_index: get_24_solar_term_index(dt).map_err(ju_error)?,
        yuan: get_yuan_index(day) as u8,
        fu_tou: GanZi::from_index(index - index % 5),
        lead_days: None,
        state: None,
        leap: false,
    };
    Ok((is_yin_ju, ju_number, Some(detail)))
}
