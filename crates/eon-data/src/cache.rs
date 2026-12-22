use chrono::{DateTime, Datelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Solar term timetable for a single year
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolarTermTable {
    pub year: i32,
    /// List of (solar term index 0..=23, timestamp)
    pub terms: Vec<(u8, DateTime<Utc>)>,
}

/// Lunar month record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LunarMonthRecord {
    /// New moon date (in KST)
    pub new_moon_date: chrono::NaiveDate,
    pub lunar_year: i32,
    pub lunar_month: u32,
    pub is_leap: bool,
}

/// Manseryuk binary cache structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ManseryukCache {
    /// Annual solar term data by year
    pub years: HashMap<i32, SolarTermTable>,
    /// Annual lunar month data by year
    pub lunar_months: HashMap<i32, Vec<LunarMonthRecord>>,
}

impl ManseryukCache {
    /// Load cache from binary bytes
    pub fn from_binary(bytes: &[u8]) -> Result<Self, crate::error::DataError> {
        bincode::serde::decode_from_slice(bytes, bincode::config::legacy())
            .map(|(cache, _)| cache)
            .map_err(|e| crate::error::DataError::Deserialization(e.to_string()))
    }

    /// Query timestamp of specific year and solar term index
    pub fn get_solar_term(&self, year: i32, term_idx: u8) -> Option<DateTime<Utc>> {
        self.years.get(&year).and_then(|table| {
            // Terms are stored in sorted order by index; use binary search for O(log n) lookup.
            table
                .terms
                .binary_search_by_key(&term_idx, |(idx, _)| *idx)
                .ok()
                .map(|i| table.terms[i].1)
        })
    }

    /// Lookup solar term index for a given timestamp
    pub fn get_term_index_at(&self, time: DateTime<Utc>) -> Option<u8> {
        let year = time.year();
        let table = self.years.get(&year)?;

        // Terms are in chronological order; find the latest term that started at or before `time`
        // using binary search via partition_point (O(log n) instead of O(n)).
        let pos = table
            .terms
            .partition_point(|(_, term_time)| *term_time <= time);
        if pos == 0 {
            // `time` is before all solar terms in `year` (e.g. in January before Lichun).
            // Look up the last solar term of `year - 1` (Xiaohan or Dahan); without that year in
            // the cache the running term is unknown.
            let prev_table = self.years.get(&(year - 1))?;
            let prev_pos = prev_table
                .terms
                .partition_point(|(_, term_time)| *term_time <= time);
            Some(prev_table.terms[prev_pos.checked_sub(1)?].0)
        } else {
            Some(table.terms[pos - 1].0)
        }
    }

    /// Query corresponding lunar date for a given solar date.
    ///
    /// `None` when the cache does not cover the whole lunar month: before the first cached month,
    /// and from the last one on, whose end is unknown because the next new moon is not cached.
    pub fn get_lunar_date(&self, solar_date: chrono::NaiveDate) -> Option<(i32, u32, u32, bool)> {
        let year = solar_date.year();
        let months_of = |y: i32| self.lunar_months.get(&y).map_or(&[][..], Vec::as_slice);
        let curr_months = months_of(year);

        // Each slice holds the months starting in that solar year, sorted by new_moon_date; use
        // binary search (partition_point) to find the latest one starting at or before
        // `solar_date`. Early January still belongs to the last month of the previous year.
        let pos = curr_months.partition_point(|r| r.new_moon_date <= solar_date);
        let record = match pos.checked_sub(1) {
            Some(i) => &curr_months[i],
            None => months_of(year - 1).last()?,
        };
        let next = curr_months
            .get(pos)
            .or_else(|| months_of(year + 1).first())?;

        // A longer span means that the month in between is missing from the cache.
        if (next.new_moon_date - record.new_moon_date).num_days() > 30 {
            return None;
        }

        let day = (solar_date - record.new_moon_date).num_days() as u32 + 1;
        Some((record.lunar_year, record.lunar_month, day, record.is_leap))
    }
}

/// Global shared cache instance (Lazy initialization)
static GLOBAL_CACHE_INTERNAL: OnceLock<ManseryukCache> = OnceLock::new();

pub struct GlobalCache;

impl GlobalCache {
    pub fn get() -> &'static ManseryukCache {
        GLOBAL_CACHE_INTERNAL.get_or_init(|| {
            // Load embedded binary cache data
            let bytes = include_bytes!("manseryuk.bin");
            ManseryukCache::from_binary(bytes).unwrap_or_else(|e| {
                eprintln!("Failed to load manseryuk cache: {}", e);
                ManseryukCache::default()
            })
        })
    }

    pub fn get_solar_term(year: i32, term_idx: u8) -> Option<DateTime<Utc>> {
        Self::get().get_solar_term(year, term_idx)
    }

    pub fn get_lunar_date(solar_date: chrono::NaiveDate) -> Option<(i32, u32, u32, bool)> {
        Self::get().get_lunar_date(solar_date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_january_term_index_lookup() {
        let cache = GlobalCache::get();
        if !cache.years.is_empty() {
            // Mid-January 2024 should be Xiaohan (term 22) or Dahan (term 23), NOT Lichun (term 0)
            let time = Utc.with_ymd_and_hms(2024, 1, 15, 12, 0, 0).unwrap();
            let idx = cache.get_term_index_at(time);
            assert!(
                idx == Some(22) || idx == Some(23),
                "Expected January 15 to be Xiaohan(22) or Dahan(23), got {:?}",
                idx
            );
        }
    }

    /// Every cached month must be as long as a lunar month: a longer span means a missing record.
    #[test]
    fn cached_lunar_months_are_contiguous() {
        let mut records: Vec<_> = GlobalCache::get().lunar_months.values().flatten().collect();
        records.sort_by_key(|r| r.new_moon_date);
        for pair in records.windows(2) {
            let days = (pair[1].new_moon_date - pair[0].new_moon_date).num_days();
            assert!((29..=30).contains(&days), "{days} days at {:?}", pair[0]);
        }
    }

    #[test]
    fn lunar_lookup_needs_a_known_month_end() {
        let d = |y, m, dd| chrono::NaiveDate::from_ymd_opt(y, m, dd).unwrap();
        let record = |date, lunar_month| LunarMonthRecord {
            new_moon_date: date,
            lunar_year: 2020,
            lunar_month,
            is_leap: false,
        };
        let mut cache = ManseryukCache::default();
        // Lunar months 1 and 2, then (month 3 missing) 4.
        cache.lunar_months.insert(
            2020,
            vec![
                record(d(2020, 1, 25), 1),
                record(d(2020, 2, 24), 2),
                record(d(2020, 4, 23), 4),
            ],
        );
        assert_eq!(cache.get_lunar_date(d(2020, 1, 24)), None);
        assert_eq!(
            cache.get_lunar_date(d(2020, 2, 23)),
            Some((2020, 1, 30, false))
        );
        // Followed by a hole: the length of the month is unknown.
        assert_eq!(cache.get_lunar_date(d(2020, 3, 30)), None);
        // Last cached month: its end is unknown.
        assert_eq!(cache.get_lunar_date(d(2020, 4, 23)), None);
        assert_eq!(cache.get_lunar_date(d(2021, 1, 10)), None);
    }

    /// The term running in early January 1950 began in 1949, which is not cached.
    #[test]
    fn term_index_before_the_first_cached_term_is_unknown() {
        let time = Utc.with_ymd_and_hms(1950, 1, 3, 12, 0, 0).unwrap();
        assert_eq!(GlobalCache::get().get_term_index_at(time), None);
    }
}
