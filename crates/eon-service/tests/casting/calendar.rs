//! Date-time casting at Seoul; calendar values cross-checked with `lunar_python` and `sxtwl`.

use eon_service::dto::{AnalysisInput, CastMethod, CastingAnalysisInput};
use eon_service::facade::analyze_casting;

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> AnalysisInput {
    AnalysisInput::new(y, m, d, h, min, "Asia/Seoul", 37.5665, 126.978)
}

struct Vector {
    id: &'static str,
    at: AnalysisInput,
    night_rat: bool,
    lunar: (i32, u32, u32, bool),
    month_day_void: [&'static str; 3],
    numbers: [u8; 4],
    sums: (u64, u64),
    result: (u8, u8, u8, u8),
    ti_yong: (&'static str, &'static str),
}

#[test]
fn date_time_casting() {
    let vector =
        |id, at, night_rat, lunar, month_day_void, numbers, sums, result, ti_yong| Vector {
            id,
            at,
            night_rat,
            lunar,
            month_day_void,
            numbers,
            sums,
            result,
            ti_yong,
        };
    #[rustfmt::skip]
    let vectors = [
        vector("T1", at(2024, 3, 15, 10, 0), false, (2024, 2, 6, false), ["卯", "戊寅", "申酉"], [5, 2, 6, 6], (13, 19), (37, 1, 53, 64), ("巽", "離")),
        vector("T2", at(2023, 4, 10, 14, 30), false, (2023, 2, 20, true), ["辰", "戊戌", "辰巳"], [4, 2, 20, 8], (26, 34), (58, 4, 60, 37), ("兌", "兌")),
        vector("T3", at(2024, 6, 20, 23, 45), false, (2024, 5, 16, false), ["午", "丙辰", "子丑"], [5, 5, 16, 1], (26, 27), (49, 3, 17, 44), ("兌", "離")),
        vector("T3n", at(2024, 6, 20, 23, 45), true, (2024, 5, 15, false), ["午", "乙卯", "子丑"], [5, 5, 15, 1], (25, 26), (10, 2, 25, 37), ("乾", "兌")),
        vector("T4", at(2025, 1, 15, 10, 0), false, (2024, 12, 16, false), ["丑", "甲申", "午未"], [5, 12, 16, 6], (33, 39), (33, 3, 12, 44), ("乾", "艮")),
        vector("T5", at(2026, 8, 20, 16, 20), false, (2026, 7, 8, false), ["申", "丙寅", "戌亥"], [7, 7, 8, 9], (22, 31), (39, 1, 63, 64), ("坎", "艮")),
        vector("T6", at(2024, 2, 7, 12, 0), false, (2023, 12, 28, false), ["寅", "辛丑", "辰巳"], [4, 12, 28, 7], (44, 51), (55, 3, 51, 28), ("震", "離")),
    ];

    for v in vectors {
        // The same hour, day and lunar date with true solar time on or off.
        for true_solar_time in [true, false] {
            let id = v.id;
            let out = analyze_casting(
                CastingAnalysisInput::new(CastMethod::Time)
                    .with_at(v.at.clone())
                    .with_night_rat_hour(v.night_rat)
                    .with_true_solar_time(true_solar_time)
                    .with_liuyao(true),
            )
            .unwrap_or_else(|e| panic!("{id}: {e}"));
            let calendar = out.calendar.expect("calendar");
            let lunar = calendar.lunar.expect("lunar date");
            assert_eq!(
                (lunar.year, lunar.month, lunar.day, lunar.is_leap_month),
                v.lunar,
                "{id}"
            );
            let voids: String = calendar
                .void_branches
                .expect("void")
                .iter()
                .map(|b| b.hanja())
                .collect();
            assert_eq!(
                [
                    calendar.month_branch.expect("month").hanja(),
                    &calendar.day.expect("day").hanja(),
                    &voids
                ],
                v.month_day_void,
                "{id}"
            );
            let [y, m, d, h] = v.numbers;
            assert_eq!(lunar.year_branch.index() + 1, y, "{id}");
            assert_eq!(lunar.month, u32::from(m), "{id}");
            assert_eq!(lunar.day, u32::from(d), "{id}");
            assert_eq!(calendar.hour_branch.expect("hour").index() + 1, h, "{id}");

            let meihua = out.meihua.expect("meihua");
            assert_eq!((meihua.upper_sum, meihua.lower_sum), v.sums, "{id}");
            assert_eq!(
                (
                    out.primary.number,
                    meihua.moving_line,
                    out.changed.expect("changed").number,
                    meihua.mutual.king_wen()
                ),
                v.result,
                "{id}"
            );
            assert_eq!((meihua.ti.name(), meihua.yong.name()), v.ti_yong, "{id}");
            assert_eq!(out.method, "time");
            assert_eq!(out.liuyao.expect("liuyao").primary.king_wen(), v.result.0);
            assert!(out.meta.is_some());
        }
    }
}

#[test]
fn the_corrected_time_is_shown() {
    // 09:10 KST in Seoul is 08:38 true solar time: 辰, not 巳.
    let hour = |true_solar_time| {
        let out = analyze_casting(
            CastingAnalysisInput::new(CastMethod::Sound(3))
                .with_at(at(2024, 3, 15, 9, 10))
                .with_true_solar_time(true_solar_time),
        )
        .expect("cast");
        (
            out.meta.expect("meta").corrected_time,
            out.calendar.expect("calendar").hour_branch.expect("hour"),
        )
    };
    let (corrected, branch) = hour(true);
    assert_eq!(
        (corrected.as_str(), branch.hanja()),
        ("2024-03-15 08:38", "辰")
    );
    let (corrected, branch) = hour(false);
    assert_eq!(
        (corrected.as_str(), branch.hanja()),
        ("2024-03-15 09:10", "巳")
    );
}

#[test]
fn daylight_saving_time_is_removed_from_civil_time() {
    let input = AnalysisInput::new(2024, 7, 1, 13, 30, "America/New_York", 40.7128, -74.006);
    let out = analyze_casting(
        CastingAnalysisInput::new(CastMethod::Sound(3))
            .with_at(input)
            .with_true_solar_time(false),
    )
    .expect("cast");
    assert_eq!(out.meta.expect("meta").corrected_time, "2024-07-01 12:30");
}
