//! Saju analysis weights, thresholds, and configurations
//!
//! Struct-based configuration management for ML optimization and user tuning.

use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

/// Global Analysis Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub strength: StrengthConfig,
    pub root: RootConfig,
    pub thermal: ThermalConfig,
    #[serde(default = "default_true")]
    pub yin_stem_reverse: bool,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            strength: StrengthConfig::default(),
            root: RootConfig::default(),
            thermal: ThermalConfig::default(),
            yin_stem_reverse: true,
        }
    }
}

/// Strength score calculation weights
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrengthConfig {
    pub criteria_score: f32,
    pub deuk_se_threshold: f32,
    pub deuk_se_weight: f32,
    pub polarized_high: f32,
    pub polarized_low: f32,
}

impl Default for StrengthConfig {
    fn default() -> Self {
        Self {
            criteria_score: 25.0,
            deuk_se_threshold: 5.5,
            deuk_se_weight: 0.25,
            polarized_high: 80.0,
            polarized_low: 20.0,
        }
    }
}

/// Hidden stem grounding (root) weights
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootConfig {
    pub main_root: f32,
    pub middle_root: f32,
    pub remain_root: f32,
    pub saryeong_bonus: f32,
    pub min_deuk_ji_score: f32,
}

impl Default for RootConfig {
    fn default() -> Self {
        Self {
            main_root: 1.0,
            middle_root: 0.6,
            remain_root: 0.3,
            saryeong_bonus: 1.2,
            min_deuk_ji_score: 3.0,
        }
    }
}

/// Climate balance index thresholds
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalConfig {
    pub extreme: i32,
    pub moderate: i32,
}

impl Default for ThermalConfig {
    fn default() -> Self {
        Self {
            extreme: 40,
            moderate: 25,
        }
    }
}
