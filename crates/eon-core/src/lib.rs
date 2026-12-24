//! # Eon Core
//!
//! Provides common primitives, types, and utilities used across all destiny engines.
//!
//! - [`Location`] - Geographical coordinates and longitude-based local solar time correction
//! - [`BirthInfo`] - Comprehensive birth data (datetime, location, timezone, gender)
//! - [`timezones`] - Commonly used IANA timezone constants
//! - [`EonError`] - Common error types
//!
//! ## Timezone & Historical DST Support
//!
//! IANA time zones come from [`tz`] (`eon-tz`: tzdata 2026f in rearguard form), which handles
//! historical Daylight Saving Time (DST) changes (e.g., Korean DST during the 1988 Seoul
//! Olympics).
//!
//! ## Calendars
//!
//! [`calendar`] converts proleptic Julian dates.

pub mod birth;
pub mod calendar;
pub mod cities;
pub mod error;
pub mod location;
pub mod timezone;

pub use eon_tz as tz;

pub use birth::{equation_of_time_minutes, timezones, BirthInfo, CalendarType, Gender};
pub use cities::{
    cities, describe as describe_city, distance_km, nearest_city, resolve_city, search_cities,
    timezone_for_coordinates, CityLookupError, TimezoneSource,
};
pub use error::{CoreError, EonError};
#[allow(deprecated)]
pub use location::BUILTIN_CITIES;
pub use location::{lookup_city, CityInfo, Location};
pub use timezone::{
    standard_meridian_from_tz, standard_meridian_from_tz_at, standard_meridian_from_tz_for,
};
