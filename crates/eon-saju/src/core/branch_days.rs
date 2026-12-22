//! Hidden Stem Command Days (月令分金, Saryeong) Analysis
//!
//! Analyzes which hidden stem of the month branch currently commands (司令) energy.

use crate::core::branch::EarthlyBranch;
use crate::core::calendar::{get_previous_solar_term_time, SolarTerm};
use crate::core::pillars::{FourPillars, SajuError};
use crate::core::stem::HeavenlyStem;
use serde::{Deserialize, Serialize};

/// Hidden Stem Command Information (司令)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaryeongAnalysis {
    /// Month Branch
    pub month_branch: EarthlyBranch,
    /// Days elapsed since solar term entry
    pub days_passed: u32,
    /// Currently commanding Heavenly Stem
    pub commanding_stem: HeavenlyStem,
    /// Duration of commanding period (days)
    pub duration_days: u32,
    /// Part of hidden stems (Remnant, Middle, Main)
    pub part: String,
}

impl SaryeongAnalysis {
    /// Analyze commanding stem from Four Pillars
    pub fn from_pillars(pillars: &FourPillars) -> Result<Self, SajuError> {
        let month_branch = pillars.month.branch;
        let start_term = SolarTerm::from_month_branch_index(month_branch.index());
        let term_time = get_previous_solar_term_time(pillars.birth_time, start_term)?;

        let duration = pillars.birth_time.signed_duration_since(term_time);
        let seconds = duration.num_seconds().max(0);
        let days_passed = (seconds / 86400) as u32 + 1;

        let (stem, duration_days, part) = calculate_saryeong(month_branch, days_passed);

        Ok(Self {
            month_branch,
            days_passed,
            commanding_stem: stem,
            duration_days,
            part,
        })
    }
}

/// Calculate commanding stem based on month branch and elapsed days
pub fn calculate_saryeong(branch: EarthlyBranch, days: u32) -> (HeavenlyStem, u32, String) {
    use EarthlyBranch as B;
    use HeavenlyStem as S;

    match branch {
        B::Yin => {
            if days <= 7 {
                (S::Wu, 7, "Remnant (餘氣)".to_string())
            } else if days <= 14 {
                (S::Bing, 7, "Middle (中氣)".to_string())
            } else {
                (S::Jia, 16, "Main (正氣)".to_string())
            }
        }
        B::Mao => {
            if days <= 10 {
                (S::Jia, 10, "Remnant (餘氣)".to_string())
            } else {
                (S::Yi, 20, "Main (正氣)".to_string())
            }
        }
        B::Chen => {
            if days <= 9 {
                (S::Yi, 9, "Remnant (餘氣)".to_string())
            } else if days <= 12 {
                (S::Gui, 3, "Middle (中氣)".to_string())
            } else {
                (S::Wu, 18, "Main (正氣)".to_string())
            }
        }
        B::Si => {
            if days <= 7 {
                (S::Wu, 7, "Remnant (餘氣)".to_string())
            } else if days <= 14 {
                (S::Geng, 7, "Middle (中氣)".to_string())
            } else {
                (S::Bing, 16, "Main (正氣)".to_string())
            }
        }
        B::Wu => {
            if days <= 10 {
                (S::Bing, 10, "Remnant (餘氣)".to_string())
            } else if days <= 19 {
                (S::Ji, 9, "Middle (中氣)".to_string())
            } else {
                (S::Ding, 11, "Main (正氣)".to_string())
            }
        }
        B::Wei => {
            if days <= 9 {
                (S::Ding, 9, "Remnant (餘氣)".to_string())
            } else if days <= 12 {
                (S::Yi, 3, "Middle (中氣)".to_string())
            } else {
                (S::Ji, 18, "Main (正氣)".to_string())
            }
        }
        B::Shen => {
            if days <= 7 {
                (S::Wu, 7, "Remnant (餘氣)".to_string())
            } else if days <= 14 {
                (S::Ren, 7, "Middle (中氣)".to_string())
            } else {
                (S::Geng, 16, "Main (正氣)".to_string())
            }
        }
        B::You => {
            if days <= 10 {
                (S::Geng, 10, "Remnant (餘氣)".to_string())
            } else {
                (S::Xin, 20, "Main (正氣)".to_string())
            }
        }
        B::Xu => {
            if days <= 9 {
                (S::Xin, 9, "Remnant (餘氣)".to_string())
            } else if days <= 12 {
                (S::Ding, 3, "Middle (中氣)".to_string())
            } else {
                (S::Wu, 18, "Main (正氣)".to_string())
            }
        }
        B::Hai => {
            if days <= 7 {
                (S::Wu, 7, "Remnant (餘氣)".to_string())
            } else if days <= 14 {
                (S::Jia, 7, "Middle (中氣)".to_string())
            } else {
                (S::Ren, 16, "Main (正氣)".to_string())
            }
        }
        B::Zi => {
            if days <= 10 {
                (S::Ren, 10, "Remnant (餘氣)".to_string())
            } else {
                (S::Gui, 20, "Main (正氣)".to_string())
            }
        }
        B::Chou => {
            if days <= 9 {
                (S::Gui, 9, "Remnant (餘氣)".to_string())
            } else if days <= 12 {
                (S::Xin, 3, "Middle (中氣)".to_string())
            } else {
                (S::Ji, 18, "Main (正氣)".to_string())
            }
        }
    }
}

impl std::fmt::Display for SaryeongAnalysis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "【Commanding Hidden Stem (司令) Analysis】")?;
        writeln!(f, "─────────────────────────────────")?;
        writeln!(
            f,
            "Month Branch: {} ({})",
            self.month_branch.hangul(),
            self.month_branch.hanja()
        )?;
        writeln!(f, "Days Elapsed: {} days", self.days_passed)?;
        writeln!(
            f,
            "▶ Current Command: {} ({}) - {}",
            self.commanding_stem.hangul(),
            self.commanding_stem.hanja(),
            self.part
        )?;
        writeln!(
            f,
            "  (This energy commands seasonal authority in this window)"
        )?;
        Ok(())
    }
}

impl FourPillars {
    /// Command (Saryeong) Analysis
    pub fn saryeong(&self) -> Result<SaryeongAnalysis, SajuError> {
        SaryeongAnalysis::from_pillars(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::supplementary_pillars::SupplementaryPillars;
    use crate::core::ganzi::GanZi;
    use crate::core::pillars::SajuInput;
    use chrono::Duration;

    fn yin_month_pillars(birth_time: chrono::DateTime<chrono::Utc>) -> FourPillars {
        let year = GanZi::new(HeavenlyStem::Jia, EarthlyBranch::Chen);
        let month = GanZi::new(HeavenlyStem::Bing, EarthlyBranch::Yin);
        let day = GanZi::new(HeavenlyStem::Wu, EarthlyBranch::Xu);
        let hour = GanZi::new(HeavenlyStem::Wu, EarthlyBranch::Wu);
        let supplementary_pillars =
            SupplementaryPillars::calculate_partial(&year, &month, &day, Some(&hour));
        FourPillars {
            year,
            month,
            day,
            hour: Some(hour),
            birth_time,
            gender: eon_core::Gender::Male,
            raw_input: SajuInput::new_solar(2024, 2, 10, 12, 0).with_birth_utc(birth_time),
            supplementary_pillars,
        }
    }

    #[test]
    fn from_pillars_computes_days_passed_and_switches_commanding_stem() {
        let sample = yin_month_pillars(
            chrono::DateTime::parse_from_rfc3339("2024-02-10T00:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        );
        let lichun = get_previous_solar_term_time(sample.birth_time, SolarTerm::Lichun).unwrap();

        // Day 1: 1 hour after Lichun (0..86400s -> days_passed = 1, Remnant Wu)
        let day1 = SaryeongAnalysis::from_pillars(&yin_month_pillars(lichun + Duration::hours(1)))
            .unwrap();
        assert_eq!(day1.days_passed, 1);
        assert_eq!(day1.commanding_stem, HeavenlyStem::Wu);
        assert_eq!(day1.duration_days, 7);

        // Exactly at solar term entry (seconds == 0 -> days_passed = 1, not negative clamp)
        let at_term = SaryeongAnalysis::from_pillars(&yin_month_pillars(lichun)).unwrap();
        assert_eq!(at_term.days_passed, 1);
        assert_eq!(at_term.commanding_stem, HeavenlyStem::Wu);

        // 9 days + 1 hour after Lichun -> days_passed = 10 (Middle Bing)
        let day10 = SaryeongAnalysis::from_pillars(&yin_month_pillars(
            lichun + Duration::days(9) + Duration::hours(1),
        ))
        .unwrap();
        assert_eq!(day10.days_passed, 10);
        assert_eq!(day10.commanding_stem, HeavenlyStem::Bing);
        assert_eq!(day10.duration_days, 7);

        // 15 days after Lichun -> days_passed = 16 (Main Jia)
        let day16 = SaryeongAnalysis::from_pillars(&yin_month_pillars(lichun + Duration::days(15)))
            .unwrap();
        assert_eq!(day16.days_passed, 16);
        assert_eq!(day16.commanding_stem, HeavenlyStem::Jia);
        assert_eq!(day16.duration_days, 16);
    }

    #[test]
    fn display_formats_month_days_and_commanding_stem() {
        let sample = yin_month_pillars(
            chrono::DateTime::parse_from_rfc3339("2024-02-15T00:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        );
        let analysis = sample.saryeong().unwrap();
        let text = format!("{analysis}");
        assert!(text.contains("Commanding Hidden Stem"));
        assert!(text.contains(&format!("Days Elapsed: {} days", analysis.days_passed)));
        assert!(text.contains(analysis.commanding_stem.hanja()));
    }
}
