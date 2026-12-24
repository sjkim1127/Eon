//! # Eon I Ching
//!
//! Casting and reading structures of the 周易, computed deterministically:
//!
//! - [`Cast`] - six line values from lines, three coins or an explicit seed
//! - [`Hexagram`] - King Wen numbers, names and the 互, 錯 and 綜 hexagrams
//! - [`cast_meihua`] - 梅花易數 number and date casting with 體用
//! - [`build_chart`] - 六爻 chart (納甲, 世應, 六親, 六神, 伏神 and the line states)
//! - [`select_use`] - candidate 用神 lines for a kind of question
//! - [`zhouyi`] and [`legge`] - the Zhouyi text and James Legge's 1882 translation
//!
//! Lines are numbered 1 to 6 from the bottom. Nothing here reads the clock or a random
//! source, and no result is scored or interpreted.

pub mod cast;
pub mod error;
pub mod hexagram;
pub mod liuyao;
pub mod meihua;
pub mod texts;
pub mod topic;

pub use cast::{splitmix64, Cast, LineValue};
pub use error::IChingError;
pub use hexagram::{Hexagram, Trigram};
pub use liuyao::{
    build_chart, najia, palace_of, CastingCalendar, ChangeTag, ChangedLine, ClashBasis,
    ClashEffect, Generation, HiddenSpirit, LiuYaoChart, Relative, Role, SeasonState, Spirit,
    YaoLine,
};
pub use meihua::{cast_meihua, MeihuaCast, MeihuaSource, TiYong, TrigramRelation};
pub use texts::{legge, zhouyi, LeggeText, ZhouyiText};
pub use topic::{select_use, topic_targets, GodLines, Topic, UseSelection, UseSource, UseTarget};
