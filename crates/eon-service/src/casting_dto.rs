//! DTOs of I Ching casting; re-exported by [`crate::dto`].

use crate::dto::{AnalysisInput, AnalysisMeta};
use eon_core::Gender;
use eon_saju::{EarthlyBranch, GanZi};
use serde::{Deserialize, Serialize};

pub use eon_iching::{
    Generation, Hexagram, LiuYaoChart, MeihuaCast, Topic, Trigram, UseSelection, UseTarget,
};

/// Which texts to return with a cast.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextSelection {
    None,
    /// The Chinese 周易.
    #[default]
    Zh,
    /// Legge's 1882 English translation.
    En,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CastMethod {
    /// Six digits from `6789`, line 1 first.
    Lines(String),
    /// Six groups of three coins (`3` = 背, `2` = 字), line 1 first.
    Coins(String),
    /// Virtual coins from an explicit seed.
    Seed(u64),
    /// 梅花易數: one number (物數占) or two (丈尺占; 尺寸占 with `add_hour`).
    Numbers {
        first: u64,
        second: Option<u64>,
        add_hour: bool,
    },
    /// 梅花易數 聲音占.
    Sound(u64),
    /// 梅花易數 年月日時起卦.
    Time,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CastingAnalysisInput {
    pub method: CastMethod,
    /// Local civil time and place. It is never taken from the clock.
    pub at: Option<AnalysisInput>,
    /// Replaces `at` for the number methods.
    pub hour_branch: Option<EarthlyBranch>,
    /// With `day`: replaces `at` for Liu Yao.
    pub month_branch: Option<EarthlyBranch>,
    pub day: Option<GanZi>,
    pub liuyao: bool,
    pub topic: Option<Topic>,
    pub use_target: Option<UseTarget>,
    pub gender: Option<Gender>,
    pub use_night_rat_hour: bool,
    pub true_solar_time: bool,
    pub texts: TextSelection,
}

impl CastingAnalysisInput {
    pub fn new(method: CastMethod) -> Self {
        Self {
            method,
            at: None,
            hour_branch: None,
            month_branch: None,
            day: None,
            liuyao: false,
            topic: None,
            use_target: None,
            gender: None,
            use_night_rat_hour: false,
            true_solar_time: true,
            texts: TextSelection::default(),
        }
    }

    pub fn with_at(mut self, at: AnalysisInput) -> Self {
        self.at = Some(at);
        self
    }

    pub fn with_hour_branch(mut self, hour_branch: EarthlyBranch) -> Self {
        self.hour_branch = Some(hour_branch);
        self
    }

    pub fn with_month_branch(mut self, month_branch: EarthlyBranch) -> Self {
        self.month_branch = Some(month_branch);
        self
    }

    pub fn with_day(mut self, day: GanZi) -> Self {
        self.day = Some(day);
        self
    }

    pub fn with_liuyao(mut self, liuyao: bool) -> Self {
        self.liuyao = liuyao;
        self
    }

    pub fn with_topic(mut self, topic: Topic) -> Self {
        self.topic = Some(topic);
        self
    }

    pub fn with_use_target(mut self, use_target: UseTarget) -> Self {
        self.use_target = Some(use_target);
        self
    }

    pub fn with_gender(mut self, gender: Gender) -> Self {
        self.gender = Some(gender);
        self
    }

    pub fn with_night_rat_hour(mut self, use_night_rat_hour: bool) -> Self {
        self.use_night_rat_hour = use_night_rat_hour;
        self
    }

    pub fn with_true_solar_time(mut self, true_solar_time: bool) -> Self {
        self.true_solar_time = true_solar_time;
        self
    }

    pub fn with_texts(mut self, texts: TextSelection) -> Self {
        self.texts = texts;
        self
    }
}

/// The lunar date of the casting day (KST-based calendar).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CastingLunarDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub is_leap_month: bool,
    /// Branch of the lunar year, which changes at lunar New Year and not at 立春.
    pub year_branch: EarthlyBranch,
}

/// The calendar values a cast used; absent members were neither given nor needed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CastingCalendarInfo {
    pub lunar: Option<CastingLunarDate>,
    pub month_branch: Option<EarthlyBranch>,
    pub day: Option<GanZi>,
    pub hour_branch: Option<EarthlyBranch>,
    pub void_branches: Option<[EarthlyBranch; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HexagramSummary {
    /// King Wen number.
    pub number: u8,
    pub name: String,
    pub symbol: char,
    /// Bottom line first, `1` for yang.
    pub bits: String,
    pub lower: Trigram,
    pub upper: Trigram,
}

impl From<Hexagram> for HexagramSummary {
    fn from(h: Hexagram) -> Self {
        Self {
            number: h.king_wen(),
            name: h.name().to_string(),
            symbol: h.symbol(),
            bits: h.bit_string(),
            lower: h.lower(),
            upper: h.upper(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HexagramText {
    pub number: u8,
    pub name: String,
    pub zh: Option<eon_iching::ZhouyiText>,
    pub en: Option<eon_iching::LeggeText>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CastingAnalysisOutput {
    /// Present only when a moment (`at`) was used.
    pub meta: Option<AnalysisMeta>,
    pub calendar: Option<CastingCalendarInfo>,
    /// `lines`, `coins`, `seed`, `numbers`, `sound` or `time`.
    pub method: String,
    pub lines: [u8; 6],
    pub primary: HexagramSummary,
    pub moving_lines: Vec<u8>,
    pub changed: Option<HexagramSummary>,
    /// 互卦
    pub nuclear: HexagramSummary,
    /// 錯卦
    pub opposite: HexagramSummary,
    /// 綜卦
    pub reverse: HexagramSummary,
    pub meihua: Option<MeihuaCast>,
    pub liuyao: Option<LiuYaoChart>,
    pub selection: Option<UseSelection>,
    /// The primary hexagram, then the changed one.
    pub texts: Vec<HexagramText>,
}

/// One hexagram looked up by number, name or symbol.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HexagramReference {
    pub hexagram: HexagramSummary,
    /// 八宮
    pub palace: Trigram,
    pub generation: Generation,
    pub shi: u8,
    pub ying: u8,
    pub nuclear: HexagramSummary,
    pub opposite: HexagramSummary,
    pub reverse: HexagramSummary,
    pub text: Option<HexagramText>,
}

/// Names of the hexagrams of a HeLuo result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeLuoHexagramNames {
    pub pre_natal: String,
    pub post_natal: String,
    /// In the order of `lifetimeCycles`.
    pub lifetime_cycles: Vec<String>,
}

impl HeLuoHexagramNames {
    pub fn of(result: &eon_saju::analysis::heluo::HeLuoResult) -> Self {
        let name = |n: u8| {
            Hexagram::from_king_wen(n)
                .map_or("", Hexagram::name)
                .to_string()
        };
        Self {
            pre_natal: name(result.pre_natal_hexagram),
            post_natal: name(result.post_natal_hexagram),
            lifetime_cycles: result
                .lifetime_cycles
                .iter()
                .map(|c| name(c.hexagram_index))
                .collect(),
        }
    }
}
