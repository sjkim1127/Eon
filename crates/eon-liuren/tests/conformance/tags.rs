//! 課體 tags.

use eon_liuren::{LiurenOptions, NoblemanTime, Tag};
use eon_saju::EarthlyBranch;

use crate::support::{board, board_at, branch_str, day, sixty_days, transmissions};

/// Occurrences on the 720 day boards (day nobleman, 寅 month, so 天馬 is 午 and 游子 rests
/// on 丁神 alone). 天網 depends on the hour and is tested apart.
#[test]
fn tag_counts() {
    use Tag::*;
    let expected = [
        (YuanTai, 124),
        (JiaSe, 35),
        (YanShang, 18),
        (QuZhi, 41),
        (CongGe, 31),
        (RunXia, 28),
        (JinLianRu, 50),
        (TuiLianRu, 54),
        (ShunJianZhuan, 59),
        (NiJianZhuan, 56),
        (LiuYang, 60),
        (LiuYin, 94),
        (WuLu, 5),
        (JueSi, 7),
        (ZhanGuan, 59),
        (BiKou, 16),
        (XuanGai, 8),
        (ZhuoLun, 16),
        (ZhuYin, 26),
        (YouZi, 6),
        (SanJiao, 24),
        (LiDe, 120),
        (SanQi, 183),
        (LiuYi, 181),
        (HuiHuan, 133),
        (WeiBoBuXiu, 3),
        (WuYi, 54),
    ];
    let boards: Vec<_> = sixty_days()
        .flat_map(|d| (0..12).map(move |o| board(d, o)))
        .collect();
    for (tag, count) in expected {
        let got = boards.iter().filter(|c| c.tags.contains(&tag)).count();
        assert_eq!(got, count, "{}", tag.hanja());
    }
}

#[test]
fn classical_boards_carry_their_tag() {
    for (name, hour, general, month, night, result, tags) in [
        ("甲子", "卯", "子", "寅", false, "午卯子", "軒蓋 六儀"),
        ("丙子", "未", "子", "寅", false, "巳戌卯", "鑄印 六儀 回環"),
        ("辛丑", "辰", "亥", "寅", false, "卯戌巳", "斫輪"),
        (
            "甲寅",
            "亥",
            "未",
            "寅",
            true,
            "戌午寅",
            "炎上 六陽 斬關 六儀",
        ),
        ("甲申", "卯", "子", "寅", false, "巳寅亥", "元胎 閉口 回環"),
        ("己巳", "寅", "酉", "寅", true, "酉辰亥", "無祿"),
        ("庚辰", "辰", "亥", "寅", false, "午丑申", "絕嗣 三奇"),
        ("甲寅", "寅", "巳", "寅", true, "申亥寅", "元胎"),
        ("戊子", "午", "酉", "寅", false, "卯午酉", "三交"),
        ("乙巳", "午", "酉", "辰", false, "未戌丑", "稼穡 游子 勵德"),
        ("丁未", "丑", "辰", "寅", true, "亥戌戌", "帷薄不修"),
    ] {
        let mut options = LiurenOptions::default();
        if night {
            options.nobleman_time = NoblemanTime::Night;
        }
        let chart = board_at(
            day(name),
            branch_str(hour),
            branch_str(general),
            branch_str(month),
            options,
        );
        assert_eq!(transmissions(&chart), result, "{name}");
        let got: Vec<&str> = chart.tags.iter().map(|t| t.hanja()).collect();
        for tag in tags.split(' ') {
            assert!(got.contains(&tag), "{name} {hour}: {tag} not in {got:?}");
        }
    }
}

#[test]
fn negative_cases() {
    let chart = board(day("甲子"), 0);
    assert_eq!(transmissions(&chart), "寅巳申");
    assert_eq!(chart.tags, [Tag::YuanTai]);

    let chart = board(day("丙寅"), 4);
    assert_eq!(transmissions(&chart), "酉丑巳");
    assert_eq!(chart.tags, [Tag::CongGe, Tag::SanQi]);
}

#[test]
fn tian_wang_needs_hour_and_first_transmission_against_the_day() {
    for d in sixty_days() {
        for offset in 0..12 {
            for hour in EarthlyBranch::ALL {
                let general = EarthlyBranch::from_index(i32::from(hour.index()) + offset);
                let chart = board_at(d, hour, general, EarthlyBranch::Yin, Default::default());
                let first = chart.transmissions[0].branch;
                let expected = hour.element().controls() == d.stem.element()
                    && first.element().controls() == d.stem.element();
                assert_eq!(chart.tags.contains(&Tag::TianWang), expected);
            }
        }
    }
}
