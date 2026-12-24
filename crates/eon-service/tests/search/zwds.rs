use chrono::NaiveDateTime;
use eon_service::dto::{AnalysisInput, ZwdsAnalysisInput, ZwdsSearchInput};
use eon_service::facade;
use eon_service::ServiceError;

fn input(from: i32, to: i32) -> ZwdsSearchInput {
    ZwdsSearchInput::new(from, to, "Asia/Seoul")
}

/// Every slot found, cast forward at both ends of its civil window, has the features.
fn check(search: ZwdsSearchInput) -> usize {
    let out = facade::search_zwds(search.clone()).unwrap();
    assert!(!out.slots.is_empty());
    for slot in out.slots.iter().step_by(out.slots.len() / 8 + 1) {
        for text in [&slot.civil_start, &slot.civil_end] {
            use chrono::{Datelike, Timelike};
            let at = NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap();
            let base = AnalysisInput::new(
                at.year(),
                at.month(),
                at.day(),
                at.hour(),
                at.minute(),
                "Asia/Seoul",
                37.5665,
                126.978,
            );
            let mut natal = ZwdsAnalysisInput::new(base, true, Some(2080));
            natal.leap_month_split = search.leap_month_split;
            natal.late_zi_day_shift = search.late_zi_day_shift;
            let chart = facade::analyze_zwds(natal).unwrap().chart;
            let palace = &chart.palaces[chart.soul_idx];
            assert_eq!(chart.five_elements, slot.bureau, "{text}");
            if let Some(branch) = &search.soul_branch {
                assert_eq!(&palace.earthly_branch, branch, "{text}");
            }
            for star in &search.stars {
                assert!(
                    palace.stars.iter().any(|s| s.star.hanja() == star),
                    "{star} at {text}"
                );
            }
        }
    }
    out.slots.len()
}

#[test]
fn slots_with_a_soul_branch_and_stars_round_trip() {
    let mut search = input(1990, 1990);
    search.soul_branch = Some("子".into());
    search.stars = vec!["紫微".into()];
    search.limit = 1000;
    check(search);
}

#[test]
fn bureau_search_round_trips_across_daylight_saving_and_the_late_rat_hour() {
    for shift in [false, true] {
        let mut search = input(1988, 1988);
        search.bureau = Some("fire6".into());
        search.late_zi_day_shift = shift;
        search.leap_month_split = shift;
        search.limit = 1000;
        check(search);
    }
}

#[test]
fn truncation_and_bad_requests() {
    let mut search = input(1990, 1995);
    search.soul_branch = Some("zi".into());
    search.limit = 3;
    let out = facade::search_zwds(search).unwrap();
    assert_eq!(out.slots.len(), 3);
    assert!(out.truncated);

    let with = |f: fn(&mut ZwdsSearchInput)| {
        let mut search = input(1990, 1990);
        search.soul_branch = Some("子".into());
        f(&mut search);
        facade::search_zwds(search)
    };
    for bad in [
        facade::search_zwds(input(1990, 1990)),
        with(|s| s.from_year = 1900),
        with(|s| s.to_year = 1989),
        with(|s| s.to_year = i32::MAX),
        with(|s| s.soul_branch = Some("moon".into())),
        with(|s| s.stars = vec!["文昌".into()]),
        with(|s| s.bureau = Some("air1".into())),
        with(|s| s.limit = 0),
    ] {
        assert!(matches!(bad, Err(ServiceError::InvalidInput(_))), "{bad:?}");
    }
}
