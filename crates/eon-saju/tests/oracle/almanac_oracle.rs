//! Daily almanac (黃曆) against reference values.
//!
//! `almanac_days.jsonl` and `almanac_hours.jsonl` come from lunar-python 1.4.8
//! (MIT) on its UTC+8 calendar, cross-checked with tyme4py 1.5.3; they are part
//! of the specification of the almanac, not output of this crate.

use chrono::{FixedOffset, NaiveDate, Weekday};
use eon_saju::almanac::{Activity, AlmanacDay, DayOfficer, SelectionCriteria, TermCalendar};
use eon_saju::EarthlyBranch;
use serde_json::{json, Value};

fn date(text: &str) -> NaiveDate {
    text.parse().expect("date")
}

fn calendar(from: &str, to: &str) -> TermCalendar {
    let zone = FixedOffset::east_opt(8 * 3600).unwrap();
    TermCalendar::covering(date(from), date(to), &zone).expect("terms")
}

fn day(text: &str) -> AlmanacDay {
    calendar(text, text).day(date(text)).expect("day")
}

fn names(list: &[Activity]) -> Vec<&'static str> {
    list.iter().map(|a| a.hanja()).collect()
}

fn rows(text: &str) -> impl Iterator<Item = Value> + '_ {
    text.lines()
        .map(|line| serde_json::from_str(line).expect("fixture row"))
}

#[test]
fn daily_values_match_the_references() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for row in rows(include_str!("../fixtures/almanac_days.jsonl")) {
        count += 1;
        let text = row["date"].as_str().unwrap();
        let d = day(text);
        let got = json!({
            "date": text,
            "year": d.year_pillar.hanja(),
            "month": d.month_pillar.hanja(),
            "day": d.day_pillar.hanja(),
            "officer": d.officer.hanja(),
            "deity": d.deity.hanja(),
            "mansion": d.mansion.hanja(),
            "clash": d.clash.pillar.hanja(),
            "sha": d.clash.sha_direction.hanja(),
            "stars": [d.stars.year.number(), d.stars.month.number(), d.stars.day.number()],
            "pentad": [d.pentad.index, d.pentad.name],
            "yi": names(&d.recommends),
            "ji": names(&d.avoids),
        });
        for (key, want) in row.as_object().unwrap() {
            if &got[key] != want {
                wrong.push(format!("{text} {key}: got {}, want {want}", got[key]));
            }
        }
    }
    assert_eq!(count, 12);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn hours_match_the_references() {
    let mut count = 0;
    for row in rows(include_str!("../fixtures/almanac_hours.jsonl")) {
        count += 1;
        let text = row["date"].as_str().unwrap();
        let terms = calendar(text, text);
        let d = terms.day(date(text)).unwrap();
        assert_eq!(d.day_pillar.hanja(), row["day"].as_str().unwrap());
        let hours = d.hours(&terms);
        for (h, hour) in hours.iter().enumerate() {
            assert_eq!(usize::from(hour.branch.index()), h);
        }
        let got: Vec<Value> = hours
            .iter()
            .map(|h| {
                json!([
                    h.pillar.hanja(),
                    h.deity.hanja(),
                    h.star.number(),
                    h.clash.pillar.hanja(),
                    h.clash.sha_direction.hanja()
                ])
            })
            .collect();
        assert_eq!(json!(got), row["hours"], "{text}");
    }
    assert_eq!(count, 3);
}

/// 6.4: `(criteria, matches as date, day, officer, deity)`.
#[test]
fn date_selection_over_a_month() {
    let activity = |s: &str| s.parse::<Activity>().unwrap();
    let select = |from: &str, to: &str, criteria: SelectionCriteria| {
        let terms = calendar(from, to);
        date(from)
            .iter_days()
            .take_while(|d| *d <= date(to))
            .map(|d| terms.day(d).unwrap())
            .filter(|d| criteria.matches(d))
            .map(|d| {
                format!(
                    "{} {} {} {}",
                    d.date.format("%m-%d"),
                    d.day_pillar.hanja(),
                    d.officer.hanja(),
                    d.deity.hanja()
                )
            })
            .collect::<Vec<_>>()
    };
    let marriage = SelectionCriteria {
        activities: vec![activity("嫁娶")],
        ..Default::default()
    };
    assert_eq!(
        select("2026-12-01", "2026-12-31", marriage.clone()),
        [
            "12-04 壬子 除 白虎",
            "12-17 乙丑 除 天德",
            "12-21 己巳 執 玄武",
            "12-24 壬申 成 青龍"
        ]
    );
    assert_eq!(
        select(
            "2026-12-01",
            "2026-12-31",
            SelectionCriteria {
                yellow_path_only: true,
                avoid_clash: vec![EarthlyBranch::Zi],
                ..marriage
            }
        ),
        ["12-17 乙丑 除 天德", "12-24 壬申 成 青龍"]
    );
    assert_eq!(
        select(
            "2026-02-01",
            "2026-02-28",
            SelectionCriteria {
                activities: vec![activity("開市")],
                weekdays: vec![Weekday::Sat, Weekday::Sun],
                ..Default::default()
            }
        ),
        ["02-28 癸酉 危 玄武"]
    );
    assert_eq!(
        select(
            "2026-12-01",
            "2026-12-31",
            SelectionCriteria {
                officers: vec![DayOfficer::Cheng, DayOfficer::Kai],
                yellow_path_only: true,
                ..Default::default()
            }
        ),
        ["12-12 庚申 成 青龍", "12-24 壬申 成 青龍"]
    );
}

#[test]
fn activities_parse_in_both_scripts_and_by_alias() {
    let traditional: Activity = "嫁娶".parse().unwrap();
    assert_eq!("marriage".parse::<Activity>().unwrap(), traditional);
    assert_eq!("开市".parse::<Activity>().unwrap().hanja(), "開市");
    assert_eq!("open-business".parse::<Activity>().unwrap().hanja(), "開市");
    for (alias, hanja) in [
        ("engagement", "訂婚"),
        ("move", "移徙"),
        ("move-in", "入宅"),
        ("contract", "立券"),
        ("trade", "交易"),
        ("travel", "出行"),
        ("ground-breaking", "動土"),
        ("renovation", "修造"),
        ("burial", "安葬"),
        ("worship", "祭祀"),
        ("prayer", "祈福"),
        ("medical", "求醫"),
        ("bed", "安床"),
        ("planting", "栽種"),
        ("buy-vehicle", "買車"),
        ("buy-property", "置產"),
    ] {
        assert_eq!(alias.parse::<Activity>().unwrap().hanja(), hanja);
    }
    assert!("flying".parse::<Activity>().is_err());
    assert_eq!(serde_json::to_value(traditional).unwrap(), json!("嫁娶"));
}

#[test]
fn a_day_outside_the_covered_range_is_refused() {
    let terms = calendar("2026-12-01", "2026-12-31");
    assert!(terms.day(date("2027-01-01")).is_err());
    assert!(terms.day(date("2026-11-30")).is_err());
}

#[test]
fn a_day_round_trips_through_json() {
    let d = day("2026-12-23");
    let v = serde_json::to_value(&d).unwrap();
    assert_eq!(v["solarTerm"]["name"], "冬至");
    assert_eq!(v["mansion"]["name"], "壁");
    let back: AlmanacDay = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(back).unwrap(), v);
}
