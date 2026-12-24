//! Trigrams, hexagrams and the hexagrams derived from them.

use eon_saju::Element;
use serde::{Deserialize, Serialize};

use crate::error::IChingError;

/// The eight trigrams in Former Heaven (先天) order.
///
/// This is not the Luo Shu numbering used by `eon_saju::analysis::heluo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Trigram {
    Qian,
    Dui,
    Li,
    Zhen,
    Xun,
    Kan,
    Gen,
    Kun,
}

impl Trigram {
    /// All trigrams; the Former Heaven number is the index plus one.
    pub const ALL: [Trigram; 8] = [
        Self::Qian,
        Self::Dui,
        Self::Li,
        Self::Zhen,
        Self::Xun,
        Self::Kan,
        Self::Gen,
        Self::Kun,
    ];

    /// From the low three bits; bit 0 is the bottom line, a set bit is yang.
    pub const fn from_bits(bits: u8) -> Self {
        match bits & 0b111 {
            0b111 => Self::Qian,
            0b011 => Self::Dui,
            0b101 => Self::Li,
            0b001 => Self::Zhen,
            0b110 => Self::Xun,
            0b010 => Self::Kan,
            0b100 => Self::Gen,
            _ => Self::Kun,
        }
    }

    /// The three lines; bit 0 is the bottom line.
    pub const fn bits(self) -> u8 {
        match self {
            Self::Qian => 0b111,
            Self::Dui => 0b011,
            Self::Li => 0b101,
            Self::Zhen => 0b001,
            Self::Xun => 0b110,
            Self::Kan => 0b010,
            Self::Gen => 0b100,
            Self::Kun => 0b000,
        }
    }

    /// 乾1 兌2 離3 震4 巽5 坎6 艮7 坤8.
    pub const fn xiantian_number(self) -> u8 {
        self as u8 + 1
    }

    /// The trigram of a count (卦以八除): the remainder by 8, where 0 means 8.
    pub const fn from_count(n: u64) -> Self {
        Self::ALL[((n % 8 + 7) % 8) as usize]
    }

    pub const fn element(self) -> Element {
        match self {
            Self::Qian | Self::Dui => Element::Metal,
            Self::Li => Element::Fire,
            Self::Zhen | Self::Xun => Element::Wood,
            Self::Kan => Element::Water,
            Self::Gen | Self::Kun => Element::Earth,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Qian => "乾",
            Self::Dui => "兌",
            Self::Li => "離",
            Self::Zhen => "震",
            Self::Xun => "巽",
            Self::Kan => "坎",
            Self::Gen => "艮",
            Self::Kun => "坤",
        }
    }

    pub const fn symbol(self) -> char {
        match self {
            Self::Qian => '\u{2630}',
            Self::Dui => '\u{2631}',
            Self::Li => '\u{2632}',
            Self::Zhen => '\u{2633}',
            Self::Xun => '\u{2634}',
            Self::Kan => '\u{2635}',
            Self::Gen => '\u{2636}',
            Self::Kun => '\u{2637}',
        }
    }
}

use Trigram::{Dui, Gen, Kan, Kun, Li, Qian, Xun, Zhen};

/// Name, lower and upper trigram in King Wen order.
const KING_WEN: [(&str, Trigram, Trigram); 64] = [
    ("乾", Qian, Qian),
    ("坤", Kun, Kun),
    ("屯", Zhen, Kan),
    ("蒙", Kan, Gen),
    ("需", Qian, Kan),
    ("訟", Kan, Qian),
    ("師", Kan, Kun),
    ("比", Kun, Kan),
    ("小畜", Qian, Xun),
    ("履", Dui, Qian),
    ("泰", Qian, Kun),
    ("否", Kun, Qian),
    ("同人", Li, Qian),
    ("大有", Qian, Li),
    ("謙", Gen, Kun),
    ("豫", Kun, Zhen),
    ("隨", Zhen, Dui),
    ("蠱", Xun, Gen),
    ("臨", Dui, Kun),
    ("觀", Kun, Xun),
    ("噬嗑", Zhen, Li),
    ("賁", Li, Gen),
    ("剝", Kun, Gen),
    ("復", Zhen, Kun),
    ("无妄", Zhen, Qian),
    ("大畜", Qian, Gen),
    ("頤", Zhen, Gen),
    ("大過", Xun, Dui),
    ("坎", Kan, Kan),
    ("離", Li, Li),
    ("咸", Gen, Dui),
    ("恒", Xun, Zhen),
    ("遯", Gen, Qian),
    ("大壯", Qian, Zhen),
    ("晉", Kun, Li),
    ("明夷", Li, Kun),
    ("家人", Li, Xun),
    ("睽", Dui, Li),
    ("蹇", Gen, Kan),
    ("解", Kan, Zhen),
    ("損", Dui, Gen),
    ("益", Zhen, Xun),
    ("夬", Qian, Dui),
    ("姤", Xun, Qian),
    ("萃", Kun, Dui),
    ("升", Xun, Kun),
    ("困", Kan, Dui),
    ("井", Xun, Kan),
    ("革", Li, Dui),
    ("鼎", Xun, Li),
    ("震", Zhen, Zhen),
    ("艮", Gen, Gen),
    ("漸", Gen, Xun),
    ("歸妹", Dui, Zhen),
    ("豐", Li, Zhen),
    ("旅", Gen, Li),
    ("巽", Xun, Xun),
    ("兌", Dui, Dui),
    ("渙", Kan, Xun),
    ("節", Dui, Kan),
    ("中孚", Dui, Xun),
    ("小過", Gen, Zhen),
    ("既濟", Li, Kan),
    ("未濟", Kan, Li),
];

/// Variant and simplified spellings accepted by [`Hexagram::find`].
const VARIANTS: [(&str, &str); 25] = [
    ("恆", "恒"),
    ("無妄", "无妄"),
    ("遁", "遯"),
    ("兑", "兌"),
    ("剥", "剝"),
    ("晋", "晉"),
    ("讼", "訟"),
    ("师", "師"),
    ("谦", "謙"),
    ("随", "隨"),
    ("蛊", "蠱"),
    ("临", "臨"),
    ("观", "觀"),
    ("贲", "賁"),
    ("复", "復"),
    ("颐", "頤"),
    ("大过", "大過"),
    ("小过", "小過"),
    ("离", "離"),
    ("大壮", "大壯"),
    ("损", "損"),
    ("渐", "漸"),
    ("归妹", "歸妹"),
    ("丰", "豐"),
    ("节", "節"),
];

const MORE_VARIANTS: [(&str, &str); 3] = [("涣", "渙"), ("既济", "既濟"), ("未济", "未濟")];

/// King Wen number of each six-bit line pattern.
const BY_BITS: [u8; 64] = {
    let mut table = [0u8; 64];
    let mut i = 0;
    while i < 64 {
        let (_, lower, upper) = KING_WEN[i];
        table[(lower.bits() | upper.bits() << 3) as usize] = i as u8 + 1;
        i += 1;
    }
    table
};

/// A hexagram as six line bits (bit 0 is line 1, a set bit is yang).
///
/// It serialises as its King Wen number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8")]
pub struct Hexagram(u8);

impl From<Hexagram> for u8 {
    fn from(hexagram: Hexagram) -> u8 {
        hexagram.king_wen()
    }
}

impl TryFrom<u8> for Hexagram {
    type Error = IChingError;

    fn try_from(n: u8) -> Result<Self, IChingError> {
        Self::from_king_wen(n).ok_or_else(|| IChingError::UnknownHexagram(n.to_string()))
    }
}

impl Hexagram {
    pub const fn new(lower: Trigram, upper: Trigram) -> Self {
        Self(lower.bits() | upper.bits() << 3)
    }

    /// From six line bits; `None` above 63.
    pub const fn from_bits(bits: u8) -> Option<Self> {
        if bits < 64 {
            Some(Self(bits))
        } else {
            None
        }
    }

    pub fn from_king_wen(n: u8) -> Option<Self> {
        let index = usize::from(n).checked_sub(1)?;
        KING_WEN
            .get(index)
            .map(|&(_, lower, upper)| Self::new(lower, upper))
    }

    /// Looks up a King Wen number, a Chinese name (including common variant and simplified
    /// spellings) or a hexagram symbol (U+4DC0..U+4DFF).
    ///
    /// Pinyin and translated names are not accepted: they are ambiguous.
    pub fn find(query: &str) -> Option<Self> {
        let query = query.trim();
        if !query.is_empty() && query.bytes().all(|b| b.is_ascii_digit()) {
            return Self::from_king_wen(query.parse().ok()?);
        }
        let mut chars = query.chars();
        if let (Some(c @ '\u{4DC0}'..='\u{4DFF}'), None) = (chars.next(), chars.next()) {
            return Self::from_king_wen((u32::from(c) - 0x4DC0) as u8 + 1);
        }
        let name = VARIANTS
            .iter()
            .chain(&MORE_VARIANTS)
            .find(|(variant, _)| *variant == query)
            .map_or(query, |(_, canonical)| canonical);
        let index = KING_WEN.iter().position(|(n, _, _)| *n == name)?;
        Self::from_king_wen(index as u8 + 1)
    }

    /// The six line bits; bit 0 is line 1.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// The lines as text, bottom line first, `1` for yang.
    pub fn bit_string(self) -> String {
        (1..=6)
            .map(|p| if self.is_yang(p) { '1' } else { '0' })
            .collect()
    }

    pub fn king_wen(self) -> u8 {
        BY_BITS[usize::from(self.0)]
    }

    pub fn name(self) -> &'static str {
        KING_WEN[usize::from(self.king_wen()) - 1].0
    }

    pub fn symbol(self) -> char {
        char::from_u32(0x4DC0 + u32::from(self.king_wen()) - 1).unwrap_or('?')
    }

    pub const fn lower(self) -> Trigram {
        Trigram::from_bits(self.0)
    }

    pub const fn upper(self) -> Trigram {
        Trigram::from_bits(self.0 >> 3)
    }

    /// Whether the line at `position` (1..=6) is yang; `false` outside that range.
    pub const fn is_yang(self, position: u8) -> bool {
        position >= 1 && position <= 6 && self.0 >> (position - 1) & 1 == 1
    }

    /// 互卦: lines 2-4 below lines 3-5.
    pub fn nuclear(self) -> Self {
        Self((self.0 >> 1 & 0b111) | (self.0 >> 2 & 0b111) << 3)
    }

    /// 錯卦: every line flipped.
    pub fn opposite(self) -> Self {
        Self(!self.0 & 0b11_1111)
    }

    /// 綜卦: the lines in reverse order.
    pub fn reverse(self) -> Self {
        Self(self.0.reverse_bits() >> 2)
    }
}
