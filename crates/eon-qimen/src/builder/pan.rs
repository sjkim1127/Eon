use crate::core::elements::{Deity, Door, Palace, Star};
use crate::core::types::{HiddenStemMethod, JuMethod, PalaceState, PlateScope, QimenPan};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem;

const EARTH_PLATE_ORDER: [HeavenlyStem; 9] = [
    HeavenlyStem::Wu,   // Wu
    HeavenlyStem::Ji,   // Ji
    HeavenlyStem::Geng, // Geng
    HeavenlyStem::Xin,  // Xin
    HeavenlyStem::Ren,  // Ren
    HeavenlyStem::Gui,  // Gui
    HeavenlyStem::Ding, // Ding
    HeavenlyStem::Bing, // Bing
    HeavenlyStem::Yi,   // Yi
];

const LUOSHU_SEQUENCE: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

/// Construct Earth Plate 9-palace stem distribution given Yin/Yang Ju and Ju number (1~9).
pub fn build_earth_plate(is_yin_ju: bool, ju_number: u8) -> [Option<HeavenlyStem>; 9] {
    // Indices 0~8 map to Palaces 1~9.
    let mut earth_stems = [None; 9];

    // Starting palace number for Wu (1~9)
    let start_palace = ju_number;

    for (i, &stem) in EARTH_PLATE_ORDER.iter().enumerate() {
        // Calculate palace number
        let current_palace_num = if !is_yin_ju {
            // Yang Ju: forward (+)
            let mut num = start_palace as i32 + i as i32;
            while num > 9 {
                num -= 9;
            }
            num as u8
        } else {
            // Yin Ju: backward (-)
            let mut num = start_palace as i32 - i as i32;
            while num < 1 {
                num += 9;
            }
            num as u8
        };

        earth_stems[(current_palace_num - 1) as usize] = Some(stem);
    }

    earth_stems
}

pub fn get_xun_shou(pillar: GanZi) -> HeavenlyStem {
    let diff = (pillar.branch.index() as i32 - pillar.stem.index() as i32).rem_euclid(12);
    match diff {
        0 => HeavenlyStem::Wu,   // Jia-Zi Xun
        10 => HeavenlyStem::Ji,  // Jia-Xu Xun
        8 => HeavenlyStem::Geng, // Jia-Shen Xun
        6 => HeavenlyStem::Xin,  // Jia-Wu Xun
        4 => HeavenlyStem::Ren,  // Jia-Chen Xun
        2 => HeavenlyStem::Gui,  // Jia-Yin Xun
        _ => unreachable!(),
    }
}

pub fn get_base_star(palace: u8) -> Star {
    match palace {
        1 => Star::Peng,
        2 => Star::Rui,
        3 => Star::Chong,
        4 => Star::Fu,
        5 => Star::Qin, // Center Palace 5 (Tian Qin, entrusted to Kun 2)
        6 => Star::Xin,
        7 => Star::Zhu,
        8 => Star::Ren,
        9 => Star::Ying,
        _ => unreachable!(),
    }
}

pub fn get_base_door(palace: u8) -> Door {
    match palace {
        1 => Door::Xiu,
        2 => Door::Si,
        3 => Door::Shang,
        4 => Door::Du,
        5 => Door::Si, // Center Palace entrusted (Kun 2)
        6 => Door::Kai,
        7 => Door::Jing2,
        8 => Door::Sheng,
        9 => Door::Jing,
        _ => unreachable!(),
    }
}

/// Luo Shu Bagua ring order (1-8-3-4-9-2-7-6)
pub const RING_PALACES: [u8; 8] = [1, 8, 3, 4, 9, 2, 7, 6];

/// Home palace of a door (休 1, 死 2, 傷 3, 杜 4, 開 6, 驚 7, 生 8, 景 9).
fn door_home_palace(door: Door) -> u8 {
    match door {
        Door::Xiu => 1,
        Door::Si => 2,
        Door::Shang => 3,
        Door::Du => 4,
        Door::Kai => 6,
        Door::Jing2 => 7,
        Door::Sheng => 8,
        Door::Jing => 9,
    }
}

const DEITIES_FROM_ZHI_FU: [Deity; 8] = [
    Deity::ZhiFu,
    Deity::TengShe,
    Deity::TaiYin,
    Deity::LiuHe,
    Deity::BaiHu,
    Deity::XuanWu,
    Deity::JiuDi,
    Deity::JiuTian,
];

/// Palace number after `steps` moves from `from`, wrapping in 1..=9.
fn wrap_palace(from: u8, steps: i32) -> u8 {
    ((i32::from(from) - 1 + steps).rem_euclid(9) + 1) as u8
}

/// The centre has no place on the ring and lodges in 坤2.
fn lodge(palace: u8) -> u8 {
    if palace == 5 {
        2
    } else {
        palace
    }
}

fn ring_index(palace: u8) -> usize {
    RING_PALACES.iter().position(|&x| x == palace).unwrap_or(0)
}

/// Hour plate (時家轉盤) with 值使門起 hidden stems.
pub fn build_qimen_pan(
    time: chrono::DateTime<chrono::Utc>,
    year_pillar: GanZi,
    month_pillar: GanZi,
    day_pillar: GanZi,
    hour_pillar: GanZi,
    is_yin_ju: bool,
    ju_number: u8,
) -> QimenPan {
    build_plate(
        time,
        [year_pillar, month_pillar, day_pillar, hour_pillar],
        PlateScope::Hour,
        is_yin_ju,
        ju_number,
        HiddenStemMethod::ZhiShi,
    )
}

/// The rotating plate (轉盤) of any scope. `pillars` are year, month, day and hour; the pillar of
/// `scope` leads the value chief, the value envoy and the hidden stems.
pub fn build_plate(
    time: chrono::DateTime<chrono::Utc>,
    pillars: [GanZi; 4],
    scope: PlateScope,
    is_yin_ju: bool,
    ju_number: u8,
    hidden: HiddenStemMethod,
) -> QimenPan {
    let [year_pillar, month_pillar, day_pillar, hour_pillar] = pillars;
    let lead = match scope {
        PlateScope::Hour => hour_pillar,
        PlateScope::Day => day_pillar,
        PlateScope::Month => month_pillar,
        PlateScope::Year => year_pillar,
    };
    let step: i32 = if is_yin_ju { -1 } else { 1 };

    let mut palaces: Vec<PalaceState> = (1..=9)
        .map(|num| PalaceState {
            palace: Palace::from_u8(num).unwrap(),
            earth_stem: None,
            heaven_stem: None,
            door: None,
            star: None,
            deity: None,
            lodged_earth_stem: None,
            lodged_heaven_stem: None,
            lodged_star: None,
            hidden_stem: None,
        })
        .collect();

    let earth = build_earth_plate(is_yin_ju, ju_number);
    for (palace, stem) in palaces.iter_mut().zip(earth) {
        palace.earth_stem = stem;
    }
    let palace_of = |stem: HeavenlyStem| {
        earth
            .iter()
            .position(|&e| e == Some(stem))
            .map_or(1, |i| i as u8 + 1)
    };

    let xun_yi = get_xun_shou(lead);
    let sought = if lead.stem == HeavenlyStem::Jia {
        xun_yi
    } else {
        lead.stem
    };
    let head = palace_of(xun_yi);
    let src = lodge(head);
    let chief_at = lodge(palace_of(sought));

    // Stars and heaven plate rotate together; 天禽 and the centre stem ride with 天芮.
    let shift = (ring_index(chief_at) + 8 - ring_index(src)) % 8;
    for (i, &origin) in RING_PALACES.iter().enumerate() {
        let target = &mut palaces[usize::from(RING_PALACES[(i + shift) % 8]) - 1];
        target.star = Some(get_base_star(origin));
        target.heaven_stem = earth[usize::from(origin) - 1];
        if get_base_star(origin) == Star::Rui {
            target.lodged_star = Some(Star::Qin);
            target.lodged_heaven_stem = earth[4];
        }
    }
    palaces[1].lodged_earth_stem = earth[4];

    // The value envoy counts from the actual 旬首 palace, the centre included; only a landing
    // on the centre moves to 坤2.
    let steps = i32::from(lead.index() % 10);
    let envoy_at = lodge(wrap_palace(head, step * steps));
    let shift = (ring_index(envoy_at) + 8 - ring_index(src)) % 8;
    for (i, &origin) in RING_PALACES.iter().enumerate() {
        palaces[usize::from(RING_PALACES[(i + shift) % 8]) - 1].door = Some(get_base_door(origin));
    }

    // Deities start with the value chief: clockwise in Yang Dun, counter-clockwise in Yin Dun.
    let chief_ring = ring_index(chief_at) as i32;
    for (i, deity) in DEITIES_FROM_ZHI_FU.into_iter().enumerate() {
        let at = (chief_ring + step * i as i32).rem_euclid(8) as usize;
        palaces[usize::from(RING_PALACES[at]) - 1].deity = Some(deity);
    }

    match hidden {
        HiddenStemMethod::ZhiShi => {
            // Only the primary earth stem counts for the "same stem" rule.
            let start = if earth[usize::from(envoy_at) - 1] == Some(sought) {
                5
            } else {
                envoy_at
            };
            let k = EARTH_PLATE_ORDER
                .iter()
                .position(|&s| s == sought)
                .unwrap_or(0);
            for i in 0..9 {
                let at = wrap_palace(start, step * i as i32);
                palaces[usize::from(at) - 1].hidden_stem = Some(EARTH_PLATE_ORDER[(k + i) % 9]);
            }
        }
        HiddenStemMethod::DoorHome => {
            for palace in &mut palaces {
                palace.hidden_stem = palace
                    .door
                    .and_then(|door| earth[usize::from(door_home_palace(door)) - 1]);
            }
        }
    }

    QimenPan {
        time,
        year_pillar,
        month_pillar,
        day_pillar,
        hour_pillar,
        is_yin_ju,
        ju_number,
        palaces,
        value_chief_star: Some(get_base_star(head)),
        value_envoy_door: Some(get_base_door(src)),
        scope,
        ju_method: JuMethod::ChaiBu,
        hidden_stem_method: hidden,
        ju_detail: None,
    }
}
