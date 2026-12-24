//! Exact transit hits over a date range: every instant at which a transiting
//! body reaches an aspect of a natal point, with retrograde pass numbers.
//!
//! Times are located to 1 s of the ephemeris. The physical uncertainty is the
//! ephemeris error divided by the body's speed: under a minute for the Sun to
//! Mars. Near a station it grows: compared with Swiss Ephemeris the largest
//! differences were about 10 minutes for Jupiter, 1 hour for Saturn and Pluto,
//! 70 minutes for Uranus, 2 hours for Neptune and 2 days for Chiron. A point only touched exactly at a station is not
//! reported.

use crate::techniques::natal_points;
use crate::zodiac::{position_in, Zodiac};
use crate::{natal_body_name, AspectType, WesternError, WesternResult};
use chrono::{DateTime, TimeDelta, Utc};
use eon_astro::{
    body_coverage, find_longitude_crossings, scan_profile, series_ids, LongitudeCrossing,
};
use serde::{Deserialize, Serialize};

/// Bodies a transit search can move (Swiss numbering): Sun to Pluto and Chiron.
pub const TRANSIT_BODY_IDS: [i32; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15];
const MOON_ID: i32 = 1;
/// Longest range, in days (100 years).
const MAX_RANGE_DAYS: i64 = 36_525;
/// Longest range that includes the Moon, in days.
const MAX_MOON_RANGE_DAYS: i64 = 731;
const MAX_HITS: usize = 5000;

/// A natal longitude, in the query's zodiac.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NatalTarget {
    pub name: String,
    pub longitude: f64,
}

/// The planets (without the South Node), Ascendant and Midheaven of a chart.
pub fn natal_targets(chart: &WesternResult) -> Vec<NatalTarget> {
    natal_points(&chart.planets, chart.ascendant, chart.midheaven)
        .into_iter()
        .map(|p| NatalTarget {
            name: p.name,
            longitude: p.longitude,
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct TransitQuery {
    pub start: DateTime<Utc>,
    /// Exclusive.
    pub end: DateTime<Utc>,
    /// Swiss ids from [`TRANSIT_BODY_IDS`].
    pub bodies: Vec<i32>,
    pub aspects: Vec<AspectType>,
    pub zodiac: Zodiac,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TransitHit {
    pub time: DateTime<Utc>,
    pub body: String,
    pub natal_point: String,
    pub aspect: AspectType,
    pub natal_longitude: f64,
    pub transit_longitude: f64,
    /// Degrees per day.
    pub speed: f64,
    pub retrograde: bool,
    /// 1-based index among the passes of this visit.
    pub pass: u8,
    /// Number of passes of this visit, including any outside the range.
    pub passes: u8,
    /// False when the visit may continue beyond the ephemeris.
    pub series_complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TransitSearchResult {
    pub hits: Vec<TransitHit>,
    pub notes: Vec<String>,
    /// Selected bodies with no ephemeris anywhere in the range.
    pub skipped: Vec<String>,
}

fn invalid(message: impl Into<String>) -> WesternError {
    WesternError::InvalidInput(message.into())
}

fn validate(natal: &[NatalTarget], query: &TransitQuery) -> Result<(), WesternError> {
    if query.start >= query.end {
        return Err(invalid("the search range must start before it ends"));
    }
    let range = query.end - query.start;
    if range > TimeDelta::days(MAX_RANGE_DAYS) {
        return Err(invalid("a transit search covers at most 100 years"));
    }
    if query.bodies.contains(&MOON_ID) && range > TimeDelta::days(MAX_MOON_RANGE_DAYS) {
        return Err(invalid(
            "a transit search that includes the Moon covers at most 2 years (731 days)",
        ));
    }
    if query.bodies.is_empty() || query.aspects.is_empty() || natal.is_empty() {
        return Err(invalid(
            "a transit search needs at least one body, aspect and natal point",
        ));
    }
    if let Some(id) = query
        .bodies
        .iter()
        .find(|id| !TRANSIT_BODY_IDS.contains(id))
    {
        return Err(invalid(format!(
            "body {id} cannot be searched; transiting bodies are the Sun to Pluto and Chiron"
        )));
    }
    if let Some(point) = natal.iter().find(|p| !p.longitude.is_finite()) {
        return Err(invalid(format!("{} has no finite longitude", point.name)));
    }
    Ok(())
}

/// Every exact hit of `query.bodies` on the natal points in `[start, end)`,
/// ordered by time, body, natal point and aspect angle.
pub fn search_transits(
    natal: &[NatalTarget],
    query: &TransitQuery,
) -> Result<TransitSearchResult, WesternError> {
    validate(natal, query)?;
    let (start, end) = (query.start, query.end);

    let mut bodies = query.bodies.clone();
    bodies.sort_unstable();
    bodies.dedup();
    let mut aspects = query.aspects.clone();
    aspects.sort_by(|a, b| a.angle().total_cmp(&b.angle()));
    aspects.dedup();

    // One target per (natal point, aspect, side).
    let mut targets = Vec::new();
    let mut meta = Vec::new();
    for (point, natal_point) in natal.iter().enumerate() {
        for &aspect in &aspects {
            let angle = aspect.angle();
            let sides: &[f64] = if angle == 0.0 || angle == 180.0 {
                &[1.0]
            } else {
                &[1.0, -1.0]
            };
            for side in sides {
                targets.push((natal_point.longitude + side * angle).rem_euclid(360.0));
                meta.push((point, aspect));
            }
        }
    }

    let mut hits: Vec<(i32, usize, TransitHit)> = Vec::new();
    let mut notes = Vec::new();
    let mut skipped = Vec::new();

    for id in bodies {
        let name = natal_body_name(id).unwrap_or("?");
        let (Some(profile), Some((first, last))) = (scan_profile(id), body_coverage(id)) else {
            return Err(invalid(format!("body {id} has no scan profile")));
        };
        let covered = format!(
            "{name}: the ephemeris covers {} to {}",
            first.format("%Y-%m-%d"),
            last.format("%Y-%m-%d")
        );
        if last <= start || first >= end {
            skipped.push(covered);
            continue;
        }
        if first > start || last < end {
            notes.push(format!(
                "{covered}; only that part of the range was searched"
            ));
        }

        let padded_start = start.checked_sub_signed(profile.pad).unwrap_or(first);
        let padded_end = end.checked_add_signed(profile.pad).unwrap_or(last);
        let (from, to) = (padded_start.max(first), padded_end.min(last));
        let crossings = find_longitude_crossings(
            &mut |t| position_in(t, id, query.zodiac),
            &targets,
            from,
            to,
            profile.step,
        )?;

        let mut by_target: Vec<Vec<LongitudeCrossing>> = vec![Vec::new(); targets.len()];
        for crossing in crossings {
            by_target[crossing.target].push(crossing);
        }
        for (target, list) in by_target.iter().enumerate() {
            let speeds: Vec<f64> = list.iter().map(|c| c.speed).collect();
            let ids = series_ids(&speeds);
            let (point, aspect) = meta[target];
            let mut begin = 0;
            while begin < list.len() {
                let len = ids[begin..]
                    .iter()
                    .take_while(|&&s| s == ids[begin])
                    .count();
                let series = &list[begin..begin + len];
                begin += len;
                let cut_before = from > padded_start && series[0].time - from < profile.pad;
                let cut_after = to < padded_end && to - series[len - 1].time < profile.pad;
                for (index, c) in series.iter().enumerate() {
                    if c.time < start || c.time >= end {
                        continue;
                    }
                    hits.push((
                        id,
                        point,
                        TransitHit {
                            time: c.time,
                            body: name.to_string(),
                            natal_point: natal[point].name.clone(),
                            aspect,
                            natal_longitude: natal[point].longitude,
                            transit_longitude: c.longitude,
                            speed: c.speed,
                            retrograde: c.speed < 0.0,
                            pass: u8::try_from(index + 1).unwrap_or(u8::MAX),
                            passes: u8::try_from(len).unwrap_or(u8::MAX),
                            series_complete: !cut_before && !cut_after,
                        },
                    ));
                }
            }
        }
        if hits.len() > MAX_HITS {
            return Err(invalid(format!(
                "more than {MAX_HITS} hits; narrow the range or filter the bodies, points or aspects"
            )));
        }
    }

    hits.sort_by(|a, b| {
        (a.2.time, a.0, a.1)
            .cmp(&(b.2.time, b.0, b.1))
            .then_with(|| a.2.aspect.angle().total_cmp(&b.2.aspect.angle()))
    });

    Ok(TransitSearchResult {
        hits: hits.into_iter().map(|(_, _, hit)| hit).collect(),
        notes,
        skipped,
    })
}
