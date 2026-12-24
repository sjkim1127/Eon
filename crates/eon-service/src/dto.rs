use crate::error::ServiceError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

pub use crate::casting_dto::*;
pub use crate::search_dto::*;
pub use eon_data::LunarStandard;
pub use eon_qimen::core::{HiddenStemMethod, JuMethod, PlateScope};

fn is_korean(standard: &LunarStandard) -> bool {
    *standard == LunarStandard::Korean
}
pub use eon_zwds::{DestinyPattern as ZwdsDestinyPattern, ZwdsSchool};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisInput {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub is_lunar: bool,
    pub is_leap_month: bool,
    pub lat: f64,
    pub lon: f64,
    pub timezone: String,
    #[serde(default)]
    pub city: Option<String>,
    /// Birth time of day is unknown (a noon placeholder was supplied).
    #[serde(default)]
    pub unknown_time: bool,
    /// `year`, `month` and `day` are a proleptic Julian calendar date (year starting
    /// 1 January). Cannot be combined with `is_lunar`. Omitted from JSON when `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_julian: bool,
    /// Lunar calendar that reads a lunar date and builds Zi Wei Dou Shu charts.
    /// Omitted from JSON when Korean.
    #[serde(default, skip_serializing_if = "is_korean")]
    pub lunar_calendar: LunarStandard,
}

impl AnalysisInput {
    pub fn new(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        timezone: impl Into<String>,
        lat: f64,
        lon: f64,
    ) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            is_lunar: false,
            is_leap_month: false,
            lat,
            lon,
            timezone: timezone.into(),
            city: None,
            unknown_time: false,
            is_julian: false,
            lunar_calendar: LunarStandard::Korean,
        }
    }

    pub fn with_unknown_time(mut self, unknown_time: bool) -> Self {
        self.unknown_time = unknown_time;
        self
    }

    pub fn with_city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Reads the date as a proleptic Julian calendar date (year starting 1 January).
    pub fn with_julian_calendar(mut self, is_julian: bool) -> Self {
        self.is_julian = is_julian;
        self
    }

    /// Selects the lunar calendar (Korean by default).
    pub fn with_lunar_calendar(mut self, lunar_calendar: LunarStandard) -> Self {
        self.lunar_calendar = lunar_calendar;
        self
    }
}

/// The calendar of the birth date as it was entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InputCalendar {
    #[default]
    Gregorian,
    Julian,
    KoreanLunar,
    ChineseLunar,
}

impl InputCalendar {
    /// The calendar in which `input` states its date.
    pub fn of(input: &AnalysisInput) -> Self {
        match (input.is_julian, input.is_lunar, input.lunar_calendar) {
            (true, _, _) => Self::Julian,
            (false, true, LunarStandard::Korean) => Self::KoreanLunar,
            (false, true, LunarStandard::Chinese) => Self::ChineseLunar,
            (false, false, _) => Self::Gregorian,
        }
    }

    pub fn is_gregorian(&self) -> bool {
        *self == Self::Gregorian
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub is_male: bool,
    pub use_night_rat_hour: bool,
    #[serde(default)]
    pub use_equation_of_time: bool,
    pub precision: BirthTimePrecision,
    /// Rule for 小運 (minor luck)
    #[serde(default)]
    pub minor_luck_method: eon_saju::analysis::minor_luck::MinorLuckMethod,
}

impl SajuAnalysisInput {
    pub fn new(
        base: AnalysisInput,
        is_male: bool,
        use_night_rat_hour: bool,
        unknown_time: Option<bool>,
    ) -> Self {
        let precision = if unknown_time.unwrap_or(base.unknown_time) {
            BirthTimePrecision::UnknownTimeNoonProxy
        } else {
            BirthTimePrecision::Exact
        };

        Self {
            base,
            is_male,
            use_night_rat_hour,
            use_equation_of_time: false,
            precision,
            minor_luck_method: Default::default(),
        }
    }

    pub fn with_equation_of_time(mut self, use_eot: bool) -> Self {
        self.use_equation_of_time = use_eot;
        self
    }

    pub fn with_minor_luck_method(
        mut self,
        method: eon_saju::analysis::minor_luck::MinorLuckMethod,
    ) -> Self {
        self.minor_luck_method = method;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitAnalysisInput {
    #[serde(flatten)]
    pub base: SajuAnalysisInput,
    pub current: CurrentContext,
}

impl TransitAnalysisInput {
    /// `now_utc` is the instant the luck cycles are evaluated at. `None` reads
    /// the system clock once, here; pass `Some` for a deterministic analysis.
    pub fn new(base: SajuAnalysisInput, now_utc: Option<DateTime<Utc>>) -> Self {
        let analysis_timezone = base.base.timezone.clone();

        Self {
            base,
            current: CurrentContext {
                now_utc: now_utc.unwrap_or_else(Utc::now),
                analysis_timezone,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub precision: BirthTimePrecision,
    pub current: CurrentContext,
    pub target_year: Option<i32>,
    /// Instant of the transits (gochara, Sarvatobhadra and Kota chakras);
    /// the evaluation instant when absent.
    #[serde(default)]
    pub transit_time: Option<DateTime<Utc>>,
    #[serde(default)]
    pub year_type: Option<String>,
    /// Ayanamsa: Lahiri (default), FaganBradley, Raman, Krishnamurti
    #[serde(default)]
    pub ayanamsa: Option<String>,
    /// Extra dashas to calculate: conditional system ids (`shodashottari` ..
    /// `shattrimsha`), `sthira`, `drig`, `sudasa`, `narayana`, `shoola`,
    /// `sudarshana`, `applicable` (the conditional systems whose condition
    /// holds) or `all`.
    #[serde(default)]
    pub dashas: Vec<String>,
    /// Depth of the extra dashas, 1..=3 (default 2).
    #[serde(default)]
    pub dasha_levels: Option<u8>,
    /// Years of the Drig dasha: `sthira` (default) or `chara`.
    #[serde(default)]
    pub drig_years: Option<String>,
    /// Sign (1..=12) that replaces the Brahma graha's sign in the Sthira dasha.
    #[serde(default)]
    pub brahma_sign: Option<u8>,
    /// Read by gender-dependent yogas (Mahabhagya), which are not reported
    /// without it.
    #[serde(default)]
    pub gender: Option<eon_core::Gender>,
}

impl VedicAnalysisInput {
    /// `now_utc` is the evaluation instant for the dasha focus, gochara and
    /// default solar-return year. `None` reads the system clock once, here;
    /// pass `Some` for a deterministic analysis.
    pub fn new(
        base: AnalysisInput,
        unknown_time: Option<bool>,
        now_utc: Option<DateTime<Utc>>,
    ) -> Self {
        let precision = if unknown_time.unwrap_or(base.unknown_time) {
            BirthTimePrecision::UnknownTimeNoonProxy
        } else {
            BirthTimePrecision::Exact
        };

        let now = now_utc.unwrap_or_else(Utc::now);
        let analysis_timezone = base.timezone.clone();

        Self {
            base,
            precision,
            current: CurrentContext {
                now_utc: now,
                analysis_timezone,
            },
            target_year: None,
            transit_time: None,
            year_type: None,
            ayanamsa: None,
            dashas: Vec::new(),
            dasha_levels: None,
            drig_years: None,
            brahma_sign: None,
            gender: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZwdsAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub is_male: bool,
    pub target_year: Option<i32>,
    /// When `true`, leap-month days 16..=30 advance to the following lunar month.
    #[serde(default)]
    pub leap_month_split: bool,
    /// When `true`, late-Zi (23:00–23:59) births shift to the next solar day before lunar conversion.
    #[serde(default)]
    pub late_zi_day_shift: bool,
    /// Lineage for the star set, 命主 and 四化.
    #[serde(default)]
    pub school: ZwdsSchool,
    /// Instant whose limit layers are returned as `horoscope`; it also decides the target year,
    /// so it excludes `target_year`.
    #[serde(default)]
    pub target_time: Option<DateTime<Utc>>,
}

impl ZwdsAnalysisInput {
    pub fn new(base: AnalysisInput, is_male: bool, target_year: Option<i32>) -> Self {
        Self {
            base,
            is_male,
            target_year,
            leap_month_split: false,
            late_zi_day_shift: false,
            school: ZwdsSchool::default(),
            target_time: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub is_male: bool,
    #[serde(default)]
    pub use_night_rat_hour: bool,
    /// Which pillar leads the plate (hour by default)
    #[serde(default)]
    pub scope: PlateScope,
    /// 拆補 (default) or 置閏; hour plates only
    #[serde(default)]
    pub ju_method: JuMethod,
    #[serde(default)]
    pub hidden_stem_method: HiddenStemMethod,
}

impl QimenAnalysisInput {
    pub fn new(base: AnalysisInput, is_male: bool) -> Self {
        Self {
            base,
            is_male,
            use_night_rat_hour: false,
            scope: PlateScope::default(),
            ju_method: JuMethod::default(),
            hidden_stem_method: HiddenStemMethod::default(),
        }
    }

    pub fn with_scope(mut self, scope: PlateScope) -> Self {
        self.scope = scope;
        self
    }

    pub fn with_ju_method(mut self, ju_method: JuMethod) -> Self {
        self.ju_method = ju_method;
        self
    }

    pub fn with_hidden_stem_method(mut self, method: HiddenStemMethod) -> Self {
        self.hidden_stem_method = method;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentContext {
    pub now_utc: DateTime<Utc>,
    pub analysis_timezone: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BirthTimePrecision {
    Exact,
    UnknownTimeNoonProxy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisMeta {
    pub precision: BirthTimePrecision,
    pub input_time: String,
    pub corrected_time: String,
    pub is_dst: bool,
    /// Total UTC offset in hours at birth (base + DST); fractional for zones like +5:30.
    pub dst_offset_hours: Option<f64>,
    pub analysis_timezone: String,
    /// Calendar of `input_time`; omitted from JSON for Gregorian input.
    #[serde(default, skip_serializing_if = "InputCalendar::is_gregorian")]
    pub input_calendar: InputCalendar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuAnalysisOutput {
    pub meta: AnalysisMeta,
    pub report: eon_saju::report::SajuReport,
    pub relationships: eon_saju::analysis::relationships::RelationshipAnalysis,
    pub void_analysis: eon_saju::analysis::void::VoidAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicAnalysisOutput {
    pub meta: AnalysisMeta,
    pub report: eon_vedic::analysis::report::VedicAnalysisReport,
    pub tajika_report: Option<eon_vedic::analysis::report::TajikaReport>,
    pub chart: eon_vedic::core::chart::VedicChart,
    pub annual_chart: Option<eon_vedic::core::chart::VedicChart>,
    pub gochara: eon_vedic::analysis::gochara::GocharaSummary,
    pub varga_nakshatra_reports: eon_vedic::analysis::varga_nakshatra_report::VargaNakshatraReports,
    pub kp_analysis: Option<eon_vedic::analysis::kp::KpAnalysis>,
    /// Whether the birth condition of each conditional dasha holds.
    #[serde(default)]
    pub conditional_dasha_applicability: Vec<ConditionalDashaApplicability>,
    /// The extra dashas named in the input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dashas: Option<VedicExtraDashas>,
    /// Natal mrityu bhaga, 64th navamsa and 22nd drekkana.
    pub sensitive_points: eon_vedic::sensitive_points::SensitivePoints,
    /// Sarvatobhadra chakra of the transit at the evaluation instant.
    pub sarvatobhadra: eon_vedic::chakra::sarvatobhadra::SarvatobhadraChakra,
    /// Kota chakra of the transit at the evaluation instant.
    pub kota: eon_vedic::chakra::kota::KotaChakra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionalDashaApplicability {
    pub system: eon_vedic::prediction::conditional::ConditionalDashaSystem,
    pub applies: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionalDashaTimeline {
    pub system: eon_vedic::prediction::conditional::ConditionalDashaSystem,
    pub applies: bool,
    pub periods: Vec<eon_vedic::dasha::DashaPeriod>,
}

/// Dashas calculated only on request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicExtraDashas {
    #[serde(default)]
    pub conditional: Vec<ConditionalDashaTimeline>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sthira: Option<eon_vedic::rasi_dashas::SthiraDasha>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drig: Option<Vec<eon_vedic::rasi_dashas::RasiDashaPeriod>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sudasa: Option<eon_vedic::rasi_dashas::SudasaDasha>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narayana: Option<Vec<eon_vedic::rasi_dashas::RasiDashaPeriod>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shoola: Option<Vec<eon_vedic::rasi_dashas::RasiDashaPeriod>>,
    /// The Sudarshana year running at the evaluation instant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sudarshana: Option<eon_vedic::prediction::sudarshana::SudarshanaYear>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZwdsAnalysisOutput {
    pub meta: AnalysisMeta,
    pub chart: eon_zwds::ZwdsChart,
    pub current_daxian: eon_zwds::types::DaXian,
    pub current_liu_nian: eon_zwds::types::LiuNian,
    /// 小限 (annual minor limit) of the target year.
    #[serde(default)]
    pub minor_limit: Option<eon_zwds::XiaoXian>,
    /// 斗君 of the target year.
    #[serde(default)]
    pub dou_jun: Option<eon_zwds::DouJun>,
    /// 大限四化: transformations flown from the current 大限 palace stem.
    #[serde(default)]
    pub daxian_si_hua: Option<eon_zwds::PalaceSiHua>,
    /// 三方四正 of the 命宮.
    #[serde(default)]
    pub soul_san_fang_si_zheng: Option<eon_zwds::SanFangSiZheng>,
    /// 童限, when the target age is below the bureau number. `current_daxian` is then the
    /// first decade, not yet in effect, and `daxian_si_hua` is absent.
    #[serde(default)]
    pub tong_xian: Option<eon_zwds::TongXian>,
    /// Limit layers at `target_time`.
    #[serde(default)]
    pub horoscope: Option<eon_zwds::Horoscope>,
}

/// Zi Wei Dou Shu two-chart comparison (合盤); the score is a heuristic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZwdsCompatibilityOutput {
    pub meta_a: AnalysisMeta,
    pub meta_b: AnalysisMeta,
    pub result: eon_zwds::ZwdsCompatibility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IChingAnalysisOutput {
    pub meta: AnalysisMeta,
    pub result: eon_saju::analysis::heluo::HeLuoResult,
    /// Chinese names of the hexagrams that `result` holds as King Wen numbers.
    pub hexagram_names: HeLuoHexagramNames,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub house_system: String, // "P", "K", "W", "E", etc.
    /// "tropical" (default) or "sidereal".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zodiac: Option<String>,
    /// Ayanamsa of the sidereal zodiac (default Fagan-Bradley).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ayanamsa: Option<String>,
}

impl WesternAnalysisInput {
    pub fn new(base: AnalysisInput, house_system: String) -> Self {
        Self {
            base,
            house_system,
            zodiac: None,
            ayanamsa: None,
        }
    }

    pub fn with_zodiac(mut self, zodiac: Option<String>, ayanamsa: Option<String>) -> Self {
        self.zodiac = zodiac;
        self.ayanamsa = ayanamsa;
        self
    }
}

/// Filters of a transit search by name; an empty list means the default.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternSearchFilter {
    /// Transiting bodies (default Mars to Pluto); "all" is every body but the Moon.
    #[serde(default)]
    pub bodies: Vec<String>,
    /// Natal points (default every planet, the Ascendant and the Midheaven).
    #[serde(default)]
    pub points: Vec<String>,
    /// Aspects (default the five major ones).
    #[serde(default)]
    pub aspects: Vec<String>,
}

/// Exact transit hits over a date range.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternTransitSearchOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::TransitSearchResult,
}

/// Solar and lunar eclipses over a date range.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternEclipseOutput {
    pub meta: AnalysisMeta,
    pub result: Vec<eon_western::EclipseHit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternAnalysisOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::WesternResult,
    /// Accidental fortitudes and debilities of the seven classical planets.
    #[serde(default)]
    pub accidental_dignities: Vec<eon_western::AccidentalDignity>,
    /// Mutual receptions by any essential dignity.
    #[serde(default)]
    pub receptions: Vec<eon_western::DignityReception>,
}

/// The natal chart of the birth instant cast for another place.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WesternRelocationOutput {
    /// Meta of the birth, which the relocation does not change.
    pub meta: AnalysisMeta,
    /// Degrees north.
    pub latitude: f64,
    /// Degrees east.
    pub longitude: f64,
    pub result: eon_western::WesternResult,
    pub accidental_dignities: Vec<eon_western::AccidentalDignity>,
    pub receptions: Vec<eon_western::DignityReception>,
}

/// Two-person Western comparison: synastry (inter-chart aspects) and composite chart.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternSynastryOutput {
    pub meta_a: AnalysisMeta,
    pub meta_b: AnalysisMeta,
    pub synastry: eon_western::SynastryResult,
    pub composite: eon_western::CompositeResult,
}

/// Secondary progression (day-for-a-year) of a natal chart to a target date.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternProgressionOutput {
    pub meta: AnalysisMeta,
    pub target_time: DateTime<Utc>,
    pub result: eon_western::ProgressionResult,
}

/// QiMen plate with a reading for a question (用神 palaces and an overall verdict).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenQuestionOutput {
    pub meta: AnalysisMeta,
    pub report: eon_qimen::analysis::report::QimenAnalysisReport,
    pub reading: eon_qimen::analysis::question::QuestionReading,
}

/// Current sky laid over the natal chart (transits).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternTransitOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::TransitResult,
}

/// Return chart (Sun, Moon or a planet) compared with the natal chart.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternReturnOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::ReturnResult,
}

/// Solar arc directions to a target date.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternSolarArcOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::SolarArcResult,
}

/// Annual profection (house and lord of the year).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternProfectionOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::ProfectionResult,
}

/// Saju two-person compatibility from classical stem and branch relations.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuCompatibilityOutput {
    pub meta_a: AnalysisMeta,
    pub meta_b: AnalysisMeta,
    pub compatibility: eon_saju::analysis::compatibility::SajuCompatibilityAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicCompatibilityInput {
    pub male: AnalysisInput,
    pub female: AnalysisInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicCompatibilityOutput {
    pub meta: AnalysisMeta,
    pub report: eon_vedic::analysis::matching::CompatibilityReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenAnalysisOutput {
    pub meta: AnalysisMeta,
    pub report: eon_qimen::analysis::report::QimenAnalysisReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NumerologyAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub name_latin: Option<String>,
    pub target_year: Option<u32>,
    /// Target month (1-12) for the Personal Month; set together with `target_day`.
    #[serde(default)]
    pub target_month: Option<u32>,
    /// Target day (1-31) for the Personal Day; set together with `target_month`.
    #[serde(default)]
    pub target_day: Option<u32>,
    /// Letter system for the name numbers (default: Pythagorean).
    #[serde(default)]
    pub system: eon_numerology::NumerologySystem,
    /// First age of a letter-transit and essence table; set together with `essence_to_age`.
    #[serde(default)]
    pub essence_from_age: Option<u32>,
    /// Last age (inclusive, at most 120) of that table.
    #[serde(default)]
    pub essence_to_age: Option<u32>,
}

impl NumerologyAnalysisInput {
    pub fn new(base: AnalysisInput, name_latin: Option<String>, target_year: Option<u32>) -> Self {
        Self {
            base,
            name_latin,
            target_year,
            target_month: None,
            target_day: None,
            system: eon_numerology::NumerologySystem::default(),
            essence_from_age: None,
            essence_to_age: None,
        }
    }

    /// Adds a table of letter transits and essence for the ages `from..=to`.
    pub fn with_essence_ages(mut self, from: u32, to: u32) -> Self {
        self.essence_from_age = Some(from);
        self.essence_to_age = Some(to);
        self
    }

    /// Calculates the Personal Year, Month and Day for this exact calendar date.
    pub fn with_target_date(mut self, year: u32, month: u32, day: u32) -> Self {
        self.target_year = Some(year);
        self.target_month = Some(month);
        self.target_day = Some(day);
        self
    }

    pub fn with_system(mut self, system: eon_numerology::NumerologySystem) -> Self {
        self.system = system;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NumerologyAnalysisOutput {
    pub meta: AnalysisMeta,
    pub result: eon_numerology::NumerologyResult,
}

/// Two-person numerology compatibility (see `eon_numerology::compare_numerology`; heuristic).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NumerologyCompatibilityOutput {
    pub person_a: NumerologyAnalysisOutput,
    pub person_b: NumerologyAnalysisOutput,
    pub compatibility: eon_numerology::NumerologyCompatibility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitAnalysisOutput {
    pub meta: AnalysisMeta,
    pub yearly_luck: eon_saju::analysis::periodic_luck::YearlyLuck,
    pub monthly_luck: eon_saju::analysis::periodic_luck::MonthlyLuck,
    pub monthly_lucks: Vec<eon_saju::analysis::periodic_luck::MonthlyLuck>,
    pub daily_luck: eon_saju::analysis::periodic_luck::DailyLuck,
    pub hourly_luck: eon_saju::analysis::periodic_luck::HourlyLuck,
    pub current_age: u32,
    pub current_major_luck: Option<eon_saju::analysis::major_luck::MajorLuck>,
    /// 小運 of the solar-term year in force. `None` before birth, after the age of 100,
    /// and for the hour-pillar rule when the birth time is unknown.
    #[serde(default)]
    pub minor_luck: Option<eon_saju::analysis::minor_luck::MinorLuck>,
    /// Natal pillars that the current major or minor luck pillar repeats (伏吟)
    #[serde(default)]
    pub luck_repetitions: Vec<LuckRepetition>,
}

/// Which luck cycle repeats a natal pillar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LuckScope {
    /// 大運
    Major,
    /// 小運
    Minor,
}

/// A luck pillar identical to a natal pillar (伏吟).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuckRepetition {
    pub scope: LuckScope,
    pub ganzi: eon_saju::core::ganzi::GanZi,
    pub natal: eon_saju::analysis::spirit_markers::PillarPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisRequest {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub is_lunar: bool,
    pub is_leap_month: bool,
    pub lat: f64,
    pub lon: f64,
    pub timezone: String,
    pub unknown_time: Option<bool>,
    #[serde(default)]
    pub is_julian: bool,
    #[serde(default)]
    pub lunar_calendar: LunarStandard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuAnalysisRequest {
    #[serde(flatten)]
    pub base: AnalysisRequest,
    pub is_male: bool,
    pub use_night_rat_hour: Option<bool>,
    #[serde(default)]
    pub use_equation_of_time: Option<bool>,
    #[serde(default)]
    pub minor_luck_method: Option<eon_saju::analysis::minor_luck::MinorLuckMethod>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenAnalysisRequest {
    #[serde(flatten)]
    pub base: AnalysisRequest,
    pub is_male: bool,
    #[serde(default)]
    pub use_night_rat_hour: Option<bool>,
    #[serde(default)]
    pub scope: Option<PlateScope>,
    #[serde(default)]
    pub ju_method: Option<JuMethod>,
    #[serde(default)]
    pub hidden_stem_method: Option<HiddenStemMethod>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicAnalysisRequest {
    #[serde(flatten)]
    pub base: AnalysisRequest,
    pub now_utc: Option<String>,
    pub target_year: Option<i32>,
    #[serde(default)]
    pub year_type: Option<String>,
    #[serde(default)]
    pub ayanamsa: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitAnalysisRequest {
    #[serde(flatten)]
    pub base: SajuAnalysisRequest,
    pub now_utc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymbolInterpretation {
    pub engine: String,
    pub symbol: String,
    pub classical_grounding: String,
    pub modern_translation: String,
    pub shadow_and_caution: String,
    pub tactical_remedy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossEngineSynthesisGuideline {
    pub domain: String,
    pub combined_insight: String,
    pub strategic_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InterpretationHandbook {
    pub archetypal_persona: String,
    pub core_essence_summary: String,
    pub symbols: Vec<SymbolInterpretation>,
    pub synthesis_guidelines: Vec<CrossEngineSynthesisGuideline>,
    pub tactical_dos: Vec<String>,
    pub tactical_donts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SynthesizedOmniAnalysis {
    pub input: AnalysisInput,
    pub saju: SajuAnalysisOutput,
    /// `None` when the birth time is unknown (Vedic requires the ascendant and Moon)
    pub vedic: Option<VedicAnalysisOutput>,
    pub western: Option<WesternAnalysisOutput>,
    pub zwds: Option<ZwdsAnalysisOutput>,
    pub qimen: Option<QimenAnalysisOutput>,
    pub numerology: Option<NumerologyAnalysisOutput>,
    pub handbook: InterpretationHandbook,
    /// Every engine without a result, with the reason (e.g. unknown birth time)
    #[serde(default)]
    pub skipped_engines: Vec<SkippedEngine>,
}

/// An engine that produced no result, with the reason why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedEngine {
    pub engine: String,
    pub reason: String,
}

impl TryFrom<SajuAnalysisRequest> for SajuAnalysisInput {
    type Error = ServiceError;

    fn try_from(req: SajuAnalysisRequest) -> Result<Self, Self::Error> {
        let precision = if req.base.unknown_time.unwrap_or(false) {
            BirthTimePrecision::UnknownTimeNoonProxy
        } else {
            BirthTimePrecision::Exact
        };

        Ok(Self {
            base: AnalysisInput {
                year: req.base.year,
                month: req.base.month,
                day: req.base.day,
                hour: req.base.hour,
                minute: req.base.minute,
                is_lunar: req.base.is_lunar,
                is_leap_month: req.base.is_leap_month,
                lat: req.base.lat,
                lon: req.base.lon,
                timezone: req.base.timezone,
                city: None,
                unknown_time: req.base.unknown_time.unwrap_or(false),
                is_julian: req.base.is_julian,
                lunar_calendar: req.base.lunar_calendar,
            },
            is_male: req.is_male,
            use_night_rat_hour: req.use_night_rat_hour.unwrap_or(false),
            use_equation_of_time: req.use_equation_of_time.unwrap_or(false),
            precision,
            minor_luck_method: req.minor_luck_method.unwrap_or_default(),
        })
    }
}

impl TryFrom<QimenAnalysisRequest> for QimenAnalysisInput {
    type Error = ServiceError;

    fn try_from(req: QimenAnalysisRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            base: AnalysisInput {
                year: req.base.year,
                month: req.base.month,
                day: req.base.day,
                hour: req.base.hour,
                minute: req.base.minute,
                is_lunar: req.base.is_lunar,
                is_leap_month: req.base.is_leap_month,
                lat: req.base.lat,
                lon: req.base.lon,
                timezone: req.base.timezone,
                city: None,
                unknown_time: req.base.unknown_time.unwrap_or(false),
                is_julian: req.base.is_julian,
                lunar_calendar: req.base.lunar_calendar,
            },
            is_male: req.is_male,
            use_night_rat_hour: req.use_night_rat_hour.unwrap_or(false),
            scope: req.scope.unwrap_or_default(),
            ju_method: req.ju_method.unwrap_or_default(),
            hidden_stem_method: req.hidden_stem_method.unwrap_or_default(),
        })
    }
}

impl TryFrom<TransitAnalysisRequest> for TransitAnalysisInput {
    type Error = ServiceError;

    fn try_from(req: TransitAnalysisRequest) -> Result<Self, Self::Error> {
        let base = SajuAnalysisInput::try_from(req.base)?;
        let now_utc = if let Some(dt_str) = req.now_utc {
            DateTime::from_str(&dt_str)
                .map_err(|e| ServiceError::InvalidInput(format!("Invalid now_utc: {e}")))?
        } else {
            Utc::now()
        };

        let analysis_timezone = base.base.timezone.clone();
        Ok(Self {
            base,
            current: CurrentContext {
                now_utc,
                analysis_timezone,
            },
        })
    }
}

impl TryFrom<VedicAnalysisRequest> for VedicAnalysisInput {
    type Error = ServiceError;

    fn try_from(req: VedicAnalysisRequest) -> Result<Self, Self::Error> {
        let precision = if req.base.unknown_time.unwrap_or(false) {
            BirthTimePrecision::UnknownTimeNoonProxy
        } else {
            BirthTimePrecision::Exact
        };

        let now_utc = if let Some(dt_str) = req.now_utc {
            DateTime::from_str(&dt_str)
                .map_err(|e| ServiceError::InvalidInput(format!("Invalid now_utc: {e}")))?
        } else {
            Utc::now()
        };

        let analysis_timezone = req.base.timezone.clone();

        Ok(Self {
            base: AnalysisInput {
                year: req.base.year,
                month: req.base.month,
                day: req.base.day,
                hour: req.base.hour,
                minute: req.base.minute,
                is_lunar: req.base.is_lunar,
                is_leap_month: req.base.is_leap_month,
                lat: req.base.lat,
                lon: req.base.lon,
                timezone: req.base.timezone,
                city: None,
                unknown_time: req.base.unknown_time.unwrap_or(false),
                is_julian: req.base.is_julian,
                lunar_calendar: req.base.lunar_calendar,
            },
            precision,
            current: CurrentContext {
                now_utc,
                analysis_timezone,
            },
            target_year: req.target_year,
            transit_time: None,
            year_type: req.year_type,
            ayanamsa: req.ayanamsa,
            dashas: Vec::new(),
            dasha_levels: None,
            drig_years: None,
            brahma_sign: None,
            gender: None,
        })
    }
}

// ───────────────────────────── Sun and Moon ─────────────────────────────

/// Request for the Sun and Moon events of one local civil day.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SunMoonInput {
    /// Local civil date, proleptic Gregorian.
    pub date: chrono::NaiveDate,
    /// IANA timezone.
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    /// Height of the observer above the visible horizon, metres.
    #[serde(default)]
    pub horizon_height_m: f64,
    #[serde(default)]
    pub disc: DiscReferenceDto,
}

impl SunMoonInput {
    /// An observer on the horizon, with the upper limb as disc reference.
    pub fn new(date: chrono::NaiveDate, timezone: String, lat: f64, lon: f64) -> Self {
        Self {
            date,
            timezone,
            lat,
            lon,
            horizon_height_m: 0.0,
            disc: DiscReferenceDto::UpperLimb,
        }
    }
}

/// What "rising" and "setting" refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscReferenceDto {
    /// Upper limb with 34' of refraction.
    #[default]
    UpperLimb,
    /// Centre of the disc, no refraction.
    Centre,
}

/// How a body stood to a horizon or twilight altitude during the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HorizonStatus {
    /// At least one crossing.
    Crosses,
    AlwaysAbove,
    AlwaysBelow,
}

/// Events of one local civil day, `[window_start, window_end)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SunMoonOutput {
    pub date: chrono::NaiveDate,
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    pub horizon_height_m: f64,
    pub disc: DiscReferenceDto,
    pub window_start: LocalInstant,
    pub window_end: LocalInstant,
    pub sun: LuminaryDay,
    pub moon: LuminaryDay,
    pub civil_twilight: TwilightDay,
    pub nautical_twilight: TwilightDay,
    pub astronomical_twilight: TwilightDay,
}

/// One instant in UTC and in the requested timezone.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalInstant {
    pub utc: DateTime<Utc>,
    /// RFC 3339 with the offset in force.
    pub local: String,
}

/// Upper culmination (not an astrological transit).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeridianTransit {
    pub time: LocalInstant,
    /// Airless altitude of the centre, degrees.
    pub altitude_deg: f64,
}

/// Events of the Sun or the Moon.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuminaryDay {
    /// Usually one; none, or two at high latitudes.
    pub rises: Vec<LocalInstant>,
    pub sets: Vec<LocalInstant>,
    pub transits: Vec<MeridianTransit>,
    pub status: HorizonStatus,
}

/// Dawns and dusks of one twilight.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TwilightDay {
    pub dawns: Vec<LocalInstant>,
    pub dusks: Vec<LocalInstant>,
    pub status: HorizonStatus,
}

// ───────────────────────────── Day panchanga ─────────────────────────────

/// Request for the panchanga and muhurta windows of one day at a place.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanchangaInput {
    /// Civil date in `timezone`; ignored when `at` is set.
    pub date: chrono::NaiveDate,
    /// IANA timezone.
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    /// Label only; the coordinates decide.
    #[serde(default)]
    pub city: Option<String>,
    /// Instant whose panchanga day is wanted: before that date's sunrise it
    /// belongs to the previous day.
    #[serde(default)]
    pub at: Option<DateTime<Utc>>,
    /// Lahiri (default), FaganBradley, Raman or Krishnamurti.
    #[serde(default)]
    pub ayanamsa: Option<String>,
    /// panchanga (default), almanac or hindu.
    #[serde(default)]
    pub rise_convention: Option<String>,
    /// Natal Moon nakshatra, 1..=27, for Tarabala.
    #[serde(default)]
    pub janma_nakshatra: Option<u8>,
    /// Natal Moon rasi, 1..=12, for Chandrabala.
    #[serde(default)]
    pub janma_rasi: Option<u8>,
}

impl PanchangaInput {
    pub fn new(date: chrono::NaiveDate, timezone: impl Into<String>, lat: f64, lon: f64) -> Self {
        Self {
            date,
            timezone: timezone.into(),
            lat,
            lon,
            city: None,
            at: None,
            ayanamsa: None,
            rise_convention: None,
            janma_nakshatra: None,
            janma_rasi: None,
        }
    }

    pub fn with_at(mut self, at: DateTime<Utc>) -> Self {
        self.at = Some(at);
        self
    }

    pub fn with_city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    pub fn with_ayanamsa(mut self, ayanamsa: impl Into<String>) -> Self {
        self.ayanamsa = Some(ayanamsa.into());
        self
    }

    pub fn with_rise_convention(mut self, convention: impl Into<String>) -> Self {
        self.rise_convention = Some(convention.into());
        self
    }

    pub fn with_janma(mut self, nakshatra: Option<u8>, rasi: Option<u8>) -> Self {
        self.janma_nakshatra = nakshatra;
        self.janma_rasi = rasi;
        self
    }
}

/// The panchanga and muhurta windows of one day. Instants are UTC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanchangaOutput {
    /// Civil date of the panchanga day.
    pub date: chrono::NaiveDate,
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    pub city: Option<String>,
    pub at: Option<DateTime<Utc>>,
    pub ayanamsa: String,
    pub rise_convention: String,
    pub day: eon_vedic::day_panchanga::DayPanchanga,
    pub muhurta: eon_vedic::muhurta::Muhurtas,
}

// ───────────────────────────── almanac (黃曆 / 擇日) ─────────────────────────────

/// A range of civil dates of the daily almanac.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlmanacInput {
    pub from: chrono::NaiveDate,
    /// Inclusive; at most 62 days from `from`.
    pub to: chrono::NaiveDate,
    /// IANA timezone that decides which date a solar term falls on.
    pub timezone: String,
    pub include_hours: bool,
}

impl AlmanacInput {
    pub fn new(date: chrono::NaiveDate, timezone: &str) -> Self {
        Self {
            from: date,
            to: date,
            timezone: timezone.to_string(),
            include_hours: false,
        }
    }

    pub fn with_end(mut self, to: chrono::NaiveDate) -> Self {
        self.to = to;
        self
    }

    pub fn with_hours(mut self) -> Self {
        self.include_hours = true;
        self
    }
}

/// Filters of a date selection (擇日). Empty lists do not filter.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateSelectionInput {
    pub from: chrono::NaiveDate,
    /// Inclusive; at most 1,100 days from `from`.
    pub to: chrono::NaiveDate,
    pub timezone: String,
    /// Traditional or simplified characters, or an English alias.
    pub activities: Vec<String>,
    pub yellow_path_only: bool,
    pub officers: Vec<String>,
    pub exclude_officers: Vec<String>,
    /// Branches (hanja or romanized name) a day must not clash with.
    pub avoid_clash: Vec<String>,
    /// `mon` to `sun`.
    pub weekdays: Vec<String>,
    /// Most dates returned.
    pub limit: usize,
}

impl DateSelectionInput {
    pub fn new(from: chrono::NaiveDate, to: chrono::NaiveDate, timezone: &str) -> Self {
        Self {
            from,
            to,
            timezone: timezone.to_string(),
            activities: Vec::new(),
            yellow_path_only: false,
            officers: Vec::new(),
            exclude_officers: Vec::new(),
            avoid_clash: Vec::new(),
            weekdays: Vec::new(),
            limit: 100,
        }
    }
}

/// A date of the Korean lunisolar calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LunarDateDto {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub leap: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlmanacDayOutput {
    #[serde(flatten)]
    pub day: eon_saju::almanac::AlmanacDay,
    /// KST-based; the Chinese lunar calendar can differ by a day.
    pub korean_lunar_date: Option<LunarDateDto>,
    pub hours: Option<Vec<eon_saju::almanac::AlmanacHour>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlmanacOutput {
    pub timezone: String,
    /// Compiler of the 宜忌 table.
    pub yi_ji_source: &'static str,
    pub days: Vec<AlmanacDayOutput>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DateSelectionOutput {
    pub timezone: String,
    pub yi_ji_source: &'static str,
    /// Days examined.
    pub scanned: usize,
    /// True when the limit was reached before the end of the range.
    pub truncated: bool,
    pub days: Vec<AlmanacDayOutput>,
}

/// Input of a Da Liu Ren board. The birth fields give the moment and place of the cast.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiurenAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    #[serde(default)]
    pub use_night_rat_hour: bool,
    /// Replaces the month general taken from the Sun.
    #[serde(default)]
    pub month_general: Option<eon_saju::EarthlyBranch>,
    /// Replaces the hour branch of the moment (活時).
    #[serde(default)]
    pub hour_branch: Option<eon_saju::EarthlyBranch>,
    #[serde(default)]
    pub options: eon_liuren::LiurenOptions,
}

impl LiurenAnalysisInput {
    pub fn new(base: AnalysisInput) -> Self {
        Self {
            base,
            use_night_rat_hour: false,
            month_general: None,
            hour_branch: None,
            options: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiurenAnalysisOutput {
    pub meta: AnalysisMeta,
    pub chart: eon_liuren::LiurenChart,
}

// ───────────────────────────── KP horary ─────────────────────────────

/// A KP horary (prashna) question: a number from 1 to 249, judged at a moment
/// and place.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KpHoraryInput {
    pub number: u16,
    pub moment: DateTime<Utc>,
    /// IANA timezone, for the local time of the result.
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    /// Label only; the coordinates decide.
    #[serde(default)]
    pub city: Option<String>,
    /// Krishnamurti (default), Lahiri, FaganBradley or Raman.
    #[serde(default)]
    pub ayanamsa: Option<String>,
}

impl KpHoraryInput {
    pub fn new(
        number: u16,
        moment: DateTime<Utc>,
        timezone: impl Into<String>,
        lat: f64,
        lon: f64,
    ) -> Self {
        Self {
            number,
            moment,
            timezone: timezone.into(),
            lat,
            lon,
            city: None,
            ayanamsa: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KpHoraryOutput {
    pub moment: DateTime<Utc>,
    pub local_time: String,
    pub timezone: String,
    pub lat: f64,
    pub lon: f64,
    pub city: Option<String>,
    /// Name of the ayanamsa used.
    pub ayanamsa: String,
    pub chart: eon_vedic::kp_horary::KpHoraryChart,
}
