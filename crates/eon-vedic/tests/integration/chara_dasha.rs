//! Chara dasha years, sequence and Scorpio/Aquarius co-lords; the Narayana years, which
//! add the exaltation and debilitation adjustment.

use crate::spec_charts::{birth, chart, CHART_A, CHART_B, CHART_D};
use eon_vedic::analysis::jaimini::JaiminiEngine;
use eon_vedic::core::chart::VedicChart;
use eon_vedic::prediction::rasi_dashas::calculate_narayana_dasha;

/// Chara years Aries..Pisces.
fn chara_years(chart: &VedicChart) -> [u32; 12] {
    let mut years = [0; 12];
    for period in JaiminiEngine::calculate_chara_dasha(chart) {
        years[usize::from(period.rasi - 1)] = period.years;
    }
    years
}

fn chara_sequence(chart: &VedicChart) -> Vec<u8> {
    JaiminiEngine::calculate_chara_dasha(chart)
        .iter()
        .map(|p| p.rasi)
        .collect()
}

fn narayana_years(chart: &VedicChart) -> [u32; 12] {
    let mut years = [u32::MAX; 12];
    for period in calculate_narayana_dasha(chart, birth()) {
        years[usize::from(period.rasi - 1)] = period.duration_years;
    }
    years
}

#[test]
fn chara_years_count_by_the_footedness_of_each_sign() {
    let a = chart("Ar", CHART_A);
    assert_eq!(chara_years(&a), [7, 12, 3, 12, 12, 12, 7, 9, 7, 3, 4, 8]);
    assert_eq!(chara_years(&a).iter().sum::<u32>(), 96);
    assert_eq!(chara_sequence(&a), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);

    let b = chart("Aq", CHART_B);
    assert_eq!(chara_years(&b), [1, 2, 3, 7, 12, 12, 9, 1, 6, 12, 8, 9]);
    assert_eq!(chara_years(&b).iter().sum::<u32>(), 82);
    assert_eq!(chara_sequence(&b), [11, 12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

    let d = chart("Sc", CHART_D);
    assert_eq!(chara_years(&d), [7, 3, 12, 2, 4, 3, 10, 12, 7, 4, 9, 8]);
    assert_eq!(chara_years(&d).iter().sum::<u32>(), 81);
    assert_eq!(chara_sequence(&d), [8, 7, 6, 5, 4, 3, 2, 1, 12, 11, 10, 9]);
}

#[test]
fn taurus_counts_forward_to_venus_in_cancer() {
    assert_eq!(chara_years(&chart("Aq", CHART_B))[1], 2);
}

/// One co-lord in the sign itself: count to the other one.
#[test]
fn a_co_lord_in_its_own_sign_yields_to_the_other() {
    let chart = chart(
        "Ar",
        "Su Ar, Mo Ta, Ma Sc, Me Ge, Ju Cn, Ve Vi, Sa Li, Ra Aq, Ke Le",
    );
    assert_eq!(chara_years(&chart)[7], 9);
}

#[test]
fn an_exalted_co_lord_wins_over_the_more_occupied_sign() {
    let chart = chart(
        "Ar",
        "Su Ge, Mo Ge, Ma Cp, Me Ar, Ju Ta, Ve Cn, Sa Le, Ra Sg, Ke Ge",
    );
    assert_eq!(chara_years(&chart)[7], 2);
}

#[test]
fn both_co_lords_in_the_sign_give_twelve_years() {
    let chart = chart(
        "Ar",
        "Su Ar, Mo Ta, Ma Ge, Me Cn, Ju Le, Ve Vi, Sa Aq, Ra Aq, Ke Li",
    );
    assert_eq!(chara_years(&chart)[10], 12);
}

#[test]
fn co_lords_together_elsewhere_give_the_count_to_that_sign() {
    let chart = chart(
        "Ar",
        "Su Ar, Mo Ta, Ma Ge, Me Cn, Ju Le, Ve Vi, Sa Li, Ra Aq, Ke Ge",
    );
    assert_eq!(chara_years(&chart)[7], 7);
}

/// Equal occupancy and no exaltation: a dual sign beats a movable one.
#[test]
fn equal_occupancy_is_broken_by_modality() {
    let chart = chart(
        "Ar",
        "Su Ta, Mo Cn, Ma Ar, Me Le, Ju Vi, Ve Li, Sa Cp, Ra Sg, Ke Ge",
    );
    assert_eq!(chara_years(&chart)[7], 7);
}

/// Equal occupancy and modality: the larger number of years (Ketu in Leo, 9 over 6).
#[test]
fn equal_modality_is_broken_by_the_larger_count() {
    let chart = chart(
        "Ar",
        "Su Ar, Mo Cn, Ma Ta, Me Ge, Ju Vi, Ve Li, Sa Cp, Ra Aq, Ke Le",
    );
    assert_eq!(chara_years(&chart)[7], 9);
}

#[test]
fn narayana_years_add_exaltation_and_subtract_debilitation() {
    assert_eq!(
        narayana_years(&chart("Ar", CHART_A)),
        [7, 12, 4, 12, 12, 13, 7, 9, 8, 4, 5, 9]
    );
    assert_eq!(
        narayana_years(&chart("Aq", CHART_B)),
        [1, 2, 4, 7, 12, 13, 9, 1, 6, 12, 8, 9]
    );
    assert_eq!(
        narayana_years(&chart("Sc", CHART_D)),
        [7, 3, 12, 3, 5, 3, 10, 12, 8, 4, 10, 9]
    );
}
