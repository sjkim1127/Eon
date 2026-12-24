//! The panchanga of one civil day at a place: rise and set of the Sun and
//! Moon, the tithi, nakshatra, yoga and karana spans, the lunar month, the
//! samvatsara and the season.
//!
//! The *panchanga day* of a civil date is `[sunrise, next sunrise)`, where the
//! sunrise is the first one at or after local midnight of that date. All spans
//! are half open and in UTC. Positions are apparent geocentric longitudes of
//! the true equinox of date; sidereal longitudes subtract the ayanamsa.
//!
//! This is independent of [`crate::panchanga`], which gives the natal chart
//! its values at one instant.

use crate::calc::ayanamsa::try_get_ayanamsa;
use crate::calc::lunar_calendar::{self, LunarMonth, Samvatsara, AYANA_NAMES, RITU_NAMES};
use crate::core::config::AyanamsaSystem;
use crate::core::error::VedicError;
use crate::core::names::get_nakshatra_name;
use crate::panchanga::PanchangaEngine;
use chrono::{DateTime, Datelike, NaiveDate, TimeDelta, Utc, Weekday};
use eon_astro::{AstroEngine, DiscReference, Observer, RiseBody};
use serde::{Deserialize, Serialize};

/// What "rising" means for the Sun (day boundaries) and the Moon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RiseConvention {
    /// Sun upper limb, Moon centre; reproduces published Indian panchangas.
    #[default]
    Panchanga,
    /// Sun and Moon upper limb, as in a civil almanac.
    Almanac,
    /// Sun and Moon centre without refraction.
    Hindu,
}

impl RiseConvention {
    pub(crate) fn sun(self) -> DiscReference {
        match self {
            Self::Panchanga | Self::Almanac => DiscReference::UpperLimb,
            Self::Hindu => DiscReference::Centre,
        }
    }

    fn moon(self) -> DiscReference {
        match self {
            Self::Almanac => DiscReference::UpperLimb,
            Self::Panchanga | Self::Hindu => DiscReference::Centre,
        }
    }
}

/// The day and place asked for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayQuery {
    /// Civil date at the place; it gives the weekday (vara).
    pub civil_date: NaiveDate,
    /// Local midnight of `civil_date`.
    pub day_start: DateTime<Utc>,
    /// Geodetic latitude, north positive.
    pub latitude: f64,
    /// Longitude, east positive.
    pub longitude: f64,
    pub ayanamsa: AyanamsaSystem,
    pub rise_convention: RiseConvention,
}

/// A half-open interval `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

/// One tithi, nakshatra, yoga or karana with its true start and end, which may
/// lie outside the day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    /// 1-based index.
    pub index: u8,
    pub name: String,
    pub span: Span,
}

/// The panchanga of one day.
///
/// A list of three tithis, nakshatras or yogas means the middle one is
/// *kshaya* (it begins and ends between two sunrises); one entry that also
/// contains `next_sunrise` is *vriddhi*.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPanchanga {
    pub date: NaiveDate,
    pub vara: String,
    pub previous_sunset: DateTime<Utc>,
    pub sunrise: DateTime<Utc>,
    pub sunset: DateTime<Utc>,
    pub next_sunrise: DateTime<Utc>,
    /// First moonrise of the panchanga day, if any.
    pub moonrise: Option<DateTime<Utc>>,
    /// First moonset of the panchanga day, if any.
    pub moonset: Option<DateTime<Utc>>,
    pub tithis: Vec<Element>,
    pub nakshatras: Vec<Element>,
    pub yogas: Vec<Element>,
    pub karanas: Vec<Element>,
    pub lunar_month: LunarMonth,
    pub samvatsara: Samvatsara,
    /// Season by the tropical Sun.
    pub ritu_solar: String,
    /// Season by the lunar month.
    pub ritu_lunar: String,
    /// Ayana by the tropical Sun.
    pub ayana_solar: String,
    /// Ayana by the sidereal Sun.
    pub ayana_sidereal: String,
}

/// The 27 nitya yogas, as printed by drikpanchang.
pub const YOGA_NAMES: [&str; 27] = [
    "Vishkambha",
    "Priti",
    "Ayushman",
    "Saubhagya",
    "Shobhana",
    "Atiganda",
    "Sukarma",
    "Dhriti",
    "Shula",
    "Ganda",
    "Vriddhi",
    "Dhruva",
    "Vyaghata",
    "Harshana",
    "Vajra",
    "Siddhi",
    "Vyatipata",
    "Variyana",
    "Parigha",
    "Shiva",
    "Siddha",
    "Sadhya",
    "Shubha",
    "Shukla",
    "Brahma",
    "Indra",
    "Vaidhriti",
];

pub const VARA_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

pub(crate) const NAKSHATRA_SPAN: f64 = 360.0 / 27.0;

/// 0 = Sunday .. 6 = Saturday.
pub(crate) fn vara_index(date: NaiveDate) -> usize {
    match date.weekday() {
        Weekday::Sun => 0,
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
    }
}

/// An angle that increases with time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Angle {
    /// Moon minus Sun.
    Elongation,
    /// Sidereal Moon.
    Moon,
    /// Sidereal Sun plus sidereal Moon.
    Sum,
    /// Sidereal Sun.
    Sun,
}

impl Angle {
    /// Mean daily motion, degrees.
    fn rate(self) -> f64 {
        match self {
            Self::Elongation => 12.19,
            Self::Moon => 13.18,
            Self::Sum => 14.17,
            Self::Sun => 0.9856,
        }
    }
}

pub(crate) fn wrap180(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

pub(crate) fn julian_day(time: DateTime<Utc>) -> f64 {
    time.timestamp_millis() as f64 / 86_400_000.0 + 2_440_587.5
}

/// `time` moved by `days`, or an error outside chrono's range.
pub(crate) fn add_days(time: DateTime<Utc>, days: f64) -> Result<DateTime<Utc>, VedicError> {
    let millis = days * 86_400_000.0;
    TimeDelta::try_milliseconds(millis.round() as i64)
        .filter(|_| millis.is_finite())
        .and_then(|delta| time.checked_add_signed(delta))
        .ok_or_else(|| VedicError::CalculationError(format!("time out of range near {time}")))
}

fn round_to_second(time: DateTime<Utc>) -> DateTime<Utc> {
    let shifted = time + TimeDelta::milliseconds(500);
    shifted - TimeDelta::nanoseconds(i64::from(shifted.timestamp_subsec_nanos()))
}

/// Longitudes of the Sun and Moon in one ayanamsa.
pub(crate) struct Sky {
    pub(crate) astro: AstroEngine,
    pub(crate) ayanamsa: AyanamsaSystem,
}

impl Sky {
    pub(crate) fn new(ayanamsa: AyanamsaSystem) -> Self {
        Self {
            astro: AstroEngine::new(),
            ayanamsa,
        }
    }

    /// Apparent tropical longitude of the Sun (0) or Moon (1).
    pub(crate) fn tropical(&self, time: DateTime<Utc>, body: i32) -> Result<f64, VedicError> {
        Ok(self.astro.get_planet_position(time, body, 0)?)
    }

    pub(crate) fn ayanamsa_at(&self, time: DateTime<Utc>) -> Result<f64, VedicError> {
        Ok(try_get_ayanamsa(&self.astro, time, self.ayanamsa)?)
    }

    pub(crate) fn angle(&self, angle: Angle, time: DateTime<Utc>) -> Result<f64, VedicError> {
        let value = match angle {
            Angle::Elongation => self.tropical(time, 1)? - self.tropical(time, 0)?,
            Angle::Moon => self.tropical(time, 1)? - self.ayanamsa_at(time)?,
            Angle::Sun => self.tropical(time, 0)? - self.ayanamsa_at(time)?,
            Angle::Sum => {
                self.tropical(time, 0)? + self.tropical(time, 1)? - 2.0 * self.ayanamsa_at(time)?
            }
        };
        Ok(value.rem_euclid(360.0))
    }

    /// The instant near `guess` at which `angle` reaches `target`, to the
    /// nearest second. Secant iteration, with bisection if it does not settle.
    pub(crate) fn crossing(
        &self,
        angle: Angle,
        target: f64,
        guess: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, VedicError> {
        const TOLERANCE_DAYS: f64 = 0.5 / 86_400.0;
        // Remaining angle at `days` after the guess; decreases through zero.
        let gap = |days: f64| -> Result<f64, VedicError> {
            Ok(wrap180(target - self.angle(angle, add_days(guess, days)?)?))
        };
        let (mut x0, mut g0) = (0.0, gap(0.0)?);
        let mut x1 = g0 / angle.rate();
        for _ in 0..20 {
            let g1 = gap(x1)?;
            let step = if g1 == g0 {
                g1 / angle.rate()
            } else {
                g1 * (x1 - x0) / (g0 - g1)
            };
            (x0, g0) = (x1, g1);
            x1 += step;
            if step.abs() < TOLERANCE_DAYS {
                return Ok(round_to_second(add_days(guess, x1)?));
            }
        }
        // Bracket around the guess in one-day steps, then bisect.
        for k in 0..40 {
            let offset = f64::from(k / 2 + 1) * if k % 2 == 0 { 1.0 } else { -1.0 };
            let (mut lo, mut hi) = (offset - 1.0, offset);
            if !(gap(lo)? >= 0.0 && gap(hi)? < 0.0) {
                continue;
            }
            while hi - lo > TOLERANCE_DAYS {
                let mid = 0.5 * (lo + hi);
                if gap(mid)? >= 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return Ok(round_to_second(add_days(guess, hi)?));
        }
        Err(VedicError::CalculationError(format!(
            "no instant near {guess} at which the angle reaches {target}"
        )))
    }

    /// The `span`-degree divisions of `angle` covering `[from, to)`, as
    /// 1-based indices with their true start and end.
    pub(crate) fn divisions(
        &self,
        angle: Angle,
        span: f64,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<(u8, Span)>, VedicError> {
        let count = (360.0 / span).round() as u32;
        let value = self.angle(angle, from)?;
        let mut k = ((value / span).floor() as u32).min(count - 1);
        let rate = angle.rate();
        let mut start = self.crossing(
            angle,
            f64::from(k) * span,
            add_days(from, -(value - f64::from(k) * span) / rate)?,
        )?;
        let mut end = self.crossing(
            angle,
            f64::from((k + 1) % count) * span,
            add_days(from, (f64::from(k + 1) * span - value) / rate)?,
        )?;
        let mut out = vec![(k as u8 + 1, Span { start, end })];
        while end < to {
            k = (k + 1) % count;
            start = end;
            end = self.crossing(
                angle,
                f64::from((k + 1) % count) * span,
                add_days(start, span / rate)?,
            )?;
            out.push((k as u8 + 1, Span { start, end }));
        }
        Ok(out)
    }
}

/// Sunset before, sunrise, sunset and next sunrise of the query's date.
fn sun_events(astro: &AstroEngine, query: &DayQuery) -> Result<[DateTime<Utc>; 4], VedicError> {
    let start = query.day_start;
    let found = astro.find_horizon_crossings(
        RiseBody::Sun,
        query.rise_convention.sun(),
        Observer::new(query.latitude, query.longitude),
        add_days(start, -1.5)?,
        add_days(start, 3.0)?,
    )?;
    let missing = |what: &str| {
        VedicError::CalculationError(format!(
            "no {what} for {} at latitude {} (polar day or night)",
            query.civil_date, query.latitude
        ))
    };
    let crossings = &found.crossings;
    let next_day = add_days(start, 1.0)?;
    let sunrise = crossings
        .iter()
        .find(|c| c.rising && c.at >= start && c.at < next_day)
        .ok_or_else(|| missing("sunrise"))?
        .at;
    let latest_next = add_days(sunrise, 1.5)?;
    let next_sunrise = crossings
        .iter()
        .find(|c| c.rising && c.at > sunrise && c.at < latest_next)
        .ok_or_else(|| missing("next sunrise"))?
        .at;
    let sunset = crossings
        .iter()
        .find(|c| !c.rising && c.at > sunrise && c.at < next_sunrise)
        .ok_or_else(|| missing("sunset"))?
        .at;
    let earliest_previous = add_days(sunrise, -1.5)?;
    let previous_sunset = crossings
        .iter()
        .rev()
        .find(|c| !c.rising && c.at < sunrise && c.at > earliest_previous)
        .ok_or_else(|| missing("previous sunset"))?
        .at;
    Ok([previous_sunset, sunrise, sunset, next_sunrise])
}

pub struct DayPanchangaEngine;

impl DayPanchangaEngine {
    /// The panchanga of `query`'s day.
    ///
    /// # Errors
    /// [`VedicError::CalculationError`] when the date has no sunrise or sunset
    /// (polar day or night), and [`VedicError::Astro`] for coordinates off the
    /// globe or a date outside the ephemeris.
    pub fn calculate(query: &DayQuery) -> Result<DayPanchanga, VedicError> {
        let sky = Sky::new(query.ayanamsa);
        let [previous_sunset, sunrise, sunset, next_sunrise] = sun_events(&sky.astro, query)?;

        let moon = sky.astro.find_horizon_crossings(
            RiseBody::Moon,
            query.rise_convention.moon(),
            Observer::new(query.latitude, query.longitude),
            sunrise,
            next_sunrise,
        )?;
        let first = |rising: bool| {
            moon.crossings
                .iter()
                .find(|c| c.rising == rising)
                .map(|c| c.at)
        };

        let elements = |angle: Angle, span: f64, name: &dyn Fn(u8) -> String| {
            Ok::<_, VedicError>(
                sky.divisions(angle, span, sunrise, next_sunrise)?
                    .into_iter()
                    .map(|(index, span)| Element {
                        index,
                        name: name(index),
                        span,
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let tithis = elements(Angle::Elongation, 12.0, &PanchangaEngine::get_tithi_name)?;
        let nakshatras = elements(Angle::Moon, NAKSHATRA_SPAN, &|i| {
            get_nakshatra_name(i).to_string()
        })?;
        let yogas = elements(Angle::Sum, NAKSHATRA_SPAN, &|i| {
            YOGA_NAMES[usize::from(i - 1)].to_string()
        })?;
        let karanas = elements(Angle::Elongation, 6.0, &|i| {
            PanchangaEngine::get_karana_name(u16::from(i))
        })?;

        let tithi = (sky.angle(Angle::Elongation, sunrise)? / 12.0).floor() as u8 + 1;
        let lunar_month = lunar_calendar::lunar_month(&sky, sunrise, tithi)?;
        let samvatsara = lunar_calendar::samvatsara(&sky, sunrise, &lunar_month)?;

        let sun_tropical = sky.tropical(sunrise, 0)?;
        let sun_sidereal = sky.angle(Angle::Sun, sunrise)?;
        let ayana = |longitude: f64| {
            let northward = !(90.0..270.0).contains(&longitude);
            AYANA_NAMES[usize::from(!northward)].to_string()
        };
        let ritu = |index: usize| RITU_NAMES[index.min(5)].to_string();

        Ok(DayPanchanga {
            date: query.civil_date,
            vara: VARA_NAMES[vara_index(query.civil_date)].to_string(),
            previous_sunset,
            sunrise,
            sunset,
            next_sunrise,
            moonrise: first(true),
            moonset: first(false),
            tithis,
            nakshatras,
            yogas,
            karanas,
            ritu_solar: ritu(((sun_tropical - 330.0).rem_euclid(360.0) / 60.0) as usize),
            ritu_lunar: ritu(usize::from((lunar_month.amanta.index - 1) / 2)),
            ayana_solar: ayana(sun_tropical),
            ayana_sidereal: ayana(sun_sidereal),
            lunar_month,
            samvatsara,
        })
    }
}
