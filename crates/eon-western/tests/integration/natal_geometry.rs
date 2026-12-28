//! `calculate_natal_geometry` against the full `calculate_western` chart.

use chrono::{DateTime, Duration, TimeZone, Utc};
use eon_western::{
    calculate_natal_geometry, calculate_western, natal_body_name, NATAL_BODY_IDS, SOUTH_NODE_ID,
};

/// Deterministic spread of births: modern, historic, BCE, high latitudes,
/// every house system the full chart special-cases.
fn births() -> Vec<(DateTime<Utc>, f64, f64, char)> {
    let mut state = 0x5EED_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let base = Utc.with_ymd_and_hms(2000, 1, 1, 0, 0, 0).unwrap();
    (0..150)
        .map(|i| {
            let years = if i % 5 == 0 {
                -5000.0 + 8900.0 * next()
            } else {
                -100.0 + 200.0 * next()
            };
            let t = base + Duration::seconds((years * 365.2425 * 86400.0) as i64);
            let lat = if i % 7 == 0 {
                60.0 + 29.0 * next()
            } else {
                -60.0 + 120.0 * next()
            };
            let lon = -180.0 + 360.0 * next();
            (t, lat, lon, ['P', 'K', 'W', 'E', 'O'][i % 5])
        })
        .collect()
}

#[test]
fn geometry_matches_the_full_chart() {
    for (t, lat, lon, hs) in births() {
        let full = calculate_western(t, lat, lon, hs).unwrap();
        let geo = calculate_natal_geometry(t, lat, lon, hs, true).unwrap();
        let ctx = format!("{t} {lat} {lon} {hs}");

        assert_eq!(geo.bodies.len(), full.planets.len(), "{ctx}");
        for (b, p) in geo.bodies.iter().zip(&full.planets) {
            assert_eq!(b.id, p.id, "{ctx}");
            assert_eq!(natal_body_name(b.id), Some(p.name.as_str()), "{ctx}");
            assert_eq!(b.longitude.to_bits(), p.longitude.to_bits(), "{ctx}");
            assert_eq!(b.speed.unwrap().to_bits(), p.speed.to_bits(), "{ctx}");
            assert_eq!(usize::from(b.sign_index), p.sign_index, "{ctx}");
            assert_eq!(usize::from(b.house_number), p.house_number, "{ctx}");
        }
        for (cusp, h) in geo.cusps.iter().zip(&full.houses) {
            assert_eq!(cusp.to_bits(), h.cusp_longitude.to_bits(), "{ctx}");
        }
        assert_eq!(geo.ascendant.to_bits(), full.ascendant.to_bits(), "{ctx}");
        assert_eq!(geo.midheaven.to_bits(), full.midheaven.to_bits(), "{ctx}");
        assert_eq!(geo.is_day_birth, full.is_day_birth, "{ctx}");

        // Every requested id is either present or listed as unavailable.
        for id in NATAL_BODY_IDS {
            assert!(
                geo.body(id).is_some() != geo.unavailable.contains(&id),
                "{ctx}: id {id}"
            );
        }
        assert!(geo.body(SOUTH_NODE_ID).is_some(), "{ctx}");
    }
}

#[test]
fn positions_only_skips_speeds_but_not_geometry() {
    for (t, lat, lon, hs) in births() {
        let with = calculate_natal_geometry(t, lat, lon, hs, true).unwrap();
        let without = calculate_natal_geometry(t, lat, lon, hs, false).unwrap();
        let ctx = format!("{t} {lat} {lon} {hs}");
        assert_eq!(with.cusps, without.cusps, "{ctx}");
        assert_eq!(with.is_day_birth, without.is_day_birth, "{ctx}");
        for b in &without.bodies {
            assert_eq!(b.speed, None, "{ctx}");
            // Chiron's window edge may differ by the ±0.5 day speed sample;
            // these births are nowhere near 1950/2050 midnight.
            let w = with.body(b.id).expect(&ctx);
            assert_eq!(w.longitude.to_bits(), b.longitude.to_bits(), "{ctx}");
            assert_eq!(
                (w.sign_index, w.house_number),
                (b.sign_index, b.house_number),
                "{ctx}"
            );
        }
    }
}

#[test]
fn optional_bodies_are_reported_unavailable_outside_their_windows() {
    let ancient = Utc.with_ymd_and_hms(-1500, 6, 15, 12, 0, 0).unwrap();
    let geo = calculate_natal_geometry(ancient, 30.0, 31.0, 'P', false).unwrap();
    assert!(geo.unavailable.contains(&15), "Chiron");
    assert!(geo.body(0).is_some() && geo.body(8).is_some());
    // Pluto covers the whole planet window.
    assert!(geo.body(9).is_some(), "Pluto");

    let modern = Utc.with_ymd_and_hms(1990, 6, 15, 12, 0, 0).unwrap();
    let geo = calculate_natal_geometry(modern, 30.0, 31.0, 'P', false).unwrap();
    assert!(geo.body(9).is_some() && geo.body(15).is_some());
    // Ceres, Pallas, Juno and Vesta are never available.
    assert_eq!(geo.unavailable, vec![17, 18, 19, 20]);
}

#[test]
fn invalid_locations_are_errors() {
    let t = Utc.with_ymd_and_hms(1990, 6, 15, 12, 0, 0).unwrap();
    assert!(calculate_natal_geometry(t, 91.0, 0.0, 'P', false).is_err());
    assert!(calculate_natal_geometry(t, 0.0, f64::NAN, 'P', false).is_err());
    assert!(calculate_western(t, 91.0, 0.0, 'P').is_err());
}
