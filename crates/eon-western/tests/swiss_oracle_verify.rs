use chrono::{TimeZone, Utc};
use eon_western::calculate_western;

/// Assert `actual` is within `tolerance_arcsec` of `expected` (degrees).
fn approx(actual: f64, expected: f64, tolerance_arcsec: f64, label: &str) {
    let diff_arcsec = ((actual - expected + 180.0).rem_euclid(360.0) - 180.0).abs() * 3600.0;
    assert!(
        diff_arcsec <= tolerance_arcsec,
        "{label}: actual={actual:.12}, expected={expected:.12}, diff={diff_arcsec:.3}\" > {tolerance_arcsec}\""
    );
}

/// Assert a daily motion is within `tolerance_arcsec` per day of `expected`.
fn approx_speed(actual: f64, expected: f64, tolerance_arcsec: f64, label: &str) {
    let diff_arcsec = (actual - expected).abs() * 3600.0;
    assert!(
        diff_arcsec <= tolerance_arcsec,
        "{label}: actual={actual:.12}, expected={expected:.12}, diff={diff_arcsec:.3}\"/day > {tolerance_arcsec}\"/day"
    );
}

#[test]
fn tropical_positions_and_placidus_angles_match_swiss_ephemeris() {
    // Reference: Swiss Ephemeris 2.10.3.2 (Moshier), UT 1990-05-15 10:00:00,
    // geocentric tropical positions at 37.5665N, 126.9780E.
    //
    // The engine uses VSOP87 / ELP2000 (xalen-ephem), an independent theory,
    // so values agree to within model differences rather than bit-for-bit.
    // Tolerances are the maximum differences measured against Swiss Ephemeris
    // over 2,000 random instants in 1900-2099, rounded up.
    let time = Utc.with_ymd_and_hms(1990, 5, 15, 10, 0, 0).unwrap();
    let result = calculate_western(time, 37.5665, 126.9780, 'P').unwrap();

    // (name, longitude, speed, longitude tolerance ″, speed tolerance ″/day)
    for (name, expected_longitude, expected_speed, lon_tol, speed_tol) in [
        ("Sun", 54.31576531225126, 0.9642460691081437, 1.0, 0.1),
        ("Moon", 296.13312884567046, 12.335417934648275, 15.0, 35.0),
        ("Mercury", 38.02275135624734, -0.1265739875170262, 1.0, 8.0),
        ("Venus", 12.723269093229508, 1.1405030101364602, 1.0, 1.5),
        ("Mars", 348.27196014868935, 0.7427464005365598, 1.0, 0.2),
        ("Jupiter", 99.52593045558825, 0.1890889768004081, 2.5, 1.0),
        ("Saturn", 295.25084708158704, -0.01676909954981326, 2.0, 1.0),
        (
            "True Node",
            310.25474801529924,
            -0.02479813056294504,
            75.0,
            55.0,
        ),
        // Mean lunar apogee: the two theories define it differently (up to ~7′).
        (
            "Lilith",
            231.46957523669772,
            0.11204669788820393,
            440.0,
            3.0,
        ),
    ] {
        let planet = result.planets.iter().find(|p| p.name == name).unwrap();
        approx(planet.longitude, expected_longitude, lon_tol, name);
        approx_speed(
            planet.speed,
            expected_speed,
            speed_tol,
            &format!("{name} speed"),
        );
    }

    approx(result.ascendant, 228.43590655342115, 9.0, "ASC");
    approx(result.midheaven, 147.6641891810983, 2.5, "MC");
    approx(
        result.houses[0].cusp_longitude,
        228.43590655342115,
        9.0,
        "House 1",
    );
    approx(
        result.houses[3].cusp_longitude,
        327.6641891810983,
        9.0,
        "House 4",
    );
    approx(
        result.houses[9].cusp_longitude,
        147.6641891810983,
        9.0,
        "House 10",
    );
}

#[test]
fn chiron_matches_jpl_horizons() {
    // Reference: JPL Horizons, 2060 Chiron, apparent geocentric ecliptic
    // longitude of date (QUANTITIES=31), UT 1990-05-15 10:00:00.
    let time = Utc.with_ymd_and_hms(1990, 5, 15, 10, 0, 0).unwrap();
    let result = calculate_western(time, 37.5665, 126.9780, 'P').unwrap();
    let chiron = result.planets.iter().find(|p| p.name == "Chiron").unwrap();
    approx(chiron.longitude, 103.2057537, 120.0, "Chiron");
}
