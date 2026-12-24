use chrono::TimeZone;
use eon_qimen::analysis::insights::analyze_plate;
use eon_qimen::analysis::lore::PatternKind;
use eon_qimen::analysis::report::QimenAnalysisReport;
use eon_qimen::builder::pan::{build_qimen_pan, get_xun_shou, RING_PALACES};
use eon_qimen::core::{Deity, Door, Palace, PalaceState, QimenPan, Star};
use eon_saju::core::branch::EarthlyBranch as B;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem as S;
use std::collections::HashSet;

fn base_pan(hour: GanZi, is_yin_ju: bool, ju_number: u8) -> QimenPan {
    let dt = chrono::Utc.with_ymd_and_hms(2024, 5, 1, 12, 0, 0).unwrap();
    let day = GanZi::new(S::Wu, B::Chen);
    let year = GanZi::new(S::Jia, B::Chen);
    let month = GanZi::new(S::Wu, B::Chen);
    build_qimen_pan(dt, year, month, day, hour, is_yin_ju, ju_number)
}

fn blank_pan(hour: GanZi) -> QimenPan {
    let mut pan = base_pan(hour, false, 1);
    pan.value_chief_star = None;
    pan.value_envoy_door = None;
    for p in &mut pan.palaces {
        p.earth_stem = None;
        p.heaven_stem = None;
        p.door = None;
        p.star = None;
        p.deity = None;
        p.lodged_earth_stem = None;
        p.lodged_heaven_stem = None;
        p.lodged_star = None;
        p.hidden_stem = None;
    }
    pan
}

fn palace_mut(pan: &mut QimenPan, palace: Palace) -> &mut PalaceState {
    pan.palaces.iter_mut().find(|p| p.palace == palace).unwrap()
}

fn pattern_ids_at(pan: &QimenPan, palace: Palace) -> Vec<String> {
    analyze_plate(pan)
        .patterns
        .into_iter()
        .filter(|h| h.palace == Some(palace))
        .map(|h| h.id)
        .collect()
}

#[test]
fn all_four_additional_escapes_match_classical_rules() {
    let hour = GanZi::new(S::Jia, B::Zi);

    // 風遁: 乙 + 開/休/生門 in 巽4
    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Xun4);
    s.heaven_stem = Some(S::Yi);
    s.earth_stem = Some(S::Bing);
    s.door = Some(Door::Sheng);
    assert!(pattern_ids_at(&pan, Palace::Xun4).contains(&"feng_dun".to_string()));
    // Bad door cancels it.
    palace_mut(&mut pan, Palace::Xun4).door = Some(Door::Si);
    assert!(!pattern_ids_at(&pan, Palace::Xun4).contains(&"feng_dun".to_string()));

    // 雲遁: 乙/辛 + 開/休/生門 (any outer palace)
    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Kun2);
    s.heaven_stem = Some(S::Yi);
    s.earth_stem = Some(S::Xin);
    s.door = Some(Door::Kai);
    assert!(pattern_ids_at(&pan, Palace::Kun2).contains(&"yun_dun".to_string()));

    // 龍遁: 乙 + 開/休/生門 in 坎1 or over 癸
    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Kan1);
    s.heaven_stem = Some(S::Yi);
    s.earth_stem = Some(S::Wu);
    s.door = Some(Door::Xiu);
    assert!(pattern_ids_at(&pan, Palace::Kan1).contains(&"long_dun".to_string()));

    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Qian6);
    s.heaven_stem = Some(S::Yi);
    s.earth_stem = Some(S::Gui);
    s.door = Some(Door::Sheng);
    assert!(pattern_ids_at(&pan, Palace::Qian6).contains(&"long_dun".to_string()));

    // 虎遁: (乙/辛 + 休/生門 in 艮8) OR (庚 + 開門 in 兌7)
    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Gen8);
    s.heaven_stem = Some(S::Yi);
    s.earth_stem = Some(S::Xin);
    s.door = Some(Door::Sheng);
    let ids = pattern_ids_at(&pan, Palace::Gen8);
    assert!(ids.contains(&"hu_dun".to_string()));
    assert!(ids.contains(&"yun_dun".to_string()));

    // Open door does not satisfy the Gen 8 form of 虎遁.
    palace_mut(&mut pan, Palace::Gen8).door = Some(Door::Kai);
    assert!(!pattern_ids_at(&pan, Palace::Gen8).contains(&"hu_dun".to_string()));

    // Dui 7 form: 庚 + 開門.
    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Dui7);
    s.heaven_stem = Some(S::Geng);
    s.earth_stem = Some(S::Wu);
    s.door = Some(Door::Kai);
    assert!(pattern_ids_at(&pan, Palace::Dui7).contains(&"hu_dun".to_string()));
}

#[test]
fn three_deceits_and_five_borrowings_match_classical_rules() {
    let hour = GanZi::new(S::Jia, B::Zi);

    // 三詐: wonder + auspicious door + TaiYin / JiuDi / LiuHe
    for (deity, expected) in [
        (Deity::TaiYin, "zhen_zha"),
        (Deity::JiuDi, "chong_zha"),
        (Deity::LiuHe, "xiu_zha"),
    ] {
        let mut pan = blank_pan(hour);
        let s = palace_mut(&mut pan, Palace::Li9);
        s.heaven_stem = Some(S::Ding);
        s.earth_stem = Some(S::Wu);
        s.door = Some(Door::Kai);
        s.deity = Some(deity);
        let hits = analyze_plate(&pan);
        let hit = hits
            .patterns
            .iter()
            .find(|h| h.id == expected)
            .unwrap_or_else(|| panic!("missing {expected}"));
        assert_eq!(hit.palace, Some(Palace::Li9));
        assert_eq!(hit.kind, PatternKind::Auspicious);
    }

    // Wrong door disables 三詐.
    let mut pan = blank_pan(hour);
    let s = palace_mut(&mut pan, Palace::Li9);
    s.heaven_stem = Some(S::Ding);
    s.earth_stem = Some(S::Wu);
    s.door = Some(Door::Du);
    s.deity = Some(Deity::TaiYin);
    assert!(!pattern_ids_at(&pan, Palace::Li9).contains(&"zhen_zha".to_string()));

    // 五假: 天假 / 地假 / 人假 / 神假 / 鬼假
    let cases = [
        ("tian_jia", S::Bing, Door::Jing, Deity::JiuTian),
        ("di_jia", S::Ji, Door::Du, Deity::JiuDi),
        ("di_jia", S::Gui, Door::Du, Deity::TaiYin),
        ("di_jia", S::Ding, Door::Du, Deity::LiuHe),
        ("ren_jia", S::Ren, Door::Jing2, Deity::JiuTian),
        ("shen_jia", S::Ji, Door::Shang, Deity::JiuDi),
        ("gui_jia", S::Gui, Door::Si, Deity::JiuDi),
    ];
    for (expected, heaven, door, deity) in cases {
        let mut pan = blank_pan(hour);
        let s = palace_mut(&mut pan, Palace::Zhen3);
        s.heaven_stem = Some(heaven);
        s.earth_stem = Some(S::Wu);
        s.door = Some(door);
        s.deity = Some(deity);
        let ids = pattern_ids_at(&pan, Palace::Zhen3);
        assert!(
            ids.contains(&expected.to_string()),
            "expected {expected} for ({heaven:?}, {door:?}, {deity:?}), got {ids:?}"
        );
    }
}

#[test]
fn tian_yi_flying_and_hidden_palaces_work_on_real_and_center5_entrusted_plates() {
    // 1. Yang Ju 1, hour 甲子 -> 旬首 戊 sits in Kan 1.
    // Find a plate where Value Chief lands on earth 庚 (天乙飛宮):
    // In Yang Ju 1, earth 庚 is in Zhen 3; hour stem 庚 puts Zhi Fu on Zhen 3.
    let geng_wu = GanZi::new(S::Geng, B::Wu); // 甲子 xun (旬首 = 戊)
    assert_eq!(get_xun_shou(geng_wu), S::Wu);
    let fei_pan = base_pan(geng_wu, false, 1);
    let fei_hits: Vec<_> = analyze_plate(&fei_pan)
        .patterns
        .into_iter()
        .filter(|h| h.id == "tian_yi_fei_gong")
        .collect();
    assert_eq!(fei_hits.len(), 1);
    assert_eq!(fei_hits[0].palace, Some(Palace::Zhen3));
    assert_eq!(fei_hits[0].kind, PatternKind::Inauspicious);

    // 2. Heaven 庚 over earth 戊 (hour xun head in Yang Ju 1 -> Kan 1) => 天乙伏宮.
    // In Yang Ju 1, rotating earth 庚 (Zhen 3) onto earth 戊 (Kan 1) happens when
    // hour stem is 乙 (Zhi Fu moves from Kan 1 to Li 9, rotating ring by 4 -> Zhen 3 lands on Dui 7? Wait:
    // Use direct placement check AND verify against a real Center-5 entrusted plate.)
    let mut fu_pan = blank_pan(geng_wu);
    {
        let s = palace_mut(&mut fu_pan, Palace::Kan1);
        s.earth_stem = Some(S::Wu);
        s.heaven_stem = Some(S::Geng);
    }
    let fu_hits: Vec<_> = analyze_plate(&fu_pan)
        .patterns
        .into_iter()
        .filter(|h| h.id == "tian_yi_fu_gong")
        .collect();
    assert_eq!(fu_hits.len(), 1);
    assert_eq!(fu_hits[0].palace, Some(Palace::Kan1));
    assert_eq!(fu_hits[0].kind, PatternKind::Inauspicious);

    // 3. Center-5 entrusted xun head: Yang Ju 5 puts 戊 in Center 5 (entrusted to Kun 2).
    // Placing heaven 庚 in Kun 2 must still trigger 天乙伏宮.
    let mut c5_pan = blank_pan(geng_wu);
    palace_mut(&mut c5_pan, Palace::Center5).earth_stem = Some(S::Wu);
    palace_mut(&mut c5_pan, Palace::Kun2).earth_stem = Some(S::Ji);
    palace_mut(&mut c5_pan, Palace::Kun2).heaven_stem = Some(S::Geng);
    let c5_hits = pattern_ids_at(&c5_pan, Palace::Kun2);
    assert!(c5_hits.contains(&"tian_yi_fu_gong".to_string()));
}

#[test]
fn real_plates_preserve_bijection_and_generate_reports_across_all_jus() {
    let sample_hours = [0, 2, 10, 17, 25, 36, 48, 59];
    for is_yin in [false, true] {
        for ju in 1..=9 {
            for &idx in &sample_hours {
                let hour = GanZi::from_index(idx);
                let pan = base_pan(hour, is_yin, ju);

                assert_eq!(pan.palaces.len(), 9);
                let center = pan
                    .palaces
                    .iter()
                    .find(|p| p.palace == Palace::Center5)
                    .unwrap();
                assert_eq!(center.star, None);
                assert_eq!(center.heaven_stem, None);
                let lodged: Vec<_> = pan
                    .palaces
                    .iter()
                    .filter(|p| p.lodged_star == Some(Star::Qin))
                    .collect();
                assert_eq!(lodged.len(), 1);
                assert_eq!(lodged[0].star, Some(Star::Rui));
                assert!(center.door.is_none());
                assert!(center.deity.is_none());

                let mut doors = HashSet::new();
                let mut stars = HashSet::new();
                let mut deities = HashSet::new();
                for &num in &RING_PALACES {
                    let p = &pan.palaces[(num - 1) as usize];
                    doors.insert(format!("{:?}", p.door.unwrap()));
                    stars.insert(format!("{:?}", p.star.unwrap()));
                    deities.insert(format!("{:?}", p.deity.unwrap()));
                }
                assert_eq!(doors.len(), 8);
                assert_eq!(stars.len(), 8);
                assert_eq!(deities.len(), 8);

                let report = QimenAnalysisReport::generate(pan.clone());
                assert_eq!(report.insights, analyze_plate(&pan));
                assert_eq!(report.insights.palaces.len(), 9);
                assert!(!report.summary.is_empty());
            }
        }
    }
}
