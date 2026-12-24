//! Boards printed in 《六壬大全》.

use eon_liuren::{LiurenOptions, NoblemanTime, SheHaiRule};
use eon_saju::EarthlyBranch;

use crate::support::{board_at, board_with, branch_str, day, offset_of, transmissions};

const BOARDS: &str = include_str!("data/classical.txt");

fn general_short(general: eon_liuren::General) -> char {
    const SHORT: [char; 12] = [
        '貴', '蛇', '朱', '合', '勾', '龍', '空', '虎', '常', '玄', '陰', '后',
    ];
    let index = eon_liuren::General::ALL
        .iter()
        .position(|&g| g == general)
        .expect("general");
    SHORT[index]
}

#[test]
fn classical_boards() {
    let mut overridden = 0;
    for line in BOARDS.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let [name, top, offset, hour, general, noble, expected, generals, method, pattern, ..] =
            f[..]
        else {
            panic!("short row: {line}");
        };
        let offset: i32 = offset.parse().expect("offset");
        let hour = if hour == "-" {
            EarthlyBranch::Wu
        } else {
            branch_str(hour)
        };
        let month_general = EarthlyBranch::from_index(i32::from(hour.index()) + offset);
        if general != "-" {
            assert_eq!(month_general, branch_str(general), "{line}");
        }
        let day_hour = (3..=8).contains(&hour.index());
        let mut options = LiurenOptions::default();
        // The default follows the hour; only boards that disagree need the override.
        if (noble == "day" && !day_hour) || (noble == "night" && day_hour) {
            options.nobleman_time = NoblemanTime::Day;
            overridden += 1;
            assert_eq!(noble, "day", "{line}");
        }
        let chart = board_at(day(name), hour, month_general, EarthlyBranch::Yin, options);
        assert_eq!(chart.lessons[0].upper, branch_str(top), "{line}");
        assert_eq!(transmissions(&chart), expected, "{line}");
        assert_eq!(chart.method.hanja(), method, "{line}");
        let (pattern, blocked) = match pattern.strip_suffix("+杜傳") {
            Some(p) => (p, true),
            None => (pattern, false),
        };
        assert_eq!(chart.pattern.hanja(), pattern, "{line}");
        if blocked {
            assert!(chart.blocked_transmission, "{line}");
        }
        if generals != "-" {
            let got: String = chart
                .transmissions
                .iter()
                .map(|t| general_short(t.general))
                .collect();
            assert_eq!(got, generals, "{line}");
        }
    }
    assert_eq!(BOARDS.lines().count(), 75);
    assert_eq!(overridden, 4);
}

#[test]
fn two_classical_boards_follow_the_meng_zhong_ji_rule() {
    for (name, top, alternative, default) in [
        ("庚辰", "午", "午辰寅", "寅子戌"),
        ("乙卯", "寅", "丑亥酉", "亥酉未"),
    ] {
        let d = day(name);
        let offset = offset_of(d, branch_str(top));
        let options = LiurenOptions {
            she_hai: SheHaiRule::MengZhongJi,
            ..LiurenOptions::default()
        };
        assert_eq!(transmissions(&board_with(d, offset, options)), alternative);
        assert_eq!(
            transmissions(&board_with(d, offset, LiurenOptions::default())),
            default
        );
    }
}
