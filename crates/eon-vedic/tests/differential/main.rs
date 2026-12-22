//! Differential tests: the Vedic engine against independent references
//! (Swiss Ephemeris oracles in `tests/fixtures/` and published tables).

#[path = "../common/mod.rs"]
mod common;

mod bphs_cases;
mod dasha_external;
mod location_oracle;
mod nodes;
mod panchanga_external;
mod panchanga_oracle;
mod position_oracle;
mod position_oracle_grid;
mod shadbala_oracle;
mod sripati_oracle;
mod sunrise_oracle;
mod varga_oracle;
mod vimshopaka_oracle;
