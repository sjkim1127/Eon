//! Da Liu Ren (大六壬): the heaven and earth plates, the four lessons, the three transmissions
//! by the nine methods (九宗門), the twelve generals, hidden stems, seasonal strength, a basic
//! set of 神煞 and structural 課體 names.
//!
//! [`cast`] is pure: a board is fixed by the day ganzhi, the hour branch, the month general and
//! the month branch. The school choices are [`LiurenOptions`]; they are recorded in
//! `docs/CALCULATION.md`. The engine reports structure only, never a judgment.
//!
//! ```
//! use eon_liuren::{cast, CastInput};
//! use eon_saju::{EarthlyBranch, GanZi, HeavenlyStem};
//!
//! let day = GanZi::new(HeavenlyStem::Geng, EarthlyBranch::Chen);
//! let input = CastInput::new(day, EarthlyBranch::Si, EarthlyBranch::You, EarthlyBranch::Si)
//!     .expect("a pair of the sixty cycle");
//! let first: String = cast(&input).transmissions.iter().map(|t| t.branch.hanja()).collect();
//! assert_eq!(first, "辰申子");
//! ```

mod calendar;
mod chart;
mod core;
mod lessons;
mod plate;
mod stars;
mod tags;
mod transmissions;

pub use crate::calendar::{month_general_at, month_general_from_longitude};
pub use crate::chart::{cast, CastInput, LiurenChart, SixKin, Transmission};
pub use crate::core::{
    month_general_name, General, LiurenOptions, NoblemanTable, NoblemanTime, SeasonalState,
    SheHaiRule,
};
pub use crate::lessons::{Lesson, LessonRelation, LowerPosition};
pub use crate::plate::{Nobleman, PlatePosition};
pub use crate::stars::{Star, StarKind, StarValue};
pub use crate::tags::Tag;
pub use crate::transmissions::{Method, Pattern};
