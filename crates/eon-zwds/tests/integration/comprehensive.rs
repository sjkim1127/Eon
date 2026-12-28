use eon_core::birth::{BirthInfo, Gender};
use eon_saju::core::stem::HeavenlyStem;
use eon_zwds::{
    build_chart, collisions_zihua::*, monthly_daily::*, transformations::get_sihua_stars,
    types::ZwdsStar,
};

fn get_test_birth_info() -> BirthInfo {
    BirthInfo::solar(1990, 5, 15, 10, 30)
        .with_gender(Gender::Male)
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone()
}

#[test]
fn test_zwds_chart_build_and_advanced_analysis() {
    let birth = get_test_birth_info();
    let chart = build_chart(&birth).unwrap();

    assert_eq!(chart.palaces.len(), 12);
    assert!(!chart.destiny_patterns.is_empty());

    // Test ZiHua detection
    let zihua_list = detect_zi_hua(&chart.palaces);
    println!("Detected {} Zihua entries", zihua_list.len());

    // Test Borrowed Stars detection
    let borrowed_list = detect_borrowed_stars(&chart.palaces);
    println!("Detected {} Borrowed Stars entries", borrowed_list.len());

    // Test Triple Sihua Collision detection
    let collisions = detect_triple_sihua_collisions(&chart.palaces, chart.daxian.first(), None);
    println!("Detected {} Triple Sihua Collisions", collisions.len());
}

#[test]
fn test_monthly_and_daily_luck_calculation() {
    let annual_palace_idx = 2; // Example: Tiger Palace
    let annual_stem = HeavenlyStem::Bing;

    let liuyue = calculate_liuyue(annual_palace_idx, annual_stem, 6); // 6th Lunar Month
    assert_eq!(liuyue.month, 6);
    assert_eq!(liuyue.palace_idx, (annual_palace_idx + 5) % 12);
    assert_eq!(liuyue.si_hua, get_sihua_stars(HeavenlyStem::Yi)); // Bing year -> 1st month Geng -> 6th month Yi

    let liuri = calculate_liuri(liuyue.palace_idx, 15, HeavenlyStem::Wu); // 15th Lunar Day with Wu stem
    assert_eq!(liuri.day, 15);
    assert_eq!(liuri.palace_idx, (liuyue.palace_idx + 14) % 12);
    assert_eq!(liuri.si_hua, get_sihua_stars(HeavenlyStem::Wu));

    // Verify date-based Liu Ri derivation
    let date = chrono::NaiveDate::from_ymd_opt(2024, 5, 20).unwrap();
    let liuri_date = calculate_liuri_from_solar_date(liuyue.palace_idx, 15, date);
    assert_eq!(liuri_date.day, 15);
}

#[test]
fn year_branch_stars_sit_in_their_classical_palaces() {
    // 庚午 year, 命宮 子, 身宮 戌.
    let chart = build_chart(&get_test_birth_info()).unwrap();
    let expected = [
        (ZwdsStar::HongLuan, "酉"),
        (ZwdsStar::TianXi, "卯"),
        (ZwdsStar::LongChi, "戌"),
        (ZwdsStar::FengGe, "辰"),
        (ZwdsStar::TianKu, "子"),
        (ZwdsStar::TianXu, "子"),
        (ZwdsStar::TianCai, "午"),
        (ZwdsStar::TianShou, "辰"),
    ];
    let actual = expected.map(|(star, _)| {
        let palace = chart
            .palaces
            .iter()
            .find(|palace| palace.stars.iter().any(|placed| placed.star == star))
            .expect("star is placed");
        (star, palace.earthly_branch.as_str())
    });
    assert_eq!(actual, expected);
}

#[path = "../vectors/horoscope.rs"]
mod horoscope;
#[path = "../vectors/patterns.rs"]
mod patterns;
#[path = "../vectors/stars.rs"]
mod stars;
#[path = "../vectors/support.rs"]
mod support;
