//! Zi Wei Dou Shu analysis service module
//!
//! Performs birth datetime adjustments and calls the ZWDS engine to compute chart, Decadal Luck (Daxian), and Annual Luck (Liunian).

use crate::birth::prepare_birth_context;
use crate::dto::{
    AnalysisMeta, BirthTimePrecision, ZwdsAnalysisInput, ZwdsAnalysisOutput,
    ZwdsCompatibilityOutput,
};
use crate::error::ServiceError;
use chrono::{Datelike, Timelike};
use eon_core::{BirthInfo, Gender};
use eon_zwds::annual::calculate_liunian_with;
use eon_zwds::chart::{build_chart_with_options, LeapMonthRule, ZwdsOptions};
use eon_zwds::collisions_zihua::detect_triple_sihua_collisions_with;
use eon_zwds::ZwdsChart;

/// Natal chart plus the meta block shared by every ZWDS entry point.
fn build_natal(input: &ZwdsAnalysisInput) -> Result<(ZwdsChart, AnalysisMeta), ServiceError> {
    crate::birth::require_known_birth_time(&input.base, "Zi Wei Dou Shu")?;
    let gender = if input.is_male {
        Gender::Male
    } else {
        Gender::Female
    };

    // ZWDS typically does not apply longitude True Solar Time correction: apply_tst = false
    let birth_ctx = prepare_birth_context(&input.base, Some(gender), false)?;

    // ZWDS reads the standard (non-DST) clock: remove the DST hour, but no longitude shift.
    let mut zwds_birth = birth_ctx.birth_info.clone();
    let (sy, sm, sd, sh, smin) = birth_ctx.birth_info.standard_clock_datetime();
    zwds_birth.year = sy;
    zwds_birth.month = sm;
    zwds_birth.day = sd;
    zwds_birth.hour = sh;
    zwds_birth.minute = smin;

    let options = ZwdsOptions {
        leap_month_rule: if input.leap_month_split {
            LeapMonthRule::SplitAtDay15
        } else {
            LeapMonthRule::KeepMonthNumber
        },
        late_zi_day_shift: input.late_zi_day_shift,
        lunar_standard: input.base.lunar_calendar,
        school: input.school,
    };
    let chart = build_chart_with_options(&zwds_birth, options)
        .map_err(|e| ServiceError::Zwds(format!("Failed to build ZWDS chart: {}", e)))?;

    let meta = AnalysisMeta {
        precision: BirthTimePrecision::Exact,
        input_time: birth_ctx.input_time_string,
        corrected_time: birth_ctx.corrected_time_string,
        is_dst: birth_ctx.is_dst,
        dst_offset_hours: birth_ctx.dst_offset_hours,
        analysis_timezone: input.base.timezone.clone(),
        input_calendar: birth_ctx.input_calendar,
    };
    Ok((chart, meta))
}

/// Civil date and hour of `instant` in `timezone` with DST removed: the clock of the natal chart.
fn standard_clock(
    instant: chrono::DateTime<chrono::Utc>,
    timezone: &str,
) -> Result<(chrono::NaiveDate, u32), ServiceError> {
    let tz: eon_core::tz::Tz = timezone
        .parse()
        .map_err(|_| ServiceError::InvalidInput(format!("Invalid IANA timezone: {timezone}")))?;
    let local = instant.with_timezone(&tz);
    let (year, month, day, hour, _) = BirthInfo::solar(
        local.year(),
        local.month(),
        local.day(),
        local.hour(),
        local.minute(),
    )
    .with_timezone(timezone)
    .standard_clock_datetime();
    let date = chrono::NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
        ServiceError::InvalidInput(format!("Invalid target date: {year}-{month}-{day}"))
    })?;
    Ok((date, hour))
}

/// Performs Zi Wei Dou Shu analysis; a missing `target_year` defaults to the
/// current year from the system clock.
///
/// Use [`analyze_at`] for a deterministic result.
pub fn analyze(input: ZwdsAnalysisInput) -> Result<ZwdsAnalysisOutput, ServiceError> {
    analyze_at(input, chrono::Utc::now())
}

/// Performs Zi Wei Dou Shu analysis; a missing `target_year` defaults to the
/// UTC year of `evaluation_time`.
pub fn analyze_at(
    input: ZwdsAnalysisInput,
    evaluation_time: chrono::DateTime<chrono::Utc>,
) -> Result<ZwdsAnalysisOutput, ServiceError> {
    if input.target_year.is_some() && input.target_time.is_some() {
        return Err(ServiceError::InvalidInput(
            "Give either a target year or a target date, not both".to_string(),
        ));
    }

    // 1. Build chart
    let (mut chart, meta) = build_natal(&input)?;

    // 2. Limit layers at the target instant, if one was given
    let horoscope = input
        .target_time
        .map(|instant| {
            let (date, hour) = standard_clock(instant, &input.base.timezone)?;
            chart
                .horoscope(date, hour)
                .map_err(|e| ServiceError::Zwds(format!("Failed to compute limits: {e}")))
        })
        .transpose()?;

    if let Some(year) = input.target_year {
        let first = chart.birth_lunar.year;
        if !(first..=9999).contains(&year) {
            return Err(ServiceError::InvalidInput(format!(
                "Invalid target year: {year}. Expected {first} (the lunar birth year) to 9999"
            )));
        }
    }

    // Target year: the lunar year of the target date, else the given or evaluation year
    let target_year = horoscope
        .as_ref()
        .map(|h| h.lunar_year)
        .or(input.target_year)
        .unwrap_or_else(|| evaluation_time.year());

    // 3. Compute Annual Luck (Liunian) for target year
    let current_liu_nian = calculate_liunian_with(target_year, input.school);

    // Update Liunian palace marker in chart
    for palace in chart.palaces.iter_mut() {
        if palace.index == current_liu_nian.palace_idx {
            palace.is_current_liu_nian = true;
        }
    }

    // 4. Identify current Decadal Luck (Daxian) from the nominal age (虛歲, counted from the
    // lunar birth year). ZWDS Daxian starts from the Bureau start age rather than Western age.
    let age = chart.nominal_age(target_year);

    let current_daxian = chart
        .daxian_for_age(age)
        .cloned()
        .or_else(|| chart.daxian.first().cloned())
        .ok_or_else(|| ServiceError::Zwds("Daxian list is empty".to_string()))?;

    // No 大限 is in effect in the childhood limit or past the twelfth decade.
    let decade_in_effect = (chart.tong_xian(target_year).is_none()
        && chart.daxian_for_age(age).is_some())
    .then_some(&current_daxian);
    chart.collisions = detect_triple_sihua_collisions_with(
        &chart.palaces,
        decade_in_effect,
        Some(&current_liu_nian),
        input.school,
    );
    let daxian_si_hua = decade_in_effect.map(|d| chart.daxian_si_hua(d));

    // 5. Minor limit (小限), 斗君, current-decade 四化 and the 命宮 三方四正
    let minor_limit = chart.xiaoxian(target_year);
    let dou_jun = chart.dou_jun(target_year);
    let tong_xian = chart.tong_xian(target_year);
    let soul_san_fang_si_zheng = chart.san_fang_si_zheng_at(chart.soul_idx);

    Ok(ZwdsAnalysisOutput {
        meta,
        chart,
        current_daxian,
        current_liu_nian,
        minor_limit: Some(minor_limit),
        dou_jun: Some(dou_jun),
        daxian_si_hua,
        soul_san_fang_si_zheng: Some(soul_san_fang_si_zheng),
        tong_xian,
        horoscope,
    })
}

/// Two-person Zi Wei Dou Shu 合盤 (heuristic; see `eon_zwds::compat`).
pub fn analyze_compatibility(
    a: ZwdsAnalysisInput,
    b: ZwdsAnalysisInput,
) -> Result<ZwdsCompatibilityOutput, ServiceError> {
    let (chart_a, meta_a) = build_natal(&a)?;
    let (chart_b, meta_b) = build_natal(&b)?;
    Ok(ZwdsCompatibilityOutput {
        meta_a,
        meta_b,
        result: eon_zwds::compat::compare_charts(&chart_a, &chart_b),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::AnalysisInput;

    fn chart_key(input: AnalysisInput) -> (usize, usize, String) {
        let out = analyze(ZwdsAnalysisInput::new(input, true, Some(2024))).unwrap();
        (
            out.chart.soul_idx,
            out.chart.body_idx,
            format!("{:?}", out.chart.five_elements),
        )
    }

    #[test]
    fn dst_hour_is_removed_before_building_chart() {
        // Seoul 1988-07-01 01:10 is DST (UTC+10): the standard clock reads 00:10 (Zi hour).
        // Tokyo has no DST (UTC+9), so its 00:10 is the same standard-clock reading.
        let seoul_dst = AnalysisInput::new(1988, 7, 1, 1, 10, "Asia/Seoul", 37.5665, 126.978);
        let tokyo_std = AnalysisInput::new(1988, 7, 1, 0, 10, "Asia/Tokyo", 37.5665, 126.978);
        assert_eq!(chart_key(seoul_dst), chart_key(tokyo_std));
    }

    #[test]
    fn output_carries_minor_limit_dou_jun_and_decade_sihua() {
        // 2004-11-27 22:00 (甲申 year, lunar 10/16, 亥 hour), male, target 2026 (丙午).
        let input = AnalysisInput::new(2004, 11, 27, 22, 0, "Asia/Seoul", 37.5665, 126.978);
        let out = analyze(ZwdsAnalysisInput::new(input, true, Some(2026))).unwrap();
        // Nominal age 2026 − 2004 + 1 = 23, counted from the lunar birth year.
        let x = out.minor_limit.expect("小限");
        assert_eq!((x.year, x.age), (2026, 23));
        // 申 year → 小限 age 1 in 戌 (8); male runs forward 22 steps → (8 + 22) mod 12 = 6 (申).
        assert_eq!(x.palace_idx, (8 + 22) % 12);
        let d = out.dou_jun.expect("斗君");
        // 午 (4) − (10 − 1) + 亥 (11) = 6 → 申.
        assert_eq!(d.palace_idx, 6);
        let sh = out.daxian_si_hua.expect("大限四化");
        assert_eq!(sh.from_palace_idx, out.current_daxian.palace_idx);
        assert_eq!(sh.landings.len(), 4);
        assert!(out.soul_san_fang_si_zheng.is_some());
        assert!(out.chart.palaces.iter().all(|p| p.twelve_gods.is_some()));
    }

    #[test]
    fn compatibility_is_deterministic_and_bounded() {
        let a = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.978);
        let b = AnalysisInput::new(1992, 9, 3, 21, 10, "Asia/Seoul", 37.5665, 126.978);
        let run = || {
            analyze_compatibility(
                ZwdsAnalysisInput::new(a.clone(), true, None),
                ZwdsAnalysisInput::new(b.clone(), false, None),
            )
            .unwrap()
        };
        let r = run();
        assert_eq!(r, run());
        assert!((0.0..=100.0).contains(&r.result.harmony_score));
        assert_eq!(r.result.a_to_b.len(), 8);
    }

    fn input_1990() -> ZwdsAnalysisInput {
        let base = AnalysisInput::new(1990, 5, 15, 10, 30, "Asia/Seoul", 37.5665, 126.978);
        ZwdsAnalysisInput::new(base, true, None)
    }

    fn instant(text: &str) -> chrono::DateTime<chrono::Utc> {
        crate::birth::parse_instant(text, "Asia/Seoul").unwrap()
    }

    #[test]
    fn target_time_adds_limit_layers_and_decides_the_year() {
        let mut input = input_1990();
        // Before the 2026 lunar new year (February 17): the lunar year is still 2025.
        input.target_time = Some(instant("2026-02-10 09:00"));
        let out = analyze(input.clone()).unwrap();
        let h = out.horoscope.expect("horoscope");
        assert_eq!(h.lunar_year, 2025);
        assert_eq!(out.current_liu_nian.year, 2025);
        assert_eq!(out.minor_limit.unwrap().year, 2025);
        assert_eq!(out.dou_jun.unwrap().year, 2025);
        assert!(out.tong_xian.is_none() && out.daxian_si_hua.is_some());

        input.target_year = Some(2026);
        assert!(matches!(analyze(input), Err(ServiceError::InvalidInput(_))));
    }

    #[test]
    fn childhood_limit_replaces_the_decade_sihua() {
        let mut input = input_1990();
        input.target_year = Some(1991);
        let out = analyze(input).unwrap();
        assert_eq!(out.tong_xian.expect("童限").age, 2);
        assert!(out.daxian_si_hua.is_none());
        assert_eq!(out.current_daxian.index, 0);
        assert!(out.horoscope.is_none());
    }

    #[test]
    fn collisions_follow_the_decade_and_year_in_effect() {
        let mut differs_from_first_decade = false;
        let mut triple = false;
        for year in 1991..2090 {
            let mut input = input_1990();
            input.target_year = Some(year);
            let out = analyze(input).unwrap();
            let age = out.chart.nominal_age(year);
            let in_effect = out
                .tong_xian
                .is_none()
                .then(|| out.chart.daxian_for_age(age))
                .flatten();
            let collisions = |decade: Option<&eon_zwds::DaXian>| {
                eon_zwds::collisions_zihua::detect_triple_sihua_collisions(
                    &out.chart.palaces,
                    decade,
                    Some(&out.current_liu_nian),
                )
            };
            triple |= out
                .chart
                .collisions
                .iter()
                .any(|c| c.collision_type.starts_with("Triple"));
            assert_eq!(out.chart.collisions, collisions(in_effect), "{year}");
            differs_from_first_decade |=
                in_effect.is_some() && out.chart.collisions != collisions(out.chart.daxian.first());
        }
        assert!(differs_from_first_decade);
        assert!(triple, "three layers of 化忌 never meet");
    }

    #[test]
    fn target_time_reads_the_standard_clock() {
        // Seoul observed DST (UTC+10) on 1988-07-01; the standard clock is one hour behind.
        let (date, hour) = standard_clock(instant("1988-07-01 00:30"), "Asia/Seoul").unwrap();
        assert_eq!((date.to_string().as_str(), hour), ("1988-06-30", 23));
    }

    #[test]
    fn school_reaches_the_chart_and_the_annual_sihua() {
        let mut input = input_1990();
        input.school = eon_zwds::ZwdsSchool::ZhongZhou;
        // 2030 庚戌: 中州 puts 化科 on 天府.
        input.target_year = Some(2030);
        let out = analyze(input).unwrap();
        assert_eq!(out.chart.options.school, eon_zwds::ZwdsSchool::ZhongZhou);
        assert_eq!(out.current_liu_nian.si_hua[2], eon_zwds::ZwdsStar::TianFu);
    }
}
