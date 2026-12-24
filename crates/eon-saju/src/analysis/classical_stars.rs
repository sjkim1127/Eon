//! Tables and detection of the classical spirit markers (神煞) from `TiandeHe` to `Gejiao`, and
//! the 天德 target they share with `Tiande`.
//!
//! Sources: 三命通會 (卷二, 卷三, 卷五, 卷六, 卷八), 淵海子平 and 神峰通考 for the classical rules.
//! 國印貴人, 血刃, 十靈, 六秀, 披麻 and 童子煞 follow permissively licensed implementations (see
//! `THIRD_PARTY_NOTICES.md`). 天官貴人 and 童子煞 are folk verses.
//!
//! Every present natal pillar is tested, the one holding the anchor included, unless the rule
//! names its pillars. A missing hour pillar is never referred to.

use crate::analysis::spirit_markers::{
    FoundMarker, PillarPosition, SpiritMarker, SpiritMarkerAnalysis,
};
use crate::core::branch::{EarthlyBranch, Season};
use crate::core::element::{Element, Polarity};
use crate::core::ganzi::GanZi;
use crate::core::pillars::FourPillars;
use crate::core::stem::HeavenlyStem;

/// What 天德 names in a month: a stem in eight months, a branch in four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TiandeTarget {
    Stem(HeavenlyStem),
    Branch(EarthlyBranch),
}

/// 天德 by month branch. 神峰通考: 「正丁二坤，三壬四辛，五乾六甲，七癸八寅，九丙十乙，子巽丑庚」,
/// where 坤 is 申, 乾 is 亥 and 巽 is 巳.
pub(crate) fn tiande_target(month_branch: EarthlyBranch) -> TiandeTarget {
    use EarthlyBranch as B;
    use HeavenlyStem as S;
    use TiandeTarget::{Branch, Stem};
    match month_branch {
        B::Yin => Stem(S::Ding),
        B::Mao => Branch(B::Shen),
        B::Chen => Stem(S::Ren),
        B::Si => Stem(S::Xin),
        B::Wu => Branch(B::Hai),
        B::Wei => Stem(S::Jia),
        B::Shen => Stem(S::Gui),
        B::You => Branch(B::Yin),
        B::Xu => Stem(S::Bing),
        B::Hai => Stem(S::Yi),
        B::Zi => Branch(B::Si),
        B::Chou => Stem(S::Geng),
    }
}

/// 五合 partner of a stem: 甲己, 乙庚, 丙辛, 丁壬, 戊癸.
fn stem_partner(stem: HeavenlyStem) -> HeavenlyStem {
    HeavenlyStem::from_index(i32::from(stem.index()) + 5)
}

/// 六合 partner of a branch: 子丑, 寅亥, 卯戌, 辰酉, 巳申, 午未.
fn branch_partner(branch: EarthlyBranch) -> EarthlyBranch {
    EarthlyBranch::from_index(1 - i32::from(branch.index()))
}

/// The branch `steps` after `branch`.
fn shifted(branch: EarthlyBranch, steps: i32) -> EarthlyBranch {
    EarthlyBranch::from_index(i32::from(branch.index()) + steps)
}

/// Natal pillars in order, without the hour pillar when the birth time is unknown.
pub(crate) fn natal_pillars(pillars: &FourPillars) -> Vec<(PillarPosition, GanZi)> {
    let mut natal = vec![
        (PillarPosition::Year, pillars.year),
        (PillarPosition::Month, pillars.month),
        (PillarPosition::Day, pillars.day),
    ];
    if let Some(hour) = pillars.hour {
        natal.push((PillarPosition::Hour, hour));
    }
    natal
}

fn hanja_of<const N: usize>(branches: [EarthlyBranch; N]) -> String {
    branches.iter().map(|b| b.hanja()).collect()
}

fn hanja_of_stems(stems: &[HeavenlyStem]) -> String {
    stems.iter().map(|s| s.hanja()).collect()
}

struct Hit {
    marker: SpiritMarker,
    position: PillarPosition,
    is_stem: bool,
    /// Every rule that fired for this marker at this position
    basis: Vec<String>,
}

/// Matches collected pillar by pillar, one entry for each `(marker, position)`.
struct Hits {
    natal: Vec<(PillarPosition, GanZi)>,
    found: Vec<Hit>,
}

impl Hits {
    fn add(&mut self, marker: SpiritMarker, position: PillarPosition, is_stem: bool, basis: &str) {
        match self
            .found
            .iter_mut()
            .find(|h| h.marker == marker && h.position == position)
        {
            Some(hit) => {
                if !hit.basis.iter().any(|b| b == basis) {
                    hit.basis.push(basis.to_string());
                }
            }
            None => self.found.push(Hit {
                marker,
                position,
                is_stem,
                basis: vec![basis.to_string()],
            }),
        }
    }

    /// Marks every natal pillar whose branch is one of `targets`.
    fn branches(&mut self, marker: SpiritMarker, targets: &[EarthlyBranch], basis: &str) {
        for (position, pillar) in self.natal.clone() {
            if targets.contains(&pillar.branch) {
                self.add(marker, position, false, basis);
            }
        }
    }

    /// Marks every natal pillar whose stem is one of `targets`.
    fn stems(&mut self, marker: SpiritMarker, targets: &[HeavenlyStem], basis: &str) {
        for (position, pillar) in self.natal.clone() {
            if targets.contains(&pillar.stem) {
                self.add(marker, position, true, basis);
            }
        }
    }

    /// Marks the pillars at `positions` whose whole GanZi is in `list` (Hanja).
    fn pillar_list(
        &mut self,
        marker: SpiritMarker,
        positions: &[PillarPosition],
        list: &[&str],
        rule: &str,
    ) {
        for (position, pillar) in self.natal.clone() {
            let name = pillar.hanja();
            if positions.contains(&position) && list.contains(&name.as_str()) {
                let basis = format!("{} pillar {name}: {rule}", position.hangul().to_lowercase());
                self.add(marker, position, false, &basis);
            }
        }
    }
}

/// Detections in a fixed order (variant order, then pillar order), deduplicated. The text is the
/// rule that fired; several rules for one `(marker, position)` are joined with `"; "`.
pub(crate) fn detect(pillars: &FourPillars) -> Vec<(FoundMarker, String)> {
    let mut hits = Hits {
        natal: natal_pillars(pillars),
        found: Vec::new(),
    };

    month_anchored(&mut hits, pillars);
    stem_anchored(&mut hits, pillars);
    year_anchored(&mut hits, pillars);
    day_pillar_lists(&mut hits);
    season_rules(&mut hits, pillars);
    stem_triples(&mut hits);
    day_hour_rules(&mut hits, pillars);

    hits.found
        .sort_by_key(|h| (h.marker as u8, h.position as u8));
    hits.found
        .into_iter()
        .map(|h| {
            let found = FoundMarker {
                marker: h.marker,
                position: h.position,
                is_stem: h.is_stem,
            };
            (found, h.basis.join("; "))
        })
        .collect()
}

/// 天德合, 月德合, 血刃 and 德秀貴人.
fn month_anchored(hits: &mut Hits, pillars: &FourPillars) {
    use EarthlyBranch as B;
    use HeavenlyStem as S;
    let month = pillars.month.branch;
    let anchor = format!("month branch {}", month.hanja());

    match tiande_target(month) {
        TiandeTarget::Stem(stem) => {
            let partner = stem_partner(stem);
            let basis = format!(
                "{anchor}: 天德 {}, 天德合 = {}",
                stem.hanja(),
                partner.hanja()
            );
            hits.stems(SpiritMarker::TiandeHe, &[partner], &basis);
        }
        TiandeTarget::Branch(branch) => {
            let partner = branch_partner(branch);
            let basis = format!(
                "{anchor}: 天德 {}, 天德合 = {}",
                branch.hanja(),
                partner.hanja()
            );
            hits.branches(SpiritMarker::TiandeHe, &[partner], &basis);
        }
    }

    let yuede = SpiritMarkerAnalysis::get_yuede_stem(month);
    let partner = stem_partner(yuede);
    let basis = format!(
        "{anchor}: 月德 {}, 月德合 = {}",
        yuede.hanja(),
        partner.hanja()
    );
    hits.stems(SpiritMarker::YuedeHe, &[partner], &basis);

    // 子..亥
    const XUEREN: [EarthlyBranch; 12] = [
        B::Wu,
        B::Zi,
        B::Chou,
        B::Wei,
        B::Yin,
        B::Shen,
        B::Mao,
        B::You,
        B::Chen,
        B::Xu,
        B::Si,
        B::Hai,
    ];
    let target = XUEREN[usize::from(month.index())];
    let basis = format!("{anchor}: 血刃 = {}", target.hanja());
    hits.branches(SpiritMarker::Xueren, &[target], &basis);

    // 三合 frame of the month: (name, 德 stems, 秀 stems)
    let (frame, de, xiu): (&str, &[HeavenlyStem], &[HeavenlyStem]) = match month {
        B::Yin | B::Wu | B::Xu => ("寅午戌", &[S::Bing, S::Ding], &[S::Wu, S::Gui]),
        B::Shen | B::Zi | B::Chen => (
            "申子辰",
            &[S::Ren, S::Gui, S::Wu, S::Ji],
            &[S::Bing, S::Xin, S::Jia, S::Ji],
        ),
        B::Si | B::You | B::Chou => ("巳酉丑", &[S::Geng, S::Xin], &[S::Yi, S::Geng]),
        B::Hai | B::Mao | B::Wei => ("亥卯未", &[S::Jia, S::Yi], &[S::Ding, S::Ren]),
    };
    let basis = format!(
        "{anchor} ({frame}): 德 = {}, 秀 = {}",
        hanja_of_stems(de),
        hanja_of_stems(xiu)
    );
    hits.stems(SpiritMarker::Dexiu, &[de, xiu].concat(), &basis);
}

/// 國印, 飛刃, 流霞, 福星, 天廚 and 天官, anchored on the day stem or on the day and year stems.
fn stem_anchored(hits: &mut Hits, pillars: &FourPillars) {
    use EarthlyBranch as B;
    // All tables run 甲..癸.
    const GUOYIN: [EarthlyBranch; 10] = [
        B::Xu,
        B::Hai,
        B::Chou,
        B::Yin,
        B::Chou,
        B::Yin,
        B::Chen,
        B::Si,
        B::Wei,
        B::Shen,
    ];
    // Opposite of the 羊刃 (祿前一辰) of the day stem.
    const FEIREN: [EarthlyBranch; 10] = [
        B::You,
        B::Xu,
        B::Zi,
        B::Chou,
        B::Zi,
        B::Chou,
        B::Mao,
        B::Chen,
        B::Wu,
        B::Wei,
    ];
    const LIUXIA: [EarthlyBranch; 10] = [
        B::You,
        B::Xu,
        B::Wei,
        B::Shen,
        B::Si,
        B::Wu,
        B::Chen,
        B::Mao,
        B::Hai,
        B::Yin,
    ];
    const FUXING: [&[EarthlyBranch]; 10] = [
        &[B::Yin, B::Zi],
        &[B::Chou, B::Mao],
        &[B::Yin, B::Zi],
        &[B::Hai],
        &[B::Shen],
        &[B::Wei],
        &[B::Wu],
        &[B::Si],
        &[B::Chen],
        &[B::Chou, B::Mao],
    ];
    const TIANCHU: [EarthlyBranch; 10] = [
        B::Si,
        B::Wu,
        B::Si,
        B::Wu,
        B::Shen,
        B::You,
        B::Hai,
        B::Zi,
        B::Yin,
        B::Mao,
    ];
    const TIANGUAN: [EarthlyBranch; 10] = [
        B::Wei,
        B::Chen,
        B::Si,
        B::You,
        B::Xu,
        B::Mao,
        B::Chou,
        B::Shen,
        B::Yin,
        B::Wu,
    ];

    let day = usize::from(pillars.day.stem.index());
    let day_anchor = format!("day stem {}", pillars.day.stem.hanja());
    for (marker, table) in [
        (SpiritMarker::Feiren, &FEIREN),
        (SpiritMarker::Liuxia, &LIUXIA),
        (SpiritMarker::Tianguan, &TIANGUAN),
    ] {
        let basis = format!("{day_anchor}: {} = {}", marker.hanja(), table[day].hanja());
        hits.branches(marker, &[table[day]], &basis);
    }

    for (label, stem) in [("day", pillars.day.stem), ("year", pillars.year.stem)] {
        let index = usize::from(stem.index());
        let anchor = format!("{label} stem {}", stem.hanja());
        for (marker, table) in [
            (SpiritMarker::Guoyin, &GUOYIN),
            (SpiritMarker::Tianchu, &TIANCHU),
        ] {
            let basis = format!("{anchor}: {} = {}", marker.hanja(), table[index].hanja());
            hits.branches(marker, &[table[index]], &basis);
        }

        let fuxing = FUXING[index];
        let targets: String = fuxing.iter().map(|b| b.hanja()).collect();
        let basis = format!(
            "{anchor}: 福星貴人 = {targets} (甲丙相邀 verse, with 卯 for 乙 and 癸 as in shunshi-bazi-core)"
        );
        hits.branches(SpiritMarker::Fuxing, fuxing, &basis);
    }
}

/// 詞館, 紅鸞, 天喜, 勾, 絞, 元辰, 喪門, 弔客 and 披麻.
fn year_anchored(hits: &mut Hits, pillars: &FourPillars) {
    use EarthlyBranch as B;
    let year = pillars.year;
    let yb = i32::from(year.branch.index());
    let anchor = format!("year branch {}", year.branch.hanja());

    // 詞館: the 臨官 branch of the element of the year pillar's 納音, and the pillar that makes
    // it 正詞館.
    let element = year.nayin().element();
    let (branch, proper) = match element {
        Element::Metal => (B::Shen, "壬申"),
        Element::Wood => (B::Yin, "庚寅"),
        Element::Water => (B::Hai, "癸亥"),
        Element::Earth => (B::Hai, "丁亥"),
        Element::Fire => (B::Si, "乙巳"),
    };
    for (position, pillar) in hits.natal.clone() {
        if position == PillarPosition::Year || pillar.branch != branch {
            continue;
        }
        let mut basis = format!(
            "year pillar {} 納音 {}: 詞館 = {}",
            year.hanja(),
            element.hanja(),
            branch.hanja()
        );
        if pillar.hanja() == proper {
            basis.push_str(&format!("; 正詞館 ({proper})"));
        }
        hits.add(SpiritMarker::Ciguan, position, false, &basis);
    }

    // 勾, 絞 and 元辰 turn with the polarity of the year stem and the gender.
    let forward = (year.stem.polarity() == Polarity::Yang) == pillars.gender.is_male();
    let turn = format!(
        "year stem {}, {}: {}",
        year.stem.hanja(),
        if pillars.gender.is_male() {
            "male"
        } else {
            "female"
        },
        if forward { "forward" } else { "backward" }
    );
    let sign = if forward { 1 } else { -1 };
    for (marker, steps) in [
        (SpiritMarker::Gousha, 3 * sign),
        (SpiritMarker::Jiaosha, -3 * sign),
        (SpiritMarker::Yuanchen, if forward { 7 } else { 5 }),
    ] {
        let target = shifted(year.branch, steps);
        let basis = format!("{anchor} ({turn}): {} = {}", marker.hanja(), target.hanja());
        hits.branches(marker, &[target], &basis);
    }

    for (marker, target) in [
        (SpiritMarker::Hongluan, EarthlyBranch::from_index(3 - yb)),
        (SpiritMarker::Tianxi, EarthlyBranch::from_index(9 - yb)),
        (SpiritMarker::Sangmen, shifted(year.branch, 2)),
        (SpiritMarker::Diaoke, shifted(year.branch, -2)),
        (SpiritMarker::Pima, shifted(year.branch, -3)),
    ] {
        let basis = format!("{anchor}: {} = {}", marker.hanja(), target.hanja());
        hits.branches(marker, &[target], &basis);
    }
}

/// Markers that are a fixed list of pillars.
fn day_pillar_lists(hits: &mut Hits) {
    use PillarPosition::{Day, Hour};
    hits.pillar_list(
        SpiritMarker::Jinshen,
        &[Day, Hour],
        &["乙丑", "己巳", "癸酉"],
        "金神 pillar",
    );
    let day_lists: [(SpiritMarker, &[&str]); 8] = [
        (
            SpiritMarker::JinshenAdvance,
            &["甲子", "己卯", "甲午", "己酉"],
        ),
        (
            SpiritMarker::Yinchayangcuo,
            &[
                "丙子", "丁丑", "戊寅", "辛卯", "壬辰", "癸巳", "丙午", "丁未", "戊申", "辛酉",
                "壬戌", "癸亥",
            ],
        ),
        (
            SpiritMarker::Shiedabai,
            &[
                "壬申", "庚辰", "辛巳", "丁亥", "己丑", "丙申", "戊戌", "甲辰", "乙巳", "癸亥",
            ],
        ),
        (
            SpiritMarker::Guluan,
            &[
                "乙巳", "丙午", "戊申", "辛亥", "壬子", "甲寅", "丁巳", "戊午",
            ],
        ),
        (
            SpiritMarker::Shiling,
            &[
                "乙亥", "癸未", "庚寅", "丁酉", "壬寅", "甲辰", "庚戌", "辛亥", "丙辰", "戊午",
            ],
        ),
        (
            SpiritMarker::Liuxiu,
            &["戊子", "己丑", "丙午", "丁未", "戊午", "己未"],
        ),
        (
            SpiritMarker::Bazhuan,
            &[
                "戊戌", "丁未", "癸丑", "甲寅", "乙卯", "己未", "庚申", "辛酉",
            ],
        ),
        (
            SpiritMarker::Jiuchou,
            &[
                "己卯", "壬午", "乙酉", "戊子", "辛卯", "己酉", "壬子", "乙卯", "戊午", "辛酉",
            ],
        ),
    ];
    for (marker, list) in day_lists {
        let rule = format!("one of the {} days", marker.hanja());
        hits.pillar_list(marker, &[Day], list, &rule);
    }
}

/// 天赦, 四廢, 天轉, 地轉 and 童子煞 turn with the season of the month branch.
fn season_rules(hits: &mut Hits, pillars: &FourPillars) {
    use EarthlyBranch as B;
    let season = pillars.month.branch.season();
    // Days of 天赦, 四廢, 天轉 and 地轉 in this season.
    let (name, tianshe, sifei, tianzhuan, dizhuan): (&str, &str, [&str; 2], &str, &str) =
        match season {
            Season::Spring => ("spring", "戊寅", ["庚申", "辛酉"], "乙卯", "辛卯"),
            Season::Summer => ("summer", "甲午", ["壬子", "癸亥"], "丙午", "戊午"),
            Season::Autumn => ("autumn", "戊申", ["甲寅", "乙卯"], "辛酉", "癸酉"),
            Season::Winter => ("winter", "甲子", ["丙午", "丁巳"], "壬子", "丙子"),
        };
    let day = [PillarPosition::Day];
    let tianshe = [tianshe];
    let tianzhuan = [tianzhuan];
    let dizhuan = [dizhuan];
    for (marker, list) in [
        (SpiritMarker::Tianshe, &tianshe[..]),
        (SpiritMarker::Sifei, &sifei[..]),
        (SpiritMarker::Tianzhuan, &tianzhuan[..]),
        (SpiritMarker::Dizhuan, &dizhuan[..]),
    ] {
        let rule = format!("{} day of {name}", marker.hanja());
        hits.pillar_list(marker, &day, list, &rule);
    }

    // 童子煞: the branches of the season or of the year 納音 element mark the day and hour.
    let by_season: &[EarthlyBranch] = match season {
        Season::Spring | Season::Autumn => &[B::Yin, B::Zi],
        Season::Summer | Season::Winter => &[B::Mao, B::Wei, B::Chen],
    };
    let element = pillars.year.nayin().element();
    let by_nayin = match element {
        Element::Metal | Element::Wood => [B::Wu, B::Mao],
        Element::Water | Element::Fire => [B::You, B::Xu],
        Element::Earth => [B::Chen, B::Si],
    };
    let season_basis = format!(
        "month branch {} ({name}): 童子煞 = {}",
        pillars.month.branch.hanja(),
        by_season.iter().map(|b| b.hanja()).collect::<String>()
    );
    let nayin_basis = format!(
        "year pillar {} 納音 {}: 童子煞 = {}",
        pillars.year.hanja(),
        element.hanja(),
        hanja_of(by_nayin)
    );
    for (position, pillar) in hits.natal.clone() {
        if !matches!(position, PillarPosition::Day | PillarPosition::Hour) {
            continue;
        }
        for (targets, basis) in [(by_season, &season_basis), (&by_nayin[..], &nayin_basis)] {
            if targets.contains(&pillar.branch) {
                hits.add(SpiritMarker::Tongzi, position, false, basis);
            }
        }
    }
}

/// 三奇: three adjacent stems, in order or exactly reversed.
fn stem_triples(hits: &mut Hits) {
    use HeavenlyStem as S;
    const SETS: [[HeavenlyStem; 3]; 3] = [
        [S::Jia, S::Wu, S::Geng],
        [S::Yi, S::Bing, S::Ding],
        [S::Ren, S::Gui, S::Xin],
    ];
    for window in hits.natal.clone().windows(3) {
        let stems = [window[0].1.stem, window[1].1.stem, window[2].1.stem];
        for set in SETS {
            let direction = if stems == set {
                "forward"
            } else if stems == [set[2], set[1], set[0]] {
                "reversed"
            } else {
                continue;
            };
            let basis = format!(
                "{}-{}-{} stems {}: 三奇 {} {direction}",
                window[0].0.hangul().to_lowercase(),
                window[1].0.hangul().to_lowercase(),
                window[2].0.hangul().to_lowercase(),
                hanja_of_stems(&stems),
                hanja_of_stems(&set)
            );
            for (position, _) in window {
                hits.add(SpiritMarker::Sanqi, *position, true, &basis);
            }
        }
    }
}

/// 拱祿 and 隔角 read the day and hour pillars together.
fn day_hour_rules(hits: &mut Hits, pillars: &FourPillars) {
    use EarthlyBranch as B;
    let Some(hour) = pillars.hour else {
        return;
    };
    let day = pillars.day;

    const GONGLU: [(&str, &str); 5] = [
        ("戊辰", "戊午"),
        ("癸丑", "癸亥"),
        ("丁巳", "丁未"),
        ("己未", "己巳"),
        ("癸亥", "癸丑"),
    ];
    let pair = (day.hanja(), hour.hanja());
    if GONGLU.contains(&(pair.0.as_str(), pair.1.as_str())) {
        let basis = format!("day {} and hour {}: 拱祿 pair", pair.0, pair.1);
        hits.add(SpiritMarker::Gonglu, PillarPosition::Day, false, &basis);
        hits.add(SpiritMarker::Gonglu, PillarPosition::Hour, false, &basis);
    }

    const GEJIAO: [(EarthlyBranch, EarthlyBranch); 4] = [
        (B::Xu, B::Zi),
        (B::Chou, B::Mao),
        (B::Chen, B::Wu),
        (B::Wei, B::You),
    ];
    let separated = GEJIAO
        .iter()
        .any(|&(a, b)| (day.branch, hour.branch) == (a, b) || (day.branch, hour.branch) == (b, a));
    if separated {
        let basis = format!(
            "day branch {} and hour branch {}: one corner apart",
            day.branch.hanja(),
            hour.branch.hanja()
        );
        hits.add(SpiritMarker::Gejiao, PillarPosition::Hour, false, &basis);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pillars::SajuInput;
    use chrono::{TimeZone, Utc};
    use serde_json::Value;
    use std::collections::BTreeSet;

    /// The spec's tables in machine-readable form, written apart from the code above.
    const TABLES: &str = include_str!("../../tests/fixtures/shensha_tables.json");

    const POSITIONS: [&str; 4] = ["year", "month", "day", "hour"];

    fn strings(value: &Value) -> Vec<&str> {
        match value {
            Value::String(text) => vec![text.as_str()],
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        }
    }

    /// Positions (0 = year) that one rule of the table file marks in a chart.
    fn marked(rule: &Value, season: &str, p: &FourPillars) -> BTreeSet<usize> {
        let natal: Vec<GanZi> = natal_pillars(p).into_iter().map(|(_, g)| g).collect();
        let at = |test: &dyn Fn(usize, GanZi) -> bool| -> BTreeSet<usize> {
            natal
                .iter()
                .enumerate()
                .filter(|(i, g)| test(*i, **g))
                .map(|(i, _)| i)
                .collect()
        };
        let branch_in = |g: GanZi, list: &Value| strings(list).contains(&g.branch.hanja());
        let stem_in = |g: GanZi, list: &Value| strings(list).contains(&g.stem.hanja());
        let month = p.month.branch.hanja();
        let day_or_hour = |i: usize| i >= 2;

        if let Some(sets) = rule.get("sets") {
            let mut found = BTreeSet::new();
            for (start, window) in natal.windows(3).enumerate() {
                let stems: String = window.iter().map(|g| g.stem.hanja()).collect();
                let reversed: String = window.iter().rev().map(|g| g.stem.hanja()).collect();
                let sets = strings(sets);
                if sets.contains(&stems.as_str()) || sets.contains(&reversed.as_str()) {
                    found.extend(start..start + 3);
                }
            }
            return found;
        }
        if let Some(pairs) = rule.get("dayHourPillars") {
            let pair = p
                .hour
                .map(|h| serde_json::json!([p.day.hanja(), h.hanja()]));
            let listed = pair.is_some_and(|pair| pairs.as_array().unwrap().contains(&pair));
            return at(&|i, _| listed && day_or_hour(i));
        }
        if let Some(pairs) = rule.get("dayHourBranchPairsUnordered") {
            let listed = p.hour.is_some_and(|h| {
                pairs.as_array().unwrap().iter().any(|pair| {
                    let pair = strings(pair);
                    let (a, b) = (p.day.branch.hanja(), h.branch.hanja());
                    (pair[0], pair[1]) == (a, b) || (pair[0], pair[1]) == (b, a)
                })
            });
            return at(&|i, _| listed && i == 3);
        }
        if let Some(positions) = rule.get("pos") {
            let positions = strings(positions);
            let in_position = |i: usize| positions.contains(&POSITIONS[i]);
            if let Some(pillars) = rule.get("pillars") {
                return at(&|i, g| {
                    in_position(i) && strings(pillars).contains(&g.hanja().as_str())
                });
            }
            if let Some(by_nayin) = rule.get("byYearNayinElement") {
                let element = p.year.nayin().element().hanja();
                return at(&|i, g| {
                    in_position(i)
                        && (branch_in(g, &rule["bySeason"][season])
                            || branch_in(g, &by_nayin[element]))
                });
            }
            let list = &rule["bySeason"][season];
            return at(&|i, g| in_position(i) && strings(list).contains(&g.hanja().as_str()));
        }

        let table = &rule["table"];
        match rule["key"].as_str().unwrap() {
            "monthBranch" => {
                let target = &table[month];
                if let Some(stem) = target.get("stem") {
                    at(&|_, g| stem_in(g, stem))
                } else if let Some(branch) = target.get("branch") {
                    at(&|_, g| branch_in(g, branch))
                } else if rule["match"] == "stem" {
                    at(&|_, g| stem_in(g, target))
                } else {
                    at(&|_, g| branch_in(g, target))
                }
            }
            "monthTrine" => {
                let (_, stems) = table
                    .as_object()
                    .unwrap()
                    .iter()
                    .find(|(frame, _)| frame.contains(month))
                    .expect("every month is in a frame");
                at(&|_, g| stem_in(g, &stems["de"]) || stem_in(g, &stems["xiu"]))
            }
            "yearNayinElement" => {
                let target = &table[p.year.nayin().element().hanja()];
                at(&|i, g| i != 0 && branch_in(g, target))
            }
            "yearBranch" => {
                let forward = (p.year.stem.polarity() == Polarity::Yang) == p.gender.is_male();
                let table = match rule.get("table") {
                    Some(table) => table,
                    None if forward => &rule["forward(yangMale|yinFemale)"],
                    None => &rule["backward(yinMale|yangFemale)"],
                };
                let target = &table[p.year.branch.hanja()];
                at(&|_, g| branch_in(g, target))
            }
            key @ ("dayStem" | "dayStem|yearStem") => {
                let day = &table[p.day.stem.hanja()];
                let year = &table[p.year.stem.hanja()];
                let both = key == "dayStem|yearStem";
                at(&|_, g| branch_in(g, day) || (both && branch_in(g, year)))
            }
            other => panic!("unknown key {other}"),
        }
    }

    /// Every rule against the table file on 20,000 charts from a fixed linear congruential
    /// sequence.
    #[test]
    fn detection_matches_the_table_file() {
        let tables: Value = serde_json::from_str(TABLES).expect("table file");
        let rules: Vec<(&String, &Value)> = tables
            .as_object()
            .unwrap()
            .iter()
            .filter(|(name, _)| !name.starts_with('_'))
            .collect();
        assert_eq!(rules.len(), 36);
        let seasons = tables["_seasonByMonthBranch"].as_object().unwrap();

        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 33) % bound) as i32
        };
        let mut seen = BTreeSet::new();
        for _ in 0..20_000 {
            let mut ganzi = || GanZi::from_index(next(60));
            let (year, month, day, hour) = (ganzi(), ganzi(), ganzi(), ganzi());
            let p = FourPillars {
                year,
                month,
                day,
                hour: (next(8) != 0).then_some(hour),
                birth_time: Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap(),
                gender: if next(2) == 0 {
                    eon_core::Gender::Male
                } else {
                    eon_core::Gender::Female
                },
                raw_input: SajuInput::new_solar(2000, 1, 1, 12, 0),
                supplementary_pillars: Default::default(),
            };
            let season = seasons
                .iter()
                .find(|(_, months)| strings(months).contains(&p.month.branch.hanja()))
                .map(|(name, _)| name.as_str())
                .expect("every month has a season");

            let expected: BTreeSet<(String, usize)> = rules
                .iter()
                .flat_map(|(name, rule)| {
                    marked(rule, season, &p)
                        .into_iter()
                        .map(|position| ((*name).clone(), position))
                })
                .collect();
            let found = detect(&p);
            let detected: BTreeSet<(String, usize)> = found
                .iter()
                .map(|(f, _)| (format!("{:?}", f.marker), f.position as usize))
                .collect();
            assert_eq!(
                detected,
                expected,
                "{} {} {} {:?} {:?}",
                p.year.hanja(),
                p.month.hanja(),
                p.day.hanja(),
                p.hour.map(|h| h.hanja()),
                p.gender
            );
            assert_eq!(found.len(), detected.len(), "duplicate detections");
            seen.extend(detected.into_iter().map(|(name, _)| name));
        }
        assert_eq!(seen.len(), 36, "every marker occurs in the sample");
    }
}
