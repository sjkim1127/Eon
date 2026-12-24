use crate::{assert_event_time, n1, utc, wrap180, N1_LAT, N1_LON};
use chrono::{DateTime, Utc};
use eon_astro::AstroEngine;
use eon_western::{
    calculate_planet_return, ChartFrame, ReturnKind, ReturnResult, WesternError, Zodiac,
};

fn planet_return(
    birth: DateTime<Utc>,
    planet: ReturnKind,
    after: DateTime<Utc>,
) -> Result<ReturnResult, WesternError> {
    calculate_planet_return(
        birth,
        N1_LAT,
        N1_LON,
        planet,
        after,
        N1_LAT,
        N1_LON,
        ChartFrame {
            house_system: 'P',
            zodiac: Zodiac::Tropical,
        },
    )
}

fn check(result: &ReturnResult, name: &str, id: i32, time: &str, pass: u8, passes: usize) {
    assert_eq!(result.pass, Some(pass), "{name}: {:?}", result.passes);
    assert_eq!(result.passes.len(), passes, "{name}: {:?}", result.passes);
    let selected = &result.passes[usize::from(pass) - 1];
    assert_eq!(selected.time, result.exact_time);
    assert_event_time(name, result.exact_time, time, selected.speed);
    let natal = result
        .natal_chart
        .planets
        .iter()
        .find(|p| p.name == name)
        .unwrap()
        .longitude;
    let (back, _) = AstroEngine::new()
        .get_planet_full(result.exact_time, id, 256)
        .unwrap();
    assert!(
        wrap180(back - natal).abs() < 2e-4,
        "{name}: {back} vs {natal}"
    );
}

fn check_passes(result: &ReturnResult, name: &str, times: &[(&str, bool)]) {
    for (pass, (time, retrograde)) in result.passes.iter().zip(times) {
        assert_event_time(name, pass.time, time, pass.speed);
        assert_eq!(pass.retrograde, *retrograde, "{name} {time}");
    }
}

#[test]
fn p1_mercury_skips_the_natal_series() {
    let r = planet_return(n1(), ReturnKind::Mercury, n1()).unwrap();
    check(&r, "Mercury", 2, "1991-05-23T03:10:03Z", 1, 1);
}

#[test]
fn p2_p3_venus_series_and_a_date_inside_it() {
    let series = [
        ("1993-02-18T05:09:52Z", false),
        ("1993-03-31T18:13:52Z", true),
        ("1993-05-15T15:17:57Z", false),
    ];
    let r = planet_return(n1(), ReturnKind::Venus, utc("1993-01-01T00:00:00Z")).unwrap();
    check(&r, "Venus", 3, series[0].0, 1, 3);
    check_passes(&r, "Venus", &series);
    let r = planet_return(n1(), ReturnKind::Venus, utc("1993-04-01T00:00:00Z")).unwrap();
    check(&r, "Venus", 3, series[2].0, 3, 3);
}

#[test]
fn p4_mars() {
    let r = planet_return(n1(), ReturnKind::Mars, n1()).unwrap();
    check(&r, "Mars", 4, "1992-04-20T08:05:23Z", 1, 1);
}

#[test]
fn p5_p6_jupiter() {
    let r = planet_return(n1(), ReturnKind::Jupiter, n1()).unwrap();
    check(&r, "Jupiter", 5, "2001-08-29T02:33:26Z", 1, 3);
    let r = planet_return(n1(), ReturnKind::Jupiter, utc("2002-01-01T00:00:00Z")).unwrap();
    check(&r, "Jupiter", 5, "2002-01-10T00:02:02Z", 2, 3);
}

#[test]
fn p7_saturn() {
    let r = planet_return(n1(), ReturnKind::Saturn, n1()).unwrap();
    check(&r, "Saturn", 6, "2020-02-02T20:28:12Z", 1, 1);
}

#[test]
fn p8_chiron() {
    let r = planet_return(n1(), ReturnKind::Chiron, n1()).unwrap();
    check(&r, "Chiron", 15, "2040-06-20T23:27:00Z", 1, 1);
}

#[test]
fn p9_chiron_with_three_passes() {
    let birth = utc("1970-01-01T00:00:00Z");
    let r = planet_return(birth, ReturnKind::Chiron, birth).unwrap();
    check(&r, "Chiron", 15, "2019-04-03T04:56:00Z", 1, 3);
    check_passes(
        &r,
        "Chiron",
        &[
            ("2019-04-03T04:56:00Z", false),
            ("2019-10-23T08:58:00Z", true),
            ("2020-01-31T22:48:00Z", false),
        ],
    );
}

#[test]
fn chiron_outside_its_ephemeris_is_an_error() {
    let early = utc("1940-01-01T00:00:00Z");
    assert!(matches!(
        planet_return(early, ReturnKind::Chiron, early),
        Err(WesternError::InvalidInput(_))
    ));
    let error = planet_return(n1(), ReturnKind::Chiron, utc("2045-01-01T00:00:00Z"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("before 2050"), "{error}");
}

#[test]
fn the_luminaries_are_not_planet_returns() {
    for kind in [ReturnKind::Solar, ReturnKind::Lunar] {
        assert!(matches!(
            planet_return(n1(), kind, n1()),
            Err(WesternError::InvalidInput(_))
        ));
    }
}
