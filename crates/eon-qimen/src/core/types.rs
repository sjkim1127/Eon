use crate::core::elements::{Deity, Door, Palace, Star};
use chrono::{DateTime, Utc};
use eon_saju::core::ganzi::GanZi;
use eon_saju::core::stem::HeavenlyStem;
use serde::{Deserialize, Serialize};

/// Which pillar leads a plate: the hour (時家), day (日家), month (月家) or year (年家).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlateScope {
    #[default]
    Hour,
    Day,
    Month,
    Year,
}

/// How the ju of an hour plate is chosen: 拆補 or 置閏.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JuMethod {
    #[default]
    ChaiBu,
    ZhiRun,
}

/// Placement of the hidden stems (暗干): from the value envoy door (值使門起) or from the home
/// palace of each door (門地暗干). Both are modern practice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HiddenStemMethod {
    #[default]
    ZhiShi,
    DoorHome,
}

/// Where a scheduled yuan stands against its solar term: 正授, 超神 or 接氣.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JuState {
    #[default]
    ZhengShou,
    ChaoShen,
    JieQi,
}

/// How the ju of an hour or day plate was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JuDetail {
    /// 0 = 立春; day scope: 21 冬至 or 9 夏至
    pub solar_term_index: u8,
    /// 0 上元, 1 中元, 2 下元
    pub yuan: u8,
    /// Hour scope: the 甲/己 day heading the five-day yuan; day scope: the cycle's 甲子
    pub fu_tou: GanZi,
    /// Term day minus the first day of the cycle; 置閏 and day scope only
    pub lead_days: Option<i32>,
    /// 置閏 and day scope only
    pub state: Option<JuState>,
    /// A 閏奇 cycle (hour scope) or the repeated 下元 of a long half-year (day scope)
    pub leap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PalaceState {
    pub palace: Palace,
    pub earth_stem: Option<HeavenlyStem>,  // Earth Plate Stem
    pub heaven_stem: Option<HeavenlyStem>, // Heaven Plate Stem
    pub door: Option<Door>,                // Eight Doors
    pub star: Option<Star>,                // Nine Stars
    pub deity: Option<Deity>,              // Eight Deities
    /// Centre stem lodged in palace 2 of the earth plate
    #[serde(default)]
    pub lodged_earth_stem: Option<HeavenlyStem>,
    /// Centre stem travelling with 天禽 on the heaven plate
    #[serde(default)]
    pub lodged_heaven_stem: Option<HeavenlyStem>,
    /// 天禽, which rides with 天芮
    #[serde(default)]
    pub lodged_star: Option<Star>,
    /// Hidden stem (暗干)
    #[serde(default)]
    pub hidden_stem: Option<HeavenlyStem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenPan {
    pub time: DateTime<Utc>,
    pub hour_pillar: GanZi,
    pub day_pillar: GanZi,
    pub month_pillar: GanZi,
    pub year_pillar: GanZi,
    pub is_yin_ju: bool,                // Dun pattern (Yin/Yang)
    pub ju_number: u8,                  // Ju number (1~9)
    pub palaces: Vec<PalaceState>,      // 1~9 Palaces (always 9)
    pub value_chief_star: Option<Star>, // Zhi Fu (Value Chief - Star)
    pub value_envoy_door: Option<Door>, // Zhi Shi (Value Envoy - Door)
    #[serde(default)]
    pub scope: PlateScope,
    /// Meaningful for the hour scope only
    #[serde(default)]
    pub ju_method: JuMethod,
    #[serde(default)]
    pub hidden_stem_method: HiddenStemMethod,
    /// `None` for year and month plates and for hand-built plates
    #[serde(default)]
    pub ju_detail: Option<JuDetail>,
}

impl QimenPan {
    /// The pillar of the plate's scope.
    pub fn lead_pillar(&self) -> GanZi {
        match self.scope {
            PlateScope::Hour => self.hour_pillar,
            PlateScope::Day => self.day_pillar,
            PlateScope::Month => self.month_pillar,
            PlateScope::Year => self.year_pillar,
        }
    }
}
