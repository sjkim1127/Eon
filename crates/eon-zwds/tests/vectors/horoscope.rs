//! Spec vectors 5.3 (limit layers), 5.4 (leap month, lunar new year, late Zi) and 5.5 (童限).

use chrono::NaiveDate;
use eon_zwds::chart::{LeapMonthRule, LunarStandard, ZwdsOptions};
use eon_zwds::{FlowStar, LimitKind, LimitLayer, PalaceName, ZwdsChart, ZwdsError};
use serde_json::Value;

use super::support::*;

fn date(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

/// The references split leap months at day 15 (`SplitAtDay15` in Eon).
fn split() -> ZwdsOptions {
    ZwdsOptions {
        leap_month_rule: LeapMonthRule::SplitAtDay15,
        ..standard()
    }
}

fn sorted(mut list: Vec<String>) -> Vec<String> {
    list.sort_unstable();
    list
}

fn flow(stars: &[FlowStar]) -> Vec<String> {
    sorted(
        stars
            .iter()
            .map(|s| format!("{}{}", s.name_hanja, branch(s.palace_idx)))
            .collect(),
    )
}

fn check_layer(id: &str, layer: &LimitLayer, expected: &Value) {
    assert_eq!(
        branch(layer.palace_idx),
        text(expected, "ming"),
        "{id} 命宮"
    );
    let ganzhi = format!("{}{}", layer.stem_hanja, layer.branch_hanja);
    assert_eq!(ganzhi, text(expected, "gz"), "{id} ganzhi");
    let hua: Vec<String> = text(expected, "hua")
        .split(' ')
        .map(str::to_string)
        .collect();
    assert_eq!(stars_hanja(layer.si_hua), hua, "{id} 四化");
    let expected_flow = expected["flow"].as_str().map_or_else(Vec::new, |f| {
        sorted(f.split(' ').map(str::to_string).collect())
    });
    assert_eq!(flow(&layer.flow_stars), expected_flow, "{id} 流曜");
    assert_eq!(layer.palace_names[layer.palace_idx], PalaceName::Ming);
    assert_eq!(layer.landings.len(), 4, "{id}");
}

#[test]
fn limit_layers_match_the_reference() {
    let all = jsonl(include_str!("../fixtures/vectors/horoscope.jsonl"));
    let (cases, gods): (Vec<&Value>, Vec<&Value>) =
        all.iter().partition(|v| v.get("gods").is_none());
    assert_eq!((cases.len(), gods.len()), (5, 5));
    for (v, g) in cases.into_iter().zip(gods) {
        let id = text(v, "id");
        assert_eq!(id, text(g, "id"));
        let t = v["t"].as_u64().unwrap() as u32;
        let c = chart(text(v, "lunar"), t, text(v, "gender"), split());
        let hour = 2 * v["target_t"].as_u64().unwrap() as u32;
        let h = c.horoscope(date(text(v, "target_solar")), hour).unwrap();

        assert_eq!(u64::from(h.nominal_age), v["nominal_age"].as_u64().unwrap());
        assert_eq!(h.hour_branch_idx as u64, v["target_t"].as_u64().unwrap());
        let decadal = h.decadal.as_ref().unwrap();
        assert_eq!(decadal.kind.hanja(), text(v, "decadal_kind"), "{id}");
        check_layer(&format!("{id} decadal"), decadal, &v["decadal"]);
        check_layer(&format!("{id} minor"), &h.minor, &v["minor"]);
        check_layer(&format!("{id} annual"), &h.annual, &v["annual"]);
        check_layer(&format!("{id} monthly"), &h.monthly, &v["monthly"]);
        check_layer(&format!("{id} daily"), &h.daily, &v["daily"]);
        check_layer(&format!("{id} hourly"), &h.hourly, &v["hourly"]);
        assert!(h.minor.patterns.is_empty() && h.monthly.patterns.is_empty());

        // 歲前 / 將前 in 寅..丑 order.
        let suiqian: Vec<&str> = h.annual_gods.iter().map(|g| g.sui_qian.hanja()).collect();
        let jiangqian: Vec<&str> = h.annual_gods.iter().map(|g| g.jiang_qian.hanja()).collect();
        assert_eq!(suiqian.join(" "), text(&g["gods"], "suiqian"), "{id}");
        assert_eq!(jiangqian.join(" "), text(&g["gods"], "jiangqian"), "{id}");

        let names: Vec<&str> = decadal
            .palace_names
            .iter()
            .map(|n| match n {
                PalaceName::Nupao => "僕役",
                PalaceName::Ming => "命宮",
                other => other.hanja().trim_end_matches('宮'),
            })
            .collect();
        assert_eq!(names.join(" "), text(g, "decadal_palace_names"), "{id}");
    }
}

/// `branch/ganzhi` of a layer.
fn short(layer: &LimitLayer) -> String {
    format!(
        "{}/{}{}",
        branch(layer.palace_idx),
        layer.stem_hanja,
        layer.branch_hanja
    )
}

#[test]
fn leap_month_new_year_and_late_zi() {
    let text = include_str!("../fixtures/vectors/leap_and_late_zi.txt");
    let (months, late) = text.split_once("@block1").unwrap();
    let c = chart("1990-4-21", 10, "m", split());
    let mut rows = 0;
    for line in months.lines().filter(|l| l.starts_with("20")) {
        let f: Vec<&str> = line.split(" | ").collect();
        let h = c.horoscope(date(f[0]), 0).unwrap();
        assert_eq!(h.nominal_age.to_string(), f[2], "{line}");
        let actual = [&h.annual, &h.monthly, &h.daily, &h.hourly].map(short);
        assert_eq!(actual.to_vec(), f[3..7], "{line}");
        rows += 1;
    }
    assert_eq!(rows, 6);

    rows = 0;
    for line in late
        .lines()
        .filter(|l| l.contains(" | ") && !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split(" | ").collect();
        let options = ZwdsOptions {
            late_zi_day_shift: f[0] == "forward",
            ..split()
        };
        let c = chart("1990-4-21", 10, "m", options);
        // iztro's timeIndex 12 is the late 子 hour (23:00); 0..=11 are the branches.
        let hour = match f[1].parse::<u32>().unwrap() {
            12 => 23,
            t => 2 * t,
        };
        let h = c.horoscope(date("2026-8-19"), hour).unwrap();
        assert_eq!(
            [short(&h.daily), short(&h.hourly)].to_vec(),
            f[3..5],
            "{line}"
        );
        rows += 1;
    }
    assert_eq!(rows, 6);
}

/// Under the default rule a leap month keeps its number (spec section 5, hand-checked).
#[test]
fn default_leap_rule_keeps_the_month_number() {
    let c = chart("1990-4-21", 10, "m", standard());
    let h = c.horoscope(date("2025-8-15"), 0).unwrap();
    assert!(h.is_leap_month);
    assert_eq!((h.lunar_month, h.effective_month), (6, 6));
    assert_eq!(short(&h.monthly), "巳/癸未");
    assert_eq!(short(&h.daily), "寅/丙辰");
    assert_eq!(branch(h.hourly.palace_idx), "寅");
}

#[test]
fn childhood_limit_matches_the_reference() {
    let lines = include_str!("../fixtures/vectors/tong_xian.txt");
    let chart_of = |id: &str| -> ZwdsChart {
        let (lunar, t, gender) = match id {
            "C1" => ("1990-4-21", 10, "m"),
            "C3" => ("2000-7-7", 6, "f"),
            "C6" => ("1964-9-28", 4, "f"),
            other => panic!("{other}"),
        };
        chart(lunar, t, gender, standard())
    };
    let mut rows = 0;
    for line in lines.lines().filter(|l| l.starts_with('C')) {
        let f: Vec<&str> = line.split(" | ").collect();
        let c = chart_of(f[0]);
        assert_eq!(branch(c.soul_idx), f[1]);
        let year: i32 = f[3].parse().unwrap();
        // Mid-year is inside the lunar year.
        let h = c
            .horoscope(NaiveDate::from_ymd_opt(year, 6, 30).unwrap(), 12)
            .unwrap();
        assert_eq!(h.nominal_age.to_string(), f[4], "{line}");
        let layer = h.decadal.unwrap();
        assert_eq!(layer.kind.hanja(), f[5], "{line}");
        assert_eq!(branch(layer.palace_idx), f[6], "{line}");
        let ganzhi = format!("{}{}", layer.stem_hanja, layer.branch_hanja);
        assert_eq!(ganzhi, f[7], "{line}");
        assert_eq!(stars_hanja(layer.si_hua).join(" "), f[8], "{line}");
        assert_eq!(
            layer.palace_name.hanja().trim_end_matches('宮'),
            f[9].trim_end_matches('宮'),
            "{line}"
        );
        assert_eq!(branch(h.minor.palace_idx), f[10], "{line}");

        let tong = c.tong_xian(year);
        assert_eq!(tong.is_some(), layer.kind == LimitKind::TongXian, "{line}");
        if let Some(t) = tong {
            assert_eq!(t.palace_idx, layer.palace_idx);
            assert_eq!(format!("{}{}", t.stem_hanja, t.branch_hanja), ganzhi);
        }
        rows += 1;
    }
    assert_eq!(rows, 12);
}

#[test]
fn limits_outside_the_supported_range() {
    let c = chart("1990-4-21", 10, "m", standard());
    let before = c.horoscope(date("1989-6-1"), 12);
    assert!(matches!(before, Err(ZwdsError::InvalidTargetDate(_))));
    let bad_hour = c.horoscope(date("2026-6-1"), 24);
    assert!(matches!(bad_hour, Err(ZwdsError::InvalidTargetDate(_))));
    // 木三局: the last decade ends at age 122.
    let last = c.horoscope(date("2111-6-30"), 12).unwrap();
    assert_eq!(last.nominal_age, 122);
    assert!(last.decadal.is_some());
    let past = c.horoscope(date("2112-6-30"), 12).unwrap();
    assert!(past.decadal.is_none());
}

/// Target dates are read in the same lunar calendar as the birth date. The new moon of
/// 2020-02-23 15:32 UTC is the 23rd in China and the 24th in Korea.
#[test]
fn target_date_follows_the_chart_lunar_calendar() {
    let lunar_day = |lunar_standard| {
        let options = ZwdsOptions {
            lunar_standard,
            ..standard()
        };
        let c = chart("1990-4-21", 10, "m", options);
        c.horoscope(date("2020-3-8"), 12).unwrap().lunar_day
    };
    assert_eq!(lunar_day(LunarStandard::Chinese), 15);
    assert_eq!(lunar_day(LunarStandard::Korean), 14);
}
