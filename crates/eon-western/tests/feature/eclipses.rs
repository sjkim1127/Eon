// Eclipse Predictions by Fred Espenak (NASA's GSFC)

use crate::utc;
use chrono::TimeDelta;
use eon_astro::EclipseType::{self, *};
use eon_western::{search_eclipses, AspectType, EclipseHit, NatalTarget, WesternError, Zodiac};

fn search(from: &str, to: &str) -> Vec<EclipseHit> {
    search_eclipses(&[], utc(from), utc(to), 3.0, Zodiac::Tropical).unwrap()
}

/// The single eclipse within a day of `maximum`, checked for type and time.
fn one(kind: EclipseType, maximum: &str) -> EclipseHit {
    let t = utc(maximum);
    let hits = search_eclipses(
        &[],
        t - TimeDelta::days(1),
        t + TimeDelta::days(1),
        3.0,
        Zodiac::Tropical,
    )
    .unwrap();
    assert_eq!(hits.len(), 1, "{maximum}: {hits:#?}");
    let hit = hits[0].clone();
    assert_eq!(hit.eclipse.eclipse_type, kind, "{maximum}");
    let off = (hit.eclipse.maximum - t).num_seconds().abs();
    assert!(off <= 60, "{maximum}: {} ({off} s)", hit.eclipse.maximum);
    hit
}

fn near(what: &str, got: Option<f64>, expected: f64, tolerance: f64) {
    let got = got.unwrap_or_else(|| panic!("{what} missing"));
    assert!(
        (got - expected).abs() <= tolerance,
        "{what}: {got} vs {expected}"
    );
}

#[test]
fn e1_to_e6_solar() {
    for (kind, maximum, gamma, longitude) in [
        (SolarTotal, "1999-08-11T11:03:05Z", 0.5062, None),
        (SolarHybrid, "2023-04-20T04:16:43Z", -0.3952, Some(29.8394)),
        (SolarAnnular, "2023-10-14T17:59:27Z", 0.3753, Some(201.1289)),
        (SolarTotal, "2024-04-08T18:17:15Z", 0.3431, Some(19.3980)),
        (
            SolarAnnular,
            "2024-10-02T18:44:59Z",
            -0.3509,
            Some(190.0602),
        ),
        (SolarPartial, "2025-03-29T10:47:21Z", 1.0405, Some(8.9945)),
    ] {
        let hit = one(kind, maximum);
        near(maximum, hit.eclipse.gamma, gamma, 0.002);
        if let Some(longitude) = longitude {
            near(maximum, Some(hit.longitude), longitude, 0.01);
        }
        assert!(hit.eclipse.contacts.is_none());
        assert!(hit.natal_contacts.is_empty());
    }
}

#[test]
fn e7_to_e10_lunar() {
    for (kind, maximum, umbral, penumbral, longitude, durations) in [
        (
            LunarPartial,
            "2023-10-28T20:14:04Z",
            0.1220,
            1.1181,
            35.0525,
            None,
        ),
        (
            LunarPenumbral,
            "2024-03-25T07:12:45Z",
            -0.1325,
            0.9557,
            185.2238,
            None,
        ),
        (
            LunarTotal,
            "2025-03-14T06:58:41Z",
            1.1784,
            2.2595,
            173.9769,
            Some([362.6, 218.3, 65.4]),
        ),
        (
            LunarTotal,
            "2025-09-07T18:11:43Z",
            1.3619,
            2.344,
            345.4039,
            Some([326.7, 209.4, 82.1]),
        ),
    ] {
        let hit = one(kind, maximum);
        near(maximum, hit.eclipse.umbral_magnitude, umbral, 0.003);
        near(maximum, hit.eclipse.penumbral_magnitude, penumbral, 0.003);
        near(maximum, Some(hit.longitude), longitude, 0.01);
        assert_eq!(hit.sign_index, (longitude / 30.0) as usize);
        if let Some(expected) = durations {
            let c = hit.eclipse.contacts.unwrap();
            let pairs = [(c.p1, c.p4), (c.u1, c.u4), (c.u2, c.u3)];
            for ((begin, end), minutes) in pairs.into_iter().zip(expected) {
                let got = (end.unwrap() - begin.unwrap()).num_seconds() as f64 / 60.0;
                near(maximum, Some(got), minutes, 4.0);
            }
        }
    }
}

#[test]
fn e11_two_years_hold_eight_eclipses() {
    let found: Vec<(String, EclipseType)> = search("2024-01-01T00:00:00Z", "2026-01-01T00:00:00Z")
        .iter()
        .map(|h| {
            (
                h.eclipse.maximum.format("%Y-%m-%d").to_string(),
                h.eclipse.eclipse_type,
            )
        })
        .collect();
    let expected = [
        ("2024-03-25", LunarPenumbral),
        ("2024-04-08", SolarTotal),
        ("2024-09-18", LunarPartial),
        ("2024-10-02", SolarAnnular),
        ("2025-03-14", LunarTotal),
        ("2025-03-29", SolarPartial),
        ("2025-09-07", LunarTotal),
        ("2025-09-21", SolarPartial),
    ]
    .map(|(d, k)| (d.to_string(), k));
    assert_eq!(found, expected);
}

#[test]
fn e12_the_range_is_half_open_on_the_time_of_maximum() {
    assert!(search("2024-04-08T00:00:00Z", "2024-04-08T18:00:00Z").is_empty());
    let hits = search("2024-04-08T18:00:00Z", "2024-04-08T19:00:00Z");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].eclipse.eclipse_type, SolarTotal);
}

/// (maximum, type, longitude, contacted natal point and orb).
type Contact = (&'static str, EclipseType, f64, Option<(&'static str, f64)>);

#[test]
fn e13_natal_contacts() {
    let natal: Vec<NatalTarget> = [
        ("Sun", 53.974230),
        ("Moon", 291.778185),
        ("Mercury", 38.072268),
        ("Venus", 12.319441),
        ("Mars", 348.008877),
        ("Jupiter", 99.459094),
        ("Saturn", 295.256653),
        ("Uranus", 279.194569),
        ("Neptune", 284.359281),
        ("Pluto", 226.179534),
        ("True Node", 310.2711),
        ("Ascendant", 125.021643),
        ("Midheaven", 23.770776),
    ]
    .map(|(name, longitude)| NatalTarget {
        name: name.to_string(),
        longitude,
    })
    .to_vec();
    let hits = search_eclipses(
        &natal,
        utc("2018-01-01T00:00:00Z"),
        utc("2019-01-01T00:00:00Z"),
        3.0,
        Zodiac::Tropical,
    )
    .unwrap();
    let expected: [Contact; 5] = [
        (
            "2018-01-31T13:29:49Z",
            LunarTotal,
            131.650,
            Some(("True Node", 1.38)),
        ),
        ("2018-02-15T20:51:22Z", SolarPartial, 327.121, None),
        (
            "2018-07-13T03:01:05Z",
            SolarPartial,
            110.696,
            Some(("Moon", 1.08)),
        ),
        (
            "2018-07-27T20:21:43Z",
            LunarTotal,
            304.759,
            Some(("Ascendant", 0.26)),
        ),
        ("2018-08-11T09:46:17Z", SolarPartial, 138.687, None),
    ];
    assert_eq!(hits.len(), expected.len(), "{hits:#?}");
    for (hit, (maximum, kind, longitude, contact)) in hits.iter().zip(expected) {
        assert_eq!(hit.eclipse.eclipse_type, kind);
        assert!((hit.eclipse.maximum - utc(maximum)).num_seconds().abs() <= 60);
        near(maximum, Some(hit.longitude), longitude, 0.01);
        match contact {
            None => assert!(hit.natal_contacts.is_empty(), "{:?}", hit.natal_contacts),
            Some((point, orb)) => {
                assert_eq!(hit.natal_contacts.len(), 1, "{:?}", hit.natal_contacts);
                let found = &hit.natal_contacts[0];
                assert_eq!(found.natal_point, point);
                assert_eq!(found.aspect, AspectType::Opposition);
                near(maximum, Some(found.orb), orb, 0.05);
            }
        }
    }
}

#[test]
fn bad_ranges_and_orbs_are_invalid_input() {
    let run = |from: &str, to: &str, orb: f64| {
        search_eclipses(&[], utc(from), utc(to), orb, Zodiac::Tropical)
    };
    let ok = "2024-01-01T00:00:00Z";
    for result in [
        run(ok, ok, 3.0),
        run("1900-01-01T00:00:00Z", "2001-01-02T00:00:00Z", 3.0),
        run("-2100-01-01T00:00:00Z", "-2099-01-01T00:00:00Z", 3.0),
        run("+3001-01-01T00:00:00Z", "+3001-06-01T00:00:00Z", 3.0),
        run(ok, "2024-06-01T00:00:00Z", 10.5),
        run(ok, "2024-06-01T00:00:00Z", -1.0),
        run(ok, "2024-06-01T00:00:00Z", f64::NAN),
    ] {
        assert!(
            matches!(result, Err(WesternError::InvalidInput(_))),
            "{result:?}"
        );
    }
}
