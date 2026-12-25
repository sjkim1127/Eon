//! Astrocartography (ACG) angular lines, paran crossings, and relocation proximity lookup.
//!
//! Uses exact equatorial coordinates `(RA, Dec)` from [`eon_astro::AstroEngine`] and Meeus
//! Greenwich Mean Sidereal Time (Ch. 12, eq. 12.4):
//! - `MC` meridian: `lon = wrap180(RA - GMST)`
//! - `IC` meridian: `lon = wrap180(RA - GMST + 180°)`
//! - `ASC` rising curve: `cos(H) = -tan(lat) * tan(dec)`, `H_asc = -acos(...)`, `lon = wrap180(RA + H_asc - GMST)`
//! - `DSC` setting curve: `H_dsc = +acos(...)`, `lon = wrap180(RA + H_dsc - GMST)`

use crate::WesternError;
use chrono::{DateTime, Datelike, Timelike, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};

/// The four angular ACG line types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AcgLineKind {
    MC,
    IC,
    ASC,
    DSC,
}

/// One geographic coordinate point `(lat, lon)` in degrees (east positive, `[-180, 180)`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    pub latitude: f64,
    pub longitude: f64,
}

/// Full ACG lines (meridians + horizon curves) for one celestial body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcgBodyLines {
    pub id: i32,
    pub name: String,
    pub ra_deg: f64,
    pub dec_deg: f64,
    /// Constant geographic east longitude of the MC (upper culmination) meridian.
    pub mc_longitude: f64,
    /// Constant geographic east longitude of the IC (lower culmination) meridian.
    pub ic_longitude: f64,
    /// Horizon rising curve points `(lat, lon)` across sampled latitudes where the body rises.
    pub asc_curve: Vec<GeoPoint>,
    /// Horizon setting curve points `(lat, lon)` across sampled latitudes where the body sets.
    pub dsc_curve: Vec<GeoPoint>,
}

/// A paran latitude where two bodies simultaneously sit on angles (cross in geographic longitude).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcgParan {
    pub latitude: f64,
    pub longitude: f64,
    pub body_a: String,
    pub line_a: AcgLineKind,
    pub body_b: String,
    pub line_b: AcgLineKind,
    /// Longitude between the two lines at `latitude`: 0 where they cross, up to the requested orb
    /// where they only come close.
    pub separation_deg: f64,
}

/// Distance from a queried location to one body's ACG line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcgProximity {
    pub body: String,
    pub line: AcgLineKind,
    /// Longitudinal separation in degrees `[0, 180]` at the queried latitude.
    pub distance_deg: f64,
    /// Approximate east-west surface distance in km at the queried latitude.
    pub distance_km: f64,
}

/// Complete Astrocartography map at a UTC instant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcgMap {
    pub datetime_utc: DateTime<Utc>,
    pub gmst_deg: f64,
    pub bodies: Vec<AcgBodyLines>,
}

const ACG_BODIES: [(i32, &str); 12] = [
    (0, "Sun"),
    (1, "Moon"),
    (2, "Mercury"),
    (3, "Venus"),
    (4, "Mars"),
    (5, "Jupiter"),
    (6, "Saturn"),
    (7, "Uranus"),
    (8, "Neptune"),
    (9, "Pluto"),
    (11, "True Node"),
    (15, "Chiron"),
];

fn wrap180(deg: f64) -> f64 {
    let w = (deg + 180.0).rem_euclid(360.0) - 180.0;
    if w >= 180.0 {
        w - 360.0
    } else {
        w
    }
}

fn abs_lon_diff(a: f64, b: f64) -> f64 {
    wrap180(a - b).abs()
}

/// Computes Julian Day (UTC) from a chrono UTC datetime.
fn julian_day_utc(dt: DateTime<Utc>) -> f64 {
    let mut y = dt.year() as i64;
    let mut m = dt.month() as i64;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let d = dt.day() as f64;
    let hour_frac = (dt.hour() as f64
        + dt.minute() as f64 / 60.0
        + (dt.second() as f64 + dt.nanosecond() as f64 * 1e-9) / 3600.0)
        / 24.0;
    let a = y.div_euclid(100) as f64;
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor()
        + (30.6001 * (m as f64 + 1.0)).floor()
        + d
        + hour_frac
        + b
        - 1524.5
}

/// Greenwich Mean Sidereal Time in degrees `[0, 360)` (Meeus Ch. 12, eq. 12.4).
pub fn gmst_degrees(dt: DateTime<Utc>) -> f64 {
    let jd = julian_day_utc(dt);
    let t = (jd - 2_451_545.0) / 36_525.0;
    let theta = 280.460_618_37 + 360.985_647_366_29 * (jd - 2_451_545.0) + 0.000_387_933 * t * t
        - (t * t * t) / 38_710_000.0;
    theta.rem_euclid(360.0)
}

/// Solves horizon rising (`ASC`) and setting (`DSC`) east longitudes at `latitude_deg`
/// for a body at `(ra_deg, dec_deg)` when Greenwich sidereal time is `gmst_deg`.
/// Returns `None` if the body is circumpolar or never rises at that latitude.
pub fn horizon_longitudes(
    ra_deg: f64,
    dec_deg: f64,
    gmst_deg: f64,
    latitude_deg: f64,
) -> Option<(f64, f64)> {
    let cos_h = -latitude_deg.to_radians().tan() * dec_deg.to_radians().tan();
    if !(-1.0..=1.0).contains(&cos_h) {
        return None;
    }
    let h_deg = cos_h.acos().to_degrees();
    // Rising = eastern sky (H < 0); Setting = western sky (H > 0).
    let asc_lon = wrap180(ra_deg - h_deg - gmst_deg);
    let dsc_lon = wrap180(ra_deg + h_deg - gmst_deg);
    Some((asc_lon, dsc_lon))
}

/// Builds the full Astrocartography map for `datetime_utc`, sampling latitudes across
/// `[-max_lat, +max_lat]` with spacing `lat_step_deg`.
pub fn calculate_acg_map(
    engine: &AstroEngine,
    datetime_utc: DateTime<Utc>,
    max_lat_deg: f64,
    lat_step_deg: f64,
) -> Result<AcgMap, WesternError> {
    if !max_lat_deg.is_finite() || !(0.0..89.5).contains(&max_lat_deg) {
        return Err(WesternError::InvalidInput(format!(
            "max_lat_deg must be in [0, 89.5), got {max_lat_deg}"
        )));
    }
    if !lat_step_deg.is_finite() || lat_step_deg <= 0.0 {
        return Err(WesternError::InvalidInput(format!(
            "lat_step_deg must be positive, got {lat_step_deg}"
        )));
    }

    let gmst = gmst_degrees(datetime_utc);
    let mut lats = Vec::new();
    let mut lat = -max_lat_deg;
    while lat <= max_lat_deg + 1e-9 {
        lats.push(lat.clamp(-max_lat_deg, max_lat_deg));
        lat += lat_step_deg;
    }

    let mut bodies = Vec::with_capacity(ACG_BODIES.len());
    for &(id, name) in &ACG_BODIES {
        let Ok((ra_deg, dec_deg)) = engine.get_planet_equatorial(datetime_utc, id) else {
            continue;
        };
        let mc_longitude = wrap180(ra_deg - gmst);
        let ic_longitude = wrap180(ra_deg - gmst + 180.0);
        let mut asc_curve = Vec::with_capacity(lats.len());
        let mut dsc_curve = Vec::with_capacity(lats.len());
        for &phi in &lats {
            if let Some((asc_lon, dsc_lon)) = horizon_longitudes(ra_deg, dec_deg, gmst, phi) {
                asc_curve.push(GeoPoint {
                    latitude: phi,
                    longitude: asc_lon,
                });
                dsc_curve.push(GeoPoint {
                    latitude: phi,
                    longitude: dsc_lon,
                });
            }
        }
        bodies.push(AcgBodyLines {
            id,
            name: name.to_string(),
            ra_deg,
            dec_deg,
            mc_longitude,
            ic_longitude,
            asc_curve,
            dsc_curve,
        });
    }

    Ok(AcgMap {
        datetime_utc,
        gmst_deg: gmst,
        bodies,
    })
}

fn line_longitude_at(
    body: &AcgBodyLines,
    line: AcgLineKind,
    gmst_deg: f64,
    lat: f64,
) -> Option<f64> {
    match line {
        AcgLineKind::MC => Some(body.mc_longitude),
        AcgLineKind::IC => Some(body.ic_longitude),
        AcgLineKind::ASC => {
            horizon_longitudes(body.ra_deg, body.dec_deg, gmst_deg, lat).map(|x| x.0)
        }
        AcgLineKind::DSC => {
            horizon_longitudes(body.ra_deg, body.dec_deg, gmst_deg, lat).map(|x| x.1)
        }
    }
}

/// Finds all ACG lines closest to `(latitude, longitude)`, sorted nearest first.
pub fn nearest_acg_lines(
    map: &AcgMap,
    latitude: f64,
    longitude: f64,
    max_distance_deg: f64,
) -> Vec<AcgProximity> {
    const KM_PER_DEG_EQ: f64 = 111.319_49;
    let cos_lat = latitude.to_radians().cos().abs();
    let mut hits = Vec::new();
    for body in &map.bodies {
        for line in [
            AcgLineKind::MC,
            AcgLineKind::IC,
            AcgLineKind::ASC,
            AcgLineKind::DSC,
        ] {
            if let Some(line_lon) = line_longitude_at(body, line, map.gmst_deg, latitude) {
                let d_deg = abs_lon_diff(longitude, line_lon);
                if d_deg <= max_distance_deg {
                    hits.push(AcgProximity {
                        body: body.name.clone(),
                        line,
                        distance_deg: d_deg,
                        distance_km: d_deg * KM_PER_DEG_EQ * cos_lat,
                    });
                }
            }
        }
    }
    hits.sort_by(|a, b| a.distance_deg.total_cmp(&b.distance_deg));
    hits
}

/// Latitudes sampled for one pair of lines: 1° steps from `-max_lat_deg`, `max_lat_deg` itself and,
/// for each horizon line, the latitudes where it ends (`90° - |dec|`, the circumpolar limit).
fn paran_latitudes(lines: [(&AcgBodyLines, AcgLineKind); 2], max_lat_deg: f64) -> Vec<f64> {
    // Just inside the limit, so rounding cannot push the hour angle out of its domain.
    const INSIDE: f64 = 1e-10;
    let mut lats: Vec<f64> = (0u32..)
        .map(|i| -max_lat_deg + f64::from(i))
        .take_while(|&lat| lat < max_lat_deg)
        .collect();
    lats.push(max_lat_deg);
    for (body, line) in lines {
        if matches!(line, AcgLineKind::ASC | AcgLineKind::DSC) {
            let limit = 90.0 - body.dec_deg.abs() - INSIDE;
            if limit < max_lat_deg {
                lats.extend([-limit, limit]);
            }
        }
    }
    lats.sort_by(f64::total_cmp);
    lats.dedup();
    lats
}

/// Latitude in `[lo, hi]` where the continuous `diff`, of opposite signs at both ends, is zero.
fn bisect_crossing(
    diff: &impl Fn(f64) -> Option<f64>,
    mut lo: f64,
    mut hi: f64,
    at_lo: f64,
) -> f64 {
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        match diff(mid) {
            Some(d) if (d < 0.0) == (at_lo < 0.0) => lo = mid,
            _ => hi = mid,
        }
    }
    0.5 * (lo + hi)
}

/// Smallest `|diff|` around the sampled minimum `best` within `[lo, hi]`, as `(latitude, |diff|)`.
fn closest_approach(
    diff: &impl Fn(f64) -> Option<f64>,
    mut lo: f64,
    mut hi: f64,
    best: (f64, f64),
) -> (f64, f64) {
    let gap = |lat: f64| diff(lat).map_or(f64::INFINITY, f64::abs);
    for _ in 0..80 {
        let third = (hi - lo) / 3.0;
        if gap(lo + third) < gap(hi - third) {
            hi -= third;
        } else {
            lo += third;
        }
    }
    let lat = 0.5 * (lo + hi);
    let found = gap(lat);
    if found < best.1 {
        (lat, found)
    } else {
        best
    }
}

/// `(latitude, separation)` of every crossing of two lines and of every approach within `orb_deg`
/// that does not cross, sampled at `lats`.
fn line_parans(diff: &impl Fn(f64) -> Option<f64>, lats: &[f64], orb_deg: f64) -> Vec<(f64, f64)> {
    let values: Vec<Option<f64>> = lats.iter().map(|&lat| diff(lat)).collect();
    // A sign change is a crossing unless it is the jump across the antimeridian.
    let crosses = |a: f64, b: f64| a * b < 0.0 && (a - b).abs() < 180.0;
    let mut found = Vec::new();
    for (i, value) in values.iter().enumerate() {
        let Some(d) = *value else { continue };
        let lat = lats[i];
        let prev = i.checked_sub(1).and_then(|k| Some((lats[k], values[k]?)));
        let next = values.get(i + 1).and_then(|v| Some((lats[i + 1], (*v)?)));
        if d == 0.0 {
            found.push((lat, 0.0));
            continue;
        }
        if let Some((next_lat, n)) = next {
            if crosses(d, n) {
                found.push((bisect_crossing(diff, lat, next_lat, d), 0.0));
            }
        }
        let neighbours = [prev, next];
        if neighbours
            .iter()
            .flatten()
            .any(|&(_, n)| n == 0.0 || crosses(d, n))
        {
            continue;
        }
        // Strictly below the previous sample, so a flat stretch is reported once.
        let lowest = prev.is_none_or(|(_, n)| d.abs() < n.abs() - 1e-9)
            && next.is_none_or(|(_, n)| d.abs() <= n.abs() + 1e-9);
        if lowest {
            let lo = prev.map_or(lat, |p| p.0);
            let hi = next.map_or(lat, |n| n.0);
            let (at, separation) = closest_approach(diff, lo, hi, (lat, d.abs()));
            if separation <= orb_deg {
                found.push((at, separation));
            }
        }
    }
    found
}

/// Finds paran latitudes in `[-max_lat, +max_lat]` where two different bodies' ACG lines cross, or
/// come within `orb_deg` of longitude of each other without crossing.
pub fn find_acg_parans(map: &AcgMap, max_lat_deg: f64, orb_deg: f64) -> Vec<AcgParan> {
    let mut parans = Vec::new();
    if !max_lat_deg.is_finite() || !(0.0..=90.0).contains(&max_lat_deg) {
        return parans;
    }
    let kinds = [
        AcgLineKind::MC,
        AcgLineKind::IC,
        AcgLineKind::ASC,
        AcgLineKind::DSC,
    ];

    for i in 0..map.bodies.len() {
        for j in (i + 1)..map.bodies.len() {
            let ba = &map.bodies[i];
            let bb = &map.bodies[j];
            for &ka in &kinds {
                for &kb in &kinds {
                    // MC/IC vs MC/IC are parallel meridians and do not cross at a specific latitude.
                    if matches!(ka, AcgLineKind::MC | AcgLineKind::IC)
                        && matches!(kb, AcgLineKind::MC | AcgLineKind::IC)
                    {
                        continue;
                    }
                    let diff = |lat: f64| {
                        let a = line_longitude_at(ba, ka, map.gmst_deg, lat)?;
                        let b = line_longitude_at(bb, kb, map.gmst_deg, lat)?;
                        Some(wrap180(a - b))
                    };
                    let lats = paran_latitudes([(ba, ka), (bb, kb)], max_lat_deg);
                    for (latitude, separation_deg) in line_parans(&diff, &lats, orb_deg) {
                        if let Some(longitude) = line_longitude_at(ba, ka, map.gmst_deg, latitude) {
                            parans.push(AcgParan {
                                latitude,
                                longitude,
                                body_a: ba.name.clone(),
                                line_a: ka,
                                body_b: bb.name.clone(),
                                line_b: kb,
                                separation_deg,
                            });
                        }
                    }
                }
            }
        }
    }
    parans
}
