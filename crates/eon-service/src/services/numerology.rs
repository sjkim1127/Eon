use crate::birth::civil_date;
use crate::dto::{
    AnalysisMeta, BirthTimePrecision, InputCalendar, NumerologyAnalysisInput,
    NumerologyAnalysisOutput, NumerologyCompatibilityOutput,
};
use crate::error::ServiceError;
use chrono::{Datelike, NaiveDate};

/// Numerology analysis; a missing target date defaults to today's UTC date
/// from the system clock.
///
/// Use [`analyze_at`] for a deterministic result.
pub fn analyze(input: NumerologyAnalysisInput) -> Result<NumerologyAnalysisOutput, ServiceError> {
    analyze_at(input, chrono::Utc::now())
}

/// Numerology analysis; a missing target date (or the missing year of a
/// month/day target) defaults to the UTC date of `evaluation_time`.
pub fn analyze_at(
    input: NumerologyAnalysisInput,
    evaluation_time: chrono::DateTime<chrono::Utc>,
) -> Result<NumerologyAnalysisOutput, ServiceError> {
    if input.base.year <= 0 {
        return Err(ServiceError::InvalidInput(format!(
            "Birth year must be positive: {}",
            input.base.year
        )));
    }

    if matches!(input.target_year, Some(0)) {
        return Err(ServiceError::InvalidInput(
            "Target year must be positive".to_string(),
        ));
    }

    let essence_ages = match (input.essence_from_age, input.essence_to_age) {
        (None, None) => None,
        (Some(from), Some(to)) => {
            if from > to || to > 120 {
                return Err(ServiceError::InvalidInput(format!(
                    "Essence age range must satisfy 0 <= from <= to <= 120 (got {from}..{to})"
                )));
            }
            Some(from..=to)
        }
        _ => {
            return Err(ServiceError::InvalidInput(
                "Essence age range needs both a first and a last age".to_string(),
            ))
        }
    };

    // Numerology counts the Gregorian date, so a lunar or Julian birth date is converted first.
    let date = civil_date(&input.base)?;
    if date.year() <= 0 {
        return Err(ServiceError::InvalidInput(format!(
            "Birth year must be positive: {}",
            date.year()
        )));
    }

    let year = date.year() as u32;
    let month = date.month();
    let day = date.day();
    // Target date: an explicit month/day gives Personal Month/Day; a bare year gives the
    // Personal Year only; with neither, today's date is used.
    let target = match (input.target_month, input.target_day) {
        (Some(m), Some(d)) => {
            let y = input
                .target_year
                .unwrap_or_else(|| evaluation_time.year() as u32);
            NaiveDate::from_ymd_opt(y as i32, m, d).ok_or_else(|| {
                ServiceError::InvalidInput(format!("Invalid target date: {y:04}-{m:02}-{d:02}"))
            })?;
            eon_numerology::TargetDate::full(y, m, d)
        }
        (None, None) => match input.target_year {
            Some(y) => eon_numerology::TargetDate::year_only(y),
            None => {
                let today = evaluation_time.date_naive();
                eon_numerology::TargetDate::full(today.year() as u32, today.month(), today.day())
            }
        },
        _ => {
            return Err(ServiceError::InvalidInput(
                "Target month and day must be given together".to_string(),
            ))
        }
    };

    let mut res = eon_numerology::calculate_numerology_ext(
        year,
        month,
        day,
        input.name_latin.as_deref(),
        target,
        input.system,
    );
    if let Some(ages) = essence_ages {
        let essence = res.essence.as_mut().ok_or_else(|| {
            ServiceError::InvalidInput("Essence table needs a name with Latin letters".to_string())
        })?;
        essence.table =
            eon_numerology::essence_years(&essence.name_parts, input.system, year, ages);
    }

    let input_calendar = InputCalendar::of(&input.base);
    let meta = AnalysisMeta {
        precision: BirthTimePrecision::Exact,
        input_time: format!(
            "{:04}-{:02}-{:02}T00:00:00Z",
            input.base.year, input.base.month, input.base.day
        ),
        corrected_time: format!("{:04}-{:02}-{:02}T00:00:00Z", year, month, day),
        is_dst: false,
        dst_offset_hours: None,
        analysis_timezone: input.base.timezone,
        input_calendar,
    };

    Ok(NumerologyAnalysisOutput { meta, result: res })
}

/// Numerology compatibility of two people. Both must use the same letter system.
/// Two-person numerology compatibility; each person's personal cycles default
/// to today's UTC date from the system clock.
///
/// Use [`analyze_compatibility_at`] for a deterministic result.
pub fn analyze_compatibility(
    a: NumerologyAnalysisInput,
    b: NumerologyAnalysisInput,
) -> Result<NumerologyCompatibilityOutput, ServiceError> {
    analyze_compatibility_at(a, b, chrono::Utc::now())
}

/// Two-person numerology compatibility; each person's personal cycles default
/// to the UTC date of `evaluation_time`.
pub fn analyze_compatibility_at(
    a: NumerologyAnalysisInput,
    b: NumerologyAnalysisInput,
    evaluation_time: chrono::DateTime<chrono::Utc>,
) -> Result<NumerologyCompatibilityOutput, ServiceError> {
    if a.system != b.system {
        return Err(ServiceError::InvalidInput(format!(
            "Both people must use the same numerology system (got {} and {})",
            a.system, b.system
        )));
    }
    let person_a = analyze_at(a, evaluation_time)?;
    let person_b = analyze_at(b, evaluation_time)?;
    let compatibility = eon_numerology::compare_numerology(&person_a.result, &person_b.result);
    Ok(NumerologyCompatibilityOutput {
        person_a,
        person_b,
        compatibility,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{AnalysisInput, NumerologyAnalysisInput};

    #[test]
    fn analyze_preserves_name_target_year_and_reduced_cycles() {
        let input = NumerologyAnalysisInput::new(
            AnalysisInput::new(1990, 5, 28, 0, 0, "Asia/Seoul", 37.5665, 126.978),
            Some("John Doe".to_string()),
            Some(2026),
        );

        let output = analyze(input).expect("numerology service analysis should succeed");
        assert_eq!(output.result.personal_year, 7);
        assert_eq!(output.result.pinnacles[0].challenge_number, 4);
        assert_eq!(output.meta.input_time, "1990-05-28T00:00:00Z");
        assert_eq!(output.meta.analysis_timezone, "Asia/Seoul");
        assert!(output.result.core.expression.is_some());
    }

    #[test]
    fn analyze_rejects_invalid_gregorian_date() {
        let base = AnalysisInput::new(2026, 2, 30, 0, 0, "UTC", 0.0, 0.0);
        let input = NumerologyAnalysisInput::new(base, None, Some(2026));

        assert!(matches!(analyze(input), Err(ServiceError::InvalidInput(_))));
    }

    #[test]
    fn analyze_rejects_non_positive_years() {
        let base = AnalysisInput::new(0, 1, 1, 0, 0, "UTC", 0.0, 0.0);
        assert!(matches!(
            analyze(NumerologyAnalysisInput::new(base.clone(), None, Some(2026))),
            Err(ServiceError::InvalidInput(_))
        ));

        let mut target_year_input = base;
        target_year_input.year = 2026;
        assert!(matches!(
            analyze(NumerologyAnalysisInput::new(
                target_year_input,
                None,
                Some(0)
            )),
            Err(ServiceError::InvalidInput(_))
        ));
    }

    /// The numbers come from the Gregorian date of a lunar birth, and the meta shows both dates.
    #[test]
    fn analyze_converts_a_lunar_birth_date_to_the_gregorian_date() {
        let input = |month, day, is_lunar| {
            let mut base =
                AnalysisInput::new(1988, month, day, 10, 0, "Asia/Seoul", 37.5665, 126.978);
            base.is_lunar = is_lunar;
            NumerologyAnalysisInput::new(base, Some("John Doe".to_string()), Some(2026))
        };

        // Lunar 1988-02-15 is 1988-04-01.
        let lunar = analyze(input(2, 15, true)).unwrap();
        let solar = analyze(input(4, 1, false)).unwrap();

        assert_eq!(lunar.result, solar.result);
        assert_eq!(lunar.meta.input_time, "1988-02-15T00:00:00Z");
        assert_eq!(lunar.meta.corrected_time, "1988-04-01T00:00:00Z");
    }

    #[test]
    fn analyze_rejects_a_lunar_date_that_does_not_exist() {
        let mut base = AnalysisInput::new(1988, 2, 31, 0, 0, "UTC", 0.0, 0.0);
        base.is_lunar = true;
        let input = NumerologyAnalysisInput::new(base, None, Some(2026));

        assert!(matches!(analyze(input), Err(ServiceError::BirthInfo(_))));
    }

    #[test]
    fn analyze_target_date_gives_personal_month_and_day() {
        let base = AnalysisInput::new(1990, 5, 28, 0, 0, "UTC", 0.0, 0.0);
        let input = NumerologyAnalysisInput::new(base, None, None).with_target_date(2026, 11, 20);
        let out = analyze(input).unwrap();
        assert_eq!(out.result.personal_year, 7);
        assert_eq!(out.result.personal_month, Some(9));
        assert_eq!(out.result.personal_day, Some(2));
    }

    #[test]
    fn analyze_target_year_only_has_no_month_or_day() {
        let base = AnalysisInput::new(1990, 5, 28, 0, 0, "UTC", 0.0, 0.0);
        let out = analyze(NumerologyAnalysisInput::new(base, None, Some(2026))).unwrap();
        assert_eq!(out.result.personal_month, None);
        assert_eq!(out.result.personal_day, None);
    }

    #[test]
    fn analyze_rejects_invalid_or_partial_target_date() {
        let base = AnalysisInput::new(1990, 5, 28, 0, 0, "UTC", 0.0, 0.0);
        let bad =
            NumerologyAnalysisInput::new(base.clone(), None, None).with_target_date(2026, 2, 30);
        assert!(matches!(analyze(bad), Err(ServiceError::InvalidInput(_))));

        let mut partial = NumerologyAnalysisInput::new(base, None, Some(2026));
        partial.target_month = Some(3);
        assert!(matches!(
            analyze(partial),
            Err(ServiceError::InvalidInput(_))
        ));
    }

    #[test]
    fn analyze_uses_requested_letter_system() {
        let base = AnalysisInput::new(1990, 5, 15, 0, 0, "UTC", 0.0, 0.0);
        let input = NumerologyAnalysisInput::new(base, Some("Dave".to_string()), Some(2026))
            .with_system(eon_numerology::NumerologySystem::Chaldean);
        let out = analyze(input).unwrap();
        assert_eq!(
            out.result.system,
            eon_numerology::NumerologySystem::Chaldean
        );
        assert_eq!(out.result.core.expression, Some(7));
    }

    #[test]
    fn compatibility_combines_both_people() {
        let mk = |name: &str| {
            NumerologyAnalysisInput::new(
                AnalysisInput::new(1990, 5, 15, 0, 0, "UTC", 0.0, 0.0),
                Some(name.to_string()),
                Some(2026),
            )
        };
        let out = analyze_compatibility(mk("Dave"), mk("John Doe")).unwrap();
        assert_eq!(out.compatibility.life_path.relation, "same-number");
        assert_eq!(out.person_a.result.core.expression, Some(5));
        assert_eq!(out.person_b.result.core.expression, Some(8));

        let chaldean = mk("Dave").with_system(eon_numerology::NumerologySystem::Chaldean);
        assert!(matches!(
            analyze_compatibility(chaldean, mk("John Doe")),
            Err(ServiceError::InvalidInput(_))
        ));
    }

    fn input(birth: (i32, u32, u32), name: Option<&str>) -> NumerologyAnalysisInput {
        NumerologyAnalysisInput::new(
            AnalysisInput::new(birth.0, birth.1, birth.2, 0, 0, "UTC", 0.0, 0.0),
            name.map(str::to_string),
            None,
        )
    }

    fn summary(rows: &[eon_numerology::EssenceYear]) -> Vec<String> {
        rows.iter()
            .map(|e| {
                let t = |t: &eon_numerology::LetterTransit| {
                    format!("{}{}[{},{})", t.letter, t.value, t.start_age, t.end_age)
                };
                format!(
                    "{} {}: {} {} {} = {}/{} {:?}",
                    e.age,
                    e.start_year,
                    t(&e.physical),
                    e.mental.as_ref().map_or("-".to_string(), t),
                    e.spiritual.as_ref().map_or("-".to_string(), t),
                    e.sum,
                    e.number,
                    e.karmic_debt
                )
            })
            .collect()
    }

    #[test]
    fn end_to_end_cycles_essence_and_grid() {
        use eon_numerology::GridLineStatus;
        let e1 = input((1962, 7, 3), Some("Thomas Cruise Mapother")).with_target_date(2003, 7, 4);
        let out = analyze(e1.clone()).unwrap().result;
        assert_eq!(
            (out.personal_year, out.personal_month, out.personal_day),
            (6, Some(4), Some(8))
        );
        assert_eq!(
            (out.universal_year, out.universal_month, out.universal_day),
            (5, Some(3), Some(7))
        );
        let essence = out.essence.unwrap();
        let age41 = "41 2003: M4[38,42) R9[33,42) R9[33,42) = 22/22 None";
        assert_eq!(summary(&essence.target), [age41]);
        assert!(essence.table.is_empty());
        assert_eq!(out.birth_grid.counts, [1, 1, 1, 0, 0, 1, 1, 0, 1]);
        let with = |status| -> Vec<[u8; 3]> {
            out.birth_grid
                .lines
                .iter()
                .filter(|l| l.status == status)
                .map(|l| l.digits)
                .collect()
        };
        assert_eq!(with(GridLineStatus::Present), [[3, 6, 9], [1, 2, 3]]);
        assert!(with(GridLineStatus::Absent).is_empty());

        // E4: an age table is added, the target rows stay.
        let e4 = analyze(e1.with_essence_ages(40, 41)).unwrap().result;
        let e4 = e4.essence.unwrap();
        assert_eq!(
            summary(&e4.table),
            ["40 2002: M4[38,42) R9[33,42) R9[33,42) = 22/22 None", age41]
        );
        assert_eq!(summary(&e4.target), [age41]);

        let e2 =
            input((1991, 7, 25), Some("Jonathan Livingston Seagull")).with_target_date(2026, 8, 10);
        let out = analyze(e2).unwrap().result;
        assert_eq!(
            (out.personal_year, out.personal_month, out.personal_day),
            (6, Some(5), Some(6))
        );
        assert_eq!(
            (out.universal_year, out.universal_month, out.universal_day),
            (1, Some(9), Some(1))
        );
        assert_eq!(
            summary(&out.essence.unwrap().target),
            ["35 2026: O6[30,36) G7[30,37) G7[30,37) = 20/2 None"]
        );
        assert_eq!(out.birth_grid.counts, [2, 1, 0, 0, 1, 0, 1, 0, 2]);

        let mut e3 = input((1990, 5, 15), Some("John Doe"));
        e3.target_year = Some(2025);
        let out = analyze(e3).unwrap().result;
        assert_eq!(out.universal_year, 9);
        assert_eq!((out.universal_month, out.universal_day), (None, None));
        assert_eq!(
            summary(&out.essence.unwrap().target),
            [
                "34 2024: H8[27,35) - O6[34,40) = 14/5 Some(14)",
                "35 2025: N5[35,40) - O6[34,40) = 11/11 None",
            ]
        );
    }

    #[test]
    fn a_name_without_latin_letters_has_no_essence() {
        for name in [None, Some("\u{ae40}\u{c218}\u{c9c4}")] {
            let out = analyze(input((1990, 5, 15), name).with_target_date(2026, 7, 4))
                .unwrap()
                .result;
            assert_eq!(out.essence, None);
            assert_eq!(out.birth_grid.lines.len(), 8);
            assert_eq!(out.universal_year, 1);
        }
    }

    #[test]
    fn analyze_rejects_bad_essence_age_ranges() {
        let message = |input| match analyze(input) {
            Err(ServiceError::InvalidInput(m)) => m,
            other => panic!("expected an input error, got {other:?}"),
        };
        let named = input((1990, 5, 15), Some("John Doe"));
        let mut only_from = named.clone();
        only_from.essence_from_age = Some(1);
        let mut only_to = named.clone();
        only_to.essence_to_age = Some(1);
        for partial in [only_from, only_to] {
            assert_eq!(
                message(partial),
                "Essence age range needs both a first and a last age"
            );
        }
        assert_eq!(
            message(named.clone().with_essence_ages(10, 5)),
            "Essence age range must satisfy 0 <= from <= to <= 120 (got 10..5)"
        );
        assert_eq!(
            message(named.clone().with_essence_ages(0, 121)),
            "Essence age range must satisfy 0 <= from <= to <= 120 (got 0..121)"
        );
        assert_eq!(
            message(input((1990, 5, 15), None).with_essence_ages(0, 1)),
            "Essence table needs a name with Latin letters"
        );
        let full = analyze(named.with_essence_ages(0, 120)).unwrap();
        assert_eq!(full.result.essence.unwrap().table.len(), 121);
    }
}
