//! Monthly luck (Wolwun) alignment, dynamic precedence and transformations.
//!
//! Empirical adversarial test suite verifying:
//! 1. Wolwun GanZi alignment at exact 1-minute before/after solar term entry boundaries.
//! 2. Precedence hierarchy: completed Triple Alliance  or Seasonal Alliance
//!    correctly suppresses lower-priority Branch Clash  and Six Combination  in combined_relations.

use chrono::{Duration, NaiveDate, TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_core::Gender;
use eon_saju::analysis::dynamic_luck::DynamicLuckAnalysis;
use eon_saju::analysis::periodic_luck::MonthlyLuck;
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::FourPillars;
use eon_saju::core::stem::HeavenlyStem;
use eon_saju::SajuInput;

fn make_pillars(
    y_s: HeavenlyStem,
    y_b: EarthlyBranch,
    m_s: HeavenlyStem,
    m_b: EarthlyBranch,
    d_s: HeavenlyStem,
    d_b: EarthlyBranch,
    h_s: HeavenlyStem,
    h_b: EarthlyBranch,
) -> FourPillars {
    let dummy_input = SajuInput::new_solar(1990, 1, 1, 12, 0);
    FourPillars {
        year: GanZi::new(y_s, y_b),
        month: GanZi::new(m_s, m_b),
        day: GanZi::new(d_s, d_b),
        hour: Some(GanZi::new(h_s, h_b)),
        birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
        gender: Gender::Male,
        raw_input: dummy_input,
        supplementary_pillars: Default::default(),
    }
}

// ============================================================================
// 1. Wolwun GanZi Alignment around Solar Term Boundaries
// ============================================================================

#[test]
fn test_wolwun_lichun_boundary_2026() {
    let engine = AstroEngine::new();
    let year_start = NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();

    // Term 0 = LiChun
    let lichun_2026 = engine.find_solar_term_time(year_start, 0).unwrap();
    println!("LiChun 2026 exact time: {}", lichun_2026);

    let dt_before = lichun_2026 - Duration::minutes(1);
    let dt_after = lichun_2026 + Duration::minutes(1);

    let ganzi_before = MonthlyLuck::try_month_ganzi_at(dt_before).unwrap();
    let ganzi_after = MonthlyLuck::try_month_ganzi_at(dt_after).unwrap();

    println!("1 min before LiChun 2026: {}", ganzi_before);
    println!("1 min after LiChun 2026: {}", ganzi_after);

    // Before LiChun 2026: Saju year 2025 (Yi-Si year), Month branch Chou (12th month).
    // Yi year (stem index 1) -> 1st month stem is Wu (4). 12th month stem is (4+11)%10 = 5 (Ji).
    // So expected before: 己丑
    assert_eq!(
        ganzi_before.branch,
        EarthlyBranch::Chou,
        "Before LiChun must be 丑 month"
    );
    assert_eq!(
        ganzi_before.stem,
        HeavenlyStem::Ji,
        "Before LiChun 2026 year 2025 (乙) month stem must be 己"
    );

    // After LiChun 2026: Saju year 2026 (Bing-Wu year), Month branch Yin (1st month).
    // Bing year (stem index 2) -> 1st month stem is Geng (6).
    // So expected after: 庚寅
    assert_eq!(
        ganzi_after.branch,
        EarthlyBranch::Yin,
        "After LiChun must be 寅 month"
    );
    assert_eq!(
        ganzi_after.stem,
        HeavenlyStem::Geng,
        "After LiChun 2026 year 2026 (丙) month stem must be 庚"
    );
}

#[test]
fn test_wolwun_early_january_saju_year() {
    // Stress test: Jan 2, 2026 is BEFORE XiaoHan (term 22, around Jan 5) and BEFORE LiChun (Feb 4).
    // On Jan 2, 2026, the solar term is term 21 (DongZhi).
    // The Saju year MUST be 2025 (Yi-Si year), NOT 2026 (Bing-Wu year).
    let dt_jan2 = NaiveDate::from_ymd_opt(2026, 1, 2)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_utc();

    let ganzi_jan2 = MonthlyLuck::try_month_ganzi_at(dt_jan2).unwrap();
    println!("Jan 2, 2026 Wolwun GanZi: {}", ganzi_jan2);

    // Saju year 2025 (Yi-Si year) -> 11th Saju month (Zi month).
    // Yi year 1st month stem = Wu(4). 11th month stem = (4+10)%10 = 4 (Wu).
    // Expected: 戊子
    assert_eq!(
        ganzi_jan2.branch,
        EarthlyBranch::Zi,
        "Jan 2, 2026 must be 子 month"
    );
    assert_eq!(
        ganzi_jan2.stem,
        HeavenlyStem::Wu,
        "Jan 2, 2026 month stem must be 戊 (year 2025 乙巳), NOT 庚 (year 2026 丙午)"
    );
}

#[test]
fn test_wolwun_jingzhi_boundary_2026() {
    let engine = AstroEngine::new();
    let year_start = NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();

    // Term 2 = JingZhi (major solar term entering Mao month)
    let jingzhi_2026 = engine.find_solar_term_time(year_start, 2).unwrap();
    println!("JingZhi 2026 exact time: {}", jingzhi_2026);

    let dt_before = jingzhi_2026 - Duration::minutes(1);
    let dt_after = jingzhi_2026 + Duration::minutes(1);

    let ganzi_before = MonthlyLuck::try_month_ganzi_at(dt_before).unwrap();
    let ganzi_after = MonthlyLuck::try_month_ganzi_at(dt_after).unwrap();

    println!("1 min before JingZhi 2026: {}", ganzi_before);
    println!("1 min after JingZhi 2026: {}", ganzi_after);

    // 2026 is Bing-Wu year -> 1st month (Yin): Geng-Yin, 2nd month (Mao): Xin-Mao
    assert_eq!(
        ganzi_before.branch,
        EarthlyBranch::Yin,
        "1 min before JingZhi must be 寅"
    );
    assert_eq!(
        ganzi_before.stem,
        HeavenlyStem::Geng,
        "1 min before JingZhi must be 庚"
    );

    assert_eq!(
        ganzi_after.branch,
        EarthlyBranch::Mao,
        "1 min after JingZhi must be 卯"
    );
    assert_eq!(
        ganzi_after.stem,
        HeavenlyStem::Xin,
        "1 min after JingZhi must be 辛"
    );
}

#[test]
fn test_wolwun_yushu_minor_term_boundary_2026() {
    let engine = AstroEngine::new();
    let year_start = NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();

    // Term 1 = YuShu (minor term). Saju month branch should NOT change.
    let yushu_2026 = engine.find_solar_term_time(year_start, 1).unwrap();
    println!("YuShu 2026 exact time: {}", yushu_2026);

    let dt_before = yushu_2026 - Duration::minutes(1);
    let dt_after = yushu_2026 + Duration::minutes(1);

    let ganzi_before = MonthlyLuck::try_month_ganzi_at(dt_before).unwrap();
    let ganzi_after = MonthlyLuck::try_month_ganzi_at(dt_after).unwrap();

    println!("1 min before YuShu 2026: {}", ganzi_before);
    println!("1 min after YuShu 2026: {}", ganzi_after);

    // YuShu is a mid-term, both before and after must remain 庚寅
    assert_eq!(
        ganzi_before, ganzi_after,
        "Minor term YuShu should not change Wolwun GanZi"
    );
    assert_eq!(ganzi_after.branch, EarthlyBranch::Yin);
}

// ============================================================================
// 2. Precedence Hierarchy in Combined Relations (Dynamic Luck)
// ============================================================================

#[test]
fn test_triple_alliance_suppresses_clash_and_six_combination() {
    // Natal: Year 申, Month 子, Day 辰 (Completes 申子辰 Water Triple Alliance)
    // Major Luck: 午 (creates 子-午 clash with 子)
    // Yearly Luck: 酉 (creates 辰-酉 Six Combination with 辰)
    let pillars = make_pillars(
        HeavenlyStem::Jia,
        EarthlyBranch::Shen,
        HeavenlyStem::Bing,
        EarthlyBranch::Zi,
        HeavenlyStem::Wu,
        EarthlyBranch::Chen,
        HeavenlyStem::Geng,
        EarthlyBranch::Yin,
    );

    let major = Some(GanZi::new(HeavenlyStem::Ren, EarthlyBranch::Wu)); // 子-午 clash
    let yearly = Some(GanZi::new(HeavenlyStem::Gui, EarthlyBranch::You)); // 辰-酉 six combination

    let analysis = DynamicLuckAnalysis::analyze(&pillars, major, yearly, None, None, None);

    println!(
        "Combined Triple Combinations: {:?}",
        analysis.combined_relations.triple_combinations
    );
    println!(
        "Combined Branch Clashes: {:?}",
        analysis.combined_relations.branch_clashes
    );
    println!(
        "Combined Six Combinations: {:?}",
        analysis.combined_relations.six_combinations
    );

    // 1. Triple Alliance 申-子-辰 must be present
    assert!(!analysis.combined_relations.triple_combinations.is_empty());

    // 2. 子-午 Branch Clash must be suppressed because 子 is part of 申-子-辰
    let has_zi_wu_clash = analysis
        .combined_relations
        .branch_clashes
        .iter()
        .any(|(clash, _, _)| {
            let (b1, b2) = clash.branches();
            (b1 == EarthlyBranch::Zi && b2 == EarthlyBranch::Wu)
                || (b1 == EarthlyBranch::Wu && b2 == EarthlyBranch::Zi)
        });
    assert!(
        !has_zi_wu_clash,
        "子-午 clash must be suppressed by 申-子-辰 Triple Alliance"
    );

    // 3. 辰-酉 Six Combination must be suppressed because 辰 is part of 申-子-辰
    let has_chen_you_six =
        analysis
            .combined_relations
            .six_combinations
            .iter()
            .any(|(six, _, _)| {
                let (b1, b2) = six.branches();
                (b1 == EarthlyBranch::Chen && b2 == EarthlyBranch::You)
                    || (b1 == EarthlyBranch::You && b2 == EarthlyBranch::Chen)
            });
    assert!(
        !has_chen_you_six,
        "辰-酉 Six Combination must be suppressed by 申-子-辰 Triple Alliance"
    );
}

#[test]
fn test_seasonal_alliance_suppresses_clash_and_six_combination() {
    // Natal: Year 寅, Month 卯, Day 辰 (Completes 寅卯辰 Wood Seasonal Alliance)
    // Major Luck: 酉 (creates 卯-酉 clash with 卯, 辰-酉 Six Combination with 辰)
    let pillars = make_pillars(
        HeavenlyStem::Jia,
        EarthlyBranch::Yin,
        HeavenlyStem::Yi,
        EarthlyBranch::Mao,
        HeavenlyStem::Bing,
        EarthlyBranch::Chen,
        HeavenlyStem::Ding,
        EarthlyBranch::Si,
    );

    let major = Some(GanZi::new(HeavenlyStem::Xin, EarthlyBranch::You));

    let analysis = DynamicLuckAnalysis::analyze(&pillars, major, None, None, None, None);

    println!(
        "Seasonal Combinations: {:?}",
        analysis.combined_relations.seasonal_combinations
    );
    println!(
        "Branch Clashes: {:?}",
        analysis.combined_relations.branch_clashes
    );
    println!(
        "Six Combinations: {:?}",
        analysis.combined_relations.six_combinations
    );

    assert!(!analysis.combined_relations.seasonal_combinations.is_empty());

    // 卯-酉 clash must be suppressed
    let has_mao_you_clash =
        analysis
            .combined_relations
            .branch_clashes
            .iter()
            .any(|(clash, _, _)| {
                let (b1, b2) = clash.branches();
                (b1 == EarthlyBranch::Mao && b2 == EarthlyBranch::You)
                    || (b1 == EarthlyBranch::You && b2 == EarthlyBranch::Mao)
            });
    assert!(
        !has_mao_you_clash,
        "卯-酉 clash must be suppressed by 寅卯辰 Seasonal Alliance"
    );

    // 辰-酉 Six Combination must be suppressed
    let has_chen_you_six =
        analysis
            .combined_relations
            .six_combinations
            .iter()
            .any(|(six, _, _)| {
                let (b1, b2) = six.branches();
                (b1 == EarthlyBranch::Chen && b2 == EarthlyBranch::You)
                    || (b1 == EarthlyBranch::You && b2 == EarthlyBranch::Chen)
            });
    assert!(
        !has_chen_you_six,
        "辰-酉 Six Combination must be suppressed by 寅卯辰 Seasonal Alliance"
    );
}

#[test]
fn test_natal_only_triple_alliance_no_gaego_events() {
    // Natal pillars with 申-子-辰 Triple Alliance
    let pillars = make_pillars(
        HeavenlyStem::Jia,
        EarthlyBranch::Shen,
        HeavenlyStem::Bing,
        EarthlyBranch::Zi,
        HeavenlyStem::Wu,
        EarthlyBranch::Chen,
        HeavenlyStem::Geng,
        EarthlyBranch::Yin,
    );

    // Static analysis with NO luck pillars
    let analysis_static = DynamicLuckAnalysis::analyze(&pillars, None, None, None, None, None);

    assert!(
        analysis_static.gaego_events.is_empty(),
        "Static natal-only triple alliance MUST NOT emit GaeGo events during luck-free analysis"
    );
}
