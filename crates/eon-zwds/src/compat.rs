//! 合盤 (two-chart comparison) for Zi Wei Dou Shu.
//!
//! The module reports what a pair of charts shows and gives **no score or verdict**: there is no
//! canonical 合盤 score. It reads two things:
//!
//! 1. 飛星 across charts: the stems of each person's 命宮 and 夫妻宮 are flown into the *other*
//!    person's chart (each stem gives 化祿·化權·化科·化忌, each landing on the palace that holds the
//!    transformed star in the other chart). This is the usual 合盤 technique ("A 的命宮化忌入 B 的
//!    夫妻宮").
//! 2. Star overlaps: stars that stand in both people's 命宮/夫妻宮 (and across 命宮 ↔ 夫妻宮).

use crate::types::{PalaceName, SiHuaType, ZwdsChart, ZwdsStar};
use serde::{Deserialize, Serialize};

/// Which person of the pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Person {
    A,
    B,
}

/// One transformation flown from a palace stem of one chart into the other chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrossSiHuaHit {
    /// Person whose stem is flying.
    pub from_person: Person,
    /// Palace (of `from_person`'s chart) whose stem flies.
    pub from_palace: PalaceName,
    /// Heavenly stem of that palace.
    pub stem_hanja: String,
    pub sihua_type: SiHuaType,
    pub star: ZwdsStar,
    /// Palace of the *other* person's chart where the transformed star stands.
    pub to_palace: PalaceName,
}

/// Stars standing in both of two compared palaces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarOverlap {
    pub palace_a: PalaceName,
    pub palace_b: PalaceName,
    pub shared_stars: Vec<ZwdsStar>,
}

/// Result of [`compare_charts`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZwdsCompatibility {
    /// 命宮 / 夫妻宮 stems of A flown into B's chart.
    pub a_to_b: Vec<CrossSiHuaHit>,
    /// 命宮 / 夫妻宮 stems of B flown into A's chart.
    pub b_to_a: Vec<CrossSiHuaHit>,
    /// Shared stars in 命宮 ↔ 命宮, 夫妻宮 ↔ 夫妻宮, A 命宮 ↔ B 夫妻宮 and A 夫妻宮 ↔ B 命宮.
    pub overlaps: Vec<StarOverlap>,
    pub summary: String,
    /// States what the comparison contains and what it leaves out.
    pub method_note: String,
}

/// Palaces whose stems are flown across the charts.
pub const SOURCE_PALACES: [PalaceName; 2] = [PalaceName::Ming, PalaceName::Fuqi];

/// Fly the stems of `SOURCE_PALACES` of `from` into `to`.
pub fn cross_si_hua(from: &ZwdsChart, person: Person, to: &ZwdsChart) -> Vec<CrossSiHuaHit> {
    let mut hits = Vec::new();
    for palace in SOURCE_PALACES {
        let idx = from.palace_index_of(palace);
        let stem = from.palace_stem(idx);
        for landing in to.si_hua_landings_for_stem_with(stem, from.options.school) {
            hits.push(CrossSiHuaHit {
                from_person: person,
                from_palace: palace,
                stem_hanja: stem.hanja().to_string(),
                sihua_type: landing.sihua_type,
                star: landing.star,
                to_palace: landing.palace_name,
            });
        }
    }
    hits
}

fn overlap(
    a: &ZwdsChart,
    palace_a: PalaceName,
    b: &ZwdsChart,
    palace_b: PalaceName,
) -> StarOverlap {
    let stars_b: Vec<ZwdsStar> = b.palace(palace_b).stars.iter().map(|s| s.star).collect();
    let shared_stars = a
        .palace(palace_a)
        .stars
        .iter()
        .map(|s| s.star)
        .filter(|s| stars_b.contains(s))
        .collect();
    StarOverlap {
        palace_a,
        palace_b,
        shared_stars,
    }
}

/// Compare two charts (see the module docs for the method and its limits).
pub fn compare_charts(a: &ZwdsChart, b: &ZwdsChart) -> ZwdsCompatibility {
    let a_to_b = cross_si_hua(a, Person::A, b);
    let b_to_a = cross_si_hua(b, Person::B, a);

    let overlaps = vec![
        overlap(a, PalaceName::Ming, b, PalaceName::Ming),
        overlap(a, PalaceName::Fuqi, b, PalaceName::Fuqi),
        overlap(a, PalaceName::Ming, b, PalaceName::Fuqi),
        overlap(a, PalaceName::Fuqi, b, PalaceName::Ming),
    ];

    let flights: Vec<&CrossSiHuaHit> = a_to_b.iter().chain(&b_to_a).collect();
    let mut into_core: Vec<String> = flights
        .iter()
        .filter(|h| matches!(h.to_palace, PalaceName::Ming | PalaceName::Fuqi))
        .map(|h| {
            format!(
                "{}'s {} stem sends {} ({}) into {}'s {}",
                person_label(h.from_person),
                h.from_palace.hanja(),
                h.sihua_type.emoji(),
                h.star.hanja(),
                person_label(match h.from_person {
                    Person::A => Person::B,
                    Person::B => Person::A,
                }),
                h.to_palace.hanja(),
            )
        })
        .collect();
    if into_core.is_empty() {
        into_core.push("none".to_string());
    }
    let shared: usize = overlaps.iter().map(|o| o.shared_stars.len()).sum();
    let summary = format!(
        "{} cross-chart transformations; into 命宮/夫妻宮: {}; {} shared star(s) across 命宮/夫妻宮.",
        flights.len(),
        into_core.join("; "),
        shared
    );

    ZwdsCompatibility {
        a_to_b,
        b_to_a,
        overlaps,
        summary,
        method_note: "Cross-chart 四化 flights from the 命宮 and 夫妻宮 stems, and shared stars. No score or verdict is given.".to_string(),
    }
}

fn person_label(p: Person) -> &'static str {
    match p {
        Person::A => "A",
        Person::B => "B",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::lunar_to_birth_info;
    use crate::chart::build_chart_from_lunar;
    use eon_core::birth::{BirthInfo, Gender};

    fn chart(year: i32, month: u32, day: u32, hour: u32, gender: Gender) -> ZwdsChart {
        let lunar = lunar_to_birth_info(year, month, day, false, hour);
        let birth = BirthInfo::solar(year, 1, 1, hour, 0).with_gender(gender);
        build_chart_from_lunar(&lunar, &birth).unwrap()
    }

    #[test]
    fn cross_flights_land_where_the_other_charts_stars_stand() {
        let a = chart(1990, 4, 21, 10, Gender::Male);
        let b = chart(1984, 6, 1, 20, Gender::Female);
        let r = compare_charts(&a, &b);
        // 2 source palaces × 4 transformations, each direction.
        assert_eq!(r.a_to_b.len(), 8);
        assert_eq!(r.b_to_a.len(), 8);
        // A's 命宮 stem is 戊 (子 palace of a 庚 year): 化祿 貪狼. It must land in the palace
        // where B's chart holds 貪狼.
        let lu = r
            .a_to_b
            .iter()
            .find(|h| h.from_palace == PalaceName::Ming && h.sihua_type == SiHuaType::HuaLu)
            .unwrap();
        assert_eq!(lu.stem_hanja, "戊");
        assert_eq!(lu.star, ZwdsStar::TanLang);
        let tan_lang_in_b = b.star_palace(ZwdsStar::TanLang).unwrap();
        assert_eq!(b.palace_name_at(tan_lang_in_b), lu.to_palace);
    }

    #[test]
    fn comparison_reports_facts_without_a_score() {
        let a = chart(1990, 4, 21, 10, Gender::Male);
        let b = chart(1984, 6, 1, 20, Gender::Female);
        let r = compare_charts(&a, &b);
        // Deterministic: the same pair yields the identical result.
        assert_eq!(r, compare_charts(&a, &b));
        let json = serde_json::to_string(&r).unwrap();
        for key in ["harmony_score", "supportive", "tense", "contribution"] {
            assert!(!json.contains(key), "{key} in {json}");
        }
        assert!(r.summary.starts_with("16 cross-chart transformations; "));
        // A chart compared with itself has overlapping stars in 命宮 ↔ 命宮.
        let same = compare_charts(&a, &a);
        assert_eq!(
            same.overlaps[0].shared_stars.len(),
            a.palace(PalaceName::Ming).stars.len()
        );
    }
}
