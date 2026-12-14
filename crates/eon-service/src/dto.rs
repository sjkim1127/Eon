use crate::error::ServiceError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub is_male: bool,
    pub use_night_rat_hour: bool,
    pub precision: BirthTimePrecision,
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
            precision,
        }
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
    #[serde(default)]
    pub year_type: Option<String>,
    /// Ayanamsa: Lahiri (default), FaganBradley, Raman, Krishnamurti
    #[serde(default)]
    pub ayanamsa: Option<String>,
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
            year_type: None,
            ayanamsa: None,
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
}

impl ZwdsAnalysisInput {
    pub fn new(base: AnalysisInput, is_male: bool, target_year: Option<i32>) -> Self {
        Self {
            base,
            is_male,
            target_year,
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
}

impl QimenAnalysisInput {
    pub fn new(base: AnalysisInput, is_male: bool) -> Self {
        Self {
            base,
            is_male,
            use_night_rat_hour: false,
        }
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuAnalysisOutput {
    pub meta: AnalysisMeta,
    pub report: eon_saju::report::SajuReport,
    pub lints: Vec<eon_saju::engine::linter::SajuLint>,
    pub entropy: eon_saju::engine::entropy::EntropyAnalysis,
    pub qi_topology: eon_saju::engine::topology::TopologyAnalysis,
    pub load_diagnostics: Vec<eon_saju::engine::load_balancer::LoadBalanceDiagnostic>,
    pub crash_count: u32,
    pub vulnerability_report: Option<eon_saju::engine::fuzzer::VulnerabilityReport>,
    pub relationships: eon_saju::analysis::relationships::RelationshipAnalysis,
    pub void_analysis: eon_saju::analysis::void::VoidAnalysis,
    pub complexity: Option<eon_saju::engine::complexity::ComplexityAnalysis>,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
    pub house_system: String, // "P", "K", "W", "E", etc.
}

impl WesternAnalysisInput {
    pub fn new(base: AnalysisInput, house_system: String) -> Self {
        Self { base, house_system }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WesternAnalysisOutput {
    pub meta: AnalysisMeta,
    pub result: eon_western::WesternResult,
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

/// Solar or lunar return chart compared with the natal chart.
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

/// Saju two-person compatibility audit (stems, branches, luck interference).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuCompatibilityOutput {
    pub meta_a: AnalysisMeta,
    pub meta_b: AnalysisMeta,
    pub audit: eon_saju::engine::interprocess::CompatibilityAudit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HumanDesignAnalysisInput {
    #[serde(flatten)]
    pub base: AnalysisInput,
}

impl HumanDesignAnalysisInput {
    pub fn new(base: AnalysisInput) -> Self {
        Self { base }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HumanDesignAnalysisOutput {
    pub meta: AnalysisMeta,
    pub result: eon_human_design::HumanDesignResult,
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
        }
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
pub struct LifeFrameDto {
    pub age: u32,
    pub ganzi: eon_saju::core::ganzi::GanZi,
    pub major_ganzi: eon_saju::core::ganzi::GanZi,
    pub score: f32,
    pub tags: Vec<String>,
    pub esil_trace: String,
    pub register_state: eon_saju::engine::vm::QiRegisters,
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
    pub current_frame: Option<LifeFrameDto>,
    pub nearby_diagnostics: Vec<eon_saju::engine::load_balancer::LoadBalanceDiagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TierGrade {
    pub grade: String,
    pub label: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainTier {
    pub house: u8,
    pub domain: String,
    pub tier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreResult {
    pub score: f32,
    pub highlights: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DestinyComponent {
    pub key: String,
    pub label: String,
    pub score: f32,
    pub weight: f32,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumSynergyItem {
    pub title: String,
    pub engines: Vec<String>,
    pub score_delta: f32,
    pub is_positive: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainRadarTier {
    pub domain_key: String,
    pub domain_name: String,
    pub score: f32,
    pub tier: String,
    pub key_factors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalTierPoint {
    pub age: u32,
    pub score: f32,
    pub tier_grade: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TierResult {
    pub natal_score: f32,
    pub current_score: f32,
    pub destiny_score: f32,
    pub destiny_tier: TierGrade,
    pub potential_score: f32,
    pub potential_tier: TierGrade,
    pub domain_tiers: Vec<DomainTier>,
    pub saju_result: ScoreResult,
    /// `None` when the birth time is unknown (Vedic requires the ascendant and Moon)
    pub vedic_result: Option<ScoreResult>,
    pub transit_result: ScoreResult,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub growth_gap: f32,
    pub risk_level: String,
    pub profile: String,
    pub version: String,
    // --- Extended Tier Model Fields ---
    pub destiny_raw_score: f32,
    pub destiny_tier_score: f32,
    pub detailed_components: Vec<DestinyComponent>,
    pub tier_model_version: String,
    pub quantum_synergies: Vec<QuantumSynergyItem>,
    pub domain_radar: Vec<DomainRadarTier>,
    pub tier_trajectory: Vec<TemporalTierPoint>,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SajuAnalysisRequest {
    #[serde(flatten)]
    pub base: AnalysisRequest,
    pub is_male: bool,
    pub use_night_rat_hour: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenAnalysisRequest {
    #[serde(flatten)]
    pub base: AnalysisRequest,
    pub is_male: bool,
    #[serde(default)]
    pub use_night_rat_hour: Option<bool>,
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
pub struct DestinyTierRequest {
    pub saju: SajuAnalysisOutput,
    pub vedic: VedicAnalysisOutput,
    pub transit: Option<TransitAnalysisOutput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OmniDestinyTierInput {
    pub saju: SajuAnalysisOutput,
    /// `None` when the birth time is unknown
    pub vedic: Option<VedicAnalysisOutput>,
    pub western: Option<WesternAnalysisOutput>,
    pub zwds: Option<ZwdsAnalysisOutput>,
    pub human_design: Option<HumanDesignAnalysisOutput>,
    pub qimen: Option<QimenAnalysisOutput>,
    pub numerology: Option<NumerologyAnalysisOutput>,
    pub transit: Option<TransitAnalysisOutput>,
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
    pub tier: TierResult,
    pub saju: SajuAnalysisOutput,
    /// `None` when the birth time is unknown (Vedic requires the ascendant and Moon)
    pub vedic: Option<VedicAnalysisOutput>,
    pub western: Option<WesternAnalysisOutput>,
    pub zwds: Option<ZwdsAnalysisOutput>,
    pub human_design: Option<HumanDesignAnalysisOutput>,
    pub qimen: Option<QimenAnalysisOutput>,
    pub numerology: Option<NumerologyAnalysisOutput>,
    pub handbook: InterpretationHandbook,
    /// Engines that were not run, with the reason (e.g. unknown birth time)
    #[serde(default)]
    pub skipped_engines: Vec<SkippedEngine>,
}

/// An engine that was intentionally not evaluated, with the reason why.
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
            },
            is_male: req.is_male,
            use_night_rat_hour: req.use_night_rat_hour.unwrap_or(false),
            precision,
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
            },
            is_male: req.is_male,
            use_night_rat_hour: req.use_night_rat_hour.unwrap_or(false),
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
            },
            precision,
            current: CurrentContext {
                now_utc,
                analysis_timezone,
            },
            target_year: req.target_year,
            year_type: req.year_type,
            ayanamsa: req.ayanamsa,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReportTheme {
    WealthAndCareer,   // Wealth and career theme
    LoveAndMarriage,   // Relationship and marriage theme
    HealthAndVitality, // Health and wellness theme
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemedReportInput {
    pub base: SajuAnalysisInput,
    pub theme: ReportTheme,
    pub user_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemedReportOutput {
    pub meta: AnalysisMeta,
    pub theme: ReportTheme,
    pub user_name: String,
    pub title: String,
    pub content: String,
}
