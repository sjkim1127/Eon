//! Daily almanac (黃曆) and the facts date selection (擇日) filters.
//!
//! An almanac day is a civil date in a timezone, and every boundary is a whole
//! day: a solar term belongs to the date that contains its instant, and that
//! whole date already counts as inside the term. The lunar calendar date is not
//! an input of any rule here.
//!
//! The 宜忌 lists are one compiler's table (see [`tables`]'s header), not a
//! derivation from the 神煞 rules; printed almanacs differ from each other.

mod select;
mod stars;
mod tables;

use crate::core::branch::EarthlyBranch;
use crate::core::ganzi::GanZi;
use crate::core::pillars::SajuError;
use crate::core::stem::HeavenlyStem;
use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveTime, TimeZone, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::str::FromStr;

pub use select::SelectionCriteria;
pub use stars::NineStar;

/// Source of the 宜忌 day table, to be shown with its lists.
pub const YI_JI_SOURCE: &str = "6tail";

/// Declares an enum with its Chinese, romanized and Korean names.
macro_rules! named {
    ($(#[$meta:meta])* $name:ident, { $($variant:ident => ($hanja:literal, $roman:literal, $korean:literal),)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$(Self::$variant,)+];

            pub const fn hanja(self) -> &'static str {
                match self { $(Self::$variant => $hanja,)+ }
            }

            /// Romanized (pinyin) name.
            pub const fn english(self) -> &'static str {
                match self { $(Self::$variant => $roman,)+ }
            }

            /// Korean reading.
            pub const fn korean(self) -> &'static str {
                match self { $(Self::$variant => $korean,)+ }
            }
        }
    };
}

named!(
    /// 建除十二神, the officer of a day.
    DayOfficer, {
        Jian => ("建", "Jian", "건"),
        Chu => ("除", "Chu", "제"),
        Man => ("滿", "Man", "만"),
        Ping => ("平", "Ping", "평"),
        Ding => ("定", "Ding", "정"),
        Zhi => ("執", "Zhi", "집"),
        Po => ("破", "Po", "파"),
        Wei => ("危", "Wei", "위"),
        Cheng => ("成", "Cheng", "성"),
        Shou => ("收", "Shou", "수"),
        Kai => ("開", "Kai", "개"),
        Bi => ("閉", "Bi", "폐"),
    }
);

named!(
    /// The twelve deities of 黃道/黑道.
    PathDeity, {
        QingLong => ("青龍", "QingLong", "청룡"),
        MingTang => ("明堂", "MingTang", "명당"),
        TianXing => ("天刑", "TianXing", "천형"),
        ZhuQue => ("朱雀", "ZhuQue", "주작"),
        JinKui => ("金匱", "JinKui", "금궤"),
        TianDe => ("天德", "TianDe", "천덕"),
        BaiHu => ("白虎", "BaiHu", "백호"),
        YuTang => ("玉堂", "YuTang", "옥당"),
        TianLao => ("天牢", "TianLao", "천뢰"),
        XuanWu => ("玄武", "XuanWu", "현무"),
        SiMing => ("司命", "SiMing", "사명"),
        GouChen => ("勾陳", "GouChen", "구진"),
    }
);

impl PathDeity {
    /// 黃道 (the yellow path); the other six are 黑道.
    pub const fn is_yellow(self) -> bool {
        matches!(
            self,
            Self::QingLong
                | Self::MingTang
                | Self::JinKui
                | Self::TianDe
                | Self::YuTang
                | Self::SiMing
        )
    }

    /// The deity of `branch` when counted for the month branch (days) or the
    /// day branch (hours) `base`: 青龍 starts at 申 for 子 and 寅 months and
    /// moves two branches per step of `base`.
    fn of(base: u8, branch: u8) -> Self {
        let start = (i32::from(base) * 2 + 8).rem_euclid(12);
        Self::ALL[(i32::from(branch) - start).rem_euclid(12) as usize]
    }
}

named!(
    /// 煞 direction.
    Direction, {
        East => ("東", "East", "동"),
        South => ("南", "South", "남"),
        West => ("西", "West", "서"),
        North => ("北", "North", "북"),
    }
);

/// One of the 二十八宿; 0 is 角.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mansion(u8);

impl Mansion {
    pub const fn index(self) -> u8 {
        self.0
    }

    fn row(self) -> tables::MansionRow {
        tables::MANSIONS[usize::from(self.0)]
    }

    pub fn hanja(self) -> &'static str {
        self.row().0
    }

    pub fn korean(self) -> &'static str {
        self.row().1
    }

    /// The seven-governor (七政) character.
    pub fn planet(self) -> &'static str {
        self.row().2
    }

    pub fn animal(self) -> &'static str {
        self.row().3
    }

    pub fn quadrant(self) -> &'static str {
        self.row().4
    }

    /// The traditional 吉宿 / 凶宿 label.
    pub fn auspicious(self) -> bool {
        self.row().5
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MansionRecord {
    name: String,
    korean: String,
    planet: String,
    animal: String,
    quadrant: String,
    auspicious: bool,
}

impl Serialize for Mansion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        MansionRecord {
            name: self.hanja().to_string(),
            korean: self.korean().to_string(),
            planet: self.planet().to_string(),
            animal: self.animal().to_string(),
            quadrant: self.quadrant().to_string(),
            auspicious: self.auspicious(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Mansion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = MansionRecord::deserialize(deserializer)?.name;
        (0..28)
            .map(Mansion)
            .find(|m| m.hanja() == name)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown mansion '{name}'")))
    }
}

/// An activity of the 宜忌 lists, serialized as its traditional characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Activity(u8);

/// English spellings accepted on input.
const ALIASES: [(&str, &str); 18] = [
    ("marriage", "嫁娶"),
    ("engagement", "訂婚"),
    ("move", "移徙"),
    ("move-in", "入宅"),
    ("open-business", "開市"),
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
];

/// 諸事不宜, "unfit for anything".
const NOTHING_FITS: &str = "諸事不宜";

impl Activity {
    /// The traditional characters.
    pub fn hanja(self) -> &'static str {
        tables::ACTIVITIES[usize::from(self.0)].0
    }

    /// The characters as the source writes them (simplified).
    pub fn simplified(self) -> &'static str {
        tables::ACTIVITIES[usize::from(self.0)].1
    }
}

impl FromStr for Activity {
    type Err = SajuError;

    /// Traditional or simplified characters, or an English alias.
    fn from_str(text: &str) -> Result<Self, SajuError> {
        let text = text.trim();
        let name = ALIASES
            .iter()
            .find(|(alias, _)| alias.eq_ignore_ascii_case(text))
            .map_or(text, |&(_, hanja)| hanja);
        tables::ACTIVITIES
            .iter()
            .position(|&(traditional, simplified)| name == traditional || name == simplified)
            .map(|i| Self(i as u8))
            .ok_or_else(|| SajuError::InvalidDateTime(format!("unknown activity '{text}'")))
    }
}

impl std::fmt::Display for Activity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.hanja())
    }
}

impl Serialize for Activity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.hanja())
    }
}

impl<'de> Deserialize<'de> for Activity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// The solar term in force on a date.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermInForce {
    /// 0 = 冬至.
    pub ordinal: u8,
    pub name: String,
    pub instant: DateTime<Utc>,
    pub starts_today: bool,
}

/// One of the 七十二候.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pentad {
    /// 0..72, 冬至 初候 first.
    pub index: u8,
    /// 1..=3.
    pub ordinal_in_term: u8,
    pub name: String,
}

/// 彭祖百忌 of the day stem and of the day branch.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PengZu {
    pub stem: String,
    pub branch: String,
}

/// 沖 and 煞.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clash {
    pub pillar: GanZi,
    pub sha_direction: Direction,
}

impl Clash {
    fn of(pillar: GanZi) -> Self {
        let branch = pillar.branch.index();
        // 申子辰 南, 巳酉丑 東, 寅午戌 北, 亥卯未 西.
        let sha_direction = [
            Direction::South,
            Direction::East,
            Direction::North,
            Direction::West,
        ][usize::from(branch % 4)];
        Self {
            pillar: GanZi::new(
                HeavenlyStem::from_index(i32::from(pillar.stem.index()) + 4),
                EarthlyBranch::from_index(i32::from(branch) + 6),
            ),
            sha_direction,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStars {
    pub year: NineStar,
    pub month: NineStar,
    pub day: NineStar,
}

/// The almanac facts of one civil date.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlmanacDay {
    pub date: NaiveDate,
    pub year_pillar: GanZi,
    pub month_pillar: GanZi,
    pub day_pillar: GanZi,
    pub solar_term: TermInForce,
    pub pentad: Pentad,
    pub officer: DayOfficer,
    pub deity: PathDeity,
    pub mansion: Mansion,
    pub peng_zu: PengZu,
    pub clash: Clash,
    pub stars: DayStars,
    /// 宜
    pub recommends: Vec<Activity>,
    /// 忌
    pub avoids: Vec<Activity>,
}

/// One of the twelve double hours of a date.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlmanacHour {
    pub branch: EarthlyBranch,
    pub pillar: GanZi,
    pub deity: PathDeity,
    pub star: NineStar,
    pub clash: Clash,
}

impl AlmanacDay {
    /// The hours 子..亥. 子 runs from 23:00 of the previous evening to 01:00 and
    /// takes this date's day stem.
    ///
    /// The term in force already tells which half of the year the date is in,
    /// so the calendar is not consulted.
    pub fn hours(&self, _calendar: &TermCalendar) -> [AlmanacHour; 12] {
        // Terms 0..12 run from 冬至 to the eve of 夏至.
        let ascending = self.solar_term.ordinal < 12;
        let day_stem = i32::from(self.day_pillar.stem.index());
        let day_branch = self.day_pillar.branch.index();
        std::array::from_fn(|h| {
            let branch = EarthlyBranch::ALL[h];
            let stem = HeavenlyStem::from_index((day_stem % 5) * 2 + h as i32);
            let pillar = GanZi::new(stem, branch);
            AlmanacHour {
                branch,
                pillar,
                deity: PathDeity::of(day_branch, branch.index()),
                star: stars::hour_star(ascending, day_branch, branch.index()),
                clash: Clash::of(pillar),
            }
        })
    }
}

/// Julian day number of a civil date.
fn julian_day(date: NaiveDate) -> i64 {
    // 0001-01-01 is day 1 of the common era and JDN 1721426.
    i64::from(date.num_days_from_ce()) + 1_721_425
}

/// Sexagenary index of a date, 甲子 = 0.
fn day_index(date: NaiveDate) -> i64 {
    (julian_day(date) + 49).rem_euclid(60)
}

/// Terms before the first date: the day-star anchor can lie most of a year back.
const DAYS_BEFORE: u64 = 400;
/// Terms after the last date: an anchor can precede its solstice by weeks.
const DAYS_AFTER: u64 = 40;

#[derive(Debug, Clone, Copy)]
struct Term {
    date: NaiveDate,
    /// 0 = 冬至.
    ordinal: u8,
    instant: DateTime<Utc>,
}

/// The 24 solar terms around a range of dates, with their local dates.
#[derive(Debug, Clone)]
pub struct TermCalendar {
    from: NaiveDate,
    to: NaiveDate,
    /// Ascending.
    terms: Vec<Term>,
}

impl TermCalendar {
    /// Terms from `from - 400 days` through `to + 40 days`, dated in `zone`.
    pub fn covering<Z: TimeZone>(
        from: NaiveDate,
        to: NaiveDate,
        zone: &Z,
    ) -> Result<Self, SajuError> {
        let out_of_range =
            || SajuError::InvalidDateTime(format!("date range {from}..{to} is out of range"));
        // The pillar arithmetic and zone conversions stay well inside chrono's limits.
        if from > to || from.year() < -9999 || to.year() > 9999 {
            return Err(out_of_range());
        }
        let start = from
            .checked_sub_days(Days::new(DAYS_BEFORE))
            .ok_or_else(out_of_range)?;
        let end = to
            .checked_add_days(Days::new(DAYS_AFTER))
            .ok_or_else(out_of_range)?;

        let engine = AstroEngine::new();
        let mut cursor = start.and_time(NaiveTime::MIN).and_utc();
        // Eon's term index: 0 = 立春.
        let mut index = (engine.get_solar_term_index(cursor)? + 1) % 24;
        let mut terms = Vec::new();
        loop {
            let instant = engine.find_solar_term_time(cursor, index)?;
            let date = instant.with_timezone(zone).date_naive();
            if date > end {
                break;
            }
            terms.push(Term {
                date,
                ordinal: (index + 3) % 24,
                instant,
            });
            // Terms are about fifteen days apart.
            cursor = instant + chrono::Duration::days(1);
            index = (index + 1) % 24;
        }
        Ok(Self { from, to, terms })
    }

    /// The latest term dated on or before `date` that `wanted` accepts.
    fn latest(&self, date: NaiveDate, wanted: impl Fn(u8) -> bool) -> Result<Term, SajuError> {
        let end = self.terms.partition_point(|t| t.date <= date);
        self.terms[..end]
            .iter()
            .rev()
            .find(|t| wanted(t.ordinal))
            .copied()
            .ok_or_else(|| {
                SajuError::CalculationError(format!("no solar term found before {date}"))
            })
    }

    /// The day star, counted from the latest 甲子 anchor of a solstice.
    fn day_star(&self, date: NaiveDate) -> Result<NineStar, SajuError> {
        let day = julian_day(date);
        self.terms
            .iter()
            .filter(|t| t.ordinal % 12 == 0)
            .filter_map(|t| {
                // The 甲子 day nearest the solstice date.
                let g = day_index(t.date);
                let offset = if g <= 29 { -g } else { 60 - g };
                let anchor = julian_day(t.date) + offset;
                (anchor <= day).then_some((anchor, t.ordinal == 0))
            })
            .max_by_key(|&(anchor, _)| anchor)
            .map(|(anchor, winter)| stars::day_star(winter, day - anchor))
            .ok_or_else(|| SajuError::CalculationError(format!("no solstice before {date}")))
    }

    /// The almanac of one date inside the covered range.
    pub fn day(&self, date: NaiveDate) -> Result<AlmanacDay, SajuError> {
        if date < self.from || date > self.to {
            return Err(SajuError::InvalidDateTime(format!(
                "{date} is outside the term calendar {}..{}",
                self.from, self.to
            )));
        }
        let term = self.latest(date, |_| true)?;
        // 節 have odd ordinals: 小寒 (1) starts 丑, 立春 (3) 寅, ... 大雪 (23) 子.
        let month_branch = self.latest(date, |o| o % 2 == 1)?.ordinal.div_ceil(2) % 12;
        // The year starts on the 立春 date (ordinal 3).
        let year = self.latest(date, |o| o == 3)?.date.year();

        let year_pillar = GanZi::from_year(year);
        let month_ordinal = (month_branch + 10) % 12;
        let month_stem = (i32::from(year_pillar.stem.index()) % 5) * 2 + 2;
        let month_pillar = GanZi::new(
            HeavenlyStem::from_index(month_stem + i32::from(month_ordinal)),
            EarthlyBranch::from_index(i32::from(month_branch)),
        );
        let day_pillar = GanZi::from_index(day_index(date) as i32);
        let (day_stem, day_branch) = (day_pillar.stem.index(), day_pillar.branch.index());

        let since = julian_day(date) - julian_day(term.date);
        let k = (since / 5).min(2) as u8;
        let officer = (day_branch + 12 - month_branch) % 12;
        let mansion = (julian_day(date) + 11).rem_euclid(28) as u8;

        let (recommends, avoids) = day_taboo(month_branch, day_index(date) as usize);

        Ok(AlmanacDay {
            date,
            year_pillar,
            month_pillar,
            day_pillar,
            solar_term: TermInForce {
                ordinal: term.ordinal,
                name: tables::TERM_NAMES[usize::from(term.ordinal)].to_string(),
                instant: term.instant,
                starts_today: term.date == date,
            },
            pentad: Pentad {
                index: term.ordinal * 3 + k,
                ordinal_in_term: k + 1,
                name: tables::PENTADS[usize::from(term.ordinal)][usize::from(k)].to_string(),
            },
            officer: DayOfficer::ALL[usize::from(officer)],
            deity: PathDeity::of(month_branch, day_branch),
            mansion: Mansion(mansion),
            peng_zu: PengZu {
                stem: tables::PENG_ZU_STEM[usize::from(day_stem)].to_string(),
                branch: tables::PENG_ZU_BRANCH[usize::from(day_branch)].to_string(),
            },
            clash: Clash::of(day_pillar),
            stars: DayStars {
                year: stars::year_star(year),
                month: stars::month_star(year_pillar.branch.index(), month_ordinal),
                day: self.day_star(date)?,
            },
            recommends,
            avoids,
        })
    }
}

/// The 宜 and 忌 lists of a day under a month branch.
fn day_taboo(month_branch: u8, day_index: usize) -> (Vec<Activity>, Vec<Activity>) {
    let entry = tables::DAY_TABOO[usize::from(month_branch)]
        .split(';')
        .nth(day_index)
        .unwrap_or_default();
    let (yi, ji) = entry.split_once(',').unwrap_or_default();
    let decode = |list: &str| {
        list.as_bytes()
            .chunks(2)
            .filter_map(|pair| {
                let hex = std::str::from_utf8(pair).ok()?;
                u8::from_str_radix(hex, 16).ok().map(Activity)
            })
            .collect()
    };
    (decode(yi), decode(ji))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every entry of the table is two lists of valid activity indices.
    #[test]
    fn the_day_table_is_well_formed() {
        for (branch, row) in tables::DAY_TABOO.iter().enumerate() {
            let entries: Vec<&str> = row.split_terminator(';').collect();
            assert_eq!(entries.len(), 60, "month branch {branch}");
            for (i, entry) in entries.iter().enumerate() {
                let lists: Vec<&str> = entry.split(',').collect();
                assert_eq!(lists.len(), 2);
                let (yi, ji) = day_taboo(branch as u8, i);
                assert_eq!(yi.len() * 2, lists[0].len());
                assert_eq!(ji.len() * 2, lists[1].len());
                for activity in yi.iter().chain(&ji) {
                    assert!(usize::from(activity.0) < tables::ACTIVITIES.len());
                }
            }
        }
    }

    #[test]
    fn aliases_and_the_unfit_entry_name_activities() {
        for (_, hanja) in ALIASES {
            assert!(hanja.parse::<Activity>().is_ok(), "{hanja}");
        }
        assert!(NOTHING_FITS.parse::<Activity>().is_ok());
    }
}
