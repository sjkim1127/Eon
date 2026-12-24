//! Sudarshana Chakra years and the Patyayini dasha of the annual chart.

use crate::spec_charts::{birth, chart, chart_at};
use chrono::Duration;
use eon_vedic::analysis::report::TajikaReport;
use eon_vedic::analysis::tajika::{calculate_patyayini, PatyayiniPeriod};
use eon_vedic::core::config::VedicYearType;
use eon_vedic::core::planets::VedicPlanet::{
    self, Ascendant as As, Jupiter as Ju, Mars as Ma, Mercury as Me, Moon as Mo, Saturn as Sa,
    Sun as Su, Venus as Ve,
};
use eon_vedic::prediction::sudarshana::{completed_dasha_years, sudarshana_year, SudarshanaSigns};

fn signs(lagna: u8, moon: u8, sun: u8) -> SudarshanaSigns {
    SudarshanaSigns { lagna, moon, sun }
}

/// Lagna Cancer, Moon Scorpio, Sun Capricorn.
const GRAHAS: &str = "Su Cp, Mo Sc, Ma Cn, Me Sg, Ju Cn, Ve Aq, Sa Ar, Ra Le, Ke Aq";

#[test]
fn sudarshana_years_and_months_advance_from_the_three_signs() {
    let chart = chart("Cn", GRAHAS);
    let year = |age| sudarshana_year(&chart, birth(), age, VedicYearType::Gregorian);
    for (age, house, expected) in [
        (0, 1, signs(4, 8, 10)),
        (13, 2, signs(5, 9, 11)),
        (35, 12, signs(3, 7, 9)),
    ] {
        let result = year(age);
        assert_eq!(result.completed_age, age);
        assert_eq!(result.house, house);
        assert_eq!(result.period.signs, expected);
        assert!(result.separate_signs);
        assert_eq!(result.months.len(), 12);
        assert_eq!(result.months[0].signs, expected);
    }
    assert_eq!(year(35).months[4].signs, signs(7, 11, 1));
}

#[test]
fn sudarshana_periods_tile_the_dasha_year() {
    let chart = chart("Cn", GRAHAS);
    let result = sudarshana_year(&chart, birth(), 3, VedicYearType::Savana);
    let year = Duration::days(360);
    assert_eq!(result.period.start, birth() + year * 3);
    assert_eq!(result.period.end, birth() + year * 4);
    assert_eq!(result.months[0].start, result.period.start);
    assert_eq!(result.months[11].end, result.period.end);
    for pair in result.months.windows(2) {
        assert_eq!(pair[0].end, pair[1].start);
        assert_eq!(pair[0].end - pair[0].start, Duration::days(30));
    }
    // Twelve pratyantars of 2.5 days, each a sign further on from the month.
    let month = &result.months[2];
    assert_eq!(month.sub_periods.len(), 12);
    assert_eq!(month.sub_periods[0].signs, month.signs);
    assert_eq!(
        month.sub_periods[5].signs.lagna,
        (month.signs.lagna + 4) % 12 + 1
    );
    assert_eq!(
        month.sub_periods[0].end - month.sub_periods[0].start,
        Duration::hours(60)
    );
    assert_eq!(month.sub_periods[11].end, month.end);
}

#[test]
fn sudarshana_reports_the_natal_grahas_in_each_sign() {
    let chart = chart("Cn", GRAHAS);
    let result = sudarshana_year(&chart, birth(), 0, VedicYearType::Gregorian);
    let grahas = &result.period.grahas;
    assert_eq!(grahas.lagna, [Ma, Ju]);
    assert_eq!(grahas.moon, [Mo]);
    assert_eq!(grahas.sun, [Su]);
}

#[test]
fn completed_dasha_years_change_on_the_boundary() {
    let year = VedicYearType::Savana;
    let at = |days: i64, seconds: i64| {
        completed_dasha_years(
            birth(),
            birth() + Duration::days(days) + Duration::seconds(seconds),
            year,
        )
    };
    assert_eq!(at(0, 0), Some(0));
    assert_eq!(at(360, -1), Some(0));
    assert_eq!(at(360, 0), Some(1));
    assert_eq!(at(0, -1), None);
}

/// Sidereal degrees in the order Su, Mo, Ma, Me, Ju, Ve, Sa, plus the ascendant.
fn annual(ascendant: f64, grahas: [f64; 7]) -> eon_vedic::core::chart::VedicChart {
    let [su, mo, ma, me, ju, ve, sa] = grahas;
    chart_at(ascendant, [su, mo, ma, me, ju, ve, sa, 100.0, 280.0], true)
}

fn lords(periods: &[PatyayiniPeriod]) -> Vec<VedicPlanet> {
    periods.iter().map(|p| p.lord).collect()
}

fn assert_days(periods: &[PatyayiniPeriod], expected: [f64; 8]) {
    for (period, expected) in periods.iter().zip(expected) {
        assert!(
            (period.duration_days - expected).abs() < 1e-4,
            "{:?}: {} instead of {expected}",
            period.lord,
            period.duration_days
        );
    }
}

fn degrees(sign: u8, deg: u32, minutes: u32) -> f64 {
    f64::from(sign - 1) * 30.0 + f64::from(deg) + f64::from(minutes) / 60.0
}

#[test]
fn patyayini_reproduces_the_published_year() {
    let chart = annual(
        degrees(1, 9, 26),
        [
            degrees(5, 3, 50),
            degrees(2, 9, 40),
            degrees(3, 7, 42),
            degrees(4, 18, 20),
            degrees(6, 9, 38),
            degrees(7, 21, 45),
            degrees(8, 17, 13),
        ],
    );
    let periods = calculate_patyayini(&chart, 365.0);
    assert_eq!(lords(&periods), [Su, Ma, As, Ju, Mo, Sa, Me, Ve]);
    assert_days(
        &periods,
        [
            64.3295, 64.8889, 29.0881, 3.3563, 0.5594, 126.7011, 18.7395, 57.3372,
        ],
    );
    let total: f64 = periods.iter().map(|p| p.duration_days).sum();
    assert!((total - 365.0).abs() < 1e-9);

    assert_eq!(lords(&periods[0].sub_periods), lords(&periods));
    assert_days(
        &periods[0].sub_periods,
        [
            11.3378, 11.4364, 5.1266, 0.5915, 0.0986, 22.3305, 3.3027, 10.1054,
        ],
    );
    assert_eq!(
        lords(&periods[5].sub_periods),
        [Sa, Me, Ve, Su, Ma, As, Ju, Mo]
    );
    assert_days(
        &periods[5].sub_periods,
        [
            43.9813, 6.5050, 19.9032, 22.3305, 22.5246, 10.0973, 1.1651, 0.1942,
        ],
    );

    assert_eq!(periods[0].start_time, birth());
    for pair in periods.windows(2) {
        assert_eq!(pair[0].end_time, pair[1].start_time);
    }
    for md in &periods {
        assert_eq!(md.sub_periods[0].start_time, md.start_time);
        assert_eq!(md.sub_periods.last().unwrap().end_time, md.end_time);
    }
    assert_eq!(periods[7].end_time, birth() + Duration::days(365));
}

#[test]
fn patyayini_orders_by_degree_in_sign() {
    let chart = annual(12.0, [35.0, 87.0, 91.5, 138.0, 172.25, 189.0, 225.0]);
    let periods = calculate_patyayini(&chart, 365.2425);
    assert_eq!(lords(&periods), [Ma, Su, Ve, As, Sa, Me, Ju, Mo]);
    let patyamsha: Vec<f64> = periods.iter().map(|p| p.patyamsha_deg).collect();
    for (actual, expected) in patyamsha
        .iter()
        .zip([1.5, 3.5, 4.0, 3.0, 3.0, 3.0, 4.25, 4.75])
    {
        assert!((actual - expected).abs() < 1e-9, "{patyamsha:?}");
    }
    assert_days(
        &periods,
        [
            20.2912, 47.3463, 54.1100, 40.5825, 40.5825, 40.5825, 57.4919, 64.2556,
        ],
    );
}

#[test]
fn patyayini_ties_follow_the_fixed_order() {
    let chart = annual(10.0, [40.0, 62.0, 110.0, 145.0, 155.0, 209.5, 210.5]);
    let periods = calculate_patyayini(&chart, 365.2425);
    assert_eq!(lords(&periods), [Sa, Mo, Ju, As, Su, Ma, Me, Ve]);
    assert_days(
        &periods,
        [
            6.1906, 18.5717, 37.1433, 61.9055, 0.0, 123.8110, 61.9055, 55.7150,
        ],
    );
}

#[test]
fn patyayini_of_a_chart_at_zero_degrees_is_empty() {
    let chart = annual(0.0, [30.0, 60.0, 90.0, 120.0, 150.0, 180.0, 210.0]);
    assert!(calculate_patyayini(&chart, 365.2425).is_empty());
}

#[test]
fn the_tajika_report_carries_the_patyayini_dasha() {
    let chart = annual(12.0, [35.0, 87.0, 91.5, 138.0, 172.25, 189.0, 225.0]);
    let report = TajikaReport::generate(&chart, 1, 20);
    assert_eq!(report.patyayini_dasha.len(), 8);
    assert_eq!(
        report.patyayini_dasha,
        calculate_patyayini(&chart, 365.2425)
    );
    let savana = TajikaReport::generate_with_year_days(&chart, 1, 20, 360.0);
    let total: f64 = savana.patyayini_dasha.iter().map(|p| p.duration_days).sum();
    assert!((total - 360.0).abs() < 1e-9);
}
