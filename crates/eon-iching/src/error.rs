use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IChingError {
    #[error("invalid lines '{0}': expected six digits from 6, 7, 8, 9 (bottom line first)")]
    InvalidLines(String),

    #[error(
        "invalid coins '{0}': expected six groups of three digits from 2 and 3 (bottom line first)"
    )]
    InvalidCoins(String),

    #[error("invalid number: {0}")]
    InvalidNumber(String),

    #[error("unknown hexagram '{0}': give a King Wen number (1-64), a Chinese name or a hexagram symbol")]
    UnknownHexagram(String),

    #[error("the spouse topic needs a gender")]
    MissingGender,
}
