//! Dasha calculations live in [`crate::analysis::dasha`].
//!
//! This module remains as a compatibility re-export for callers that imported
//! `eon_vedic::prediction::dasha` or the root `eon_vedic::dasha`.

pub use crate::analysis::dasha::{DashaPeriod, Vimshottari, VimshottariDasha, Yogini, YoginiDasha};
