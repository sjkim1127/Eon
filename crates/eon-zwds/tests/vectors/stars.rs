//! Spec vectors 5.1 (natal stars, both schools) and 5.2 (中州派 四化).

use std::collections::BTreeMap;

use eon_zwds::{SiHuaType, ZwdsChart};

use super::support::*;

fn check_stars(id: &str, chart: &ZwdsChart, expected: &serde_json::Value) {
    let expected: BTreeMap<String, String> = serde_json::from_value(expected.clone()).unwrap();
    let actual: BTreeMap<String, String> = expected
        .keys()
        .map(|name| {
            let at = star_palace(chart, name).map_or_else(|| "-".to_string(), branch);
            (name.clone(), at)
        })
        .collect();
    assert_eq!(actual, expected, "{id}");
}

#[test]
fn natal_stars_and_masters_match_the_reference_in_both_schools() {
    for v in jsonl(include_str!("../fixtures/vectors/natal_stars.jsonl")) {
        let id = text(&v, "id");
        let t = v["t"].as_u64().unwrap() as u32;
        for (school, options) in [("standard", standard()), ("zhongzhou", zhongzhou())] {
            let c = chart(text(&v, "lunar"), t, text(&v, "gender"), options);
            assert_eq!(branch(c.soul_idx), text(&v, "ming"), "{id}");
            check_stars(&format!("{id} {school}"), &c, &v[school]);
            // Eon writes 祿存 with the simplified 禄.
            let masters = [c.soul_master, c.body_master].map(|s| s.hanja().replace('禄', "祿"));
            let expected: Vec<String> =
                serde_json::from_value(v[format!("{school}_masters")].clone()).unwrap();
            assert_eq!(masters.to_vec(), expected, "{id} {school}");
        }
    }
}

#[test]
fn each_school_places_only_its_own_stars() {
    for v in jsonl(include_str!("../fixtures/vectors/natal_stars.jsonl")) {
        let t = v["t"].as_u64().unwrap() as u32;
        let standard = chart(text(&v, "lunar"), t, text(&v, "gender"), standard());
        for name in ["龍德", "截空", "大耗"] {
            assert_eq!(star_palace(&standard, name), None, "{name}");
        }
        let zhongzhou = chart(text(&v, "lunar"), t, text(&v, "gender"), zhongzhou());
        for name in ["截路", "空亡"] {
            assert_eq!(star_palace(&zhongzhou, name), None, "{name}");
        }
        assert!(star_palace(&zhongzhou, "劫殺").is_some());
        let renamed = |c: &ZwdsChart, name: &str| {
            c.palaces
                .iter()
                .filter(|p| p.twelve_gods.unwrap().sui_qian.hanja() == name)
                .count()
        };
        assert_eq!(
            (renamed(&standard, "大耗"), renamed(&standard, "歲破")),
            (1, 0)
        );
        assert_eq!(
            (renamed(&zhongzhou, "大耗"), renamed(&zhongzhou, "歲破")),
            (0, 1)
        );
    }
}

#[test]
fn zhongzhou_si_hua_matches_the_reference() {
    const TYPES: [(&str, SiHuaType); 4] = [
        ("祿", SiHuaType::HuaLu),
        ("權", SiHuaType::HuaQuan),
        ("科", SiHuaType::HuaKe),
        ("忌", SiHuaType::HuaJi),
    ];
    for v in jsonl(include_str!("../fixtures/vectors/zhongzhou_sihua.jsonl")) {
        let id = text(&v, "id");
        let t = v["t"].as_u64().unwrap() as u32;
        for (column, options) in [("standard", standard()), ("zhongzhou_fortel", zhongzhou())] {
            let c = chart(text(&v, "lunar"), t, text(&v, "gender"), options);
            for (name, sihua) in TYPES {
                let tagged: Vec<String> = c
                    .palaces
                    .iter()
                    .flat_map(|p| {
                        p.stars
                            .iter()
                            .filter(|s| s.si_hua == Some(sihua))
                            .map(|s| format!("{}@{}", s.star.hanja(), branch(p.index)))
                    })
                    .collect();
                assert_eq!(tagged, [text(&v[column], name)], "{id} {column} {name}");
            }
        }
    }
}
