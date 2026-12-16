#![allow(
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::doc_lazy_continuation,
    clippy::manual_clamp,
    clippy::unnecessary_sort_by,
    clippy::vec_init_then_push
)]
//! # Eon Saju (四柱)
//!
//! Four Pillars of Destiny (四柱) calculation library.

pub mod analysis;
pub mod core;
pub mod report;

// Re-exports for convenience
pub use core::branch::EarthlyBranch;
pub use core::branch_days::SaryeongAnalysis;
pub use core::config::AnalysisConfig;
pub use core::element::{Element, ElementRelation, Polarity};
pub use core::ganzi::GanZi;
pub use core::nayin::NayinType;
pub use core::pillars::{FourPillars, SajuInput};
pub use core::stem::HeavenlyStem;
pub use core::ten_gods::{TenGod, TenGodAnalysis};
pub use core::twelve_stages::{TwelveStage, TwelveStageAnalysis};

pub use analysis::dynamic_luck::DynamicLuckAnalysis;
pub use analysis::heluo::{calculate_heluo, Era, HeLuoCycle, HeLuoResult};
pub use analysis::major_luck::{LuckDirection, MajorLuck, MajorLuckAnalysis};
pub use analysis::periodic_luck::{LuckAnalysis, MonthlyLuck, YearlyLuck};
pub use analysis::relationships::RelationshipAnalysis;
pub use analysis::spirit_markers::{SpiritMarker, SpiritMarkerAnalysis};
pub use analysis::strength::{StrengthAnalysis, StrengthType};
pub use analysis::structure::{StructureAnalysis, StructureType};
pub use analysis::transformations::{EffectiveElement, TransformationAnalysis};
pub use analysis::void::VoidAnalysis;
pub use analysis::yongshin::{YongshinAnalysis, YongshinType};
