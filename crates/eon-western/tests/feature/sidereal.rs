//! Fagan-Bradley, Lahiri, Raman and Krishnamurti charts. Expected values are
//! Swiss Ephemeris fixture values minus `SwissMeanAyanamsa + IAU 2000A
//! nutation`, and Skyfield searches.

use crate::{assert_event_time, n1, utc, wrap180, N1_LAT, N1_LON};
use eon_astro::{AstroEngine, Ayanamsa};
use eon_western::{
    calculate_planet_return, calculate_solar_return_in, calculate_western, calculate_western_in,
    search_transits, AspectPatternType, AspectType, ChartFrame, NatalTarget, ReturnKind,
    TransitQuery, WesternResult, Zodiac,
};

fn frame(house_system: char, ayanamsa: Ayanamsa) -> ChartFrame {
    ChartFrame {
        house_system,
        zodiac: Zodiac::Sidereal(ayanamsa),
    }
}

fn planet<'a>(chart: &'a WesternResult, name: &str) -> &'a eon_western::WesternPlanetData {
    chart.planets.iter().find(|p| p.name == name).unwrap()
}

#[test]
fn z1_to_z6_ayanamsa_sun_and_ascendant() {
    use Ayanamsa::*;
    for (time, lat, lon, ayanamsa, value, sun, asc) in [
        (
            "1905-01-15T06:30:00Z",
            64.1466,
            -21.9426,
            Lahiri,
            22.529579,
            271.941960,
            213.343641,
        ),
        (
            "2000-01-01T00:00:00Z",
            51.5074,
            -0.1278,
            Lahiri,
            23.853203,
            256.006012,
            163.083464,
        ),
        (
            "2010-08-08T08:08:00Z",
            35.6762,
            139.6503,
            Raman,
            22.563936,
            113.127759,
            267.359216,
        ),
        (
            "2024-04-15T12:00:00Z",
            37.5665,
            126.978,
            Lahiri,
            24.194977,
            1.813096,
            205.255191,
        ),
        (
            "2035-12-21T23:30:00Z",
            -54.8019,
            -68.303,
            FaganBradley,
            25.240341,
            244.674187,
            45.770494,
        ),
        (
            "2085-05-05T14:20:00Z",
            1.3521,
            103.8198,
            Krishnamurti,
            24.957010,
            20.854388,
            247.253183,
        ),
    ] {
        let chart = calculate_western_in(utc(time), lat, lon, frame('P', ayanamsa)).unwrap();
        let info = chart.sidereal.as_ref().expect("sidereal info");
        assert_eq!(info.ayanamsa, ayanamsa);
        assert!(
            (info.value_deg - value).abs() < 2.0 / 3600.0,
            "{time}: {}",
            info.value_deg
        );
        let s = planet(&chart, "Sun").longitude;
        assert!(wrap180(s - sun).abs() < 0.005, "{time}: Sun {s}");
        assert!(
            wrap180(chart.ascendant - asc).abs() < 0.005,
            "{time}: ASC {}",
            chart.ascendant
        );
    }
}

#[test]
fn z5_whole_sign_cusps_follow_the_sidereal_ascendant() {
    let chart = calculate_western_in(
        utc("2035-12-21T23:30:00Z"),
        -54.8019,
        -68.303,
        frame('W', Ayanamsa::FaganBradley),
    )
    .unwrap();
    assert_eq!(chart.houses[0].cusp_longitude, 30.0);
    assert_eq!(chart.houses[0].sign_index, 1);
}

#[test]
fn z7_fagan_bradley_at_j2000() {
    let value = AstroEngine::new()
        .try_get_ayanamsa_ut_for_mode(utc("2000-01-01T11:58:56Z"), 0)
        .unwrap();
    assert!((value - 24.736542).abs() < 2.0 / 3600.0, "{value}");
    assert_eq!(Ayanamsa::FaganBradley.mode_id(), 0);
    assert_eq!(Ayanamsa::Lahiri.mode_id(), 1);
    assert_eq!(Ayanamsa::Raman.mode_id(), 3);
    assert_eq!(Ayanamsa::Krishnamurti.mode_id(), 5);
}

#[test]
fn z8_natal_chart_n1() {
    let chart =
        calculate_western_in(n1(), N1_LAT, N1_LON, frame('W', Ayanamsa::FaganBradley)).unwrap();
    let houses = [
        ("Sun", 29.365124, 10, 10),
        ("Moon", 267.169079, 6, 6),
        ("Mercury", 13.463162, 10, 10),
        ("Venus", 347.710335, 9, 9),
        ("Mars", 323.399771, 8, 8),
        ("Jupiter", 74.849988, 12, 12),
        ("Saturn", 270.647547, 7, 6),
        ("Uranus", 254.585464, 6, 6),
        ("Neptune", 259.750176, 6, 6),
        ("Pluto", 201.570428, 4, 4),
    ];
    let tropical = calculate_western(n1(), N1_LAT, N1_LON, 'W').unwrap();
    for (name, longitude, house, tropical_house) in houses {
        let p = planet(&chart, name);
        assert!(wrap180(p.longitude - longitude).abs() < 0.005, "{name}");
        assert_eq!(p.sign_index, (longitude / 30.0) as usize, "{name}");
        assert_eq!(p.house_number, house, "{name}");
        assert_eq!(
            planet(&tropical, name).house_number,
            tropical_house,
            "{name}"
        );
    }
    assert!(wrap180(chart.ascendant - 100.412537).abs() < 0.005);
    assert!(wrap180(chart.midheaven - 359.161670).abs() < 0.005);
    assert_eq!(chart.houses[0].cusp_longitude, 90.0);
    assert_eq!(tropical.houses[0].cusp_longitude, 120.0);
    assert_eq!(chart.is_day_birth, tropical.is_day_birth);
}

#[test]
fn z9_solar_return_is_precession_corrected() {
    let r = calculate_solar_return_in(
        n1(),
        N1_LAT,
        N1_LON,
        2025,
        N1_LAT,
        N1_LON,
        frame('P', Ayanamsa::FaganBradley),
    )
    .unwrap();
    assert_event_time("Sun", r.exact_time, "2025-05-15T00:53:02Z", 0.96);
}

fn sidereal_return(planet: ReturnKind) -> eon_western::ReturnResult {
    calculate_planet_return(
        n1(),
        N1_LAT,
        N1_LON,
        planet,
        n1(),
        N1_LAT,
        N1_LON,
        frame('P', Ayanamsa::FaganBradley),
    )
    .unwrap()
}

fn check_series(name: &str, kind: ReturnKind, expected: [(&str, bool); 3]) {
    let r = sidereal_return(kind);
    assert_eq!(r.passes.len(), 3, "{:?}", r.passes);
    for (pass, (time, retrograde)) in r.passes.iter().zip(expected) {
        assert_event_time(name, pass.time, time, pass.speed);
        assert_eq!(pass.retrograde, retrograde, "{time}");
    }
}

#[test]
fn z10_saturn_return_has_three_passes() {
    check_series(
        "Saturn",
        ReturnKind::Saturn,
        [
            ("2020-02-06T10:21:50Z", false),
            ("2020-09-08T21:07:20Z", true),
            ("2020-10-19T09:09:10Z", false),
        ],
    );
}

#[test]
fn z11_jupiter_return() {
    check_series(
        "Jupiter",
        ReturnKind::Jupiter,
        [
            ("2001-08-29T23:44:08Z", false),
            ("2002-01-08T19:50:59Z", true),
            ("2002-04-22T07:58:38Z", false),
        ],
    );
}

#[test]
fn a_sidereal_transit_search_uses_sidereal_longitudes() {
    // The sidereal solar return found as a transit of the Sun to its own place.
    let result = search_transits(
        &[NatalTarget {
            name: "Sun".to_string(),
            longitude: 29.365124,
        }],
        &TransitQuery {
            start: utc("2025-01-01T00:00:00Z"),
            end: utc("2026-01-01T00:00:00Z"),
            bodies: vec![0],
            aspects: vec![AspectType::Conjunction],
            zodiac: Zodiac::Sidereal(Ayanamsa::FaganBradley),
        },
    )
    .unwrap();
    assert_eq!(result.hits.len(), 1);
    // 29.365124 is given to 0.005 degrees, about 8 minutes of the Sun.
    let off = result.hits[0].time - utc("2025-05-15T00:53:02Z");
    assert!(off.num_minutes().abs() <= 8, "{:?}", result.hits[0]);
    assert!(wrap180(result.hits[0].transit_longitude - 29.365124).abs() < 2e-4);
}

#[test]
fn aspects_and_non_stellium_patterns_are_bit_identical_between_zodiacs() {
    for time in ["1999-08-11T11:03:00Z", "2026-08-12T12:00:00Z"] {
        let tropical = calculate_western(utc(time), N1_LAT, N1_LON, 'P').unwrap();
        let sidereal =
            calculate_western_in(utc(time), N1_LAT, N1_LON, frame('P', Ayanamsa::Lahiri)).unwrap();
        assert_eq!(tropical.aspects, sidereal.aspects);
        let others = |c: &WesternResult| {
            c.aspect_patterns
                .iter()
                .filter(|p| p.pattern_type != AspectPatternType::Stellium)
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(others(&tropical), others(&sidereal));
    }
}

#[test]
fn the_tropical_frame_is_the_unchanged_tropical_chart() {
    let tropical = calculate_western(n1(), N1_LAT, N1_LON, 'P').unwrap();
    let framed = calculate_western_in(
        n1(),
        N1_LAT,
        N1_LON,
        ChartFrame {
            house_system: 'P',
            zodiac: Zodiac::Tropical,
        },
    )
    .unwrap();
    assert_eq!(tropical, framed);
    assert!(tropical.sidereal.is_none());
}
