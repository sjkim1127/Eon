//! 擇日: a filter over almanac days that returns facts, without ranking.

use super::{Activity, AlmanacDay, DayOfficer, NOTHING_FITS};
use crate::core::branch::EarthlyBranch;
use chrono::{Datelike, Weekday};

/// Conditions a date must all meet. An empty criterion does not filter.
#[derive(Debug, Clone, Default)]
pub struct SelectionCriteria {
    /// Each must be in 宜 and none in 忌; 忌 諸事不宜 rejects the day.
    pub activities: Vec<Activity>,
    pub yellow_path_only: bool,
    pub officers: Vec<DayOfficer>,
    pub exclude_officers: Vec<DayOfficer>,
    /// Days whose clash branch is listed are rejected (本命沖 and the like).
    pub avoid_clash: Vec<EarthlyBranch>,
    pub weekdays: Vec<Weekday>,
}

impl SelectionCriteria {
    pub fn matches(&self, day: &AlmanacDay) -> bool {
        let recommended = self.activities.iter().all(|a| day.recommends.contains(a));
        let avoided = !self.activities.is_empty()
            && day
                .avoids
                .iter()
                .any(|a| a.hanja() == NOTHING_FITS || self.activities.contains(a));
        recommended
            && !avoided
            && (!self.yellow_path_only || day.deity.is_yellow())
            && (self.officers.is_empty() || self.officers.contains(&day.officer))
            && !self.exclude_officers.contains(&day.officer)
            && !self.avoid_clash.contains(&day.clash.pillar.branch)
            && (self.weekdays.is_empty() || self.weekdays.contains(&day.date.weekday()))
    }
}
