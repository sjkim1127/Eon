//! The measured calls and the canonical text each result is checksummed by.
//!
//! A workload call is split in two: [`Workload::compute`] is the timed part and
//! returns the engine's own output; [`Output::canonical`] runs afterwards,
//! untimed, and renders that output as two lines of text:
//!
//! * `discrete`: signs, houses, nakshatras, pillars, luck ages, aspect kinds…
//!   anything an application branches on;
//! * `float`: the same plus every longitude/speed/cusp rounded to 1e-6° and
//!   the instants derived from them (luck and dasha starts).
//!
//! It also keeps the raw values and a boundary margin, for fixture comparisons
//! that need tolerances rather than hashes.
//!
//! A 1e-6° rounding can still flip on another CPU when a value sits on the
//! rounding edge, so only the discrete checksum is meant for cross-platform
//! comparison; the float checksum is for same-machine before/after checks.

use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use eon_astro::AstroEngine;
use eon_core::Gender;
use eon_saju::{FourPillars, MajorLuckAnalysis, SajuInput};
use eon_vedic::chart::{VedicChart, VedicChartCalculator};
use eon_vedic::config::{AyanamsaSystem, VedicYearType};
use eon_vedic::dasha::{DashaPeriod, Vimshottari};
use eon_western::WesternResult;

use crate::corpus::Birth;

/// Swiss-Ephemeris body ids measured by the ephemeris workloads: the Sun,
/// Moon, eight planets, mean and true node, and Chiron.
pub const EPHEMERIS_BODIES: [i32; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 15];
const SEFLG_SPEED: i32 = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Workload {
    /// `FourPillars::calculate` followed by `major_luck`.
    Saju,
    /// Ecliptic longitude of the 13 bodies, no speed.
    EphemLongitude,
    /// Ecliptic longitude and daily speed of the 13 bodies.
    EphemFull,
    /// Full Western natal chart (`calculate_western`, Placidus).
    Western,
    /// Full Vedic chart (`VedicChartCalculator::calculate`).
    VedicChart,
    /// Sidereal Moon (Lahiri) plus a two-level Vimshottari timeline.
    VedicDasha,
}

impl Workload {
    pub const ALL: [Workload; 6] = [
        Workload::Saju,
        Workload::EphemLongitude,
        Workload::EphemFull,
        Workload::Western,
        Workload::VedicChart,
        Workload::VedicDasha,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Workload::Saju => "saju",
            Workload::EphemLongitude => "ephem_longitude",
            Workload::EphemFull => "ephem_full",
            Workload::Western => "western",
            Workload::VedicChart => "vedic_chart",
            Workload::VedicDasha => "vedic_dasha",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.name() == name)
    }

    /// The timed call.
    pub fn compute(self, ctx: &Context, birth: &Birth) -> Output {
        match self {
            Workload::Saju => {
                let gender = if birth.female {
                    Gender::Female
                } else {
                    Gender::Male
                };
                let input = SajuInput::new_solar_at(
                    birth.year,
                    birth.month,
                    birth.day,
                    birth.hour,
                    birth.minute,
                    birth.longitude,
                    birth.latitude,
                )
                .with_timezone_offset(birth.offset_minutes as f32 / 60.0)
                .with_birth_utc(birth.utc())
                .with_gender(gender);
                let result = FourPillars::calculate(&input).and_then(|pillars| {
                    let luck = pillars.major_luck(
                        gender,
                        birth.year,
                        birth.month,
                        birth.day,
                        birth.hour,
                        birth.minute,
                    )?;
                    Ok((pillars, luck))
                });
                Output::Saju(result.map_err(|e| e.to_string()))
            }
            Workload::EphemLongitude | Workload::EphemFull => {
                let flag = if self == Workload::EphemFull {
                    SEFLG_SPEED
                } else {
                    0
                };
                let utc = birth.utc();
                let mut out = [None; EPHEMERIS_BODIES.len()];
                for (slot, id) in out.iter_mut().zip(EPHEMERIS_BODIES) {
                    *slot = ctx.engine.get_planet_full(utc, id, flag).ok();
                }
                Output::Ephem(out, flag == SEFLG_SPEED)
            }
            Workload::Western => Output::Western(
                eon_western::calculate_western(birth.utc(), birth.latitude, birth.longitude, 'P')
                    .map_err(|e| e.to_string()),
            ),
            Workload::VedicChart => Output::Vedic(
                ctx.vedic
                    .calculate(birth.utc(), birth.latitude, birth.longitude)
                    .map_err(|e| e.to_string()),
            ),
            Workload::VedicDasha => {
                let utc = birth.utc();
                let result = ctx.engine.get_planet_position(utc, 1, 0).map(|tropical| {
                    let ayanamsa =
                        eon_vedic::ayanamsa::get_ayanamsa(&ctx.engine, utc, AyanamsaSystem::Lahiri);
                    let moon = (tropical - ayanamsa).rem_euclid(360.0);
                    (
                        moon,
                        Vimshottari::calculate(moon, utc, 2, VedicYearType::Gregorian),
                    )
                });
                Output::Dasha(result.map_err(|e| e.to_string()))
            }
        }
    }
}

/// Per-thread engine handles, built outside the timed region.
pub struct Context {
    pub engine: AstroEngine,
    pub vedic: VedicChartCalculator,
}

impl Context {
    pub fn new() -> Self {
        Self {
            engine: AstroEngine::new(),
            vedic: VedicChartCalculator::new(),
        }
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

pub enum Output {
    Saju(Result<(FourPillars, MajorLuckAnalysis), String>),
    /// `None` where the body is outside its ephemeris window (Chiron outside 1950–2050).
    Ephem([Option<(f64, f64)>; EPHEMERIS_BODIES.len()], bool),
    Western(Result<WesternResult, String>),
    Vedic(Result<VedicChart, String>),
    Dasha(Result<(f64, Vec<DashaPeriod>), String>),
}

/// Canonical form of one result.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Canonical {
    /// Discrete answers only (see the module docs).
    pub discrete: String,
    /// `discrete` plus floats rounded to 1e-6 (same-machine comparisons).
    pub float: String,
    /// The engine returned an error for this input.
    pub failed: bool,
    /// Raw angular outputs (degrees or degrees/day), in a fixed order.
    pub degrees: Vec<f64>,
    /// Instants derived from continuous quantities (luck start, dasha starts),
    /// as Unix seconds. Kept out of `discrete` because a last-bit change in a
    /// longitude can move them by a second.
    pub seconds: Vec<i64>,
    /// Smallest distance, in the value's own unit, from a value that decides a
    /// discrete answer to the edge where that answer flips (sign, nakshatra,
    /// pada/navamsa, house cusp, zero speed). `None` when not tracked (Saju).
    pub margin: Option<f64>,
}

/// Distance from `value` to the nearest multiple of `step`.
fn edge_distance(value: f64, step: f64) -> f64 {
    let r = value.rem_euclid(step);
    r.min(step - r)
}

/// Angular distance between two longitudes, in [0, 180].
fn arc(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

impl Canonical {
    fn deg(&mut self, value: f64) {
        // `{:.6}` of a tiny negative prints "-0.000000"; normalise it.
        let rounded = (value * 1e6).round() / 1e6;
        let rounded = if rounded == 0.0 { 0.0 } else { rounded };
        let _ = write!(self.float, "{rounded:.6},");
        self.degrees.push(value);
    }

    fn instant(&mut self, value: DateTime<Utc>) {
        let _ = write!(self.float, "{},", value.timestamp());
        self.seconds.push(value.timestamp());
    }

    fn edge(&mut self, distance: f64) {
        self.margin = Some(self.margin.map_or(distance, |m| m.min(distance)));
    }
}

impl Output {
    pub fn canonical(&self) -> Canonical {
        let mut c = Canonical::default();
        match self {
            Output::Saju(Err(e))
            | Output::Western(Err(e))
            | Output::Vedic(Err(e))
            | Output::Dasha(Err(e)) => {
                let _ = write!(c.discrete, "error:{e}");
                c.float.push_str(&c.discrete.clone());
                c.failed = true;
            }
            Output::Saju(Ok((p, luck))) => {
                let hour = p.hour.map_or_else(|| "-".to_string(), |h| h.hanja());
                let _ = write!(
                    c.discrete,
                    "{}{}{}{}|{:?}|{}y{}m{}d|",
                    p.year.hanja(),
                    p.month.hanja(),
                    p.day.hanja(),
                    hour,
                    luck.direction,
                    luck.start_age,
                    luck.start_months,
                    luck.start_days
                );
                for cycle in &luck.cycles {
                    let _ = write!(c.discrete, "{}@{},", cycle.ganzi.hanja(), cycle.start_age);
                }
                c.float.push_str(&c.discrete.clone());
                c.float.push('|');
                c.instant(luck.start_date);
            }
            Output::Ephem(bodies, with_speed) => {
                for (id, body) in EPHEMERIS_BODIES.iter().zip(bodies) {
                    let _ = write!(c.float, "{id}:");
                    match body {
                        Some((lon, speed)) => {
                            let sign = (lon.rem_euclid(360.0) / 30.0).floor() as u8;
                            let _ = write!(c.discrete, "{id}:{sign}");
                            c.deg(*lon);
                            c.edge(edge_distance(*lon, 30.0));
                            if *with_speed {
                                let retro = if *speed < 0.0 { "R" } else { "D" };
                                c.discrete.push_str(retro);
                                c.deg(*speed);
                                c.edge(speed.abs());
                            }
                            c.discrete.push(',');
                        }
                        None => {
                            let _ = write!(c.discrete, "{id}:-,");
                            c.float.push_str("-,");
                        }
                    }
                }
            }
            Output::Western(Ok(w)) => {
                let cusps: Vec<f64> = w.houses.iter().map(|h| h.cusp_longitude).collect();
                for p in &w.planets {
                    let _ = write!(
                        c.discrete,
                        "{}:{}/{}{},",
                        p.id,
                        p.sign_index,
                        p.house_number,
                        if p.is_retrograde { "R" } else { "" }
                    );
                    let _ = write!(c.float, "{}:", p.id);
                    c.deg(p.longitude);
                    c.deg(p.speed);
                    c.edge(edge_distance(p.longitude, 30.0));
                    if let Some(nearest) =
                        cusps.iter().map(|&k| arc(p.longitude, k)).reduce(f64::min)
                    {
                        c.edge(nearest);
                    }
                    // The South Node's retrograde flag is fixed, not a speed test.
                    if p.id >= 0 {
                        c.edge(p.speed.abs());
                    }
                }
                c.discrete.push('|');
                c.float.push('|');
                for h in &w.houses {
                    let _ = write!(c.discrete, "{},", h.sign_index);
                    c.deg(h.cusp_longitude);
                    c.edge(edge_distance(h.cusp_longitude, 30.0));
                }
                c.discrete.push('|');
                for a in &w.aspects {
                    let _ = write!(
                        c.discrete,
                        "{}-{}:{:?},",
                        a.body_a_name, a.body_b_name, a.aspect_type
                    );
                }
                let _ = write!(c.discrete, "|day:{}", w.is_day_birth);
                c.float.push('|');
                c.deg(w.ascendant);
                c.deg(w.midheaven);
                c.float.push('|');
                c.float.push_str(&c.discrete.clone());
            }
            Output::Vedic(Ok(chart)) => {
                let _ = write!(c.discrete, "asc:{}|", chart.ascendant.rasi);
                c.deg(chart.ascendant.sidereal_deg);
                c.edge(edge_distance(chart.ascendant.sidereal_deg, 30.0));
                c.deg(chart.ayanamsa);
                for p in &chart.planets {
                    let _ = write!(
                        c.discrete,
                        "{:?}:{}/{}/{}/{}/D9={}{},",
                        p.planet,
                        p.rasi,
                        p.nakshatra,
                        p.pada,
                        p.house_index,
                        p.navamsa_rasi,
                        if p.is_retrograde { "R" } else { "" }
                    );
                    c.deg(p.sidereal_deg);
                    c.deg(p.speed);
                    // Pada and navamsa edges (3°20') include the sign and
                    // nakshatra edges.
                    c.edge(edge_distance(p.sidereal_deg, 10.0 / 3.0));
                    c.edge(p.speed.abs());
                }
                c.float.push('|');
                c.float.push_str(&c.discrete.clone());
            }
            Output::Dasha(Ok((moon, periods))) => {
                // Lords of every period and sub-period; start instants of the
                // major periods (sub-period starts follow from them arithmetically).
                for period in periods {
                    let _ = write!(c.discrete, "{:?}[", period.planet);
                    for sub in &period.sub_periods {
                        let _ = write!(c.discrete, "{:?},", sub.planet);
                    }
                    c.discrete.push_str("]|");
                }
                c.deg(*moon);
                c.edge(edge_distance(*moon, 40.0 / 3.0));
                for period in periods {
                    c.instant(period.start_date);
                }
                c.float.push('|');
                c.float.push_str(&c.discrete.clone());
            }
        }
        c
    }
}
