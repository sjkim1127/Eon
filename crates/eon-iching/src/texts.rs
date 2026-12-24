//! The embedded texts: the 周易 (卦辭, 爻辭, 彖傳, 象傳) and James Legge's translation
//! (*The Yi King*, Sacred Books of the East XVI, 1882).

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::hexagram::Hexagram;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZhouyiText {
    pub number: u8,
    pub name: String,
    pub pinyin: String,
    /// Bottom line first, `1` for yang.
    pub bits: String,
    /// 卦辭
    pub judgment: String,
    /// 爻辭, line 1 first.
    pub lines: [String; 6],
    /// 用九 or 用六; only for hexagrams 1 and 2.
    #[serde(alias = "use_line")]
    pub use_line: Option<String>,
    /// 彖傳
    pub tuan: String,
    /// 大象
    #[serde(alias = "great_image")]
    pub great_image: String,
    /// 小象, line 1 first.
    #[serde(alias = "line_images")]
    pub line_images: [String; 6],
    #[serde(alias = "use_line_image")]
    pub use_line_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeggeText {
    pub number: u8,
    pub name: String,
    pub judgment: String,
    pub lines: [String; 6],
    #[serde(alias = "use_line")]
    pub use_line: Option<String>,
    /// The paragraphs of the 彖傳.
    pub tuan: Vec<String>,
    #[serde(alias = "great_image")]
    pub great_image: String,
    #[serde(alias = "line_images")]
    pub line_images: [String; 6],
    #[serde(alias = "use_line_image")]
    pub use_line_image: Option<String>,
}

#[derive(Deserialize)]
struct TextFile<T> {
    hexagrams: Vec<T>,
}

/// Parses an embedded file; its 64 records are in King Wen order.
fn parse<T: serde::de::DeserializeOwned>(json: &str) -> Vec<T> {
    serde_json::from_str::<TextFile<T>>(json)
        .expect("embedded I Ching text is valid")
        .hexagrams
}

pub fn zhouyi(hexagram: Hexagram) -> &'static ZhouyiText {
    static TEXTS: OnceLock<Vec<ZhouyiText>> = OnceLock::new();
    let texts = TEXTS.get_or_init(|| parse(include_str!("../data/zhouyi_zh.json")));
    &texts[usize::from(hexagram.king_wen()) - 1]
}

pub fn legge(hexagram: Hexagram) -> &'static LeggeText {
    static TEXTS: OnceLock<Vec<LeggeText>> = OnceLock::new();
    let texts = TEXTS.get_or_init(|| parse(include_str!("../data/legge_1882_en.json")));
    &texts[usize::from(hexagram.king_wen()) - 1]
}
