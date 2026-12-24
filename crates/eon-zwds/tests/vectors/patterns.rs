//! Spec vectors 5.6 to 5.10 (destiny patterns).

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use eon_zwds::{DestinyPattern, ZwdsChart};
use serde_json::Value;

use super::support::*;

/// The 62 natal keys of the reference; the other ten natal keys exist only in Eon.
const EON_ONLY: [&str; 10] = [
    "zi_fu_chao_yuan",
    "sha_gong_jie_zhao",
    "zi_fu_lian_wu_xiang",
    "shuang_lu_chao_yuan",
    "bai_guan_chao_gong",
    "xing_ji_jia_yin",
    "fan_shui_tao_hua",
    "yang_tuo_jia_ji",
    "huo_ling_jia_ming",
    "shuang_lu_shou_ming",
];
const LIMIT_ONLY: [&str; 2] = ["lu_shuai_ma_kun", "feng_yun_ji_hui"];

/// Reference hits Eon drops on purpose: the conditions of these patterns follow
/// 《紫微斗數全書》 or a modern reading where `x-iztro` is wider or different.
const BOOK_DEPARTURES: &[(&str, &str)] = &[
    ("1950-6-5 t8 f", "lu_ma_jiao_chi@申"),
    ("1982-5-26 t4 f", "xiong_su_chao_yuan!@寅"),
    ("1984-4-2 t8 f", "lu_ma_jiao_chi@寅"),
    ("1993-3-11 t5 m", "dan_chi_gui_chi@亥"),
    ("1960-3-1 t5 f", "dan_chi_gui_chi@亥"),
    ("2000-3-22 t1 m", "ling_chang_tuo_wu@卯"),
    ("2004-5-4 t9 m", "lu_ma_jiao_chi@寅"),
    ("2004-5-4 t9 m", "wen_gui_wen_hua@丑"),
    ("1963-1-13 t9 m", "wen_gui_wen_hua@丑"),
    ("1991-9-15 t10 f", "ling_chang_tuo_wu@子"),
    ("1988-1-13 t3 f", "wen_gui_wen_hua@未"),
    ("1950-1-5 t1 m", "lu_ma_jiao_chi@申"),
    ("1984-2-2 t0 m", "dan_chi_gui_chi@卯"),
    ("1984-2-2 t0 m", "lu_ma_jiao_chi@寅"),
    ("1984-2-2 t0 m", "lu_ma_pei_yin@寅"),
    ("2004-12-12 t8 f", "lu_ma_jiao_chi@寅"),
    ("1953-1-20 t11 m", "ling_chang_tuo_wu@卯"),
    ("1970-3-3 t1 m", "lu_ma_jiao_chi@申"),
    ("1990-3-17 t10 m", "lu_ma_jiao_chi@申"),
    ("1990-4-21 t10 m", "lu_ma_jiao_chi@申"),
    ("1957-8-29 t10 f", "dan_chi_gui_chi@亥"),
    ("1975-9-9 t4 f", "ling_chang_tuo_wu@午"),
    ("2004-2-15 t10 m", "lu_ma_pei_yin@寅"),
    ("1964-12-15 t8 f", "lu_ma_pei_yin!@寅"),
];

/// Whether Eon drops this reference hit of chart `spec` on purpose.
fn departs(spec: &str, hit: &str) -> bool {
    BOOK_DEPARTURES.contains(&(spec, hit))
}

fn key(p: &DestinyPattern) -> String {
    let key = serde_json::to_value(p.key.unwrap()).unwrap();
    key.as_str().unwrap().to_string()
}

/// `key[variant]!@branch`, the notation of vector 5.7.
fn notation(p: &DestinyPattern) -> String {
    format!(
        "{}{}{}@{}",
        key(p),
        p.variant
            .as_ref()
            .map_or_else(String::new, |v| format!("[{v}]")),
        if p.broken { "!" } else { "" },
        branch(p.palace_idx.unwrap())
    )
}

/// Hits the wider Eon rules report and the reference does not (section 2.4.4).
fn union_only(p: &DestinyPattern) -> bool {
    match key(p).as_str() {
        "yang_liang_chang_lu" => p.variant.as_deref() == Some("hua_lu"),
        "ji_xiang_li_ming" | "ri_yue_jia_ming" => p.broken,
        "ri_yue_jia_cai" => p.variant.as_deref() == Some("wu_qu_soul"),
        _ => false,
    }
}

/// Eon writes 祿存 with the simplified 禄; the vectors use the traditional form.
fn traditional(name: &str) -> String {
    name.replace('禄', "祿")
}

fn evidence(p: &DestinyPattern) -> Vec<String> {
    let mut stars: Vec<String> = p
        .stars
        .iter()
        .map(|s| {
            let hua = s
                .si_hua
                .map_or_else(String::new, |h| format!("({})", h.emoji()));
            format!(
                "{}{}{hua}",
                traditional(&s.name_hanja),
                branch(s.palace_idx)
            )
        })
        .collect();
    stars.sort_unstable();
    stars
}

/// `lunar t gender` of a vector line.
fn chart_of(spec: &str) -> ZwdsChart {
    let f: Vec<&str> = spec.split_whitespace().collect();
    chart(
        f[0],
        f[1].trim_start_matches('t').parse().unwrap(),
        f[2],
        standard(),
    )
}

#[test]
fn positive_vectors_with_evidence() {
    let lines = include_str!("../fixtures/vectors/patterns_positive.txt");
    let mut current = "";
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in lines.lines() {
        if let Some(k) = line.strip_prefix("# ") {
            current = k.trim();
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        rows += 1;
        let line_full = line;
        let line = line.trim_end_matches(" [needs brightness fix]");
        let f: Vec<&str> = line.split(" | ").collect();
        let c = chart_of(f[0]);
        assert_eq!(format!("命{}", branch(c.soul_idx)), f[1], "{line}");
        let variant = (f[3] != "-").then_some(f[3]);
        let broken = f[4] == "broken";
        let mut expected: Vec<String> = f[5].split(' ').map(str::to_string).collect();
        expected.sort_unstable();
        let hit = c.destiny_patterns.iter().find(|p| {
            key(p) == current
                && branch(p.palace_idx.unwrap()) == f[2]
                && p.variant.as_deref() == variant
        });
        let mark = if broken { "!" } else { "" };
        let written = format!(
            "{current}{}{mark}@{}",
            variant.map_or(String::new(), |v| format!("[{v}]")),
            f[2]
        );
        if departs(f[0], &written) {
            assert!(hit.is_none(), "{line}: listed as a departure but reported");
            continue;
        }
        match hit {
            Some(p) if p.broken == broken && evidence(p) == expected => {}
            Some(p) => failures.push(format!(
                "{current} {line_full}: broken {} evidence {:?}",
                p.broken,
                evidence(p)
            )),
            None => failures.push(format!("{current} {line_full}: missing")),
        }
    }
    assert!(rows > 190, "{rows}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn complete_reference_hit_sets() {
    let lines = include_str!("../fixtures/vectors/patterns_complete.txt");
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in lines.lines().filter(|l| !l.trim().is_empty()) {
        rows += 1;
        let (spec, hits) = line.split_once(": ").unwrap();
        let expected: BTreeSet<String> = hits
            .split(' ')
            .filter(|h| *h != "(none)" && !departs(spec, h))
            .map(str::to_string)
            .collect();
        let patterns = chart_of(spec).destiny_patterns;
        let actual: BTreeSet<String> = patterns
            .iter()
            .filter(|p| !EON_ONLY.contains(&key(p).as_str()))
            .filter(|p| !(union_only(p) && !expected.contains(&notation(p))))
            .map(notation)
            .collect();
        if actual != expected {
            failures.push(format!(
                "{spec}: missing {:?} extra {:?}",
                expected.difference(&actual).collect::<Vec<_>>(),
                actual.difference(&expected).collect::<Vec<_>>()
            ));
        }
    }
    assert_eq!(rows, 108);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn limit_only_patterns() {
    let target = NaiveDate::from_ymd_opt(2026, 8, 19).unwrap();
    let six = [
        ("C1", "1990-4-21 t10 m"),
        ("C2", "1985-6-15 t0 m"),
        ("C3", "2000-7-7 t6 f"),
        ("C4", "1977-2-10 t2 f"),
        ("C5", "2023-11-3 t8 m"),
        ("C6", "1964-9-28 t4 f"),
    ];
    let limit_hits = |c: &ZwdsChart, view: &str| {
        let h = c.horoscope(target, 6).unwrap();
        let layer = match view {
            "decadal" => h.decadal.clone().unwrap(),
            "yearly" => h.annual.clone(),
            other => panic!("{other}"),
        };
        let hits: Vec<DestinyPattern> = layer
            .patterns
            .into_iter()
            .filter(|p| LIMIT_ONLY.contains(&key(p).as_str()))
            .collect();
        (h, hits)
    };
    // Positive lines, grouped by chart and view.
    type Hit = (String, Option<String>, String, Vec<String>);
    let mut expected: BTreeMap<(String, String), Vec<Hit>> = BTreeMap::new();
    let mut context: BTreeMap<(String, String), Value> = BTreeMap::new();
    let mut sets = 0;
    for v in jsonl(include_str!("../fixtures/vectors/patterns_limit.jsonl")) {
        if let Some(id) = v["chart"].as_str() {
            let spec = six.iter().find(|(i, _)| *i == id).unwrap().1;
            let (_, hits) = limit_hits(&chart_of(spec), text(&v, "view"));
            let mut actual: Vec<String> = hits
                .iter()
                .map(|p| {
                    let variant = p.variant.as_ref().map(|v| format!("[{v}]"));
                    format!("{}{}", key(p), variant.unwrap_or_default())
                })
                .collect();
            actual.sort_unstable();
            let want: Vec<String> = serde_json::from_value(v["limit_only_hits"].clone()).unwrap();
            assert_eq!(actual, want, "{id} {v}");
            sets += 1;
            continue;
        }
        let gender = text(&v, "gender");
        let spec = format!("{} t{} {gender}", text(&v, "lunar"), v["t"]);
        let id = (spec, text(&v, "view").to_string());
        let mut stars: Vec<String> = text(&v, "stars").split(' ').map(str::to_string).collect();
        stars.sort_unstable();
        expected.entry(id.clone()).or_default().push((
            text(&v, "key").to_string(),
            v["variant"].as_str().map(str::to_string),
            text(&v, "at").to_string(),
            stars,
        ));
        context.insert(id, v);
    }
    assert_eq!(sets, 12);
    let mut failures = Vec::new();
    for (id, mut want) in expected {
        let v = &context[&id];
        let (h, hits) = limit_hits(&chart_of(&id.0), &id.1);
        let decadal = h.decadal.unwrap();
        assert_eq!(
            format!("{}{}", branch(decadal.palace_idx), decadal.stem_hanja),
            text(v, "decadal"),
            "{id:?}"
        );
        assert_eq!(branch(h.minor.palace_idx), text(v, "minor"), "{id:?}");
        assert_eq!(branch(h.annual.palace_idx), text(v, "annual"), "{id:?}");
        let mut actual: Vec<Hit> = hits
            .iter()
            .map(|p| {
                let stars = p
                    .stars
                    .iter()
                    .map(|s| format!("{}{}", traditional(&s.name_hanja), branch(s.palace_idx)))
                    .collect::<Vec<_>>();
                let mut stars = stars;
                stars.sort_unstable();
                (
                    key(p),
                    p.variant.clone(),
                    branch(p.palace_idx.unwrap()),
                    stars,
                )
            })
            .collect();
        // 祿衰馬困 needs 七殺 (全書 卷一); the reference only marks it as a variant.
        want.retain(|w| w.0 != "lu_shuai_ma_kun" || w.1.as_deref() == Some("qisha"));
        for w in want.iter_mut().filter(|w| w.0 == "lu_shuai_ma_kun") {
            w.1 = None;
        }
        actual.sort();
        want.sort();
        // The positive lines are one sample per variant, not complete hit sets.
        if !want.iter().all(|w| actual.contains(w)) {
            failures.push(format!("{id:?}\n  want {want:?}\n  got  {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Vector 5.9: rules only Eon has.
#[test]
fn eon_only_patterns_keep_firing() {
    let lines = include_str!("../fixtures/vectors/patterns_eon_only.txt");
    let mut current = "";
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in lines.lines() {
        if let Some(k) = line.strip_prefix("# ") {
            current = k.trim();
            continue;
        }
        let Some((kind, rest)) = line.split_once(' ') else {
            continue;
        };
        let f: Vec<&str> = rest.trim_start().split(" | ").collect();
        let c = chart_of(f[0]);
        assert_eq!(format!("命{}", branch(c.soul_idx)), f[1], "{line}");
        let found = c.destiny_patterns.iter().any(|p| key(p) == current);
        if found != (kind == "hit") {
            failures.push(format!("{current}: {line}"));
        }
        rows += 1;
    }
    assert_eq!(rows, 40);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Vector 5.10: hits of the wider Eon rules, marked by variant or broken flag.
#[test]
fn union_cases_carry_their_mark() {
    let lines = include_str!("../fixtures/vectors/patterns_union.txt");
    let mut marked = "";
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in lines.lines() {
        if let Some(k) = line.strip_prefix("# ") {
            marked = k.trim();
            continue;
        }
        let Some((kind, rest)) = line.split_once(' ') else {
            continue;
        };
        let f: Vec<&str> = rest.trim_start().split(" | ").collect();
        let c = chart_of(f[0]);
        assert_eq!(format!("命{}", branch(c.soul_idx)), f[1], "{line}");
        let name = marked.split(['[', '!']).next().unwrap();
        let prefix = marked.trim_end_matches("!broken");
        let hits: Vec<&DestinyPattern> = c
            .destiny_patterns
            .iter()
            .filter(|p| key(p) == name)
            .collect();
        let ok = if kind == "hit" {
            hits.len() == 1
                && union_only(hits[0])
                && notation(hits[0]).starts_with(prefix)
                && hits[0].broken == marked.ends_with("!broken")
        } else {
            hits.is_empty()
        };
        if !ok {
            let got: Vec<String> = hits.iter().map(|p| notation(p)).collect();
            failures.push(format!("{marked}: {line} got {got:?}"));
        }
        rows += 1;
    }
    assert_eq!(rows, 12);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn metadata_and_order() {
    let c = chart_of("1986-3-20 t4 f");
    for p in &c.destiny_patterns {
        assert!(p.key.is_some() && p.palace_idx.is_some() && !p.stars.is_empty());
        assert_eq!(p.name_korean, p.name_english);
        assert_eq!(p.description_korean, p.description_english);
    }
    let keys: Vec<String> = c.destiny_patterns.iter().map(key).collect();
    let at = |k: &str| keys.iter().position(|x| x == k).unwrap();
    // Eon's original rules come first, then the reference rules in table order.
    assert!(at("ji_yue_tong_liang") < at("yue_sheng_cang_hai"));
    assert!(at("yue_sheng_cang_hai") < at("wen_xing_chao_ming"));
}
