//! Input validation, determinism and serialization.

use eon_liuren::{cast, CastInput, General, LiurenChart, LiurenOptions, SheHaiRule};
use eon_saju::{EarthlyBranch, GanZi, HeavenlyStem};

use crate::support::{board, day, sixty_days};

#[test]
fn only_pairs_of_the_sixty_cycle_are_accepted() {
    let mut accepted = 0;
    for stem in HeavenlyStem::ALL {
        for branch in EarthlyBranch::ALL {
            let zi = EarthlyBranch::Zi;
            accepted += usize::from(CastInput::new(GanZi::new(stem, branch), zi, zi, zi).is_some());
        }
    }
    assert_eq!(accepted, 60);
    assert!(sixty_days().all(|d| {
        let zi = EarthlyBranch::Zi;
        CastInput::new(d, zi, zi, zi).is_some()
    }));
}

#[test]
fn deserializing_a_cast_input_validates_the_day() {
    let zi = EarthlyBranch::Zi;
    let input = CastInput::new(day("甲子"), zi, zi, zi)
        .unwrap()
        .with_options(LiurenOptions {
            she_hai: SheHaiRule::MengZhongJi,
            ..LiurenOptions::default()
        });
    let mut value = serde_json::to_value(input).unwrap();
    assert_eq!(
        serde_json::from_value::<CastInput>(value.clone()).unwrap(),
        input
    );
    value["day"]["branch"] = serde_json::json!("Chou");
    assert!(serde_json::from_value::<CastInput>(value).is_err());
}

#[test]
fn casting_is_deterministic_and_charts_round_trip() {
    let first = serde_json::to_string(&board(day("壬辰"), 0)).unwrap();
    let second = serde_json::to_string(&board(day("壬辰"), 0)).unwrap();
    assert_eq!(first, second);
    let chart: LiurenChart = serde_json::from_str(&first).unwrap();
    assert_eq!(chart, board(day("壬辰"), 0));
    assert_eq!(
        cast(&CastInput::new(chart.day, chart.hour, chart.month_general, chart.month,).unwrap()),
        chart
    );
    assert!(first.contains("\"monthGeneral\""));
}

#[test]
fn generals_have_their_home_pair_and_element() {
    let got: Vec<String> = General::ALL
        .iter()
        .map(|g| {
            let home = g.home();
            format!(
                "{}{}{}{}",
                g.hanja(),
                home.stem.hanja(),
                home.branch.hanja(),
                g.element().hanja()
            )
        })
        .collect();
    assert_eq!(
        got.join(" "),
        "貴人己丑土 螣蛇丁巳火 朱雀丙午火 六合乙卯木 勾陳戊辰土 青龍甲寅木 \
         天空戊戌土 白虎庚申金 太常己未土 玄武癸亥水 太陰辛酉金 天后壬子水"
    );
}
