pub mod balance;
pub(crate) mod classical_stars;
pub mod compatibility;
pub mod dynamic_luck;
pub mod heluo;
pub mod major_luck;
pub mod minor_luck;
pub mod pattern_judgement;
pub mod periodic_luck;
pub mod relationships;
pub mod shinsal;
pub mod spirit_markers;
pub mod strength;
pub mod structure;
pub mod supplementary_pillars;
pub mod tiaohou;
pub mod transformations;
pub mod void;
pub mod yongshin;

pub use crate::core::config::AnalysisConfig;
pub use crate::core::pillars::FourPillars;

pub use dynamic_luck::DynamicLuckAnalysis;
pub use heluo::{calculate_heluo, Era, HeLuoCycle, HeLuoResult};
pub use supplementary_pillars::SupplementaryPillars;
pub use void::VoidAnalysis;

/// Common trait for Four Pillars analysis engines
pub trait Analyzable {
    type Output;
    fn analyze(pillars: &FourPillars, config: &AnalysisConfig) -> Self::Output;
}
