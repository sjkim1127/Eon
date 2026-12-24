use crate::{assert_event_time, utc, wrap180};
use eon_astro::AstroEngine;
use eon_western::{
    search_transits, AspectType, NatalTarget, TransitHit, TransitQuery, TransitSearchResult,
    WesternError, Zodiac,
};

fn target(name: &str, longitude: f64) -> NatalTarget {
    NatalTarget {
        name: name.to_string(),
        longitude,
    }
}

fn query(body: i32, aspect: AspectType, from: &str, to: &str) -> TransitQuery {
    TransitQuery {
        start: utc(from),
        end: utc(to),
        bodies: vec![body],
        aspects: vec![aspect],
        zodiac: Zodiac::Tropical,
    }
}

fn day(date: &str) -> String {
    format!("{date}T00:00:00Z")
}

fn run(body: i32, aspect: AspectType, natal: f64, from: &str, to: &str) -> Vec<TransitHit> {
    let result = search_transits(
        &[target("Point", natal)],
        &query(body, aspect, &day(from), &day(to)),
    )
    .unwrap();
    assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    let engine = AstroEngine::new();
    for hit in &result.hits {
        let (longitude, _) = engine.get_planet_full(hit.time, body, 256).unwrap();
        let residual = [natal + aspect.angle(), natal - aspect.angle()]
            .iter()
            .map(|t| wrap180(longitude - t).abs())
            .fold(f64::INFINITY, f64::min);
        assert!(residual < 2e-4, "{}: residual {residual}", hit.time);
    }
    result.hits
}

/// (time, retrograde, speed, pass, passes); a speed of 0 is not checked.
type Expected<'a> = (&'a str, bool, f64, u8, u8);

fn check(what: &str, hits: &[TransitHit], expected: &[Expected<'_>]) {
    assert_eq!(hits.len(), expected.len(), "{what}: {hits:#?}");
    for (hit, (time, retrograde, speed, pass, passes)) in hits.iter().zip(expected) {
        assert_event_time(&hit.body, hit.time, time, hit.speed);
        assert_eq!(hit.retrograde, *retrograde, "{what} {time}");
        assert_eq!((hit.pass, hit.passes), (*pass, *passes), "{what} {time}");
        assert!(hit.series_complete, "{what} {time}");
        if *speed != 0.0 {
            assert!(
                (hit.speed - speed).abs() < 2e-3,
                "{what} {time}: speed {}",
                hit.speed
            );
        }
    }
}

#[test]
fn t1_jupiter_return_to_its_place_has_three_passes() {
    let hits = run(
        5,
        AspectType::Conjunction,
        99.459094,
        "2001-01-01",
        "2003-01-01",
    );
    check(
        "T1",
        &hits,
        &[
            ("2001-08-29T02:33:26Z", false, 0.1707, 1, 3),
            ("2002-01-10T00:02:02Z", true, -0.1314, 2, 3),
            ("2002-04-21T05:06:52Z", false, 0.1405, 3, 3),
        ],
    );
}

#[test]
fn t2_mars_over_the_ascendant() {
    let hits = run(
        4,
        AspectType::Conjunction,
        125.021643,
        "2024-06-01",
        "2025-12-01",
    );
    check(
        "T2",
        &hits,
        &[
            ("2024-11-23T12:58:54Z", false, 0.1656, 1, 3),
            ("2024-12-19T22:23:43Z", true, -0.1787, 2, 3),
            ("2025-04-29T17:57:50Z", false, 0.4546, 3, 3),
        ],
    );
}

#[test]
fn t3_saturn_square_sun() {
    let hits = run(6, AspectType::Square, 53.974230, "2021-01-01", "2024-01-01");
    check(
        "T3",
        &hits,
        &[
            ("2022-04-25T21:59:21Z", false, 0.0621, 1, 3),
            ("2022-07-15T19:37:43Z", true, -0.0585, 2, 3),
            ("2023-01-15T17:06:42Z", false, 0.1110, 3, 3),
        ],
    );
}

#[test]
fn t4_pluto_conjunct_saturn() {
    let hits = run(
        9,
        AspectType::Conjunction,
        295.256653,
        "2018-01-01",
        "2025-01-01",
    );
    check(
        "T4",
        &hits,
        &[
            ("2021-02-02T10:43:42Z", false, 0.0319, 1, 3),
            ("2021-07-30T16:44:31Z", true, -0.0234, 2, 3),
            ("2021-12-09T10:27:30Z", false, 0.0274, 3, 3),
        ],
    );
}

#[test]
fn t5_moon_over_the_sun() {
    let hits = run(
        1,
        AspectType::Conjunction,
        53.974230,
        "2025-01-01",
        "2025-03-01",
    );
    check(
        "T5",
        &hits,
        &[
            ("2025-01-09T14:52:51Z", false, 0.0, 1, 1),
            ("2025-02-05T20:22:03Z", false, 0.0, 1, 1),
        ],
    );
}

#[test]
fn t6_sun_over_the_sun() {
    let hits = run(
        0,
        AspectType::Conjunction,
        53.974230,
        "2025-01-01",
        "2026-01-01",
    );
    check("T6", &hits, &[("2025-05-14T12:47:39Z", false, 0.0, 1, 1)]);
}

#[test]
fn t7_saturn_never_opposes_venus_in_the_range() {
    let hits = run(
        6,
        AspectType::Opposition,
        12.319441,
        "2024-01-01",
        "2026-01-01",
    );
    check("T7", &hits, &[]);
}

#[test]
fn t8_pluto_five_passes() {
    let hits = run(
        9,
        AspectType::Conjunction,
        255.0,
        "2000-01-01",
        "2004-01-01",
    );
    check(
        "T8",
        &hits,
        &[
            ("2001-02-14T15:31:01Z", false, 0.0, 1, 5),
            ("2001-04-19T09:51:02Z", true, 0.0, 2, 5),
            ("2001-12-04T11:52:39Z", false, 0.0, 3, 5),
            ("2002-08-07T00:30:39Z", true, 0.0, 4, 5),
            ("2002-09-14T11:14:19Z", false, 0.0, 5, 5),
        ],
    );
}

#[test]
fn t9_neptune_five_passes_and_t10_keeps_the_numbers_in_a_sub_range() {
    let hits = run(8, AspectType::Conjunction, 2.0, "2024-01-01", "2029-01-01");
    check(
        "T9",
        &hits,
        &[
            ("2025-06-09T11:56:38Z", false, 0.0, 1, 5),
            ("2025-07-30T17:51:24Z", true, 0.0, 2, 5),
            ("2026-03-26T14:05:29Z", false, 0.0, 3, 5),
            ("2026-11-05T03:51:27Z", true, 0.0, 4, 5),
            ("2027-01-18T18:20:27Z", false, 0.0, 5, 5),
        ],
    );
    let hits = run(8, AspectType::Conjunction, 2.0, "2026-01-01", "2026-06-01");
    check("T10", &hits, &[("2026-03-26T14:05:29Z", false, 0.0, 3, 5)]);
}

#[test]
fn t11_neptune_conjunct_mars() {
    let hits = run(
        8,
        AspectType::Conjunction,
        348.008877,
        "2017-01-01",
        "2023-01-01",
    );
    check(
        "T11",
        &hits,
        &[
            ("2019-04-30T10:15:50Z", false, 0.0, 1, 3),
            ("2019-08-14T18:25:37Z", true, 0.0, 2, 3),
            ("2020-02-27T07:21:40Z", false, 0.0, 3, 3),
        ],
    );
}

fn search(body: i32, from: &str, to: &str) -> Result<TransitSearchResult, WesternError> {
    search_transits(
        &[target("Sun", 53.97423)],
        &query(body, AspectType::Conjunction, &day(from), &day(to)),
    )
}

#[test]
fn limits_are_invalid_input() {
    for result in [
        search(1, "2025-01-01", "2028-01-01"),
        search(4, "2025-01-01", "2025-01-01"),
        search(4, "2025-01-02", "2025-01-01"),
        search(4, "1900-01-01", "2001-01-02"),
        search(11, "2025-01-01", "2026-01-01"),
    ] {
        assert!(
            matches!(result, Err(WesternError::InvalidInput(_))),
            "{result:?}"
        );
    }
}

#[test]
fn a_body_without_coverage_is_skipped() {
    let result = search(15, "1800-01-01", "1801-01-01").unwrap();
    assert!(result.hits.is_empty());
    assert!(result.skipped[0].contains("Chiron"), "{:?}", result.skipped);
}

#[test]
fn partial_coverage_clips_the_scan_and_says_so() {
    let result = search(15, "1900-01-01", "1960-01-01").unwrap();
    assert!(result.notes[0].contains("Chiron"), "{:?}", result.notes);
    assert!(result
        .hits
        .iter()
        .all(|h| h.time >= utc(&day("1950-01-01"))));
}

#[test]
fn too_many_hits_are_refused_not_truncated() {
    let natal: Vec<NatalTarget> = (0..16)
        .map(|i| target(&format!("P{i}"), f64::from(i) * 22.0))
        .collect();
    let mut q = query(
        4,
        AspectType::Conjunction,
        &day("1950-01-01"),
        &day("2040-01-01"),
    );
    q.bodies = vec![2, 3, 4];
    q.aspects = vec![
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
    ];
    let error = search_transits(&natal, &q).unwrap_err().to_string();
    assert!(error.contains("5000"), "{error}");
}

#[test]
fn hits_are_sorted_by_time_then_body_point_and_aspect() {
    let q = TransitQuery {
        start: utc(&day("2025-01-01")),
        end: utc(&day("2026-01-01")),
        bodies: vec![4, 0],
        aspects: vec![AspectType::Square, AspectType::Conjunction],
        zodiac: Zodiac::Tropical,
    };
    let result = search_transits(&[target("A", 10.0), target("B", 200.0)], &q).unwrap();
    assert!(result.hits.len() > 4);
    assert!(result.hits.windows(2).all(|w| w[0].time <= w[1].time));
}
