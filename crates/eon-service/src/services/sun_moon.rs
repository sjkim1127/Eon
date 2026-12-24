//! Sun and Moon rise, set, meridian transit and twilight of one local civil day.

use crate::dto::{
    DiscReferenceDto, HorizonStatus, LocalInstant, LuminaryDay, MeridianTransit, SunMoonInput,
    SunMoonOutput, TwilightDay,
};
use crate::error::ServiceError;
use chrono::{
    DateTime, Datelike, LocalResult, NaiveDate, NaiveTime, SecondsFormat, TimeDelta, TimeZone, Utc,
};
use eon_astro::{AstroEngine, DiscReference, HorizonCrossings, Observer, RiseBody, TwilightKind};
use eon_core::tz::Tz;
use std::str::FromStr;

/// Years the calendar arithmetic is done in. The ephemeris window lies well
/// inside; the bound keeps zone conversions away from chrono's limits.
pub(crate) const YEARS: std::ops::RangeInclusive<i32> = -9999..=9999;

fn invalid(message: impl std::fmt::Display) -> ServiceError {
    ServiceError::InvalidInput(message.to_string())
}

pub(crate) fn parse_timezone(timezone: &str) -> Result<Tz, ServiceError> {
    Tz::from_str(timezone).map_err(|_| invalid(format!("Invalid IANA timezone: {timezone}")))
}

/// The calendar date in `timezone` at `instant`, e.g. "today" for a host that
/// read the clock.
pub fn local_date_at(instant: DateTime<Utc>, timezone: &str) -> Result<NaiveDate, ServiceError> {
    Ok(instant
        .with_timezone(&parse_timezone(timezone)?)
        .date_naive())
}

/// First instant of `date` in `tz`: local midnight, the first of the two when
/// it occurs twice, or one hour later when a clock change skips it (as
/// `BirthInfo::to_utc` does). `None` when the zone has neither.
pub(crate) fn start_of_day(tz: Tz, date: NaiveDate) -> Option<DateTime<Utc>> {
    let midnight = date.and_time(NaiveTime::MIN);
    [midnight, midnight + TimeDelta::hours(1)]
        .into_iter()
        .find_map(|local| match tz.from_local_datetime(&local) {
            LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => Some(dt.with_timezone(&Utc)),
            LocalResult::None => None,
        })
}

/// The window `[start, end)` of the local civil day.
fn local_day(tz: Tz, date: NaiveDate) -> Result<(DateTime<Utc>, DateTime<Utc>), ServiceError> {
    if !YEARS.contains(&date.year()) {
        return Err(invalid(format!("date {date} is out of range")));
    }
    let start = start_of_day(tz, date)
        .ok_or_else(|| invalid(format!("{date} does not exist in {}", tz.name())))?;
    // A zone that skipped a whole calendar day (Samoa, 2011-12-30) ends the day
    // before it at the start of the day after.
    let end = date
        .iter_days()
        .skip(1)
        .take(2)
        .find_map(|next| start_of_day(tz, next))
        .ok_or_else(|| invalid(format!("the day after {date} does not exist")))?;
    Ok((start, end))
}

struct Day {
    tz: Tz,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    observer: Observer,
}

impl Day {
    fn instant(&self, utc: DateTime<Utc>) -> LocalInstant {
        LocalInstant {
            utc,
            local: utc
                .with_timezone(&self.tz)
                .to_rfc3339_opts(SecondsFormat::Secs, false),
        }
    }

    /// `(rises, sets, status)`.
    fn split(
        &self,
        found: &HorizonCrossings,
    ) -> (Vec<LocalInstant>, Vec<LocalInstant>, HorizonStatus) {
        let pick = |rising: bool| {
            found
                .crossings
                .iter()
                .filter(|c| c.rising == rising)
                .map(|c| self.instant(c.at))
                .collect()
        };
        let status = if !found.crossings.is_empty() {
            HorizonStatus::Crosses
        } else if found.above_at_start {
            HorizonStatus::AlwaysAbove
        } else {
            HorizonStatus::AlwaysBelow
        };
        (pick(true), pick(false), status)
    }

    fn luminary(&self, body: RiseBody, disc: DiscReference) -> Result<LuminaryDay, ServiceError> {
        let engine = AstroEngine::new();
        let crossings = engine
            .find_horizon_crossings(body, disc, self.observer, self.start, self.end)
            .map_err(invalid)?;
        let transits = engine
            .find_culminations(body, self.observer, self.start, self.end)
            .map_err(invalid)?
            .into_iter()
            .map(|c| MeridianTransit {
                time: self.instant(c.at),
                altitude_deg: c.altitude_deg,
            })
            .collect();
        let (rises, sets, status) = self.split(&crossings);
        Ok(LuminaryDay {
            rises,
            sets,
            transits,
            status,
        })
    }

    fn twilight(&self, kind: TwilightKind) -> Result<TwilightDay, ServiceError> {
        let crossings = AstroEngine::new()
            .find_twilight_crossings(kind, self.observer, self.start, self.end)
            .map_err(invalid)?;
        let (dawns, dusks, status) = self.split(&crossings);
        Ok(TwilightDay {
            dawns,
            dusks,
            status,
        })
    }
}

pub fn analyze(input: SunMoonInput) -> Result<SunMoonOutput, ServiceError> {
    let tz = parse_timezone(&input.timezone)?;
    let (start, end) = local_day(tz, input.date)?;
    let day = Day {
        tz,
        start,
        end,
        observer: Observer::new(input.lat, input.lon)
            .with_height_above_horizon(input.horizon_height_m),
    };
    let disc = match input.disc {
        DiscReferenceDto::UpperLimb => DiscReference::UpperLimb,
        DiscReferenceDto::Centre => DiscReference::Centre,
    };

    let sun = day.luminary(RiseBody::Sun, disc)?;
    let moon = day.luminary(RiseBody::Moon, disc)?;
    let civil_twilight = day.twilight(TwilightKind::Civil)?;
    let nautical_twilight = day.twilight(TwilightKind::Nautical)?;
    let astronomical_twilight = day.twilight(TwilightKind::Astronomical)?;
    let window_start = day.instant(start);
    let window_end = day.instant(end);

    Ok(SunMoonOutput {
        date: input.date,
        timezone: input.timezone,
        lat: input.lat,
        lon: input.lon,
        horizon_height_m: input.horizon_height_m,
        disc: input.disc,
        window_start,
        window_end,
        sun,
        moon,
        civil_twilight,
        nautical_twilight,
        astronomical_twilight,
    })
}
