//! Sign dashas: Sthira with the Brahma graha, Drig, Sudasa and the rasi antardashas.

use crate::spec_charts::{birth, chart, chart_at, sign, CHART_A, CHART_B, CHART_D, SIGNS};
use chrono::Duration;
use eon_vedic::analysis::jaimini::JaiminiEngine;
use eon_vedic::core::config::VedicYearType;
use eon_vedic::core::planets::VedicPlanet;
use eon_vedic::prediction::rasi_dashas::{
    brahma_graha, calculate_drig_dasha, calculate_sthira_dasha, calculate_sudasa, stronger_sign,
    DrigYears, RasiDashaPeriod,
};

const YEAR: VedicYearType = VedicYearType::Gregorian;

fn signs(names: &str) -> Vec<u8> {
    names.split(',').map(|n| sign(n.trim())).collect()
}

fn rasis(periods: &[RasiDashaPeriod]) -> Vec<u8> {
    periods.iter().map(|p| p.rasi).collect()
}

fn years(periods: &[RasiDashaPeriod]) -> Vec<u32> {
    periods.iter().map(|p| p.duration_years).collect()
}

fn sub_rasis(period: &RasiDashaPeriod) -> Vec<u8> {
    period.sub_periods.iter().map(|p| p.rasi).collect()
}

fn assert_timeline(periods: &[RasiDashaPeriod]) {
    assert_eq!(periods[0].start_time, birth());
    for pair in periods.windows(2) {
        assert_eq!(pair[0].end_time, pair[1].start_time);
    }
    for md in periods {
        assert!(!md.sub_periods.is_empty());
        assert_eq!(md.sub_periods[0].start_time, md.start_time);
        assert_eq!(md.sub_periods.last().unwrap().end_time, md.end_time);
        for pair in md.sub_periods.windows(2) {
            assert_eq!(pair[0].end_time, pair[1].start_time);
        }
        if md.balance_years.is_none() {
            assert_eq!(md.sub_periods.len(), 12);
            let twelfth = (md.end_time - md.start_time) / 12;
            for sub in &md.sub_periods {
                let drift = (sub.end_time - sub.start_time) - twelfth;
                assert!(drift.num_seconds().abs() <= 1);
            }
        }
    }
}

#[test]
fn stronger_sign_counts_grahas_then_exaltation_then_modality() {
    let a = chart("Ar", CHART_A);
    assert_eq!(stronger_sign(&a, sign("Ar"), sign("Li")), sign("Li"));
    // One graha each, none exalted, both fixed: the lord further in its sign (Venus).
    assert_eq!(stronger_sign(&a, sign("Ta"), sign("Sc")), sign("Ta"));
    let d = chart("Sc", CHART_D);
    // Two grahas each; Taurus holds two exalted ones.
    assert_eq!(stronger_sign(&d, sign("Sc"), sign("Ta")), sign("Ta"));
}

#[test]
fn sthira_dasha_starts_from_the_brahma_graha() {
    let a = calculate_sthira_dasha(&chart("Ar", CHART_A), birth(), YEAR, None);
    assert_eq!(a.brahma, Some(VedicPlanet::Venus));
    assert!(a.brahma_qualified);
    assert_eq!(a.seed_rasi, sign("Ta"));
    assert_eq!(
        rasis(&a.periods),
        signs("Ta,Ar,Pi,Aq,Cp,Sg,Sc,Li,Vi,Le,Cn,Ge")
    );
    assert_eq!(years(&a.periods), [8, 7, 9, 8, 7, 9, 8, 7, 9, 8, 7, 9]);
    assert_eq!(years(&a.periods).iter().sum::<u32>(), 96);
    assert_timeline(&a.periods);
    // Antardashas of the Taurus period start from Taurus and run backward in sixes.
    assert_eq!(
        sub_rasis(&a.periods[0]),
        signs("Ta,Sg,Cn,Aq,Vi,Ar,Sc,Ge,Cp,Le,Pi,Li")
    );

    let b = calculate_sthira_dasha(&chart("Aq", CHART_B), birth(), YEAR, None);
    assert_eq!(b.brahma, Some(VedicPlanet::Sun));
    assert!(b.brahma_qualified);
    assert_eq!(
        rasis(&b.periods),
        signs("Le,Vi,Li,Sc,Sg,Cp,Aq,Pi,Ar,Ta,Ge,Cn")
    );
    assert_eq!(years(&b.periods), [8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 7]);

    let d = calculate_sthira_dasha(&chart("Sc", CHART_D), birth(), YEAR, None);
    assert_eq!(d.brahma, Some(VedicPlanet::Venus));
    assert!(!d.brahma_qualified);
    assert_eq!(rasis(&d.periods), rasis(&b.periods));
    assert_eq!(
        brahma_graha(&chart("Sc", CHART_D)),
        (VedicPlanet::Venus, false)
    );
}

#[test]
fn a_brahma_sign_override_replaces_the_seed() {
    let dasha = calculate_sthira_dasha(&chart("Ar", CHART_A), birth(), YEAR, Some(3));
    assert_eq!(dasha.seed_rasi, 3);
    assert_eq!(dasha.brahma, Some(VedicPlanet::Venus));
    assert_eq!(
        rasis(&dasha.periods),
        [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1, 2]
    );
}

/// The full table of Drig sequences, one row per lagna.
const DRIG: [&str; 12] = [
    "Sg,Pi,Ge,Vi,Cp,Sc,Le,Ta,Aq,Ar,Cn,Li",
    "Cp,Sc,Le,Ta,Aq,Ar,Cn,Li,Pi,Sg,Vi,Ge",
    "Aq,Ar,Cn,Li,Pi,Sg,Vi,Ge,Ar,Aq,Sc,Le",
    "Pi,Sg,Vi,Ge,Ar,Aq,Sc,Le,Ta,Cn,Li,Cp",
    "Ar,Aq,Sc,Le,Ta,Cn,Li,Cp,Ge,Vi,Sg,Pi",
    "Ta,Cn,Li,Cp,Ge,Vi,Sg,Pi,Cn,Ta,Aq,Sc",
    "Ge,Vi,Sg,Pi,Cn,Ta,Aq,Sc,Le,Li,Cp,Ar",
    "Cn,Ta,Aq,Sc,Le,Li,Cp,Ar,Vi,Ge,Pi,Sg",
    "Le,Li,Cp,Ar,Vi,Ge,Pi,Sg,Li,Le,Ta,Aq",
    "Vi,Ge,Pi,Sg,Li,Le,Ta,Aq,Sc,Cp,Ar,Cn",
    "Li,Le,Ta,Aq,Sc,Cp,Ar,Cn,Sg,Pi,Ge,Vi",
    "Sc,Cp,Ar,Cn,Sg,Pi,Ge,Vi,Cp,Sc,Le,Ta",
];

#[test]
fn drig_sequences_reproduce_the_table_for_every_lagna() {
    for (lagna, row) in SIGNS.iter().zip(DRIG) {
        let chart = chart(lagna, CHART_A);
        let periods = calculate_drig_dasha(&chart, birth(), YEAR, DrigYears::Sthira);
        assert_eq!(rasis(&periods), signs(row), "lagna {lagna}");
        assert_eq!(years(&periods).iter().sum::<u32>(), 96, "lagna {lagna}");
        assert_timeline(&periods);
    }
}

#[test]
fn drig_years_default_to_sthira_with_chara_as_an_option() {
    let chart = chart("Ar", CHART_A);
    let sthira = calculate_drig_dasha(&chart, birth(), YEAR, DrigYears::default());
    assert_eq!(years(&sthira), [9, 9, 9, 9, 7, 8, 8, 8, 8, 7, 7, 7]);

    let chara = calculate_drig_dasha(&chart, birth(), YEAR, DrigYears::Chara);
    let by_sign = JaiminiEngine::calculate_chara_dasha(&chart);
    for period in &chara {
        let expected = by_sign.iter().find(|p| p.rasi == period.rasi).unwrap();
        assert_eq!(period.duration_years, expected.years, "{}", period.rasi);
    }
}

fn dms(degrees: u32, minutes: u32, seconds: u32) -> f64 {
    f64::from(degrees) + f64::from(minutes) / 60.0 + f64::from(seconds) / 3600.0
}

/// The published Sudasa example: ascendant 164°28'17", Moon 328°34'05".
fn sudasa_example() -> eon_vedic::core::chart::VedicChart {
    let mid = |name: &str| f64::from(sign(name) - 1) * 30.0 + 15.0;
    chart_at(
        dms(164, 28, 17),
        [
            mid("Pi"),
            dms(328, 34, 5),
            mid("Ar"),
            mid("Ar"),
            mid("Li"),
            mid("Ar"),
            mid("Ar"),
            mid("Aq"),
            mid("Le"),
        ],
        true,
    )
}

#[test]
fn sudasa_reproduces_the_published_example() {
    let dasha = calculate_sudasa(&sudasa_example(), birth(), YEAR);
    assert!(
        (dasha.sree_lagna_deg - 35.808889).abs() < 1e-5,
        "{}",
        dasha.sree_lagna_deg
    );
    assert_eq!(
        rasis(&dasha.periods),
        signs("Ta,Aq,Sc,Le,Ar,Cp,Li,Cn,Pi,Sg,Vi,Ge")
    );
    assert_eq!(
        years(&dasha.periods),
        [11, 9, 5, 5, 12, 8, 6, 5, 5, 10, 5, 10]
    );
    assert_eq!(years(&dasha.periods).iter().sum::<u32>(), 91);
    let balance = dasha.periods[0]
        .balance_years
        .expect("partial first period");
    assert!((balance - 8.870074).abs() < 1e-5, "{balance}");
    assert!(dasha.periods[1..].iter().all(|p| p.balance_years.is_none()));
    assert_timeline(&dasha.periods);

    // Antardashas: forward from Aries (Saturn there), reversed from Leo (Ketu there).
    assert_eq!(
        sub_rasis(&dasha.periods[4]),
        signs("Ar,Cn,Li,Cp,Ta,Le,Sc,Aq,Ge,Vi,Sg,Pi")
    );
    assert_eq!(
        sub_rasis(&dasha.periods[3]),
        signs("Le,Ta,Aq,Sc,Cn,Ar,Cp,Li,Ge,Pi,Sg,Vi")
    );

    // The first period is clipped: birth falls in its third antardasha (Scorpio).
    let first = &dasha.periods[0];
    assert_eq!(sub_rasis(first), signs("Sc,Le,Ar,Cp,Li,Cn,Pi,Sg,Vi,Ge"));
    let left = first.sub_periods[0].end_time - first.start_time;
    let expected = Duration::seconds((0.620074 * 365.2425 * 86_400.0) as i64);
    assert!((left - expected).num_minutes().abs() < 10, "{left}");
}
