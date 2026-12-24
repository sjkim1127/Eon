use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "type", content = "message", rename_all = "camelCase")]
pub enum ServiceError {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("birth info construction failed: {0}")]
    BirthInfo(String),

    #[error("saju analysis failed: {0}")]
    Saju(String),

    #[error("vedic analysis failed: {0}")]
    Vedic(String),

    #[error("transit analysis failed: {0}")]
    Transit(String),

    #[error("compatibility analysis failed: {0}")]
    Compatibility(String),

    #[error("zwds analysis failed: {0}")]
    Zwds(String),

    #[error("western analysis failed: {0}")]
    Western(String),

    #[error("human design analysis failed: {0}")]
    HumanDesign(String),

    #[error("{0} requires a known birth time of day")]
    BirthTimeRequired(String),

    #[error("almanac failed: {0}")]
    Almanac(String),

    #[error("serialization failed: {0}")]
    Serialization(String),
}
