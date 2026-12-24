//! The eight conditional nakshatra dashas: birth lord and balance, antardashas, timeline
//! invariants and applicability.

use crate::spec_charts::{birth, chart_at};
use chrono::Duration;
use eon_vedic::core::config::VedicYearType;
use eon_vedic::core::planets::VedicPlanet::{
    self, Jupiter as Ju, Ketu as Ke, Mars as Ma, Mercury as Me, Moon as Mo, Rahu as Ra,
    Saturn as Sa, Sun as Su, Venus as Ve,
};
use eon_vedic::dasha::DashaPeriod;
use eon_vedic::prediction::conditional::ConditionalDashaSystem as System;

const MOONS: [f64; 5] = [0.0, 88.36187870759836, 200.5, 278.0, 359.0];
const GREGORIAN_DAYS: f64 = 365.2425;

fn timeline(system: System, moon: f64, levels: u8) -> Vec<DashaPeriod> {
    system.calculate(moon, birth(), levels, VedicYearType::Gregorian)
}

/// (lord, full years, balance in years) for each Moon longitude in `MOONS`.
type Balances = [(VedicPlanet, f64, f64); 5];

fn balance_vectors() -> [(System, Balances); 8] {
    [
        (
            System::Shodashottari,
            [
                (Ke, 15.0, 15.0),
                (Ju, 13.0, 4.847168260),
                (Su, 11.0, 10.5875),
                (Mo, 16.0, 2.4),
                (Sa, 14.0, 1.05),
            ],
        ),
        (
            System::Dwadashottari,
            [
                (Ke, 11.0, 11.0),
                (Ra, 15.0, 5.592886454),
                (Me, 13.0, 12.5125),
                (Sa, 19.0, 2.85),
                (Su, 7.0, 0.525),
            ],
        ),
        (
            System::Panchottari,
            [
                (Ve, 16.0, 16.0),
                (Ma, 15.0, 5.592886454),
                (Mo, 17.0, 16.3625),
                (Ve, 16.0, 2.4),
                (Ma, 15.0, 1.125),
            ],
        ),
        (
            System::Shatabdika,
            [
                (Mo, 5.0, 5.0),
                (Su, 5.0, 1.864295485),
                (Ve, 10.0, 9.625),
                (Su, 5.0, 0.75),
                (Su, 5.0, 0.375),
            ],
        ),
        (
            System::Chaturashiti,
            [
                (Sa, 12.0, 12.0),
                (Ve, 12.0, 4.474309163),
                (Mo, 12.0, 11.55),
                (Sa, 12.0, 1.8),
                (Ve, 12.0, 0.9),
            ],
        ),
        (
            System::Dwisaptati,
            [
                (Mo, 9.0, 9.0),
                (Ra, 9.0, 3.355731872),
                (Su, 9.0, 8.6625),
                (Ma, 9.0, 1.35),
                (Su, 9.0, 0.675),
            ],
        ),
        (
            System::ShatTrimsha,
            [
                (Ve, 7.0, 7.0),
                (Me, 5.0, 1.864295485),
                (Sa, 6.0, 5.775),
                (Ju, 3.0, 0.45),
                (Sa, 6.0, 0.45),
            ],
        ),
        (
            System::Shashtihayani,
            [
                (Ju, 10.0, 10.0),
                (Su, 10.0, 0.932147742),
                (Me, 6.0, 3.925),
                (Sa, 6.0, 5.368421053),
                (Ra, 6.0, 0.1125),
            ],
        ),
    ]
}

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-6
}

#[test]
fn birth_lord_and_balance_match_the_vectors() {
    for (system, expected) in balance_vectors() {
        // The full period of the first lord comes round again after one cycle.
        let cycle = match system {
            System::Shodashottari
            | System::Dwadashottari
            | System::ShatTrimsha
            | System::Shashtihayani
            | System::Dwisaptati => 8,
            _ => 7,
        };
        for (moon, (lord, years, balance)) in MOONS.iter().zip(expected) {
            let periods = timeline(system, *moon, 1);
            let first = &periods[0];
            assert_eq!(first.planet, lord, "{system:?} {moon}");
            assert!(
                close(first.duration_years, balance),
                "{system:?} {moon}: balance {} instead of {balance}",
                first.duration_years
            );
            assert_eq!(periods[cycle].planet, lord, "{system:?} {moon}");
            assert!(close(periods[cycle].duration_years, years), "{system:?}");
        }
    }
}

#[test]
fn shashtihayani_covers_the_28_nakshatra_vectors() {
    for (moon, lord, balance) in [
        (266.0, Ve, 1.575),
        (278.0, Sa, 5.368421053),
        (283.0, Sa, 3.660714286),
    ] {
        let first = &timeline(System::Shashtihayani, moon, 1)[0];
        assert_eq!(first.planet, lord, "{moon}");
        assert!(
            close(first.duration_years, balance),
            "{}",
            first.duration_years
        );
    }
}

/// A Moon exactly on a cusp belongs to the nakshatra that starts there.
#[test]
fn a_moon_on_a_cusp_starts_a_full_period() {
    let nakshatra_start = |n: u8| f64::from(n - 1) * (360.0 / 27.0);
    for (system, seed, lord, years) in [
        (System::Shodashottari, 8, Su, 11.0),
        (System::Dwadashottari, 27, Su, 7.0),
        (System::Panchottari, 17, Su, 12.0),
        (System::Shatabdika, 27, Su, 5.0),
        (System::Chaturashiti, 15, Su, 12.0),
        (System::Dwisaptati, 19, Su, 9.0),
        (System::ShatTrimsha, 22, Mo, 1.0),
    ] {
        let first = &timeline(system, nakshatra_start(seed), 1)[0];
        assert_eq!(first.planet, lord, "{system:?}");
        assert!(
            close(first.duration_years, years),
            "{system:?}: {}",
            first.duration_years
        );
    }
    // Abhijit starts at 276°40': Venus (Uttarashadha) just below, Saturn from the cusp.
    let abhijit = 276.0 + 40.0 / 60.0;
    let on = &timeline(System::Shashtihayani, abhijit, 1)[0];
    assert_eq!(on.planet, Sa);
    assert!(close(on.duration_years, 6.0), "{}", on.duration_years);
    // (A balance under one second would leave no period at all, so step further back.)
    let below = &timeline(System::Shashtihayani, abhijit - 1e-6, 1)[0];
    assert_eq!(below.planet, Ve);
}

#[test]
fn the_birth_antardashas_are_clipped_from_the_full_mahadasha() {
    let periods = timeline(System::Shodashottari, 88.36187870759836, 2);
    let first = &periods[0];
    let lords: Vec<_> = first.sub_periods.iter().map(|p| p.planet).collect();
    assert_eq!(lords, [Me, Ve, Su, Ma]);
    for (sub, expected) in
        first
            .sub_periods
            .iter()
            .zip([0.252340675, 2.017241379, 1.232758621, 1.344827586])
    {
        assert!(
            close(sub.duration_years, expected),
            "{}",
            sub.duration_years
        );
        assert_eq!(sub.level, 2);
    }
    assert_eq!(first.sub_periods[0].start_date, birth());

    // The first full mahadasha is Saturn; its antardashas start with Saturn.
    let second = &periods[1];
    assert_eq!(second.planet, Sa);
    assert_eq!(second.sub_periods.len(), 8);
    assert_eq!(second.sub_periods[0].planet, Sa);
    assert!(close(
        second.sub_periods[0].duration_years,
        14.0 * 14.0 / 116.0
    ));
}

fn assert_contiguous(periods: &[DashaPeriod], parent: &DashaPeriod) {
    assert!(!periods.is_empty());
    assert_eq!(periods[0].start_date, parent.start_date);
    assert_eq!(periods.last().unwrap().end_date, parent.end_date);
    for pair in periods.windows(2) {
        assert_eq!(pair[0].end_date, pair[1].start_date);
    }
    let sum: f64 = periods.iter().map(|p| p.duration_years).sum();
    let tolerance = periods.len() as f64 / (GREGORIAN_DAYS * 86_400.0);
    assert!(
        (sum - parent.duration_years).abs() <= tolerance,
        "{sum} != {}",
        parent.duration_years
    );
}

#[test]
fn timelines_are_contiguous_and_reach_120_years() {
    let limit = birth() + Duration::seconds((120.0 * GREGORIAN_DAYS * 86_400.0) as i64);
    for system in System::ALL {
        for moon in MOONS {
            let periods = timeline(system, moon, 3);
            assert_eq!(periods[0].start_date, birth());
            for pair in periods.windows(2) {
                assert_eq!(pair[0].end_date, pair[1].start_date);
            }
            let (last, before) = periods.split_last().unwrap();
            assert!(last.end_date >= limit, "{system:?} {moon}");
            assert!(before.iter().all(|p| p.end_date < limit), "{system:?}");
            for md in &periods {
                assert_eq!(md.level, 1);
                assert_contiguous(&md.sub_periods, md);
                for ad in &md.sub_periods {
                    assert_contiguous(&ad.sub_periods, ad);
                    assert!(ad.sub_periods.iter().all(|p| p.sub_periods.is_empty()));
                }
            }
        }
    }
}

#[test]
fn year_type_and_level_are_honoured() {
    let gregorian = timeline(System::Chaturashiti, 0.0, 1);
    let savana = System::Chaturashiti.calculate(0.0, birth(), 1, VedicYearType::Savana);
    assert!(savana[0].end_date < gregorian[0].end_date);
    assert!(gregorian.iter().all(|p| p.sub_periods.is_empty()));
}

#[test]
fn totals_and_ids_are_those_of_the_systems() {
    let expected = [
        ("shodashottari", 116),
        ("dwadashottari", 112),
        ("panchottari", 105),
        ("shatabdika", 100),
        ("chaturashiti", 84),
        ("dwisaptati", 72),
        ("shashtihayani", 60),
        ("shattrimsha", 36),
    ];
    for (system, (id, total)) in System::ALL.iter().zip(expected) {
        assert_eq!(system.id(), id);
        assert_eq!(system.total_years(), total);
    }
}

fn applicable(ascendant: f64, grahas: [(usize, f64); 5], is_day_birth: bool) -> Vec<&'static str> {
    // Grahas that no condition of these vectors reads stay at 0 degrees.
    let mut longitudes = [0.0; 9];
    for (index, longitude) in grahas {
        longitudes[index] = longitude;
    }
    let chart = chart_at(ascendant, longitudes, is_day_birth);
    System::ALL
        .iter()
        .filter(|s| s.applies(&chart))
        .map(|s| s.id())
        .collect()
}

#[test]
fn applicability_matches_the_vectors() {
    // Indices: 0 Sun, 1 Moon, 2 Mars, 5 Venus, 6 Saturn (3 Mercury is unused padding).
    let ap1 = [(0, 95.0), (1, 329.0), (2, 10.0), (6, 200.0), (3, 0.0)];
    assert_eq!(
        applicable(91.0, ap1, true),
        [
            "shodashottari",
            "panchottari",
            "shatabdika",
            "chaturashiti",
            "shashtihayani"
        ]
    );
    assert_eq!(
        applicable(91.0, ap1, false),
        [
            "shodashottari",
            "panchottari",
            "shatabdika",
            "chaturashiti",
            "shashtihayani",
            "shattrimsha"
        ]
    );
    let ap3 = [(0, 150.0), (1, 204.0), (2, 100.0), (5, 70.0), (6, 250.0)];
    assert_eq!(
        applicable(46.0, ap3, true),
        [
            "shodashottari",
            "dwadashottari",
            "shatabdika",
            "shattrimsha"
        ]
    );
    let ap4 = [(0, 10.0), (1, 270.0), (5, 40.0), (6, 190.0), (3, 0.0)];
    assert_eq!(
        applicable(125.0, ap4, false),
        ["dwadashottari", "chaturashiti"]
    );
    let ap5 = [(0, 40.0), (1, 170.0), (2, 100.0), (5, 8.0), (6, 100.0)];
    assert_eq!(
        applicable(5.0, ap5, true),
        [
            "shodashottari",
            "dwadashottari",
            "dwisaptati",
            "shattrimsha"
        ]
    );
}
