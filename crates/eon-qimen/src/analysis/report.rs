use crate::analysis::insights::{analyze_plate, QimenInsights};
use crate::analysis::strength::QimenStrength;
use crate::core::{PlateScope, QimenPan};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QimenAnalysisReport {
    pub pan: QimenPan,
    pub summary: String,
    /// Void palaces, horse star, formations and per-palace scores
    #[serde(default)]
    pub insights: QimenInsights,
    /// 旺相休囚 of stars, doors and palaces and the 十二長生 of the stems
    #[serde(default)]
    pub strength: QimenStrength,
}

impl QimenAnalysisReport {
    pub fn generate(pan: QimenPan) -> Self {
        let mode = if pan.is_yin_ju { "Yin Dun" } else { "Yang Dun" };
        let ju = pan.ju_number;
        let scope = match pan.scope {
            PlateScope::Hour => "Hour",
            PlateScope::Day => "Day",
            PlateScope::Month => "Month",
            PlateScope::Year => "Year",
        };
        let chief_star = pan
            .value_chief_star
            .map(|star| format!("Chief Star {:?}", star))
            .unwrap_or_else(|| "Chief Star Unknown".to_string());
        let envoy_door = pan
            .value_envoy_door
            .map(|door| format!("Envoy Door {:?}", door))
            .unwrap_or_else(|| "Envoy Door Unknown".to_string());
        let insights = analyze_plate(&pan);
        let strength = QimenStrength::of(&pan);
        Self {
            pan,
            summary: format!(
                "QiMen DunJia {} plate, {} Ju {} — {}, {}",
                scope, mode, ju, chief_star, envoy_door
            ),
            insights,
            strength,
        }
    }
}
