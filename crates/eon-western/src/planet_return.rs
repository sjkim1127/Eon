//! Returns of Mercury, Venus, Mars, Jupiter, Saturn and Chiron to their natal
//! longitude, with every pass of a retrograde series.

use crate::timing::{finish_return, ReturnKind, ReturnPass, ReturnResult};
use crate::zodiac::{calculate_western_in, position_in, ChartFrame};
use crate::WesternError;
use chrono::{DateTime, TimeDelta, Utc};
use eon_astro::{body_coverage, find_longitude_crossings, scan_profile, series_ids};

/// A series that starts within this many days of birth is the natal one; a
/// later visit is at least one revolution away.
const NATAL_SERIES_DAYS: i64 = 30;
const YEAR_DAYS: f64 = 365.2425;

/// Body id, name and search horizon in years.
fn body_of(planet: ReturnKind) -> Option<(i32, &'static str, u32)> {
    Some(match planet {
        ReturnKind::Mercury => (2, "Mercury", 2),
        ReturnKind::Venus => (3, "Venus", 2),
        ReturnKind::Mars => (4, "Mars", 3),
        ReturnKind::Jupiter => (5, "Jupiter", 13),
        ReturnKind::Saturn => (6, "Saturn", 31),
        ReturnKind::Chiron => (15, "Chiron", 52),
        ReturnKind::Solar | ReturnKind::Lunar => return None,
    })
}

/// First planetary return pass at or after `after` (not before birth), leaving
/// out the series of the birth itself. The return chart is cast for
/// `return_lat`/`return_lon`.
#[allow(clippy::too_many_arguments)]
pub fn calculate_planet_return(
    birth_time: DateTime<Utc>,
    birth_lat: f64,
    birth_lon: f64,
    planet: ReturnKind,
    after: DateTime<Utc>,
    return_lat: f64,
    return_lon: f64,
    frame: ChartFrame,
) -> Result<ReturnResult, WesternError> {
    let invalid = |message: String| WesternError::InvalidInput(message);
    let Some((id, name, years)) = body_of(planet) else {
        return Err(invalid(
            "solar and lunar returns have their own functions".to_string(),
        ));
    };
    let natal = calculate_western_in(birth_time, birth_lat, birth_lon, frame)?;
    let level = natal
        .planets
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.longitude)
        .ok_or_else(|| {
            invalid(format!(
                "{name} is not available at this birth time (the {name} ephemeris covers 1950-2050)"
            ))
        })?;
    let (Some(profile), Some((first, last))) = (scan_profile(id), body_coverage(id)) else {
        return Err(invalid(format!("{name} has no ephemeris")));
    };

    let after = after.max(birth_time);
    let out_of_range = || invalid(format!("{after} is outside the supported range"));
    let horizon = TimeDelta::seconds((f64::from(years) * YEAR_DAYS * 86_400.0) as i64);
    let horizon_end = after.checked_add_signed(horizon).ok_or_else(out_of_range)?;
    let from = after
        .checked_sub_signed(profile.pad)
        .ok_or_else(out_of_range)?
        .max(first);
    let padded_end = horizon_end
        .checked_add_signed(profile.pad)
        .ok_or_else(out_of_range)?;
    let to = padded_end.min(last);

    let crossings = find_longitude_crossings(
        &mut |t| position_in(t, id, frame.zodiac),
        &[level],
        from,
        to,
        profile.step,
    )?;
    let speeds: Vec<f64> = crossings.iter().map(|c| c.speed).collect();
    let ids = series_ids(&speeds);
    let natal_limit = birth_time + TimeDelta::days(NATAL_SERIES_DAYS);

    let mut begin = 0;
    while begin < crossings.len() {
        let len = ids[begin..]
            .iter()
            .take_while(|&&s| s == ids[begin])
            .count();
        let series = &crossings[begin..begin + len];
        begin += len;
        if series[0].time <= natal_limit {
            continue;
        }
        let Some(index) = series
            .iter()
            .position(|c| c.time >= after && c.time <= horizon_end)
        else {
            continue;
        };
        let mut result = finish_return(
            planet,
            natal,
            series[index].time,
            return_lat,
            return_lon,
            frame,
        )?;
        result.pass = Some(u8::try_from(index + 1).unwrap_or(u8::MAX));
        result.passes = series
            .iter()
            .map(|c| ReturnPass {
                time: c.time,
                retrograde: c.speed < 0.0,
                speed: c.speed,
            })
            .collect();
        return Ok(result);
    }

    Err(invalid(if id == 15 && last < padded_end {
        format!("no Chiron return before 2050, the end of the Chiron ephemeris (after {after})")
    } else {
        format!("no {name} return within {years} years of {after}")
    }))
}
