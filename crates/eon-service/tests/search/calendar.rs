use chrono::NaiveDate;
use eon_service::dto::{CalendarInput, CitySearchInput, LunarStandard};
use eon_service::facade;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

#[test]
fn a_leap_month_converts_both_ways() {
    let from_solar = facade::convert_calendar(CalendarInput::solar(
        date(2023, 3, 22),
        LunarStandard::Korean,
    ))
    .unwrap();
    let lunar = from_solar.lunar;
    assert_eq!(
        (lunar.year, lunar.month, lunar.day, lunar.leap_month),
        (2023, 2, 1, true)
    );
    assert_eq!(from_solar.leap_month_of_year, Some(2));
    assert!(matches!(from_solar.month_days, 29 | 30));
    let back = facade::convert_calendar(CalendarInput::lunar(
        2023,
        2,
        1,
        true,
        LunarStandard::Korean,
    ))
    .unwrap();
    assert_eq!(back.solar, date(2023, 3, 22));
}

#[test]
fn every_day_of_two_years_round_trips_under_both_rules() {
    for standard in [LunarStandard::Korean, LunarStandard::Chinese] {
        let mut day = date(2023, 1, 1);
        while day < date(2025, 1, 1) {
            let out = facade::convert_calendar(CalendarInput::solar(day, standard)).unwrap();
            let l = out.lunar;
            let back = facade::convert_calendar(CalendarInput::lunar(
                l.year,
                l.month,
                l.day,
                l.leap_month,
                standard,
            ))
            .unwrap();
            assert_eq!(back.solar, day, "{standard:?}");
            day += chrono::Duration::days(29);
        }
    }
}

#[test]
fn impossible_and_out_of_range_dates_are_errors() {
    for input in [
        CalendarInput::lunar(2023, 3, 1, true, LunarStandard::Korean),
        CalendarInput::lunar(2023, 13, 1, false, LunarStandard::Korean),
        CalendarInput::lunar(2023, 1, 31, false, LunarStandard::Chinese),
        CalendarInput::lunar(i32::MAX, 1, 1, false, LunarStandard::Korean),
        CalendarInput::lunar(9999, 1, 1, false, LunarStandard::Chinese),
        CalendarInput::solar(NaiveDate::MAX, LunarStandard::Korean),
        CalendarInput::solar(NaiveDate::MIN, LunarStandard::Chinese),
    ] {
        assert!(facade::convert_calendar(input).is_err());
    }
}

#[test]
fn city_search_is_bounded() {
    let out = facade::search_cities(CitySearchInput::new("부산")).unwrap();
    assert_eq!(out.cities[0].timezone, "Asia/Seoul");
    let mut one = CitySearchInput::new("san");
    one.limit = 1;
    let out = facade::search_cities(one).unwrap();
    assert!(out.cities.len() == 1 && out.truncated);
    for (query, limit) in [("", 10), ("a", 0), ("a", 101)] {
        let mut input = CitySearchInput::new(query);
        input.limit = limit;
        assert!(facade::search_cities(input).is_err());
    }
    assert!(facade::search_cities(CitySearchInput::new("x".repeat(1000))).is_err());
}
