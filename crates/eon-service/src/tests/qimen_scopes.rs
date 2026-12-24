//! QiMen DunJia test vectors through the service: 置閏 (C), day plates (D), year plates (Y),
//! month plates (M) and the centre palace (A6).

use crate::dto::*;
use crate::facade;
use crate::ServiceError;
use eon_qimen::analysis::question::QimenQuestion;
use eon_qimen::core::{Door, JuState, QimenPan, Star};

fn input(date: (i32, u32, u32), time: (u32, u32)) -> QimenAnalysisInput {
    let base = AnalysisInput::new(
        date.0,
        date.1,
        date.2,
        time.0,
        time.1,
        "Asia/Shanghai",
        31.2,
        120.0,
    );
    QimenAnalysisInput::new(base, true)
}

fn pan(input: QimenAnalysisInput) -> QimenPan {
    facade::analyze_qimen(input).expect("qimen").report.pan
}

fn noon(date: (i32, u32, u32), scope: PlateScope) -> QimenPan {
    pan(input(date, (12, 0)).with_scope(scope))
}

/// (solar term index, yuan, leap, Yin Dun, ju)
type Ju = (u8, u8, bool, bool, u8);

fn ju_of(pan: &QimenPan) -> Ju {
    let detail = pan.ju_detail.as_ref().expect("ju detail");
    (
        detail.solar_term_index,
        detail.yuan,
        detail.leap,
        pan.is_yin_ju,
        pan.ju_number,
    )
}

fn zhirun(input: QimenAnalysisInput) -> (Ju, i32) {
    let pan = pan(input.with_ju_method(JuMethod::ZhiRun));
    assert_eq!(pan.ju_method, JuMethod::ZhiRun);
    let detail = pan.ju_detail.as_ref().unwrap();
    let lead = detail.lead_days.unwrap();
    let state = match lead.signum() {
        1 => JuState::ChaoShen,
        -1 => JuState::JieQi,
        _ => JuState::ZhengShou,
    };
    assert_eq!(detail.state, Some(state));
    (ju_of(&pan), lead)
}

#[test]
fn c_zhirun_and_chaibu_with_true_solar_terms() {
    const T: bool = true;
    const F: bool = false;
    // (date, time, day pillar, 置閏, lead, 拆補)
    #[allow(clippy::type_complexity)]
    let cases: [((i32, u32, u32), (u32, u32), &str, Ju, i32, Ju); 17] = [
        (
            (1717, 12, 16),
            (12, 0),
            "甲子",
            (21, 0, F, F, 1),
            6,
            (20, 0, F, T, 4),
        ),
        (
            (1718, 5, 30),
            (12, 0),
            "己酉",
            (8, 0, F, F, 6),
            7,
            (7, 0, F, F, 5),
        ),
        (
            (1718, 6, 14),
            (12, 0),
            "甲子",
            (8, 0, T, F, 6),
            -8,
            (8, 0, F, F, 6),
        ),
        (
            (1718, 6, 24),
            (12, 0),
            "甲戌",
            (8, 2, T, F, 9),
            -8,
            (9, 2, F, T, 6),
        ),
        (
            (1718, 6, 29),
            (12, 0),
            "己卯",
            (9, 0, F, T, 9),
            -7,
            (9, 0, F, T, 9),
        ),
        (
            (1719, 8, 8),
            (12, 0),
            "甲子",
            (12, 0, F, T, 2),
            0,
            (11, 0, F, T, 7),
        ),
        (
            (1719, 8, 24),
            (12, 0),
            "庚辰",
            (13, 0, F, T, 1),
            1,
            (13, 0, F, T, 1),
        ),
        (
            (2015, 12, 15),
            (12, 0),
            "乙丑",
            (20, 0, T, T, 4),
            -7,
            (20, 0, F, T, 4),
        ),
        (
            (2015, 12, 23),
            (12, 0),
            "癸酉",
            (20, 1, T, T, 7),
            -7,
            (21, 1, F, F, 7),
        ),
        (
            (2024, 12, 21),
            (20, 0),
            "己未",
            (20, 2, T, T, 1),
            -4,
            (21, 2, F, F, 4),
        ),
        (
            (2025, 12, 21),
            (12, 0),
            "甲子",
            (21, 0, F, F, 1),
            1,
            (20, 0, F, T, 4),
        ),
        (
            (2026, 1, 5),
            (12, 0),
            "己卯",
            (22, 0, F, F, 2),
            0,
            (21, 0, F, F, 1),
        ),
        (
            (2026, 6, 19),
            (12, 0),
            "甲子",
            (9, 0, F, T, 9),
            2,
            (8, 0, F, F, 6),
        ),
        (
            (2026, 12, 16),
            (12, 0),
            "甲子",
            (21, 0, F, F, 1),
            6,
            (20, 0, F, T, 4),
        ),
        (
            (2026, 12, 23),
            (12, 0),
            "辛未",
            (21, 1, F, F, 7),
            6,
            (21, 1, F, F, 7),
        ),
        (
            (1841, 6, 15),
            (12, 0),
            "庚戌",
            (8, 0, T, F, 6),
            -8,
            (8, 0, F, F, 6),
        ),
        (
            (1841, 6, 30),
            (12, 0),
            "乙丑",
            (9, 0, F, T, 9),
            -7,
            (9, 0, F, T, 9),
        ),
    ];
    for (date, time, day, expected, lead, chaibu) in cases {
        let plain = pan(input(date, time));
        assert_eq!(plain.day_pillar.hanja(), day, "{date:?}");
        assert_eq!(plain.ju_method, JuMethod::ChaiBu);
        assert_eq!(ju_of(&plain), chaibu, "拆補 {date:?}");
        assert_eq!(zhirun(input(date, time)), (expected, lead), "置閏 {date:?}");
    }
}

#[test]
fn c_the_day_boundary_follows_the_day_pillar() {
    let night_rat = |date, time| {
        let mut input = input(date, time);
        input.use_night_rat_hour = true;
        zhirun(input)
    };
    // 冬至 2025 falls at 23:03 and 夏至 1841 at 23:33.
    assert_eq!(
        night_rat((2025, 12, 21), (12, 0)),
        ((21, 0, false, false, 1), 0)
    );
    assert_eq!(night_rat((2024, 12, 21), (20, 0)).1, -5);
    assert_eq!(
        night_rat((1841, 6, 15), (12, 0)),
        ((9, 0, false, true, 9), 7)
    );
    assert_eq!(
        night_rat((1841, 6, 30), (12, 0)),
        ((10, 0, false, true, 8), 8)
    );
}

#[test]
fn d_day_plates_and_their_boundaries() {
    for (date, yin, ju) in [
        ((2026, 12, 23), false, 1),
        ((2026, 6, 21), true, 9),
        ((2020, 6, 1), false, 4),
        ((2019, 11, 22), true, 6),
        ((2019, 11, 23), false, 1),
        ((2020, 7, 19), false, 4),
        ((2020, 7, 20), true, 9),
        ((2025, 12, 21), false, 1),
        ((2026, 2, 19), false, 7),
        ((2026, 12, 15), true, 6),
        ((2026, 12, 16), false, 1),
    ] {
        let pan = noon(date, PlateScope::Day);
        assert_eq!((pan.is_yin_ju, pan.ju_number), (yin, ju), "{date:?}");
        assert_eq!(pan.scope, PlateScope::Day);
        assert_eq!(pan.lead_pillar(), pan.day_pillar);
        assert_eq!(pan.ju_method, JuMethod::ChaiBu);
    }
    for (date, lead, leap) in [
        ((2026, 12, 23), 6, false),
        ((2026, 6, 21), 2, false),
        ((2020, 6, 1), 29, true),
    ] {
        let pan = noon(date, PlateScope::Day);
        let detail = pan.ju_detail.unwrap();
        assert_eq!(detail.lead_days, Some(lead), "{date:?}");
        assert_eq!(detail.leap, leap, "{date:?}");
        assert_eq!(detail.fu_tou.hanja(), "甲子");
    }
}

fn palace_of_star(pan: &QimenPan, star: Star) -> u8 {
    pan.palaces
        .iter()
        .find(|p| p.star == Some(star) || p.lodged_star == Some(star))
        .unwrap()
        .palace
        .as_u8()
}

fn palace_of_door(pan: &QimenPan, door: Door) -> u8 {
    pan.palaces
        .iter()
        .find(|p| p.door == Some(door))
        .unwrap()
        .palace
        .as_u8()
}

fn assert_chief_and_envoy(pan: &QimenPan, star: (Star, u8), door: (Door, u8)) {
    assert_eq!(pan.value_chief_star, Some(star.0));
    assert_eq!(pan.value_envoy_door, Some(door.0));
    assert_eq!(palace_of_star(pan, star.0), star.1);
    assert_eq!(palace_of_door(pan, door.0), door.1);
}

#[test]
fn y_year_plates() {
    for (date, year, ju, star, door) in [
        ((1564, 6, 15), "甲子", 4, (Star::Fu, 4), (Door::Du, 4)),
        ((1594, 6, 15), "甲午", 4, (Star::Peng, 1), (Door::Xiu, 1)),
        ((1864, 6, 15), "甲子", 1, (Star::Peng, 1), (Door::Xiu, 1)),
        ((1865, 6, 15), "乙丑", 1, (Star::Peng, 2), (Door::Xiu, 9)),
        ((2026, 6, 15), "丙午", 7, (Star::Chong, 9), (Door::Shang, 1)),
    ] {
        let pan = noon(date, PlateScope::Year);
        assert_eq!(pan.year_pillar.hanja(), year, "{date:?}");
        assert_eq!((pan.is_yin_ju, pan.ju_number), (true, ju), "{date:?}");
        assert!(pan.ju_detail.is_none());
        assert_eq!(pan.lead_pillar(), pan.year_pillar);
        assert_chief_and_envoy(&pan, star, door);
    }
    // The year changes at 立春 (1984-02-04 23:18), and so does the yuan.
    for (date, year, ju) in [((1984, 2, 3), "癸亥", 4), ((1984, 2, 6), "甲子", 7)] {
        let pan = noon(date, PlateScope::Year);
        assert_eq!(pan.year_pillar.hanja(), year);
        assert_eq!(pan.ju_number, ju, "{date:?}");
    }
}

#[test]
fn m_month_plates() {
    for (date, year, month, ju) in [
        ((2019, 2, 10), "己亥", "丙寅", 1),
        ((2026, 12, 23), "丙午", "庚子", 4),
        ((1984, 3, 10), "甲子", "丁卯", 7),
    ] {
        let pan = noon(date, PlateScope::Month);
        assert_eq!(pan.year_pillar.hanja(), year, "{date:?}");
        assert_eq!(pan.month_pillar.hanja(), month, "{date:?}");
        assert_eq!((pan.is_yin_ju, pan.ju_number), (true, ju), "{date:?}");
        assert!(pan.ju_detail.is_none());
        assert_eq!(pan.lead_pillar(), pan.month_pillar);
    }
    let pan = noon((1984, 3, 10), PlateScope::Month);
    assert_chief_and_envoy(&pan, (Star::Zhu, 1), (Door::Jing2, 4));
}

#[test]
fn a6_and_s5_centre_stem_through_the_service() {
    let a6 = pan(input((2026, 6, 4), (12, 0)));
    let pillars = [
        a6.year_pillar,
        a6.month_pillar,
        a6.day_pillar,
        a6.hour_pillar,
    ]
    .map(|p| p.hanja());
    assert_eq!(pillars, ["丙午", "癸巳", "己酉", "庚午"]);
    assert_eq!(ju_of(&a6), (7, 0, false, false, 5));
    assert_eq!(a6.ju_detail.as_ref().unwrap().fu_tou.hanja(), "己酉");
    let seven = &a6.palaces[6];
    assert_eq!(seven.heaven_stem.unwrap().hanja(), "丁");
    assert_eq!(seven.lodged_heaven_stem.unwrap().hanja(), "戊");
    assert_eq!(seven.star, Some(Star::Rui));
    assert_eq!(seven.lodged_star, Some(Star::Qin));
    assert_eq!(a6.palaces[4].heaven_stem, None);
    assert_eq!(a6.palaces[4].star, None);
    assert_eq!(a6.palaces[1].door, Some(Door::Si));

    let s5 = pan(input((2026, 12, 23), (12, 0)));
    assert_eq!(s5.hour_pillar.hanja(), "甲午");
    assert_eq!((s5.is_yin_ju, s5.ju_number), (false, 7));
}

#[test]
fn zhirun_and_questions_are_hour_plate_only() {
    for scope in [PlateScope::Day, PlateScope::Month, PlateScope::Year] {
        let base = input((2026, 12, 23), (12, 0)).with_scope(scope);
        assert!(matches!(
            facade::analyze_qimen(base.clone().with_ju_method(JuMethod::ZhiRun)),
            Err(ServiceError::InvalidInput(_))
        ));
        assert!(matches!(
            facade::analyze_qimen_question(base, QimenQuestion::Wealth),
            Err(ServiceError::InvalidInput(_))
        ));
    }
}

#[test]
fn request_carries_scope_method_and_hidden_stems() {
    let request: QimenAnalysisRequest = serde_json::from_value(serde_json::json!({
        "year": 2026, "month": 12, "day": 23, "hour": 12, "minute": 0,
        "isLunar": false, "isLeapMonth": false,
        "lat": 31.2, "lon": 120.0, "timezone": "Asia/Shanghai",
        "isMale": true,
        "juMethod": "zhiRun",
        "hiddenStemMethod": "doorHome"
    }))
    .unwrap();
    let input = QimenAnalysisInput::try_from(request).unwrap();
    assert_eq!(input.scope, PlateScope::Hour);
    assert_eq!(input.ju_method, JuMethod::ZhiRun);
    assert_eq!(input.hidden_stem_method, HiddenStemMethod::DoorHome);
    let plate = pan(input);
    assert_eq!(plate.hidden_stem_method, HiddenStemMethod::DoorHome);
    assert_eq!(plate.palaces[4].hidden_stem, None);
}

#[test]
fn the_zhirun_day_is_the_day_pillar_when_the_zone_offset_has_seconds() {
    // Before 1854 Asia/Kolkata is local mean time, +05:53:28: seconds that would round down.
    for day in 1..=5 {
        for hour_minute in [(22, 59), (23, 0), (23, 1)] {
            for lon in [88.0, 88.3667, 88.5] {
                let mut input = input((1850, 3, day), hour_minute);
                input.base.timezone = "Asia/Kolkata".to_string();
                input.base.lon = lon;
                let pan = pan(input.with_ju_method(JuMethod::ZhiRun));
                let index = pan.day_pillar.index();
                assert_eq!(
                    pan.ju_detail.unwrap().fu_tou.index(),
                    index - index % 5,
                    "1850-03-0{day} {hour_minute:?} lon {lon}"
                );
            }
        }
    }
}
