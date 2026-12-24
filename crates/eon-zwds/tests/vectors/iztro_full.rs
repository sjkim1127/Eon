//! Whole-chart cross-check against `iztro` 2.7.1 (`tests/fixtures/iztro_full_oracle.json`): every
//! star with its brightness and 四化, the four twelve-god groups, 大限, 小限 and the 流年 / 流月 /
//! 流日 / 流時 layers with their flow stars. Both sides use the Chinese calendar.
//!
//! `EON_ZWDS_ORACLE=<file>` checks a larger sweep instead (see `scripts/gen_zwds_oracle.mjs`).

use chrono::NaiveDate;
use eon_core::birth::{BirthInfo, Gender};
use eon_zwds::annual::calculate_liunian_with;
use eon_zwds::chart::{build_chart_with_options, LeapMonthRule, LunarStandard, ZwdsOptions};
use eon_zwds::horoscope::{LimitKind, LimitLayer};
use eon_zwds::limits::xiaoxian_palace;
use eon_zwds::types::{PalaceName, SiHuaType, StarInPalace, ZwdsBrightness, ZwdsChart, ZwdsStar};
use eon_zwds::ZwdsSchool;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The one place where the two calendars differ in 1900-2099: the new moon of 7 August 2097 falls
/// at 16:01 UTC in Eon's ephemeris, 87 seconds after midnight in China, and before midnight in the
/// ephemeris behind `iztro`. That far ahead ΔT is not known to the minute, so the dates of that
/// lunar month are left out.
fn in_disputed_month(date: NaiveDate) -> bool {
    let day = |d| NaiveDate::from_ymd_opt(2097, 8, d).expect("date");
    (day(6)..day(6) + chrono::Days::new(31)).contains(&date)
}

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    date: NaiveDate,
    hour: u32,
    male: bool,
    fix_leap: bool,
    zhongzhou: bool,
    next_day: bool,
    lunar: (i32, u32, u32, bool),
    soul: String,
    body: String,
    bureau: String,
    masters: String,
    palaces: Vec<Palace>,
    limits: Vec<Limit>,
}

#[derive(Deserialize)]
struct Palace {
    head: String,
    stars: String,
    gods: String,
    decadal: String,
    ages: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limit {
    date: NaiveDate,
    hour: u32,
    age: u32,
    childhood: bool,
    decadal: Layer,
    minor: Layer,
    annual: Layer,
    monthly: Layer,
    daily: Layer,
    hourly: Layer,
    annual_gods: String,
}

#[derive(Deserialize)]
struct Layer {
    head: String,
    stars: String,
}

fn name(star: ZwdsStar) -> &'static str {
    match star {
        ZwdsStar::LuCun => "祿存",
        other => other.hanja(),
    }
}

fn brightness(b: Option<ZwdsBrightness>) -> &'static str {
    match b {
        Some(ZwdsBrightness::Miao) => "廟",
        Some(ZwdsBrightness::Wang) => "旺",
        Some(ZwdsBrightness::De) => "得",
        Some(ZwdsBrightness::Li) => "利",
        Some(ZwdsBrightness::Ping) => "平",
        Some(ZwdsBrightness::Bu) => "不",
        Some(ZwdsBrightness::Xian) => "陷",
        None => "",
    }
}

fn si_hua(s: Option<SiHuaType>) -> &'static str {
    match s {
        Some(SiHuaType::HuaLu) => "祿",
        Some(SiHuaType::HuaQuan) => "權",
        Some(SiHuaType::HuaKe) => "科",
        Some(SiHuaType::HuaJi) => "忌",
        None => "",
    }
}

fn palace_name(n: PalaceName) -> &'static str {
    match n {
        PalaceName::Ming => "命宮",
        PalaceName::Nupao => "僕役",
        other => other.hanja().trim_end_matches('宮'),
    }
}

fn joined(mut items: Vec<String>) -> String {
    items.sort();
    items.join(" ")
}

/// Mismatches by field: `(count, first example)`.
#[derive(Default)]
struct Report(BTreeMap<String, (usize, String)>);

impl Report {
    fn check(&mut self, field: &str, context: &str, eon: &str, iztro: &str) {
        if eon != iztro {
            let entry = self
                .0
                .entry(field.to_string())
                .or_insert_with(|| (0, format!("{context}\n    eon   {eon}\n    iztro {iztro}")));
            entry.0 += 1;
        }
    }
}

/// `iztro` places 劫殺 only with the 中州 algorithm; Eon places it in both schools.
fn star_entry(s: &StarInPalace, school: ZwdsSchool) -> Option<String> {
    if s.star == ZwdsStar::JieSha && school == ZwdsSchool::Standard {
        return None;
    }
    Some(format!(
        "{}:{}:{}",
        name(s.star),
        brightness(s.brightness),
        si_hua(s.si_hua)
    ))
}

/// `iztro` uses one 四化 table for both algorithms; Eon's 中州 school changes the 化科 of
/// 戊, 庚 and 壬 (documented on [`ZwdsSchool::ZhongZhou`]).
fn without_zhongzhou_ke(entry: &str) -> String {
    entry.trim_end_matches('科').to_string()
}

fn check_natal(report: &mut Report, ctx: &str, c: &Case, chart: &ZwdsChart) {
    let school = chart.options.school;
    let branch = |p: usize| chart.palaces[p].earthly_branch.as_str();
    report.check("soul", ctx, branch(chart.soul_idx), &c.soul);
    report.check("body", ctx, branch(chart.body_idx), &c.body);
    let bureau = ["水二局", "木三局", "金四局", "土五局", "火六局"]
        [chart.five_elements.value() as usize - 2];
    report.check("bureau", ctx, bureau, &c.bureau);
    let masters = format!("{} {}", name(chart.soul_master), name(chart.body_master));
    report.check("masters", ctx, &masters, &c.masters);

    for (p, expected) in c.palaces.iter().enumerate() {
        let palace = &chart.palaces[p];
        let ctx = format!("{ctx} palace {p}");
        let head = format!(
            "{}{} {}",
            palace.heavenly_stem,
            palace.earthly_branch,
            palace_name(palace.name)
        );
        report.check("palace", &ctx, &head, &expected.head);

        let mut eon = joined(
            palace
                .stars
                .iter()
                .filter_map(|s| star_entry(s, school))
                .collect(),
        );
        let mut iztro = expected.stars.clone();
        if school == ZwdsSchool::ZhongZhou && matches!(c_year_stem(c), 4 | 6 | 8) {
            eon = eon
                .split(' ')
                .map(without_zhongzhou_ke)
                .collect::<Vec<_>>()
                .join(" ");
            iztro = iztro
                .split(' ')
                .map(without_zhongzhou_ke)
                .collect::<Vec<_>>()
                .join(" ");
        }
        report.check("stars", &ctx, &eon, &iztro);

        let g = palace.twelve_gods.expect("twelve gods");
        let gods = format!(
            "{} {} {} {}",
            g.chang_sheng.hanja(),
            g.bo_shi.hanja(),
            g.jiang_qian.hanja(),
            g.sui_qian.hanja()
        );
        report.check("gods", &ctx, &gods, &expected.gods);

        let decade = chart
            .daxian
            .iter()
            .find(|d| d.palace_idx == p)
            .expect("大限");
        let decade = format!(
            "{}-{} {}{}",
            decade.age_start, decade.age_end, decade.stem_hanja, decade.branch_hanja
        );
        report.check("daxian", &ctx, &decade, &expected.decadal);

        let ages: Vec<String> = (1..=36)
            .filter(|&age| {
                xiaoxian_palace(chart.birth_lunar.year_branch_idx, chart.is_male, age) == p
            })
            .map(|age| age.to_string())
            .collect();
        report.check("xiaoxian", &ctx, &ages.join(","), &expected.ages);
    }
}

fn c_year_stem(c: &Case) -> i32 {
    (c.lunar.0 - 4).rem_euclid(10)
}

fn check_layer(report: &mut Report, ctx: &str, eon: &LimitLayer, iztro: &Layer) {
    let field = format!("{:?}", eon.kind);
    let zhongzhou_ke = |stars: String| {
        // The 化科 of 戊, 庚 and 壬 differs by school (see `without_zhongzhou_ke`).
        let parts: Vec<&str> = stars.split(' ').collect();
        if ["戊", "庚", "壬"].iter().any(|s| parts[1].starts_with(s)) {
            [parts[0], parts[1], parts[2], parts[3], parts[5]].join(" ")
        } else {
            stars
        }
    };
    let mut head = format!(
        "{} {}{} {}",
        eon.palace_idx,
        eon.stem_hanja,
        eon.branch_hanja,
        eon.si_hua.map(name).join(" ")
    );
    let mut expected = iztro.head.clone();
    if ctx.contains("zhongzhou=true") {
        head = zhongzhou_ke(head);
        expected = zhongzhou_ke(expected);
    }
    report.check(&format!("{field} head"), ctx, &head, &expected);
    // 小限 has no flow stars.
    if eon.kind != LimitKind::XiaoXian {
        let stars = joined(
            eon.flow_stars
                .iter()
                .map(|f| format!("{}@{}", f.name_hanja, f.palace_idx))
                .collect(),
        );
        report.check(&format!("{field} stars"), ctx, &stars, &iztro.stars);
    }
}

/// `flow` answers 流月, 流日 and 流時. `iztro` always advances the second half of a leap month
/// there, also for a chart that keeps the month number (`fixLeap=false`), so `flow` is the
/// `SplitAtDay15` chart of the same birth. Eon applies the chart's one leap-month rule to both.
fn check_limit(report: &mut Report, ctx: &str, l: &Limit, chart: &ZwdsChart, flow: &ZwdsChart) {
    let ctx = format!("{ctx} target {} {}h", l.date, l.hour);
    let h = chart
        .horoscope(l.date, l.hour)
        .unwrap_or_else(|e| panic!("{ctx}: {e}"));
    report.check("age", &ctx, &h.nominal_age.to_string(), &l.age.to_string());
    let decadal = h.decadal.as_ref().expect("a decade within 100 years");
    let childhood = decadal.kind == LimitKind::TongXian;
    report.check(
        "childhood",
        &ctx,
        &childhood.to_string(),
        &l.childhood.to_string(),
    );
    check_layer(report, &ctx, decadal, &l.decadal);
    check_layer(report, &ctx, &h.minor, &l.minor);
    check_layer(report, &ctx, &h.annual, &l.annual);
    // The per-year accessors agree with the limit layers.
    let year = h.lunar_year;
    let index = |layer: &Layer| layer.head.split(' ').next().unwrap_or_default().to_string();
    let minor = chart.xiaoxian(year).palace_idx.to_string();
    report.check("xiaoxian(year)", &ctx, &minor, &index(&l.minor));
    let annual = calculate_liunian_with(year, chart.options.school);
    report.check(
        "liunian(year)",
        &ctx,
        &annual.palace_idx.to_string(),
        &index(&l.annual),
    );
    report.check(
        "tong_xian(year)",
        &ctx,
        &chart.tong_xian(year).is_some().to_string(),
        &l.childhood.to_string(),
    );
    report.check(
        "dou_jun(year)",
        &ctx,
        &chart.dou_jun(year).palace_idx.to_string(),
        &h.dou_jun_palace_idx.to_string(),
    );
    let f = flow
        .horoscope(l.date, l.hour)
        .unwrap_or_else(|e| panic!("{ctx}: {e}"));
    check_layer(report, &ctx, &f.monthly, &l.monthly);
    check_layer(report, &ctx, &f.daily, &l.daily);
    check_layer(report, &ctx, &f.hourly, &l.hourly);
    let gods: Vec<String> = h
        .annual_gods
        .iter()
        .map(|g| format!("{}/{}", g.sui_qian.hanja(), g.jiang_qian.hanja()))
        .collect();
    report.check("annual gods", &ctx, &gods.join(" "), &l.annual_gods);
}

#[test]
fn whole_charts_and_limits_match_iztro() {
    let raw = match std::env::var("EON_ZWDS_ORACLE") {
        Ok(path) => std::fs::read_to_string(&path).expect("EON_ZWDS_ORACLE"),
        Err(_) => include_str!("../fixtures/iztro_full_oracle.json").to_string(),
    };
    let fixture: Fixture = serde_json::from_str(&raw).unwrap();
    assert!(fixture.cases.len() >= 200);

    let mut report = Report::default();
    let mut limits = 0;
    for c in fixture.cases.iter().filter(|c| !in_disputed_month(c.date)) {
        let ctx = format!(
            "{} {}h male={} fixLeap={} zhongzhou={} nextDay={}",
            c.date, c.hour, c.male, c.fix_leap, c.zhongzhou, c.next_day
        );
        let birth = {
            use chrono::Datelike;
            BirthInfo::solar(c.date.year(), c.date.month(), c.date.day(), c.hour, 0)
                .with_gender(if c.male { Gender::Male } else { Gender::Female })
                .with_location(eon_core::Location::seoul())
                .with_korea_timezone()
        };
        let options = ZwdsOptions {
            leap_month_rule: if c.fix_leap {
                LeapMonthRule::SplitAtDay15
            } else {
                LeapMonthRule::KeepMonthNumber
            },
            late_zi_day_shift: c.next_day,
            lunar_standard: LunarStandard::Chinese,
            school: if c.zhongzhou {
                ZwdsSchool::ZhongZhou
            } else {
                ZwdsSchool::Standard
            },
        };
        let chart =
            build_chart_with_options(&birth, options).unwrap_or_else(|e| panic!("{ctx}: {e}"));
        let lunar = &chart.birth_lunar;
        report.check(
            "lunar date",
            &ctx,
            &format!("{} {} {}", lunar.year, lunar.day, lunar.is_leap_month),
            &format!("{} {} {}", c.lunar.0, c.lunar.2, c.lunar.3),
        );
        check_natal(&mut report, &ctx, c, &chart);
        let split = build_chart_with_options(
            &birth,
            ZwdsOptions {
                leap_month_rule: LeapMonthRule::SplitAtDay15,
                ..options
            },
        )
        .unwrap_or_else(|e| panic!("{ctx}: {e}"));
        for l in c.limits.iter().filter(|l| !in_disputed_month(l.date)) {
            check_limit(&mut report, &ctx, l, &chart, &split);
            limits += 1;
        }
    }

    for (field, (count, example)) in &report.0 {
        eprintln!("{field}: {count} mismatches, first: {example}");
    }
    let charts = fixture.cases.len();
    eprintln!("checked {charts} charts (less the disputed month), {limits} limit instants");
    assert!(report.0.is_empty(), "differences from iztro");
}
