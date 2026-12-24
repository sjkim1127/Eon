//! 小運 (minor luck): one pillar for every year of age.
//!
//! Age is 虛歲: age 1 is the solar-term year of birth, which starts at 立春.
//!
//! Two methods are offered, both described in 三命通會 卷二 論小運:
//!
//! - [`MinorLuckMethod::HourPillar`] (醉醒子法): step from the hour pillar, once per year of age,
//!   in the direction of 大運. It needs the birth hour.
//! - [`MinorLuckMethod::FixedStart`] (古法): men step forward from 丙寅 and women backward from
//!   壬申, whatever the chart.

use crate::analysis::major_luck::LuckDirection;
use crate::core::ganzi::GanZi;
use crate::core::pillars::FourPillars;
use crate::core::ten_gods::TenGod;
use chrono::Datelike;
use serde::{Deserialize, Serialize};

/// Last age of the sequence (the span of ten major luck cycles).
const MAX_AGE: u32 = 100;
/// Sexagenary index of 丙寅, where the fixed-start method begins for men.
const BING_YIN: i32 = 2;
/// Sexagenary index of 壬申, where the fixed-start method begins for women.
const REN_SHEN: i32 = 8;

/// How the minor luck pillars are counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MinorLuckMethod {
    /// 醉醒子法: from the hour pillar, in the direction of 大運
    #[default]
    HourPillar,
    /// 古法: from 丙寅 (male, forward) or 壬申 (female, backward)
    FixedStart,
}

/// The minor luck of one year of age.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinorLuck {
    /// 虛歲, from 1
    pub age: u32,
    /// Solar-term year (it starts at 立春)
    pub year: i32,
    pub ganzi: GanZi,
    pub stem_god: TenGod,
    pub branch_god: TenGod,
}

/// Minor luck pillars for ages 1 to 100.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinorLuckAnalysis {
    pub method: MinorLuckMethod,
    pub direction: LuckDirection,
    pub cycles: Vec<MinorLuck>,
}

impl MinorLuckAnalysis {
    /// `None` for [`MinorLuckMethod::HourPillar`] when the birth time is unknown.
    /// Uses `pillars.gender`.
    pub fn calculate(pillars: &FourPillars, method: MinorLuckMethod) -> Option<Self> {
        // The pillar of age 1 and the direction of the count.
        let (first, direction) = match method {
            MinorLuckMethod::HourPillar => {
                let hour = pillars.hour?;
                let direction =
                    LuckDirection::from_year_and_gender(pillars.year.stem, pillars.gender);
                (i32::from(hour.index()) + step(direction), direction)
            }
            MinorLuckMethod::FixedStart => {
                if pillars.gender.is_male() {
                    (BING_YIN, LuckDirection::Forward)
                } else {
                    (REN_SHEN, LuckDirection::Reverse)
                }
            }
        };
        let birth_year = birth_solar_year(pillars);
        let day_master = pillars.day_master();

        let cycles = (1..=MAX_AGE)
            .map(|age| {
                let elapsed = (age - 1) as i32;
                let ganzi = GanZi::from_index(first + step(direction) * elapsed);
                MinorLuck {
                    age,
                    year: birth_year + elapsed,
                    ganzi,
                    stem_god: TenGod::from_stems(day_master, ganzi.stem),
                    branch_god: TenGod::from_stem_and_branch(day_master, ganzi.branch),
                }
            })
            .collect();

        Some(Self {
            method,
            direction,
            cycles,
        })
    }

    /// The entry of an age in 虛歲.
    pub fn at_age(&self, age: u32) -> Option<&MinorLuck> {
        self.cycles.iter().find(|c| c.age == age)
    }

    /// The entry of a solar-term year.
    pub fn for_year(&self, solar_year: i32) -> Option<&MinorLuck> {
        self.cycles.iter().find(|c| c.year == solar_year)
    }
}

const fn step(direction: LuckDirection) -> i32 {
    match direction {
        LuckDirection::Forward => 1,
        LuckDirection::Reverse => -1,
    }
}

/// The solar-term year of birth, which the year pillar names. It is the UTC calendar year or the
/// one before it: 立春 is far from the turn of the calendar year in every time zone.
fn birth_solar_year(pillars: &FourPillars) -> i32 {
    let calendar_year = pillars.birth_time.year();
    if (calendar_year - 4).rem_euclid(60) == i32::from(pillars.year.index()) {
        calendar_year
    } else {
        calendar_year - 1
    }
}
