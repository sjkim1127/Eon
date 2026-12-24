//! Limit layers (運限): 童限 / 大限, 小限, 流年, 流月, 流日 and 流時, with the flow stars (流曜·運曜)
//! and the twelve palace names of each layer.
//!
//! | Layer | 命宮 | Ganzhi |
//! |---|---|---|
//! | 童限 (age below the bureau number) | 命·財帛·疾厄·夫妻·福德·官祿 for ages 1..=6 | that palace |
//! | 大限 | the decade palace | that palace |
//! | 小限 | [`xiaoxian_palace`] | that palace |
//! | 流年 | palace of the lunar-year branch | lunar year |
//! | 流月 | 斗君 + (month − 1) | 五虎遁 month |
//! | 流日 | 流月 + (day − 1) | day of the civil date |
//! | 流時 | 流日 + hour branch | 五鼠遁 hour |
//!
//! Rules as in `iztro` 2.7.1 (MIT); 童限 follows 《紫微斗數全書》安童限訣.

use chrono::NaiveDate;
use eon_saju::core::branch::EarthlyBranch;
use eon_saju::core::stem::HeavenlyStem;
use serde::{Deserialize, Serialize};

use crate::annual::liu_chang_qu;
use crate::calendar::{hour_to_time_branch_idx, solar_to_lunar_birth_with};
use crate::chart::LeapMonthRule;
use crate::destiny_patterns::{self, PatternView, ViewStar};
use crate::error::ZwdsError;
use crate::limits::{dou_jun_palace, xiaoxian_palace};
use crate::palace::{
    fix_index, get_palace_name, get_palace_stem, std_idx_to_zwds_idx, zwds_idx_to_std_idx,
};
use crate::query::SiHuaLanding;
use crate::stars::{assistant, location};
use crate::twelve_gods::{annual_gods, AnnualGods};
use crate::types::{DestinyPattern, PalaceIndex, PalaceName, SiHuaType, ZwdsChart, ZwdsStar};

/// Which limit a [`LimitLayer`] describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitKind {
    TongXian,
    DaXian,
    XiaoXian,
    LiuNian,
    LiuYue,
    LiuRi,
    LiuShi,
}

impl LimitKind {
    /// Chinese name of the limit.
    pub fn hanja(&self) -> &'static str {
        match self {
            Self::TongXian => "童限",
            Self::DaXian => "大限",
            Self::XiaoXian => "小限",
            Self::LiuNian => "流年",
            Self::LiuYue => "流月",
            Self::LiuRi => "流日",
            Self::LiuShi => "流時",
        }
    }

    /// Prefix of the layer's flow stars; 小限 has none.
    fn flow_prefix(&self) -> Option<&'static str> {
        match self {
            Self::TongXian | Self::DaXian => Some("運"),
            Self::XiaoXian => None,
            Self::LiuNian => Some("流"),
            Self::LiuYue => Some("月"),
            Self::LiuRi => Some("日"),
            Self::LiuShi => Some("時"),
        }
    }
}

/// The stars that move with a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowStarKind {
    Kui,
    Yue,
    Chang,
    Qu,
    Lu,
    Yang,
    Tuo,
    Ma,
    Luan,
    Xi,
    /// 年解, on the 流年 layer only.
    NianJie,
}

impl FlowStarKind {
    fn hanja(&self) -> &'static str {
        match self {
            Self::Kui => "魁",
            Self::Yue => "鉞",
            Self::Chang => "昌",
            Self::Qu => "曲",
            Self::Lu => "祿",
            Self::Yang => "羊",
            Self::Tuo => "陀",
            Self::Ma => "馬",
            Self::Luan => "鸞",
            Self::Xi => "喜",
            Self::NianJie => "年解",
        }
    }

    /// The natal star a limit-layer pattern reads this flow star as.
    fn natal_counterpart(&self) -> Option<ZwdsStar> {
        Some(match self {
            Self::Kui => ZwdsStar::TianKui,
            Self::Yue => ZwdsStar::TianYue,
            Self::Chang => ZwdsStar::WenChang,
            Self::Qu => ZwdsStar::WenQu,
            Self::Lu => ZwdsStar::LuCun,
            Self::Yang => ZwdsStar::QingYang,
            Self::Tuo => ZwdsStar::TuoLuo,
            Self::Ma => ZwdsStar::TianMa,
            Self::Luan => ZwdsStar::HongLuan,
            Self::Xi => ZwdsStar::TianXi,
            Self::NianJie => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlowStar {
    pub kind: FlowStarKind,
    /// Prefixed name, e.g. 運祿 or 流馬 (年解 has no prefix).
    pub name_hanja: String,
    pub palace_idx: PalaceIndex,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LimitLayer {
    pub kind: LimitKind,
    /// 命宮 of the layer.
    pub palace_idx: PalaceIndex,
    /// Natal name of that palace.
    pub palace_name: PalaceName,
    pub stem_hanja: String,
    /// Calendar branch; differs from the palace branch for 流月, 流日 and 流時.
    pub branch_hanja: String,
    /// [化祿, 化權, 化科, 化忌] of the layer stem in the chart's school.
    pub si_hua: [ZwdsStar; 4],
    /// Where those stars stand, with natal palace names.
    pub landings: Vec<SiHuaLanding>,
    /// Palace names of the layer, by palace index.
    pub palace_names: [PalaceName; 12],
    pub flow_stars: Vec<FlowStar>,
    /// Patterns of the layer (大限 / 童限 and 流年 only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patterns: Vec<DestinyPattern>,
}

/// Every limit in effect at one instant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Horoscope {
    pub lunar_year: i32,
    pub lunar_month: u32,
    pub lunar_day: u32,
    pub is_leap_month: bool,
    /// Month used for 流月 after the chart's leap-month rule.
    pub effective_month: u32,
    /// Hour branch, 子 = 0.
    pub hour_branch_idx: usize,
    /// 虛歲, counted from the lunar birth year.
    pub nominal_age: u32,
    /// 斗君 of the target year, where 流月 month 1 starts.
    pub dou_jun_palace_idx: PalaceIndex,
    /// 童限 or 大限; `None` past the twelfth decade.
    pub decadal: Option<LimitLayer>,
    pub minor: LimitLayer,
    pub annual: LimitLayer,
    /// 流年 歲前 / 將前 by palace.
    pub annual_gods: [AnnualGods; 12],
    pub monthly: LimitLayer,
    pub daily: LimitLayer,
    pub hourly: LimitLayer,
}

/// Childhood limit (童限) of one lunar year.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TongXian {
    pub age: u32,
    pub palace_idx: PalaceIndex,
    pub palace_name: PalaceName,
    pub stem_hanja: String,
    pub branch_hanja: String,
    pub si_hua: [ZwdsStar; 4],
}

/// 童限 palaces for ages 1..=6, as offsets from the 命宮 (命 財帛 疾厄 夫妻 福德 官祿).
const TONG_XIAN_OFFSETS: [usize; 6] = [0, 8, 7, 10, 2, 4];

/// Stem and standard branch index of a layer.
type Ganzhi = (HeavenlyStem, usize);

impl ZwdsChart {
    /// Limits in effect at `date` and `hour`, civil local time without DST.
    pub fn horoscope(&self, date: NaiveDate, hour: u32) -> Result<Horoscope, ZwdsError> {
        use chrono::Datelike;

        if hour > 23 {
            return Err(ZwdsError::InvalidTargetDate(format!("hour {hour}")));
        }
        let (date, hour_branch_idx) = if hour == 23 && self.options.late_zi_day_shift {
            let next = date
                .succ_opt()
                .ok_or_else(|| ZwdsError::InvalidTargetDate(format!("{date} {hour}:00")))?;
            (next, 0)
        } else {
            (date, hour_to_time_branch_idx(hour))
        };
        let lunar = solar_to_lunar_birth_with(
            date.year(),
            date.month(),
            date.day(),
            hour,
            self.options.lunar_standard,
        )?;
        let age = lunar.year - self.birth_lunar.year + 1;
        if age < 1 {
            return Err(ZwdsError::InvalidTargetDate(format!(
                "{date} is before the lunar birth year {}",
                self.birth_lunar.year
            )));
        }
        let age = age as u32;
        let effective_month = if lunar.is_leap_month
            && lunar.day > 15
            && self.options.leap_month_rule == LeapMonthRule::SplitAtDay15
        {
            lunar.month + 1
        } else {
            lunar.month
        };

        let year_stem = HeavenlyStem::from_index(lunar.year_stem_idx as i32);
        let annual_palace = std_idx_to_zwds_idx(lunar.year_branch_idx);
        let dou_jun = dou_jun_palace(
            lunar.year_branch_idx,
            self.birth_lunar.month,
            self.birth_lunar.time_branch_idx,
        );

        let month_step = effective_month as usize - 1;
        let month_palace = (dou_jun + month_step) % 12;
        let month_ganzhi = (
            // 五虎遁: the stem of the 寅 month is the stem of the 寅 palace.
            HeavenlyStem::from_index(
                ((get_palace_stem(year_stem, 0).index() as usize + month_step) % 10) as i32,
            ),
            (2 + month_step) % 12,
        );

        let day_palace = (month_palace + lunar.day as usize - 1) % 12;
        let day_index = eon_data::manseryuk::get_day_ganzi_index(date);
        let day_stem = day_index % 10;
        let day_ganzhi = (
            HeavenlyStem::from_index(day_stem as i32),
            (day_index % 12) as usize,
        );

        let hour_palace = (day_palace + hour_branch_idx) % 12;
        let hour_ganzhi = (
            // 五鼠遁.
            HeavenlyStem::from_index(((day_stem as usize % 5 * 2 + hour_branch_idx) % 10) as i32),
            hour_branch_idx,
        );

        let minor_palace = xiaoxian_palace(self.birth_lunar.year_branch_idx, self.is_male, age);
        let minor = self.layer(
            LimitKind::XiaoXian,
            minor_palace,
            self.palace_ganzhi(minor_palace),
        );
        let mut annual = self.layer(
            LimitKind::LiuNian,
            annual_palace,
            (year_stem, lunar.year_branch_idx),
        );

        let mut decadal = if age < self.five_elements.value() {
            let palace = self.tong_xian_palace(age);
            Some(self.layer(LimitKind::TongXian, palace, self.palace_ganzhi(palace)))
        } else {
            self.daxian_for_age(age).map(|d| {
                let palace = d.palace_idx;
                self.layer(LimitKind::DaXian, palace, self.palace_ganzhi(palace))
            })
        };

        // Patterns: the 大限 view reads 運 stars, the 流年 view 運 and 流 stars.
        let decadal_view = decadal.as_ref().map(|d| self.limit_view(d, &[d]));
        let annual_layers: Vec<&LimitLayer> =
            decadal.iter().chain(std::iter::once(&annual)).collect();
        let annual_view = self.limit_view(&annual, &annual_layers);
        let annual_patterns = destiny_patterns::yearly_patterns(&annual_view);
        if let (Some(layer), Some(view)) = (decadal.as_mut(), decadal_view) {
            layer.patterns = destiny_patterns::decadal_patterns(&view, &annual_view, minor_palace);
        }
        annual.patterns = annual_patterns;

        Ok(Horoscope {
            lunar_year: lunar.year,
            lunar_month: lunar.month,
            lunar_day: lunar.day,
            is_leap_month: lunar.is_leap_month,
            effective_month,
            hour_branch_idx,
            nominal_age: age,
            dou_jun_palace_idx: dou_jun,
            decadal,
            minor,
            annual,
            annual_gods: annual_gods(lunar.year_branch_idx, self.options.school),
            monthly: self.layer(LimitKind::LiuYue, month_palace, month_ganzhi),
            daily: self.layer(LimitKind::LiuRi, day_palace, day_ganzhi),
            hourly: self.layer(LimitKind::LiuShi, hour_palace, hour_ganzhi),
        })
    }

    /// Childhood limit for a target lunar year, `None` once the first 大限 has started (and
    /// before the birth year).
    pub fn tong_xian(&self, target_year: i32) -> Option<TongXian> {
        let age = u32::try_from(
            target_year
                .checked_sub(self.birth_lunar.year)?
                .checked_add(1)?,
        )
        .ok()?;
        if age == 0 || age >= self.five_elements.value() {
            return None;
        }
        let palace_idx = self.tong_xian_palace(age);
        let (stem, branch) = self.palace_ganzhi(palace_idx);
        Some(TongXian {
            age,
            palace_idx,
            palace_name: self.palace_name_at(palace_idx),
            stem_hanja: stem.hanja().to_string(),
            branch_hanja: EarthlyBranch::from_index(branch as i32).hanja().to_string(),
            si_hua: self.si_hua_stars(stem),
        })
    }

    /// `age` must be in 1..=6 (every age below a bureau number is).
    fn tong_xian_palace(&self, age: u32) -> PalaceIndex {
        (self.soul_idx + TONG_XIAN_OFFSETS[(age as usize - 1) % 6]) % 12
    }

    fn palace_ganzhi(&self, palace_idx: PalaceIndex) -> Ganzhi {
        (
            self.palace_stem(palace_idx),
            zwds_idx_to_std_idx(palace_idx),
        )
    }

    fn layer(&self, kind: LimitKind, palace_idx: PalaceIndex, ganzhi: Ganzhi) -> LimitLayer {
        let (stem, branch) = ganzhi;
        LimitLayer {
            kind,
            palace_idx,
            palace_name: self.palace_name_at(palace_idx),
            stem_hanja: stem.hanja().to_string(),
            branch_hanja: EarthlyBranch::from_index(branch as i32).hanja().to_string(),
            si_hua: self.si_hua_stars(stem),
            landings: self.si_hua_landings_for_stem(stem),
            palace_names: std::array::from_fn(|p| get_palace_name(palace_idx, p)),
            flow_stars: flow_stars(kind, stem, branch),
            patterns: Vec::new(),
        }
    }

    /// The view of `layer` for pattern rules, with the flow stars of `flow_layers`.
    fn limit_view(&self, layer: &LimitLayer, flow_layers: &[&LimitLayer]) -> PatternView {
        let mut view = PatternView::natal(layer.palace_idx, None, &self.palaces);
        // Natal 四化 tags give way to the layer's.
        const TYPES: [SiHuaType; 4] = [
            SiHuaType::HuaLu,
            SiHuaType::HuaQuan,
            SiHuaType::HuaKe,
            SiHuaType::HuaJi,
        ];
        for stars in &mut view.palaces {
            for star in stars.iter_mut() {
                star.si_hua = TYPES
                    .into_iter()
                    .zip(layer.si_hua)
                    .find(|&(_, s)| s == star.star)
                    .map(|(t, _)| t);
            }
        }
        for flow in flow_layers.iter().flat_map(|l| &l.flow_stars) {
            if let Some(star) = flow.kind.natal_counterpart() {
                view.palaces[flow.palace_idx].push(ViewStar {
                    star,
                    name_hanja: flow.name_hanja.clone(),
                    si_hua: None,
                    brightness: None,
                });
            }
        }
        view
    }
}

fn flow_stars(kind: LimitKind, stem: HeavenlyStem, branch: usize) -> Vec<FlowStar> {
    use FlowStarKind as F;

    let Some(prefix) = kind.flow_prefix() else {
        return Vec::new();
    };
    let (kui, yue) = assistant::place_tiankui_tianyue(stem);
    let (chang, qu) = liu_chang_qu(stem);
    let (lu, yang, tuo) = location::place_lucun_qingyang_tuoluo(stem);
    let b = branch as i32;
    // 鸞 starts at 卯 for 子 and runs backwards; 喜 is opposite. Palace index = branch − 2.
    let luan = fix_index(1 - b);
    let mut list = vec![
        (F::Kui, kui),
        (F::Yue, yue),
        (F::Chang, chang),
        (F::Qu, qu),
        (F::Lu, lu),
        (F::Yang, yang),
        (F::Tuo, tuo),
        (F::Ma, location::place_tianma(branch)),
        (F::Luan, luan),
        (F::Xi, fix_index(luan as i32 + 6)),
    ];
    if kind == LimitKind::LiuNian {
        // 年解: 戌 counted backwards.
        list.push((F::NianJie, fix_index(8 - b)));
    }
    list.into_iter()
        .map(|(kind, palace_idx)| FlowStar {
            kind,
            name_hanja: match kind {
                F::NianJie => kind.hanja().to_string(),
                _ => format!("{prefix}{}", kind.hanja()),
            },
            palace_idx,
        })
        .collect()
}
