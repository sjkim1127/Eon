use super::strength::{ElementPhase, QimenStrength, StarPhase};
use crate::builder::pan::build_qimen_pan;
use crate::core::elements::{Door, Palace, Star};
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::element::Element;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem;
use eon_saju::TwelveStage;

/// 煙波釣叟歌: 天蓬 (water) is 相 in months 10-11, 旺 in 1-2, 休 in 4-5.
#[test]
fn star_phases_follow_the_song_for_tian_peng() {
    let phase = |branch| StarPhase::of(Star::Peng.element(), branch);
    use EarthlyBranch as B;
    for (branches, expected) in [
        ([B::Hai, B::Zi], StarPhase::Xiang),
        ([B::Yin, B::Mao], StarPhase::Wang),
        ([B::Si, B::Wu], StarPhase::Xiu),
        ([B::Shen, B::You], StarPhase::Fei),
        ([B::Chen, B::Xu], StarPhase::Qiu),
    ] {
        for branch in branches {
            assert_eq!(phase(branch), expected, "{branch:?}");
        }
    }
}

/// 五行休王: 當令者旺, 令生者相, 生令者休, 剋令者囚, 令剋者死.
#[test]
fn element_phases_in_a_spring_month() {
    let spring = EarthlyBranch::Mao;
    for (element, expected) in [
        (Element::Wood, ElementPhase::Wang),
        (Element::Fire, ElementPhase::Xiang),
        (Element::Water, ElementPhase::Xiu),
        (Element::Metal, ElementPhase::Qiu),
        (Element::Earth, ElementPhase::Si),
    ] {
        assert_eq!(ElementPhase::of(element, spring), expected, "{element:?}");
    }
}

#[test]
fn elements_of_doors_stars_and_palaces() {
    assert_eq!(Door::Xiu.element(), Element::Water);
    assert_eq!(Door::Jing.element(), Element::Fire);
    assert_eq!(Door::Kai.element(), Element::Metal);
    assert_eq!(Star::Ren.element(), Element::Earth);
    assert_eq!(Star::Qin.element(), Element::Earth);
    assert_eq!(Palace::Xun4.element(), Element::Wood);
    assert_eq!(Palace::Kan1.branches(), [EarthlyBranch::Zi]);
    assert_eq!(
        Palace::Qian6.branches(),
        [EarthlyBranch::Xu, EarthlyBranch::Hai]
    );
    assert!(Palace::Center5.branches().is_empty());
}

#[test]
fn a_plate_reports_every_palace_with_stem_stages() {
    let pillar = |i| GanZi::from_index(i);
    let pan = build_qimen_pan(
        chrono::DateTime::from_timestamp(0, 0).unwrap(),
        pillar(0),
        pillar(2), // 丙寅 month
        pillar(4),
        pillar(6),
        false,
        1,
    );
    let strength = QimenStrength::of(&pan);
    assert_eq!(strength.month_branch, EarthlyBranch::Yin);
    assert_eq!(strength.palaces.len(), 9);
    let kan = &strength.palaces[0];
    assert_eq!(kan.palace_phase, ElementPhase::Xiu);
    // Yang Ju 1 puts 戊 on palace 1; 戊 in 子 is 胎.
    assert_eq!(kan.earth_stem_stages.len(), 1);
    assert_eq!(kan.earth_stem_stages[0].stem, HeavenlyStem::Wu);
    assert_eq!(kan.earth_stem_stages[0].branch, EarthlyBranch::Zi);
    assert_eq!(kan.earth_stem_stages[0].stage, TwelveStage::Tai);
    let center = &strength.palaces[4];
    assert!(center.door_phase.is_none() && center.earth_stem_stages.is_empty());
    // 天禽 rides with 天芮 and has its own phase.
    assert_eq!(
        strength
            .palaces
            .iter()
            .filter(|p| p.lodged_star_phase.is_some())
            .count(),
        1
    );
}
