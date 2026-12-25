//! Reading of a built plate: void palaces (空亡), the horse star (馬星), formations (格局) and a
//! per-palace auspice score.
//!
//! The scores are a transparent heuristic over classical tables (see [`crate::analysis::lore`]); they
//! rank palaces against each other and are not a prediction.

use crate::analysis::lore::{self, PatternInfo, PatternKind};
use crate::builder::pan::get_xun_shou;
use crate::core::{Deity, Door, Palace, PalaceState, PlateScope, QimenPan, Star};
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    VeryAuspicious,
    Auspicious,
    Neutral,
    Inauspicious,
    VeryInauspicious,
}

impl Verdict {
    pub fn from_score(score: f64) -> Self {
        if score >= 3.0 {
            Verdict::VeryAuspicious
        } else if score >= 1.0 {
            Verdict::Auspicious
        } else if score > -1.0 {
            Verdict::Neutral
        } else if score > -3.0 {
            Verdict::Inauspicious
        } else {
            Verdict::VeryInauspicious
        }
    }

    pub fn korean(self) -> &'static str {
        match self {
            Verdict::VeryAuspicious => "대길",
            Verdict::Auspicious => "길",
            Verdict::Neutral => "평",
            Verdict::Inauspicious => "흉",
            Verdict::VeryInauspicious => "대흉",
        }
    }
}

/// Branches that fall into the gap of the ten-day 旬 of a pillar, and the palaces holding them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoidInfo {
    pub branches: Vec<EarthlyBranch>,
    pub palaces: Vec<Palace>,
}

/// One heaven-over-earth pair of a palace. Pairs carry no score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StemPairHit {
    pub id: String,
    pub heaven: HeavenlyStem,
    pub earth: HeavenlyStem,
    pub hanja: String,
    pub korean: String,
    pub english: String,
    pub kind: Option<PatternKind>,
    /// The heaven stem is the one lodged from the centre
    pub lodged_heaven: bool,
    /// The earth stem is the one lodged from the centre
    pub lodged_earth: bool,
}

/// The stem pairs of a palace, primary over primary first.
fn stem_pair_hits(state: &PalaceState) -> Vec<StemPairHit> {
    let mut hits = Vec::new();
    for (heaven, lodged_heaven) in [(state.heaven_stem, false), (state.lodged_heaven_stem, true)] {
        for (earth, lodged_earth) in [(state.earth_stem, false), (state.lodged_earth_stem, true)] {
            let Some(pair) = heaven.zip(earth).and_then(|(h, e)| lore::stem_pair(h, e)) else {
                continue;
            };
            hits.push(StemPairHit {
                id: pair.id.to_string(),
                heaven: pair.heaven,
                earth: pair.earth,
                hanja: pair.hanja.to_string(),
                korean: pair.korean.to_string(),
                english: pair.english.to_string(),
                kind: pair.kind,
                lodged_heaven,
                lodged_earth,
            });
        }
    }
    hits
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternHit {
    pub id: String,
    pub hanja: String,
    pub english: String,
    pub korean: String,
    pub kind: PatternKind,
    /// `None` for formations of the whole plate (伏吟/反吟, 五不遇時)
    pub palace: Option<Palace>,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PalaceReading {
    pub palace: Palace,
    pub earth_stem: Option<HeavenlyStem>,
    pub heaven_stem: Option<HeavenlyStem>,
    pub door: Option<Door>,
    pub star: Option<Star>,
    pub deity: Option<Deity>,
    #[serde(default)]
    pub lodged_earth_stem: Option<HeavenlyStem>,
    #[serde(default)]
    pub lodged_heaven_stem: Option<HeavenlyStem>,
    #[serde(default)]
    pub lodged_star: Option<Star>,
    #[serde(default)]
    pub hidden_stem: Option<HeavenlyStem>,
    pub door_score: i32,
    pub star_score: i32,
    pub deity_score: i32,
    pub hour_void: bool,
    pub day_void: bool,
    /// Void of the lead pillar of the plate's scope
    #[serde(default)]
    pub lead_void: bool,
    pub horse: bool,
    /// The door's element controls the palace's element (門迫)
    pub door_oppresses_palace: bool,
    /// Ids of the formations located in this palace
    pub patterns: Vec<String>,
    pub score: i32,
    pub verdict: Verdict,
    /// Every heaven-over-earth pair of the palace (十干克應), lodged stems included
    #[serde(default)]
    pub stem_pairs: Vec<StemPairHit>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenInsights {
    pub hour_void: VoidInfo,
    pub day_void: VoidInfo,
    /// Void of the lead pillar (the hour pillar on an hour plate)
    #[serde(default)]
    pub lead_void: VoidInfo,
    pub horse_branch: Option<EarthlyBranch>,
    pub horse_palace: Option<Palace>,
    /// Palace of the day stem on the earth plate (日干宮): the querent
    pub self_palace: Option<Palace>,
    /// Palace of the lead stem on the earth plate (時干宮 on an hour plate): the matter at hand
    pub event_palace: Option<Palace>,
    /// Palace holding the value envoy door (值使門)
    pub envoy_palace: Option<Palace>,
    pub patterns: Vec<PatternHit>,
    pub palaces: Vec<PalaceReading>,
}

impl QimenInsights {
    pub fn palace(&self, palace: Palace) -> Option<&PalaceReading> {
        self.palaces.iter().find(|p| p.palace == palace)
    }
}

/// The ten-day 旬 gap: the two branches after the last branch of the xun.
pub fn void_branches(pillar: GanZi) -> [EarthlyBranch; 2] {
    let jia_branch = (pillar.branch.index() as i32 - pillar.stem.index() as i32).rem_euclid(12);
    [
        EarthlyBranch::from_index((jia_branch + 10) % 12),
        EarthlyBranch::from_index((jia_branch + 11) % 12),
    ]
}

/// Horse star (驛馬) of a branch: 申子辰 寅, 寅午戌 申, 巳酉丑 亥, 亥卯未 巳.
pub fn horse_branch(branch: EarthlyBranch) -> EarthlyBranch {
    use EarthlyBranch::*;
    match branch {
        Shen | Zi | Chen => Yin,
        Yin | Wu | Xu => Shen,
        Si | You | Chou => Hai,
        Hai | Mao | Wei => Si,
    }
}

fn void_info(pillar: GanZi) -> VoidInfo {
    let branches = void_branches(pillar).to_vec();
    let mut palaces: Vec<Palace> = branches
        .iter()
        .map(|b| lore::palace_of_branch(*b))
        .collect();
    palaces.dedup();
    VoidInfo { branches, palaces }
}

/// Palace of a stem on the earth plate. 甲 hides under the xun head of `pillar`; a stem that sits in
/// the centre is entrusted to Kun 2 (the same convention the plate builder uses).
fn earth_palace_of(pan: &QimenPan, stem: HeavenlyStem, pillar: GanZi) -> Option<Palace> {
    let target = if stem == HeavenlyStem::Jia {
        get_xun_shou(pillar)
    } else {
        stem
    };
    let found = pan
        .palaces
        .iter()
        .find(|p| p.earth_stem == Some(target))
        .map(|p| p.palace)?;
    Some(if found == Palace::Center5 {
        Palace::Kun2
    } else {
        found
    })
}

fn hit(info: PatternInfo, palace: Option<Palace>, detail: String) -> PatternHit {
    PatternHit {
        id: info.id.to_string(),
        hanja: info.hanja.to_string(),
        english: info.english.to_string(),
        korean: info.korean.to_string(),
        kind: info.kind,
        palace,
        detail,
    }
}

fn base_door_of(palace: u8) -> Door {
    crate::builder::pan::get_base_door(palace)
}

fn base_star_of(palace: u8) -> Star {
    crate::builder::pan::get_base_star(palace)
}

fn scope_word(scope: PlateScope) -> &'static str {
    match scope {
        PlateScope::Hour => "hour",
        PlateScope::Day => "day",
        PlateScope::Month => "month",
        PlateScope::Year => "year",
    }
}

/// Formations of the whole plate.
fn plate_patterns(pan: &QimenPan) -> Vec<PatternHit> {
    let mut hits = Vec::new();
    let outer: Vec<_> = pan
        .palaces
        .iter()
        .filter(|p| p.palace != Palace::Center5)
        .collect();

    let all_stars_home = outer
        .iter()
        .all(|p| p.star == Some(base_star_of(p.palace.as_u8())));
    let all_stars_opposite = outer
        .iter()
        .all(|p| p.star == Some(base_star_of(10 - p.palace.as_u8())));
    if all_stars_home {
        hits.push(hit(
            lore::FU_YIN_STAR,
            None,
            "Every star sits in its home palace: stagnation, things stay as they are".to_string(),
        ));
    } else if all_stars_opposite {
        hits.push(hit(
            lore::FAN_YIN_STAR,
            None,
            "Every star sits opposite its home palace: reversal and upheaval".to_string(),
        ));
    }

    let all_doors_home = outer
        .iter()
        .all(|p| p.door == Some(base_door_of(p.palace.as_u8())));
    let all_doors_opposite = outer
        .iter()
        .all(|p| p.door == Some(base_door_of(10 - p.palace.as_u8())));
    if all_doors_home {
        hits.push(hit(
            lore::FU_YIN_DOOR,
            None,
            "Every door sits in its home palace: delay and standstill".to_string(),
        ));
    } else if all_doors_opposite {
        hits.push(hit(
            lore::FAN_YIN_DOOR,
            None,
            "Every door sits opposite its home palace: sudden change".to_string(),
        ));
    }

    // 五不遇時: the hour stem is the same-polarity controller (七殺) of the day stem.
    let (day, hour) = (pan.day_pillar.stem, pan.hour_pillar.stem);
    if pan.scope == PlateScope::Hour
        && hour.element().controls() == day.element()
        && hour.polarity() == day.polarity()
    {
        hits.push(hit(
            lore::WU_BU_YU_SHI,
            None,
            format!(
                "Hour stem {} attacks day stem {}: an unfavourable hour for any undertaking",
                hour.hanja(),
                day.hanja()
            ),
        ));
    }

    hits
}

/// Formations located in one palace: every rule is tried on the primary and the lodged stems and
/// reported at most once.
fn palace_patterns(pan: &QimenPan, state: &PalaceState, envoy: Option<Palace>) -> Vec<PatternHit> {
    let mut hits: Vec<PatternHit> = Vec::new();
    if state.palace == Palace::Center5 {
        return hits;
    }
    // 玉女守門: the earth-plate 丁 under the value envoy door (地盤六丁守直使之門).
    let earth_ding =
        [state.earth_stem, state.lodged_earth_stem].contains(&Some(HeavenlyStem::Ding));
    if envoy == Some(state.palace) && earth_ding {
        hits.push(hit(
            lore::YU_NV_SHOU_MEN,
            Some(state.palace),
            "Earth 丁 guards the value envoy door".to_string(),
        ));
    }
    for heaven in [state.heaven_stem, state.lodged_heaven_stem]
        .into_iter()
        .flatten()
    {
        for earth in [state.earth_stem, state.lodged_earth_stem]
            .into_iter()
            .flatten()
        {
            for hit in stem_patterns(pan, state, heaven, earth) {
                if hits.iter().all(|known| known.id != hit.id) {
                    hits.push(hit);
                }
            }
        }
    }
    hits
}

/// Formations of one heaven stem over one earth stem in a palace.
fn stem_patterns(
    pan: &QimenPan,
    state: &PalaceState,
    heaven: HeavenlyStem,
    earth: HeavenlyStem,
) -> Vec<PatternHit> {
    let mut hits = Vec::new();
    let p = state.palace;

    for (h, e, info) in lore::STEM_PAIRS {
        if heaven == h && earth == e {
            hits.push(hit(
                info,
                Some(p),
                format!("Heaven {} over earth {}", h.hanja(), e.hanja()),
            ));
        }
    }

    let is_wonder = matches!(
        heaven,
        HeavenlyStem::Yi | HeavenlyStem::Bing | HeavenlyStem::Ding
    );
    if is_wonder && lore::temple_palace(heaven) == Some(p) {
        hits.push(hit(
            lore::SAN_QI_SHENG_DIAN,
            Some(p),
            format!("{} stands in {}", heaven.hanja(), p.trigram()),
        ));
    }
    if is_wonder && lore::tomb_palace(heaven) == Some(p) {
        hits.push(hit(
            lore::SAN_QI_RU_MU,
            Some(p),
            format!(
                "{} falls into the tomb palace {}",
                heaven.hanja(),
                p.trigram()
            ),
        ));
    }
    if lore::punishment_palace(heaven) == Some(p) {
        hits.push(hit(
            lore::LIU_YI_JI_XING,
            Some(p),
            format!("{} is punished in {}", heaven.hanja(), p.trigram()),
        ));
    }

    // 三奇得使 (煙波釣叟歌): 乙逢犬馬 (甲戌己, 甲午辛), 丙鼠猴 (甲子戊, 甲申庚),
    // 六丁玉女騎龍虎 (甲辰壬, 甲寅癸).
    use HeavenlyStem::*;
    if matches!(
        (heaven, earth),
        (Yi, Ji | Xin) | (Bing, Wu | Geng) | (Ding, Ren | Gui)
    ) {
        hits.push(hit(
            lore::SAN_QI_DE_SHI,
            Some(p),
            format!("Heaven {} over earth {}", heaven.hanja(), earth.hanja()),
        ));
    }

    let (door, deity) = (state.door, state.deity);
    let is_good_door = matches!(door, Some(Door::Kai | Door::Xiu | Door::Sheng));
    let is_yin_yi = matches!(
        heaven,
        HeavenlyStem::Ding | HeavenlyStem::Ji | HeavenlyStem::Gui
    );

    // 九遁 (Nine Escapes)
    if heaven == HeavenlyStem::Bing && earth == HeavenlyStem::Ding && door == Some(Door::Sheng) {
        hits.push(hit(
            lore::TIAN_DUN,
            Some(p),
            "丙 over 丁 with the Life door".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Yi && earth == HeavenlyStem::Ji && door == Some(Door::Kai) {
        hits.push(hit(
            lore::DI_DUN,
            Some(p),
            "乙 over 己 with the Open door".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Ding && deity == Some(Deity::TaiYin) && door == Some(Door::Xiu) {
        hits.push(hit(
            lore::REN_DUN,
            Some(p),
            "丁 with Tai Yin and the Rest door".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Bing && deity == Some(Deity::JiuTian) && door == Some(Door::Sheng) {
        hits.push(hit(
            lore::SHEN_DUN,
            Some(p),
            "丙 with Jiu Tian and the Life door".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Ding && deity == Some(Deity::JiuDi) && door == Some(Door::Du) {
        hits.push(hit(
            lore::GUI_DUN,
            Some(p),
            "丁 with Jiu Di and the Delusion door".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Yi && is_good_door && p == Palace::Xun4 {
        hits.push(hit(
            lore::FENG_DUN,
            Some(p),
            "乙 with an auspicious door in Xun 4".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Yi && earth == HeavenlyStem::Xin && is_good_door {
        hits.push(hit(
            lore::YUN_DUN,
            Some(p),
            "乙 over 辛 with an auspicious door".to_string(),
        ));
    }
    if heaven == HeavenlyStem::Yi
        && is_good_door
        && (p == Palace::Kan1 || earth == HeavenlyStem::Gui)
    {
        hits.push(hit(
            lore::LONG_DUN,
            Some(p),
            "乙 with an auspicious door in Kan 1 or over 癸".to_string(),
        ));
    }
    if (heaven == HeavenlyStem::Yi
        && earth == HeavenlyStem::Xin
        && matches!(door, Some(Door::Xiu | Door::Sheng))
        && p == Palace::Gen8)
        || (heaven == HeavenlyStem::Geng && door == Some(Door::Kai) && p == Palace::Dui7)
    {
        hits.push(hit(
            lore::HU_DUN,
            Some(p),
            "乙 over 辛 with Rest/Life door in Gen 8, or 庚 with Open door in Dui 7".to_string(),
        ));
    }

    // 三詐 (Three Deceits): three-wonder stem + auspicious door + TaiYin / JiuDi / LiuHe
    if is_wonder && is_good_door {
        match deity {
            Some(Deity::TaiYin) => hits.push(hit(
                lore::ZHEN_ZHA,
                Some(p),
                format!("{} with an auspicious door and Tai Yin", heaven.hanja()),
            )),
            Some(Deity::JiuDi) => hits.push(hit(
                lore::CHONG_ZHA,
                Some(p),
                format!("{} with an auspicious door and Jiu Di", heaven.hanja()),
            )),
            Some(Deity::LiuHe) => hits.push(hit(
                lore::XIU_ZHA,
                Some(p),
                format!("{} with an auspicious door and Liu He", heaven.hanja()),
            )),
            _ => {}
        }
    }

    // 五假 (Five Borrowings)
    if is_wonder && door == Some(Door::Jing) && deity == Some(Deity::JiuTian) {
        hits.push(hit(
            lore::TIAN_JIA,
            Some(p),
            format!("{} with Scenery door and Jiu Tian", heaven.hanja()),
        ));
    }
    if is_yin_yi
        && door == Some(Door::Du)
        && matches!(deity, Some(Deity::JiuDi | Deity::TaiYin | Deity::LiuHe))
    {
        hits.push(hit(
            lore::DI_JIA,
            Some(p),
            format!("{} with Delusion door and an yin deity", heaven.hanja()),
        ));
    }
    if heaven == HeavenlyStem::Ren && door == Some(Door::Jing2) && deity == Some(Deity::JiuTian) {
        hits.push(hit(
            lore::REN_JIA,
            Some(p),
            "壬 with Fear door and Jiu Tian".to_string(),
        ));
    }
    if is_yin_yi && door == Some(Door::Shang) && deity == Some(Deity::JiuDi) {
        hits.push(hit(
            lore::SHEN_JIA,
            Some(p),
            format!("{} with Harm door and Jiu Di", heaven.hanja()),
        ));
    }
    if is_yin_yi && door == Some(Door::Si) && deity == Some(Deity::JiuDi) {
        hits.push(hit(
            lore::GUI_JIA,
            Some(p),
            format!(
                "{} with Death door and Jiu Di (favourable for burials/exorcism, caution for illness)",
                heaven.hanja()
            ),
        ));
    }

    // 天乙飛宮 (Value Chief over earth 庚) and 天乙伏宮 (heaven 庚 over earth Xun Shou)
    if deity == Some(Deity::ZhiFu) && earth == HeavenlyStem::Geng {
        hits.push(hit(
            lore::TIAN_YI_FEI_GONG,
            Some(p),
            "Value Chief (天乙) lands over earth 庚: unfavourable for offensive action".to_string(),
        ));
    }
    let lead = pan.lead_pillar();
    let xun_shou = get_xun_shou(lead);
    if heaven == HeavenlyStem::Geng && earth_palace_of(pan, xun_shou, lead) == Some(p) {
        hits.push(hit(
            lore::TIAN_YI_FU_GONG,
            Some(p),
            format!(
                "Heaven 庚 lands over earth {} ({} xun head): Value Chief oppressed",
                xun_shou.hanja(),
                scope_word(pan.scope)
            ),
        ));
    }

    // 庚格: heaven 庚 over the earth-plate position of the stem of a pillar at or above the scope.
    if heaven == HeavenlyStem::Geng {
        let pillars = match pan.scope {
            PlateScope::Year => 1,
            PlateScope::Month => 2,
            PlateScope::Day => 3,
            PlateScope::Hour => 4,
        };
        for (info, pillar) in [
            (lore::NIAN_GE, pan.year_pillar),
            (lore::YUE_GE, pan.month_pillar),
            (lore::RI_GE, pan.day_pillar),
            (lore::SHI_GE, pan.hour_pillar),
        ]
        .into_iter()
        .take(pillars)
        {
            if earth_palace_of(pan, pillar.stem, pillar) == Some(p) {
                hits.push(hit(
                    info,
                    Some(p),
                    format!("庚 over the position of {}", pillar.stem.hanja()),
                ));
            }
        }
    }

    hits
}

/// Compute every insight of a plate.
pub fn analyze_plate(pan: &QimenPan) -> QimenInsights {
    let hour_void = void_info(pan.hour_pillar);
    let day_void = void_info(pan.day_pillar);
    let lead = pan.lead_pillar();
    let lead_void = void_info(lead);

    let horse_b = horse_branch(lead.branch);
    let horse_palace = Some(lore::palace_of_branch(horse_b));

    let envoy_palace = pan.value_envoy_door.and_then(|door| {
        pan.palaces
            .iter()
            .find(|p| p.door == Some(door))
            .map(|p| p.palace)
    });

    let mut patterns = plate_patterns(pan);
    for state in &pan.palaces {
        patterns.extend(palace_patterns(pan, state, envoy_palace));
    }

    let palaces = pan
        .palaces
        .iter()
        .map(|state| {
            let door_score = state.door.map(lore::door_score).unwrap_or(0);
            let star_score = state.star.map(lore::star_score).unwrap_or(0);
            let deity_score = state.deity.map(lore::deity_score).unwrap_or(0);
            let hour_void_here = hour_void.palaces.contains(&state.palace);
            let day_void_here = day_void.palaces.contains(&state.palace);
            let lead_void_here = lead_void.palaces.contains(&state.palace);

            // A void palace keeps only half of what its door, star and deity promise.
            let mut score = door_score + star_score + deity_score;
            if lead_void_here || (pan.scope == PlateScope::Hour && day_void_here) {
                score /= 2;
            }

            let door_oppresses_palace = state
                .door
                .map(|d| lore::door_element(d).controls() == lore::palace_element(state.palace))
                .unwrap_or(false);
            if door_oppresses_palace {
                score -= 2;
            }

            let here: Vec<&PatternHit> = patterns
                .iter()
                .filter(|h| h.palace == Some(state.palace))
                .collect();
            for h in &here {
                score += match h.kind {
                    PatternKind::Auspicious => 2,
                    PatternKind::Inauspicious => -2,
                };
            }

            PalaceReading {
                palace: state.palace,
                earth_stem: state.earth_stem,
                heaven_stem: state.heaven_stem,
                door: state.door,
                star: state.star,
                deity: state.deity,
                lodged_earth_stem: state.lodged_earth_stem,
                lodged_heaven_stem: state.lodged_heaven_stem,
                lodged_star: state.lodged_star,
                hidden_stem: state.hidden_stem,
                door_score,
                star_score,
                deity_score,
                hour_void: hour_void_here,
                day_void: day_void_here,
                lead_void: lead_void_here,
                horse: horse_palace == Some(state.palace),
                door_oppresses_palace,
                patterns: here.iter().map(|h| h.id.clone()).collect(),
                score,
                verdict: Verdict::from_score(f64::from(score)),
                stem_pairs: stem_pair_hits(state),
            }
        })
        .collect();

    QimenInsights {
        self_palace: earth_palace_of(pan, pan.day_pillar.stem, pan.day_pillar),
        event_palace: earth_palace_of(pan, lead.stem, lead),
        envoy_palace,
        hour_void,
        day_void,
        lead_void,
        horse_branch: Some(horse_b),
        horse_palace,
        patterns,
        palaces,
    }
}
