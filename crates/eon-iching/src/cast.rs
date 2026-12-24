//! A cast: six line values, bottom line first.

use serde::{Deserialize, Serialize};

use crate::error::IChingError;
use crate::hexagram::Hexagram;

/// The value of one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LineValue {
    /// 6, moving yin.
    OldYin,
    /// 7, static yang.
    YoungYang,
    /// 8, static yin.
    YoungYin,
    /// 9, moving yang.
    OldYang,
}

impl LineValue {
    pub const fn value(self) -> u8 {
        match self {
            Self::OldYin => 6,
            Self::YoungYang => 7,
            Self::YoungYin => 8,
            Self::OldYang => 9,
        }
    }

    pub const fn is_yang(self) -> bool {
        matches!(self, Self::YoungYang | Self::OldYang)
    }

    pub const fn is_moving(self) -> bool {
        matches!(self, Self::OldYin | Self::OldYang)
    }

    const fn from_value(value: u32) -> Option<Self> {
        match value {
            6 => Some(Self::OldYin),
            7 => Some(Self::YoungYang),
            8 => Some(Self::YoungYin),
            9 => Some(Self::OldYang),
            _ => None,
        }
    }

    const fn new(yang: bool, moving: bool) -> Self {
        match (yang, moving) {
            (false, true) => Self::OldYin,
            (true, false) => Self::YoungYang,
            (false, false) => Self::YoungYin,
            (true, true) => Self::OldYang,
        }
    }
}

/// One step of SplitMix64 (Sebastiano Vigna's public-domain `splitmix.c`).
pub fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cast {
    lines: [LineValue; 6],
}

impl Cast {
    pub fn new(lines: [LineValue; 6]) -> Self {
        Self { lines }
    }

    /// Six digits from `6789`, line 1 first; spaces and commas are ignored.
    pub fn parse_lines(text: &str) -> Result<Self, IChingError> {
        let invalid = || IChingError::InvalidLines(text.to_string());
        let lines = text
            .chars()
            .filter(|c| !matches!(c, ' ' | ','))
            .map(|c| c.to_digit(10).and_then(LineValue::from_value))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(invalid)?;
        Ok(Self::new(lines.try_into().map_err(|_| invalid())?))
    }

    /// Six tosses of three coins, line 1 first, separated by commas or spaces. A coin is
    /// `3` for 背 (reverse face) or `2` for 字 (inscribed face); the line value is the sum.
    pub fn parse_coins(text: &str) -> Result<Self, IChingError> {
        let invalid = || IChingError::InvalidCoins(text.to_string());
        let toss = |group: &str| {
            if group.len() != 3 || !group.bytes().all(|b| b == b'2' || b == b'3') {
                return None;
            }
            LineValue::from_value(group.bytes().map(|b| u32::from(b - b'0')).sum())
        };
        let lines = text
            .split([',', ' '])
            .filter(|group| !group.is_empty())
            .map(toss)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(invalid)?;
        Ok(Self::new(lines.try_into().map_err(|_| invalid())?))
    }

    /// Three virtual coins per line from [`splitmix64`]; a coin is 背 when the top bit of
    /// its output is set. This mapping is part of the output contract and must not change.
    pub fn from_seed(seed: u64) -> Self {
        let mut state = seed;
        Self::new(std::array::from_fn(|_| {
            let backs: u32 = (0..3).map(|_| (splitmix64(&mut state) >> 63) as u32).sum();
            match backs {
                0 => LineValue::OldYin,
                1 => LineValue::YoungYang,
                2 => LineValue::YoungYin,
                _ => LineValue::OldYang,
            }
        }))
    }

    /// `hexagram` with only the line at `line` (1..=6) moving.
    pub fn single_moving(hexagram: Hexagram, line: u8) -> Result<Self, IChingError> {
        if !(1..=6).contains(&line) {
            return Err(IChingError::InvalidNumber(format!(
                "moving line must be 1 to 6, got {line}"
            )));
        }
        Ok(Self::new(std::array::from_fn(|i| {
            let position = i as u8 + 1;
            LineValue::new(hexagram.is_yang(position), position == line)
        })))
    }

    pub fn lines(&self) -> [LineValue; 6] {
        self.lines
    }

    fn hexagram_of(&self, yang: impl Fn(LineValue) -> bool) -> Hexagram {
        let bits = (0..6).fold(0, |bits, i| bits | u8::from(yang(self.lines[i])) << i);
        Hexagram::new(
            crate::hexagram::Trigram::from_bits(bits),
            crate::hexagram::Trigram::from_bits(bits >> 3),
        )
    }

    /// 本卦: the hexagram as cast.
    pub fn primary(&self) -> Hexagram {
        self.hexagram_of(LineValue::is_yang)
    }

    /// Positions of the moving lines, ascending.
    pub fn moving(&self) -> Vec<u8> {
        (1..=6)
            .filter(|&p| self.lines[usize::from(p) - 1].is_moving())
            .collect()
    }

    /// 變卦 (之卦): the moving lines flipped; `None` without a moving line.
    pub fn changed(&self) -> Option<Hexagram> {
        self.lines
            .iter()
            .any(|l| l.is_moving())
            .then(|| self.hexagram_of(|l| l.is_yang() != l.is_moving()))
    }
}
