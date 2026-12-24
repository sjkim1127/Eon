#![allow(
    clippy::match_like_matches_macro,
    clippy::wildcard_in_or_patterns,
    clippy::if_same_then_else,
    clippy::manual_checked_ops,
    clippy::vec_init_then_push,
    clippy::field_reassign_with_default
)]
//! # Eon Vedic
//!
//! `eon-vedic` is the core library for Vedic astrology calculations in the Eon ecosystem.
//! It handles the construction of Vedic charts, planetary positions using sidereal zodiac,
//! ayanamsa calculations, Vargas (divisional charts), Yogas, Dashas (planetary periods),
//! and comprehensive Vedic astrology reports.
//!
//! ## Modules
//!
//! * `analysis` - Astrological interpretation logic including Yogas, Gochara (transit), and compatibility.
//! * `calc` - Mathematical and astronomical calculations like Ayanamsa, Panchanga, and Vargas.
//! * `core` - Foundational structures such as Chart, Planets, Constants, and Configuration.
//! * `prediction` - Predictive systems like Vimshottari Dasha timelines.

pub mod analysis;
pub mod calc;
pub mod core;
pub mod prediction;

// Re-export common items for easier access
pub use analysis::chakra;
pub use analysis::dashakoota;
pub use analysis::kp;
pub use analysis::kp_horary;
pub use analysis::matching;
pub use analysis::yogas;
pub use calc::ayanamsa;
pub use calc::day_panchanga;
pub use calc::lunar_calendar;
pub use calc::muhurta;
pub use calc::panchanga;
pub use calc::sensitive_points;
pub use calc::upagrahas;
pub use calc::varga;
pub use core::chart;
pub use core::config;
pub use core::constants;
pub use core::error::VedicError;
pub use core::names;
pub use core::planets;
pub use prediction::ashtottari;
pub use prediction::dasha;
pub use prediction::kalachakra;
pub use prediction::rasi_dashas;
