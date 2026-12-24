//! 天地盤, 四課, 天將, 遁干, 六親, 旺衰 and 神煞.

use eon_liuren::{
    LessonRelation, LiurenChart, LiurenOptions, LowerPosition, Method, NoblemanTable, NoblemanTime,
    Pattern, SeasonalState, SixKin, StarKind,
};
use eon_saju::{EarthlyBranch, Element};

use crate::support::{board, board_at, board_with, branch, branch_str, branches, day, offset_of};

fn heaven_over_zi_to_hai(chart: &LiurenChart) -> String {
    chart.plate.iter().map(|p| p.heaven.hanja()).collect()
}

fn lessons(chart: &LiurenChart) -> String {
    let cells: Vec<String> = chart
        .lessons
        .iter()
        .map(|l| {
            let lower = match l.lower {
                LowerPosition::Stem(s) => s.hanja(),
                LowerPosition::Branch(b) => b.hanja(),
            };
            format!("{}/{lower}", l.upper.hanja())
        })
        .collect();
    cells.join(" ")
}

fn options(table: NoblemanTable, time: NoblemanTime) -> LiurenOptions {
    LiurenOptions {
        nobleman_table: table,
        nobleman_time: time,
        ..LiurenOptions::default()
    }
}

#[test]
fn v1_board_of_geng_chen() {
    let chart = board_at(
        day("庚辰"),
        EarthlyBranch::Si,
        EarthlyBranch::You,
        EarthlyBranch::Si,
        LiurenOptions::default(),
    );
    assert_eq!(heaven_over_zi_to_hai(&chart), "辰巳午未申酉戌亥子丑寅卯");
    assert_eq!(lessons(&chart), "子/庚 辰/子 申/辰 子/申");
    use LessonRelation::{LowerGenerates, UpperControls};
    assert_eq!(
        chart.lessons.map(|l| l.relation),
        [
            LowerGenerates,
            UpperControls,
            LowerGenerates,
            LowerGenerates
        ]
    );
    assert_eq!(chart.method, Method::ZeiKe);
    assert_eq!(chart.pattern, Pattern::YuanShou);
    assert_eq!(chart.nobleman.branch, branch('丑'));
    assert_eq!(chart.nobleman.ground, branch('酉'));
    assert!(!chart.nobleman.night);
    assert!(!chart.nobleman.forward);
    let t = chart.transmissions;
    assert_eq!(
        t.map(|t| t.branch).to_vec(),
        branches("辰申子"),
        "transmissions"
    );
    assert_eq!(t.map(|t| t.general.hanja()), ["玄武", "青龍", "螣蛇"]);
    assert_eq!(
        t.map(|t| t.hidden_stem.map(|s| s.hanja())),
        [Some("庚"), None, Some("丙")]
    );
    assert_eq!(t.map(|t| t.void), [false, true, false]);
    assert_eq!(
        t.map(|t| t.kin),
        [SixKin::Parent, SixKin::Sibling, SixKin::Child]
    );
    assert_eq!(
        t.map(|t| t.state),
        [SeasonalState::Xiang, SeasonalState::Si, SeasonalState::Qiu]
    );
    // 庚 (金) is 死 and 辰 (土) is 相 in a 巳 (火) month.
    assert_eq!(chart.day_stem_state, SeasonalState::Si);
    assert_eq!(chart.day_branch_state, SeasonalState::Xiang);
}

#[test]
fn v2_she_hai_of_gui_chou() {
    let chart = board_at(
        day("癸丑"),
        EarthlyBranch::Wei,
        EarthlyBranch::Hai,
        EarthlyBranch::Yin,
        LiurenOptions::default(),
    );
    assert_eq!(lessons(&chart), "巳/癸 酉/巳 巳/丑 酉/巳");
    assert_eq!(chart.method, Method::SheHai);
    assert_eq!(chart.pattern, Pattern::SheHai);
    assert_eq!(
        chart.transmissions.map(|t| t.branch).to_vec(),
        branches("酉丑巳")
    );
}

#[test]
fn v3_bie_ze_of_bing_chen() {
    let d = day("丙辰");
    let offset = offset_of(d, branch('午'));
    assert_eq!(offset, 1);
    let chart = board(d, offset);
    assert_eq!(lessons(&chart), "午/丙 未/午 巳/辰 午/巳");
    assert_eq!(chart.method, Method::BieZe);
    assert_eq!(
        chart.transmissions.map(|t| t.branch).to_vec(),
        branches("亥午午")
    );
}

#[test]
fn printed_general_placements() {
    for (name, hour, general, noble, forward, expected) in [
        ("戊申", "卯", "辰", "丑", true, "戌玄武 酉太常 午青龍"),
        ("丁丑", "辰", "丑", "亥", true, "子螣蛇 辰青龍 戌天后"),
        ("丙子", "未", "子", "亥", false, "巳天空 戌螣蛇 卯太常"),
        ("丁丑", "子", "申", "酉", true, "巳太常 丑勾陳 酉貴人"),
        ("甲子", "丑", "子", "未", false, "子白虎 亥太常 戌玄武"),
    ] {
        let chart = board_at(
            day(name),
            branch_str(hour),
            branch_str(general),
            EarthlyBranch::Yin,
            LiurenOptions::default(),
        );
        assert_eq!(chart.nobleman.branch, branch_str(noble), "{name}");
        assert_eq!(chart.nobleman.forward, forward, "{name}");
        let got: Vec<String> = chart
            .transmissions
            .iter()
            .map(|t| format!("{}{}", t.branch.hanja(), t.general.hanja()))
            .collect();
        assert_eq!(got.join(" "), expected, "{name}");
    }
}

#[test]
fn full_general_placement() {
    let chart = board_with(
        day("甲子"),
        0,
        options(NoblemanTable::Standard, NoblemanTime::Night),
    );
    assert_eq!(chart.nobleman.branch, branch('未'));
    assert!(chart.nobleman.night);
    assert!(!chart.nobleman.forward);
    let mut by_heaven: Vec<(u8, &str)> = chart
        .plate
        .iter()
        .map(|p| (p.heaven.index(), p.general.hanja()))
        .collect();
    by_heaven.sort_unstable();
    let got: Vec<&str> = by_heaven.into_iter().map(|(_, g)| g).collect();
    assert_eq!(
        got.join(" "),
        "白虎 天空 青龍 勾陳 六合 朱雀 螣蛇 貴人 天后 太陰 玄武 太常"
    );
}

#[test]
fn both_nobleman_tables() {
    // (stem day, standard day/night, jia-yang day/night)
    for (name, standard, jia_yang) in [
        ("甲子", "丑未", "未丑"),
        ("乙丑", "子申", "申子"),
        ("丙寅", "亥酉", "酉亥"),
        ("丁卯", "亥酉", "亥酉"),
        ("戊辰", "丑未", "丑未"),
        ("己巳", "子申", "子申"),
        ("庚午", "丑未", "丑未"),
        ("辛未", "午寅", "寅午"),
        ("壬申", "巳卯", "卯巳"),
        ("癸酉", "巳卯", "巳卯"),
    ] {
        for (table, expected) in [
            (NoblemanTable::Standard, standard),
            (NoblemanTable::JiaYang, jia_yang),
        ] {
            let got: Vec<EarthlyBranch> = [NoblemanTime::Day, NoblemanTime::Night]
                .into_iter()
                .map(|time| {
                    board_with(day(name), 0, options(table, time))
                        .nobleman
                        .branch
                })
                .collect();
            assert_eq!(got, branches(expected), "{name} {table:?}");
        }
    }
}

#[test]
fn day_hours_are_mao_to_shen() {
    for hour in EarthlyBranch::ALL {
        let chart = board_at(
            day("甲子"),
            hour,
            hour,
            EarthlyBranch::Yin,
            LiurenOptions::default(),
        );
        assert_eq!(chart.nobleman.night, !(3..=8).contains(&hour.index()));
    }
}

#[test]
fn hidden_stems_follow_the_ten_day_week() {
    for (name, ground, stem) in [
        ("甲子", "午", Some("庚")),
        ("甲子", "戌", None),
        ("丙辰", "亥", Some("癸")),
        ("丙辰", "午", Some("戊")),
        ("丙辰", "子", None),
        ("癸丑", "未", Some("丁")),
        ("癸丑", "丑", Some("癸")),
        ("癸丑", "寅", None),
    ] {
        // On the 伏吟 board every heaven branch sits on its own ground.
        let chart = board(day(name), 0);
        let position = chart.plate[usize::from(branch_str(ground).index())];
        assert_eq!(
            position.hidden_stem.map(|s| s.hanja()),
            stem,
            "{name} {ground}"
        );
    }
    let chart = board(day("甲子"), 0);
    assert_eq!(chart.void_branches.to_vec(), branches("戌亥"));
}

#[test]
fn seasonal_states() {
    use SeasonalState::{Qiu, Si, Wang, Xiang, Xiu};
    for (month, states) in [
        ("寅", [Wang, Xiang, Si, Qiu, Xiu]),
        ("午", [Xiu, Wang, Xiang, Si, Qiu]),
        ("辰", [Qiu, Xiu, Wang, Xiang, Si]),
    ] {
        let elements = [
            Element::Wood,
            Element::Fire,
            Element::Earth,
            Element::Metal,
            Element::Water,
        ];
        for (element, state) in elements.into_iter().zip(states) {
            assert_eq!(
                SeasonalState::of(element, branch_str(month)),
                state,
                "{month} {element:?}"
            );
        }
    }
}

#[test]
fn spirit_stars() {
    use StarKind::*;
    const ORDER: [StarKind; 21] = [
        RiDe, RiLu, YangRen, YouDu, TianLuo, DiWang, ZhiDe, YiMa, JieSha, HuaGai, XianChi, TianDe,
        YueDe, TianMa, TianXi, YueYan, DingShen, XunShou, XunWei, XunKong, XunKong,
    ];
    for (name, month, expected) in [
        ("甲子", "寅", "寅寅卯丑卯酉巳寅巳辰酉丁丙午戌戌卯子酉戌亥"),
        ("庚辰", "巳", "申申酉子酉卯酉寅巳辰酉辛庚子丑未丑戌未申酉"),
        ("丁亥", "子", "亥午未巳申寅辰巳申未子巳壬寅未子亥申巳午未"),
    ] {
        let chart = board_at(
            day(name),
            EarthlyBranch::Wu,
            EarthlyBranch::Wu,
            branch_str(month),
            LiurenOptions::default(),
        );
        let kinds: Vec<StarKind> = chart.stars.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, ORDER, "{name}");
        let values: String = chart.stars.iter().map(|s| s.value.hanja()).collect();
        assert_eq!(values, expected, "{name}");
    }
}
