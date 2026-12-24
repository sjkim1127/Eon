use crate::birth::prepare_birth_context;
use crate::context::{calculate_current_age, resolve_analysis_local_datetime};
use crate::dto::{
    AnalysisMeta, BirthTimePrecision, LuckRepetition, LuckScope, TransitAnalysisInput,
    TransitAnalysisOutput,
};
use crate::error::ServiceError;
use chrono::{DateTime, Datelike, TimeZone, Utc};
use eon_astro::{AstroEngine, AstroError};
use eon_core::Gender;
use eon_saju::analysis::major_luck::MajorLuckAnalysis;
use eon_saju::analysis::minor_luck::MinorLuckAnalysis;
use eon_saju::analysis::periodic_luck::{MonthlyLuck, YearlyLuck};
use eon_saju::analysis::relationships::repeated_natal_pillars;
use eon_saju::core::pillars::{FourPillars, SajuInput};

/// Solar-term year containing `at` (it starts at Lichun) and the index of the
/// solar-term month within it (0 = 寅 from Lichun … 11 = 丑 from Xiaohan).
///
/// The year is derived from the month, so both always change together at Lichun.
fn solar_year_and_month_index(at: DateTime<Utc>) -> Result<(i32, usize), ServiceError> {
    let astro_error = |e: AstroError| ServiceError::Transit(e.to_string());
    let engine = AstroEngine::new();
    let mut month = engine.get_solar_term_index(at).map_err(astro_error)? / 2;
    // Term instants are rounded to whole seconds, so the longitude can still be a
    // hair short of the term at its published instant. The new month includes it.
    let next_month = (month + 1) % 12;
    let next_start = engine
        .find_solar_term_time(at, next_month * 2)
        .map_err(astro_error)?;
    if next_start <= at {
        month = next_month;
    }
    let month_index = usize::from(month);
    // In January and February the 子 and 丑 months still belong to the previous solar year.
    let before_lichun = at.month() <= 2 && month_index >= 10;
    Ok((at.year() - i32::from(before_lichun), month_index))
}

/// The twelve solar-term months of `solar_year`, 寅 to 丑. Each is labelled with
/// the calendar month its opening solar term falls in: February to the next January.
///
/// Fails when the solar year begins before the ephemeris does.
fn solar_year_months(
    solar_year: i32,
    pillars: &FourPillars,
) -> Result<Vec<MonthlyLuck>, ServiceError> {
    // `MonthlyLuck::calculate` evaluates mid-month and panics outside the ephemeris.
    let first_month = Utc
        .with_ymd_and_hms(solar_year, 2, 15, 12, 0, 0)
        .single()
        .ok_or_else(|| ServiceError::Transit(format!("Unsupported year: {solar_year}")))?;
    MonthlyLuck::try_month_ganzi_at(first_month)
        .map_err(|e| ServiceError::Transit(e.to_string()))?;

    Ok((2..=12)
        .map(|month| (solar_year, month))
        .chain([(solar_year + 1, 1)])
        .map(|(year, month)| MonthlyLuck::calculate(year, month, pillars))
        .collect())
}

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
    .with_night_rat_hour(input.base.use_night_rat_hour)
    .with_unknown_time(matches!(
        input.base.precision,
        BirthTimePrecision::UnknownTimeNoonProxy
    ));

    let pillars = FourPillars::calculate(&saju_input)
        .map_err(|e| ServiceError::Saju(format!("Four Pillars calculation failed: {}", e)))?;

    // Determine analysis local datetime
    let (cy, cm, cd, ch) = resolve_analysis_local_datetime(&input.current)?;

    // Yearly / Monthly Luck of the solar-term year and month in force at the instant
    let (solar_year, month_index) = solar_year_and_month_index(input.current.now_utc)?;
    let yearly_luck = YearlyLuck::calculate(solar_year, &pillars);
    let monthly_lucks = solar_year_months(solar_year, &pillars)?;
    let monthly_luck = monthly_lucks[month_index].clone();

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

    // 小運 of the solar-term year in force; its age is 虛歲, not the international age.
    let minor_luck = if input.current.now_utc < birth_utc {
        None
    } else {
        MinorLuckAnalysis::calculate(&pillars, input.base.minor_luck_method)
            .and_then(|analysis| analysis.for_year(solar_year).cloned())
    };

    let luck_repetitions = [
        (
            LuckScope::Major,
            current_major_luck.as_ref().map(|l| l.ganzi),
        ),
        (LuckScope::Minor, minor_luck.as_ref().map(|l| l.ganzi)),
    ]
    .into_iter()
    .filter_map(|(scope, ganzi)| Some((scope, ganzi?)))
    .flat_map(|(scope, ganzi)| {
        repeated_natal_pillars(ganzi, &pillars)
            .into_iter()
            .map(move |natal| LuckRepetition {
                scope,
                ganzi,
                natal,
            })
    })
    .collect();

    Ok(TransitAnalysisOutput {
        meta: AnalysisMeta {
            precision: input.base.precision,
            input_time: birth_ctx.input_time_string,
            corrected_time: birth_ctx.corrected_time_string,
            is_dst: birth_ctx.is_dst,
            dst_offset_hours: birth_ctx.dst_offset_hours,
            analysis_timezone: input.base.base.timezone,
            input_calendar: birth_ctx.input_calendar,
        },
        yearly_luck,
        monthly_luck,
        monthly_lucks,
        daily_luck,
        hourly_luck,
        current_age,
        current_major_luck,
        minor_luck,
        luck_repetitions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{AnalysisInput, SajuAnalysisInput};
    use eon_saju::analysis::major_luck::MajorLuck;
    use eon_saju::analysis::minor_luck::MinorLuckMethod;
    use eon_saju::analysis::spirit_markers::PillarPosition;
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

    /// Luck cycles of a fixed birth at a local (Asia/Seoul) or RFC 3339 instant.
    fn transit_at(at: &str) -> TransitAnalysisOutput {
        let at = crate::birth::parse_instant(at, "Asia/Seoul").expect("instant");
        transit_at_utc(at)
    }

    fn transit_at_utc(at: chrono::DateTime<Utc>) -> TransitAnalysisOutput {
        analyze(TransitAnalysisInput::new(
            saju_input(1990, 5, 15, 10, 30),
            Some(at),
        ))
        .expect("transit")
    }

    // Lichun 2026 is 2026-02-04 05:02 KST: 乙巳 before, 丙午 after.
    #[test]
    fn year_luck_changes_at_lichun() {
        let yi_si = GanZi::new(HeavenlyStem::Yi, EarthlyBranch::Si);
        let bing_wu = GanZi::new(HeavenlyStem::Bing, EarthlyBranch::Wu);
        for (at, year, ganzi) in [
            ("2025-12-31", 2025, yi_si),
            ("2026-01-15", 2025, yi_si),
            ("2026-02-04 05:01", 2025, yi_si),
            ("2026-02-04 05:03", 2026, bing_wu),
            ("2026-12-31", 2026, bing_wu),
        ] {
            let out = transit_at(at);
            assert_eq!(
                (out.yearly_luck.year, out.yearly_luck.ganzi),
                (year, ganzi),
                "year luck at {at}"
            );
        }
    }

    // Jie instants (KST): Xiaohan 2026-01-05 17:23, Lichun 02-04 05:02, Jingzhe 03-05 22:59.
    // The 寅 month of a 乙 year is 戊寅 and of a 丙 year 庚寅 (五虎遁).
    #[test]
    fn month_luck_changes_at_the_jie_terms() {
        use EarthlyBranch as B;
        use HeavenlyStem as S;
        for (at, year, month, ganzi) in [
            ("2026-01-03", 2025, 12, GanZi::new(S::Wu, B::Zi)),
            ("2026-01-15", 2026, 1, GanZi::new(S::Ji, B::Chou)),
            ("2026-02-04 05:01", 2026, 1, GanZi::new(S::Ji, B::Chou)),
            ("2026-02-04 05:03", 2026, 2, GanZi::new(S::Geng, B::Yin)),
            ("2026-03-02", 2026, 2, GanZi::new(S::Geng, B::Yin)),
            ("2026-03-05 22:57", 2026, 2, GanZi::new(S::Geng, B::Yin)),
            ("2026-03-05 23:00", 2026, 3, GanZi::new(S::Xin, B::Mao)),
        ] {
            let luck = transit_at(at).monthly_luck;
            assert_eq!(
                (luck.year, luck.month, luck.ganzi),
                (year, month, ganzi),
                "month luck at {at}"
            );
        }
    }

    #[test]
    fn luck_changes_on_the_exact_solar_term_instant() {
        let engine = eon_astro::AstroEngine::new();
        let january = Utc.with_ymd_and_hms(2026, 1, 10, 0, 0, 0).unwrap();
        let second = chrono::Duration::seconds(1);

        let lichun = engine.find_solar_term_time(january, 0).unwrap();
        let before = transit_at_utc(lichun - second);
        let on = transit_at_utc(lichun);
        assert_eq!(before.yearly_luck.year, 2025);
        assert_eq!(before.monthly_luck.ganzi.branch, EarthlyBranch::Chou);
        assert_eq!(on.yearly_luck.year, 2026);
        assert_eq!(on.monthly_luck.ganzi.branch, EarthlyBranch::Yin);

        let jingzhe = engine.find_solar_term_time(january, 2).unwrap();
        let before = transit_at_utc(jingzhe - second);
        let on = transit_at_utc(jingzhe);
        assert_eq!(before.monthly_luck.ganzi.branch, EarthlyBranch::Yin);
        assert_eq!(on.monthly_luck.ganzi.branch, EarthlyBranch::Mao);
    }

    #[test]
    fn month_list_covers_the_solar_year_of_the_year_luck() {
        for (at, first_year, first_stem) in [
            ("2026-01-15", 2025, HeavenlyStem::Wu),
            ("2026-02-10", 2026, HeavenlyStem::Geng),
        ] {
            let out = transit_at(at);
            let first = GanZi::new(first_stem, EarthlyBranch::Yin);
            let expected: Vec<_> = (0..12)
                .map(|i| {
                    let (year, month) = if i == 11 {
                        (first_year + 1, 1)
                    } else {
                        (first_year, i + 2)
                    };
                    (
                        year,
                        month,
                        GanZi::from_index(first.index() as i32 + i as i32),
                    )
                })
                .collect();
            let listed: Vec<_> = out
                .monthly_lucks
                .iter()
                .map(|l| (l.year, l.month, l.ganzi))
                .collect();
            assert_eq!(listed, expected, "month list at {at}");
            assert_eq!(out.yearly_luck.year, first_year);
            assert!(listed.contains(&(
                out.monthly_luck.year,
                out.monthly_luck.month,
                out.monthly_luck.ganzi
            )));
        }
    }

    /// Male, born 1990-05-15 10:30: 庚午 辛巳 庚辰 辛巳. 小運 counts from the hour pillar 辛巳
    /// (age 1 = 壬午) or from 丙寅; age 1 is the solar year 1990.
    fn minor_luck_at(
        at: &str,
        method: MinorLuckMethod,
    ) -> (Option<(u32, String)>, TransitAnalysisOutput) {
        let at = crate::birth::parse_instant(at, "Asia/Seoul").expect("instant");
        let out = analyze(TransitAnalysisInput::new(
            saju_input(1990, 5, 15, 10, 30).with_minor_luck_method(method),
            Some(at),
        ))
        .expect("transit");
        let entry = out
            .minor_luck
            .as_ref()
            .map(|luck| (luck.age, luck.ganzi.hanja()));
        (entry, out)
    }

    #[test]
    fn minor_luck_follows_the_solar_year() {
        use MinorLuckMethod::{FixedStart, HourPillar};
        for (at, method, expected) in [
            // 立春 2027 had not come yet.
            ("2027-01-15", HourPillar, Some((37, "戊午"))),
            ("2027-03-01", HourPillar, Some((38, "己未"))),
            ("2027-03-01", FixedStart, Some((38, "癸卯"))),
            // Before birth, and past the age of 100.
            ("1990-05-01", HourPillar, None),
            ("2095-03-01", HourPillar, None),
        ] {
            let expected = expected.map(|(age, ganzi): (u32, &str)| (age, ganzi.to_string()));
            assert_eq!(minor_luck_at(at, method).0, expected, "{at} {method:?}");
        }
    }

    #[test]
    fn repeated_natal_pillars_of_the_luck_cycles_are_listed() {
        use MinorLuckMethod::{FixedStart, HourPillar};
        let repeated = |at, method| -> Vec<(LuckScope, String, PillarPosition)> {
            minor_luck_at(at, method)
                .1
                .luck_repetitions
                .iter()
                .map(|r| (r.scope, r.ganzi.hanja(), r.natal))
                .collect()
        };
        let minor = |ganzi: &str, natal| (LuckScope::Minor, ganzi.to_string(), natal);
        assert_eq!(
            repeated("1994-06-01", FixedStart),
            [minor("庚午", PillarPosition::Year)]
        );
        assert_eq!(
            repeated("2049-06-01", HourPillar),
            [
                minor("辛巳", PillarPosition::Month),
                minor("辛巳", PillarPosition::Hour)
            ]
        );
        assert_eq!(repeated("2027-03-01", HourPillar), []);
    }

    #[test]
    fn hour_pillar_minor_luck_needs_a_birth_time() {
        let mut birth = saju_input(1990, 5, 15, 12, 0).base;
        birth.unknown_time = true;
        let at = crate::birth::parse_instant("2027-03-01", "Asia/Seoul").expect("instant");
        for (method, evaluated) in [
            (MinorLuckMethod::HourPillar, false),
            (MinorLuckMethod::FixedStart, true),
        ] {
            let input = SajuAnalysisInput::new(birth.clone(), true, false, None)
                .with_minor_luck_method(method);
            let out = analyze(TransitAnalysisInput::new(input, Some(at))).expect("transit");
            assert_eq!(out.minor_luck.is_some(), evaluated, "{method:?}");
        }
    }

    #[test]
    fn solar_year_starting_before_the_ephemeris_is_an_error() {
        // January -3100 is supported, but its solar year began in February -3101.
        let at = Utc.with_ymd_and_hms(-3100, 1, 10, 3, 0, 0).unwrap();
        let result = analyze(TransitAnalysisInput::new(
            saju_input(1990, 5, 15, 10, 30),
            Some(at),
        ));
        assert!(matches!(result, Err(ServiceError::Transit(_))));
    }

    #[test]
    fn daily_luck_follows_the_local_calendar_day() {
        let out = transit_at("2026-01-15");
        let d = &out.daily_luck;
        assert_eq!((d.year, d.month, d.day), (2026, 1, 15));
    }

    #[test]
    fn unknown_birth_time_has_no_hour_pillar_influence() {
        let mut birth = saju_input(1990, 5, 15, 12, 0).base;
        birth.unknown_time = true;
        // 子 days and years clash with the 午 hour a noon placeholder would give.
        let at = crate::birth::parse_instant("2032-06-15", "Asia/Seoul").unwrap();
        let out = analyze(TransitAnalysisInput::new(
            SajuAnalysisInput::new(birth, true, false, None),
            Some(at),
        ))
        .expect("transit");
        let json = serde_json::to_string(&out).unwrap();
        assert!(!json.contains("hour_stem"), "{json}");
        assert!(!json.contains("hour_branch"), "{json}");
    }
}
