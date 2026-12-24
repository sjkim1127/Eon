//! Zodiac and filter parsing of the Western searches.

use crate::dto::{AnalysisInput, WesternAnalysisInput, WesternSearchFilter};
use crate::error::ServiceError;
use crate::facade;
use chrono::{DateTime, Utc};

fn input() -> WesternAnalysisInput {
    let base = AnalysisInput::new(
        1990,
        5,
        15,
        10,
        30,
        "Asia/Seoul".to_string(),
        37.5665,
        126.978,
    );
    WesternAnalysisInput::new(base, "Placidus".to_string())
}

fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn message<T>(result: Result<T, ServiceError>) -> String {
    match result {
        Err(ServiceError::InvalidInput(m)) => m,
        Err(other) => panic!("not an input error: {other}"),
        Ok(_) => panic!("no error"),
    }
}

#[test]
fn zodiac_and_ayanamsa_names_are_checked() {
    let with = |z: Option<&str>, a: Option<&str>| {
        input().with_zodiac(z.map(str::to_string), a.map(str::to_string))
    };
    let sidereal = facade::analyze_western(with(Some("Sidereal"), None)).unwrap();
    let info = sidereal.result.sidereal.unwrap();
    assert_eq!(info.ayanamsa, eon_astro::Ayanamsa::FaganBradley);
    let lahiri = facade::analyze_western(with(Some("sidereal"), Some("chitrapaksha"))).unwrap();
    assert_eq!(
        lahiri.result.sidereal.unwrap().ayanamsa,
        eon_astro::Ayanamsa::Lahiri
    );
    assert!(facade::analyze_western(with(Some("tropical"), None))
        .unwrap()
        .result
        .sidereal
        .is_none());

    let text = message(facade::analyze_western(with(Some("draconic"), None)));
    assert!(text.contains("tropical, sidereal"), "{text}");
    let text = message(facade::analyze_western(with(Some("sidereal"), Some("x"))));
    assert!(text.contains("Krishnamurti"), "{text}");
    for zodiac in [None, Some("tropical")] {
        let text = message(facade::analyze_western(with(zodiac, Some("lahiri"))));
        assert!(text.contains("sidereal"), "{text}");
    }
}

#[test]
fn transit_filters_take_names_and_aliases() {
    let search = |filter: WesternSearchFilter| {
        facade::analyze_western_transit_search(
            input(),
            utc("2024-06-01T00:00:00Z"),
            utc("2025-12-01T00:00:00Z"),
            filter,
        )
    };
    let list = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let found = search(WesternSearchFilter {
        bodies: list(&["mars"]),
        points: list(&["ASC"]),
        aspects: list(&["conjunction"]),
    })
    .unwrap();
    assert_eq!(found.result.hits.len(), 3, "{:#?}", found.result.hits);
    assert!(found
        .result
        .hits
        .iter()
        .all(|h| h.natal_point == "Ascendant" && h.body == "Mars"));

    for (filter, accepted) in [
        (
            WesternSearchFilter {
                bodies: list(&["Lilith"]),
                ..Default::default()
            },
            "Chiron",
        ),
        (
            WesternSearchFilter {
                points: list(&["South Node"]),
                ..Default::default()
            },
            "Midheaven",
        ),
        (
            WesternSearchFilter {
                aspects: list(&["novile"]),
                ..Default::default()
            },
            "Biquintile",
        ),
    ] {
        let text = message(search(filter));
        assert!(text.contains(accepted), "{text}");
    }
}

#[test]
fn eclipses_and_returns_through_the_facade() {
    let from = utc("2018-07-27T00:00:00Z");
    let to = utc("2018-07-28T00:00:00Z");
    let found = facade::analyze_western_eclipses(input(), from, to, None, vec![]).unwrap();
    assert_eq!(found.result.len(), 1);
    assert_eq!(found.result[0].natal_contacts[0].natal_point, "Ascendant");

    let mut unknown = input();
    unknown.base.unknown_time = true;
    let found = facade::analyze_western_eclipses(unknown.clone(), from, to, None, vec![]).unwrap();
    assert!(found.result[0].natal_contacts.is_empty());
    assert!(
        facade::analyze_western_eclipses(unknown, from, to, None, vec!["mc".to_string()]).is_err()
    );

    let saturn = facade::analyze_western_planet_return(input(), "saturn", None, None).unwrap();
    assert_eq!(saturn.result.pass, Some(1));
    let text = message(facade::analyze_western_planet_return(
        input(),
        "pluto",
        None,
        None,
    ));
    assert!(text.contains("Chiron"), "{text}");
}
