use eon_core::birth::{BirthInfo, Gender};
use eon_saju::core::stem::HeavenlyStem;
use eon_zwds::chart::{build_chart, build_chart_with_options, LeapMonthRule, ZwdsOptions};
use eon_zwds::limits::dou_jun_palace;
use eon_zwds::monthly_daily::{calculate_liuyue, calculate_liuyue_from_doujun};

#[test]
fn default_options_match_build_chart_exactly() {
    let birth = BirthInfo::solar(1990, 5, 15, 10, 30)
        .with_gender(Gender::Male)
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone();

    let a = build_chart(&birth).unwrap();
    let b = build_chart_with_options(&birth, ZwdsOptions::default()).unwrap();
    assert_eq!(a.soul_idx, b.soul_idx);
    assert_eq!(a.body_idx, b.body_idx);
    assert_eq!(a.birth_lunar, b.birth_lunar);
    assert_eq!(a.five_elements, b.five_elements);
}

#[test]
fn late_zi_day_shift_advances_date_only_at_hour_23() {
    let birth_22 = BirthInfo::solar(2024, 5, 10, 22, 30)
        .with_gender(Gender::Female)
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone();
    let opts = ZwdsOptions {
        late_zi_day_shift: true,
        ..ZwdsOptions::default()
    };
    let c22_default = build_chart(&birth_22).unwrap();
    let c22_shift = build_chart_with_options(&birth_22, opts).unwrap();
    assert_eq!(c22_default.birth_lunar.day, c22_shift.birth_lunar.day);

    let birth_23 = BirthInfo::solar(2024, 5, 10, 23, 15)
        .with_gender(Gender::Female)
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone();
    let c23_default = build_chart(&birth_23).unwrap();
    let c23_shift = build_chart_with_options(&birth_23, opts).unwrap();
    assert_eq!(c23_shift.birth_lunar.day, c23_default.birth_lunar.day + 1);
    assert_eq!(
        c23_shift.birth_lunar.time_branch_idx,
        c23_default.birth_lunar.time_branch_idx
    );
}

#[test]
fn leap_month_split_at_day_15_advances_only_days_16_plus() {
    // 2023 had a leap 2nd lunar month: 2023-04-05 is leap 2-15; 2023-04-06 is leap 2-16.
    let split = ZwdsOptions {
        leap_month_rule: LeapMonthRule::SplitAtDay15,
        ..ZwdsOptions::default()
    };

    let day15 = BirthInfo::solar(2023, 4, 5, 12, 0)
        .with_gender(Gender::Male)
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone();
    let c15_keep = build_chart(&day15).unwrap();
    assert!(c15_keep.birth_lunar.is_leap_month);
    assert_eq!(c15_keep.birth_lunar.month, 2);
    assert_eq!(c15_keep.birth_lunar.day, 15);
    let c15_split = build_chart_with_options(&day15, split).unwrap();
    assert_eq!(c15_split.birth_lunar.month, 2);
    assert_eq!(c15_split.soul_idx, c15_keep.soul_idx);

    let day16 = BirthInfo::solar(2023, 4, 6, 12, 0)
        .with_gender(Gender::Male)
        .with_location(eon_core::Location::seoul())
        .with_korea_timezone();
    let c16_keep = build_chart(&day16).unwrap();
    assert!(c16_keep.birth_lunar.is_leap_month);
    assert_eq!(c16_keep.birth_lunar.month, 2);
    assert_eq!(c16_keep.birth_lunar.day, 16);
    let c16_split = build_chart_with_options(&day16, split).unwrap();
    assert_eq!(c16_split.birth_lunar.month, 3);
    assert_eq!(c16_split.soul_idx, (c16_keep.soul_idx + 1) % 12);
}

#[test]
fn liuyue_from_doujun_anchors_month_1_on_doujun_palace() {
    // 午 year (std 6 -> ZWDS 4), born month 4, 巳 hour (std 5) -> Dou Jun = 申 (6).
    let dj = dou_jun_palace(6, 4, 5);
    assert_eq!(dj, 6);

    let annual = calculate_liuyue(4, HeavenlyStem::Bing, 1);
    let from_dj = calculate_liuyue_from_doujun(dj, HeavenlyStem::Bing, 1);
    assert_eq!(annual.palace_idx, 4);
    assert_eq!(from_dj.palace_idx, 6);
    // Month stem follows 五虎遁 (丙 year -> 庚寅) in both schools.
    assert_eq!(annual.stem_hanja, from_dj.stem_hanja);
    assert_eq!(from_dj.stem_hanja, "庚");

    let m3 = calculate_liuyue_from_doujun(dj, HeavenlyStem::Bing, 3);
    assert_eq!(m3.palace_idx, (dj + 2) % 12);
}
