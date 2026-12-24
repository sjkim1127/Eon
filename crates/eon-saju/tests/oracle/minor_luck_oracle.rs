//! 胎息 and 小運 vectors. `lunar-python` 1.5.0 and `tyme4py` 1.5.3 (both MIT) were run on these
//! local civil times in the UTC+8 frame and agree. Year labels follow Eon's rule: age 1 is the
//! solar-term year of birth, so a birth before 立春 2000 is in 1999.

use chrono::{TimeZone, Utc};
use eon_core::Gender;
use eon_saju::analysis::major_luck::LuckDirection;
use eon_saju::analysis::minor_luck::{MinorLuckAnalysis, MinorLuckMethod};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::core::ten_gods::TenGod;

fn ganzi(text: &str) -> GanZi {
    (0..60)
        .map(GanZi::from_index)
        .find(|g| g.hanja() == text)
        .unwrap_or_else(|| panic!("unknown pillar {text}"))
}

fn born(
    (year, month, day, hour, minute): (i32, u32, u32, u32, u32),
    gender: Gender,
) -> FourPillars {
    let input = SajuInput::new_solar(year, month, day, hour, minute)
        .with_timezone_offset(8.0)
        .with_gender(gender);
    FourPillars::calculate(&input).expect("pillars")
}

/// A chart written `year month day hour`, with a birth instant inside the named year.
fn chart(text: &str, gender: Gender) -> FourPillars {
    let p: Vec<GanZi> = text.split_whitespace().map(ganzi).collect();
    FourPillars {
        year: p[0],
        month: p[1],
        day: p[2],
        hour: p.get(3).copied(),
        birth_time: Utc.with_ymd_and_hms(1984, 6, 1, 12, 0, 0).unwrap(),
        gender,
        raw_input: SajuInput::new_solar(1984, 6, 1, 12, 0),
        supplementary_pillars: Default::default(),
    }
}

struct Case {
    birth: (i32, u32, u32, u32, u32),
    gender: Gender,
    pillars: &'static str,
    taixi: &'static str,
    direction: LuckDirection,
    year_of_age_one: i32,
    minor_luck: &'static str,
}

fn cases() -> [Case; 5] {
    use LuckDirection::{Forward, Reverse};
    [
        Case {
            birth: (1990, 5, 15, 10, 30),
            gender: Gender::Male,
            pillars: "庚午 辛巳 庚辰 辛巳",
            taixi: "乙酉",
            direction: Forward,
            year_of_age_one: 1990,
            minor_luck: "壬午 癸未 甲申 乙酉 丙戌 丁亥 戊子 己丑 庚寅 辛卯",
        },
        Case {
            birth: (1977, 11, 20, 4, 15),
            gender: Gender::Female,
            pillars: "丁巳 辛亥 辛巳 庚寅",
            taixi: "丙申",
            direction: Forward,
            year_of_age_one: 1977,
            minor_luck: "辛卯 壬辰 癸巳 甲午 乙未 丙申 丁酉 戊戌 己亥",
        },
        Case {
            birth: (2000, 2, 3, 12, 0),
            gender: Gender::Female,
            pillars: "己卯 丁丑 辛卯 甲午",
            taixi: "丙戌",
            direction: Forward,
            year_of_age_one: 1999,
            minor_luck: "乙未 丙申 丁酉",
        },
        Case {
            birth: (1984, 2, 5, 0, 30),
            gender: Gender::Female,
            pillars: "甲子 丙寅 己巳 甲子",
            taixi: "甲申",
            direction: Reverse,
            year_of_age_one: 1984,
            minor_luck: "癸亥 壬戌 辛酉",
        },
        Case {
            birth: (2003, 7, 30, 16, 45),
            gender: Gender::Male,
            pillars: "癸未 己未 甲辰 壬申",
            taixi: "己酉",
            direction: Reverse,
            year_of_age_one: 2003,
            minor_luck: "辛未 庚午 己巳 戊辰 丁卯 丙寅 乙丑 甲子 癸亥 壬戌 辛酉",
        },
    ]
}

#[test]
fn fetal_breath_matches_the_reference_charts() {
    for case in cases() {
        let p = born(case.birth, case.gender);
        let written = format!(
            "{} {} {} {}",
            p.year.hanja(),
            p.month.hanja(),
            p.day.hanja(),
            p.hour.expect("hour").hanja()
        );
        assert_eq!(written, case.pillars, "pillars of {:?}", case.birth);
        assert_eq!(
            p.supplementary_pillars.taixi,
            ganzi(case.taixi),
            "胎息 of {}",
            case.pillars
        );
    }
}

#[test]
fn minor_luck_from_the_hour_pillar_matches_the_reference_charts() {
    for case in cases() {
        let p = born(case.birth, case.gender);
        let luck = MinorLuckAnalysis::calculate(&p, MinorLuckMethod::HourPillar).expect("luck");
        assert_eq!(luck.method, MinorLuckMethod::HourPillar);
        assert_eq!(luck.direction, case.direction, "{}", case.pillars);
        assert_eq!(luck.cycles.len(), 100);
        for (i, expected) in case.minor_luck.split_whitespace().enumerate() {
            let entry = &luck.cycles[i];
            assert_eq!(entry.age, i as u32 + 1);
            assert_eq!(entry.year, case.year_of_age_one + i as i32);
            assert_eq!(
                entry.ganzi,
                ganzi(expected),
                "age {} of {}",
                entry.age,
                case.pillars
            );
            assert_eq!(
                entry.stem_god,
                TenGod::from_stems(p.day.stem, entry.ganzi.stem)
            );
            assert_eq!(
                entry.branch_god,
                TenGod::from_stem_and_branch(p.day.stem, entry.ganzi.branch)
            );
        }
    }
}

#[test]
fn minor_luck_is_addressed_by_age_and_by_solar_year() {
    let p = born((2000, 2, 3, 12, 0), Gender::Female);
    let luck = MinorLuckAnalysis::calculate(&p, MinorLuckMethod::HourPillar).expect("luck");
    assert_eq!(luck.at_age(1).map(|c| c.year), Some(1999));
    assert_eq!(luck.for_year(2000).map(|c| c.ganzi), Some(ganzi("丙申")));
    assert!(luck.at_age(0).is_none());
    assert!(luck.at_age(101).is_none());
    assert!(luck.for_year(1998).is_none());
}

/// 三命通會 卷二: 「陽命陽年甲子時生堕地即行乙丑二嵗丙寅」.
#[test]
fn published_example_of_a_yang_year_male() {
    let p = chart("甲子 丙寅 甲子 甲子", Gender::Male);
    let luck = MinorLuckAnalysis::calculate(&p, MinorLuckMethod::HourPillar).expect("luck");
    assert_eq!(luck.at_age(1).map(|c| c.ganzi), Some(ganzi("乙丑")));
    assert_eq!(luck.at_age(2).map(|c| c.ganzi), Some(ganzi("丙寅")));
}

/// 三命通會 卷二: 「男起丙寅順行女起壬申逆行」.
#[test]
fn fixed_start_ignores_the_chart() {
    for (gender, direction, first, tenth) in [
        (Gender::Male, LuckDirection::Forward, "丙寅", "乙亥"),
        (Gender::Female, LuckDirection::Reverse, "壬申", "癸亥"),
    ] {
        for text in ["甲子 丙寅 甲子 甲子", "乙丑 戊寅 丙戌 庚寅"] {
            let luck =
                MinorLuckAnalysis::calculate(&chart(text, gender), MinorLuckMethod::FixedStart)
                    .expect("luck");
            assert_eq!(luck.method, MinorLuckMethod::FixedStart);
            assert_eq!(luck.direction, direction);
            assert_eq!(luck.at_age(1).map(|c| c.ganzi), Some(ganzi(first)));
            assert_eq!(luck.at_age(10).map(|c| c.ganzi), Some(ganzi(tenth)));
        }
    }
}

#[test]
fn unknown_birth_time_needs_the_fixed_start() {
    let p = chart("甲子 丙寅 甲子", Gender::Male);
    assert!(MinorLuckAnalysis::calculate(&p, MinorLuckMethod::HourPillar).is_none());
    let luck = MinorLuckAnalysis::calculate(&p, MinorLuckMethod::FixedStart).expect("luck");
    assert_eq!(luck.cycles.len(), 100);
}

#[test]
fn the_hour_pillar_method_is_the_default() {
    assert_eq!(MinorLuckMethod::default(), MinorLuckMethod::HourPillar);
}
