//! Spirit markers checked against sources outside this crate.
//!
//! 太極貴人 follows the verse of 三命通會: 「甲乙生人子午中，丙丁雞兔定亨通。戊己兩干臨四季，
//! 庚辛寅亥祿豐隆。壬癸巳申偏喜美」. 亡神 is the 臨官 branch of the 三合 frame of the anchor
//! branch. Both agree with `cantian-tymext` 0.0.27, used for behaviour comparison only.

use chrono::{TimeZone, Utc};
use eon_core::Gender;
use eon_saju::analysis::shinsal::ShinsalAnalysis;
use eon_saju::analysis::spirit_markers::{PillarPosition, SpiritMarker, SpiritMarkerAnalysis};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::pillars::{FourPillars, SajuInput};

fn ganzi(index: i32) -> GanZi {
    GanZi::from_index(index)
}

fn chart(year: GanZi, month: GanZi, day: GanZi, hour: GanZi) -> FourPillars {
    FourPillars {
        year,
        month,
        day,
        hour: Some(hour),
        birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
        gender: Gender::Male,
        raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
        supplementary_pillars: Default::default(),
    }
}

fn hour_has(p: &FourPillars, marker: SpiritMarker) -> bool {
    SpiritMarkerAnalysis::from_pillars(p)
        .markers
        .iter()
        .any(|m| m.marker == marker && m.position == PillarPosition::Hour)
}

fn branches_where(p: impl Fn(GanZi) -> bool) -> String {
    (0..12)
        .map(ganzi)
        .filter(|g| p(*g))
        .map(|g| g.branch.hanja())
        .collect()
}

#[test]
fn taiji_follows_the_verse_for_every_day_stem() {
    let expected = [
        ("甲", "子午"),
        ("乙", "子午"),
        ("丙", "卯酉"),
        ("丁", "卯酉"),
        ("戊", "丑辰未戌"),
        ("己", "丑辰未戌"),
        ("庚", "寅亥"),
        ("辛", "寅亥"),
        ("壬", "巳申"),
        ("癸", "巳申"),
    ];
    for (index, (stem, branches)) in expected.into_iter().enumerate() {
        let day = ganzi(index as i32);
        assert_eq!(day.stem.hanja(), stem);
        let got = branches_where(|hour| hour_has(&chart(day, day, day, hour), SpiritMarker::Taiji));
        assert_eq!(got, branches, "day stem {stem}");
    }
}

#[test]
fn wangshen_and_jiesha_follow_the_trine_of_the_year_and_day_branch() {
    // Branch index of the anchor, then 劫煞 and 亡神.
    let expected = [
        (0, "巳", "亥"), // 子
        (1, "寅", "申"), // 丑
        (2, "亥", "巳"), // 寅
        (3, "申", "寅"), // 卯
    ];
    for (anchor, jiesha, wangshen) in expected {
        let anchor = ganzi(anchor);
        for (marker, branch) in [
            (SpiritMarker::Jiesha, jiesha),
            (SpiritMarker::Wangshen, wangshen),
        ] {
            let got = branches_where(|hour| hour_has(&chart(anchor, anchor, anchor, hour), marker));
            assert_eq!(got, branch, "anchor {}", anchor.branch.hanja());
        }
    }
}

#[test]
fn a_marker_is_listed_once_for_each_pillar_part() {
    for year in 0..60 {
        for hour in 0..60 {
            let p = chart(ganzi(year), ganzi(2), ganzi(year + 1), ganzi(hour));
            let markers = SpiritMarkerAnalysis::from_pillars(&p).markers;
            for (i, m) in markers.iter().enumerate() {
                assert!(
                    !markers[i + 1..].iter().any(|n| n.marker == m.marker
                        && n.position == m.position
                        && n.is_stem == m.is_stem),
                    "{:?} twice at {:?} ({} {})",
                    m.marker,
                    m.position,
                    p.year.hanja(),
                    ganzi(hour).hanja()
                );
            }
        }
    }
}

#[test]
fn luck_pillars_and_natal_pillars_agree_on_kuigang_and_baihu() {
    let natal = chart(ganzi(0), ganzi(2), ganzi(0), ganzi(0));
    for index in 0..60 {
        let luck = ganzi(index);
        let labels = ShinsalAnalysis::calculate_for_luck(luck, &natal);
        assert_eq!(
            labels.iter().any(|l| l == "KuiGangSal"),
            SpiritMarkerAnalysis::is_kuigang(luck),
            "{}",
            luck.hanja()
        );
        assert_eq!(
            labels.iter().any(|l| l == "BaekHoSal"),
            SpiritMarkerAnalysis::is_baihu(luck),
            "{}",
            luck.hanja()
        );
    }
}
