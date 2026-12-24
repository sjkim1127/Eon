use chrono::{TimeZone, Utc};
use eon_vedic::chakra::kota::{kota_position, KotaChakra, KotaHeading, KotaRing};
use eon_vedic::chakra::sarvatobhadra::{grid, vedha_cells, SarvatobhadraChakra, VedhaDirection};
use eon_vedic::chakra::Nakshatra28;
use eon_vedic::core::chart::VedicChartCalculator;

fn labels(nakshatra: &str, direction: VedhaDirection) -> Vec<String> {
    let star = Nakshatra28::from_name(nakshatra).unwrap();
    vedha_cells(star, direction)
        .into_iter()
        .map(|c| c.label)
        .collect()
}

#[test]
fn twenty_eight_stars_include_abhijit() {
    assert_eq!(Nakshatra28::from_longitude(276.0).name(), "Uttara Ashadha");
    assert_eq!(Nakshatra28::from_longitude(277.0).name(), "Abhijit");
    assert_eq!(Nakshatra28::from_longitude(281.0).name(), "Shravana");
    assert_eq!(Nakshatra28::from_longitude(359.9).name(), "Revati");
    assert_eq!(Nakshatra28::from_longitude(-0.1).name(), "Revati");
}

#[test]
fn the_grid_is_nine_by_nine() {
    let grid = grid();
    assert_eq!(grid.len(), 9);
    assert!(grid.iter().all(|row| row.len() == 9));
    let stars = grid
        .iter()
        .flatten()
        .filter(|c| c.kind == "nakshatra")
        .count();
    assert_eq!(stars, 28);
}

/// The worked examples of the Phaladeepika ch. 26 notes (from Rajavijaya).
#[test]
fn vedha_of_krittika_rohini_and_mrigashira() {
    use VedhaDirection::{Front, Left, Right};
    assert_eq!(labels("Krittika", Right), ["Bharani"]);
    assert_eq!(
        labels("Krittika", Left),
        [
            "a",
            "Taurus",
            "Nanda (Sunday, Tuesday)",
            "Bhadra (Monday, Wednesday)",
            "Libra",
            "ta",
            "Vishakha"
        ]
    );
    assert_eq!(labels("Krittika", Front), ["Shravana"]);
    assert_eq!(labels("Rohini", Right), ["u", "Ashwini"]);
    assert_eq!(
        labels("Rohini", Left),
        ["va", "Gemini", "au", "Virgo", "ra", "Swati"]
    );
    assert_eq!(labels("Rohini", Front), ["Abhijit"]);
    assert_eq!(
        labels("Mrigashira", Left),
        ["ka", "Cancer", "Leo", "pa", "Chitra"]
    );
    assert_eq!(labels("Mrigashira", Right), ["a", "la", "Revati"]);
    assert_eq!(labels("Mrigashira", Front), ["Uttara Ashadha"]);
}

#[test]
fn transits_are_placed_with_the_vedha_of_their_motion() {
    let calc = VedicChartCalculator::new();
    let natal = calc
        .calculate_natal(
            Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap(),
            37.5665,
            126.978,
        )
        .unwrap();
    let transit = calc
        .calculate_natal(
            Utc.with_ymd_and_hms(2026, 12, 24, 0, 0, 0).unwrap(),
            37.5665,
            126.978,
        )
        .unwrap();
    let chakra = SarvatobhadraChakra::calculate(&natal, &transit);
    assert_eq!(chakra.transits.len(), 9);
    for t in &chakra.transits {
        let name = format!("{:?}", t.planet);
        match name.as_str() {
            "Sun" | "Moon" => assert_eq!(t.active_vedha, VedhaDirection::Left),
            "Rahu" | "Ketu" => assert_eq!(t.active_vedha, VedhaDirection::Right),
            _ => {}
        }
    }
    assert_eq!(chakra.natal_stars.len(), 9);
    assert_eq!(chakra.natal_stars[0].name, "janma");
}

#[test]
fn kota_rings_follow_narapatijayacharya() {
    let ring = |count| kota_position(count).0;
    for count in [4, 11, 18, 25] {
        assert_eq!(ring(count), KotaRing::Stambha);
    }
    for count in [3, 10, 17, 24] {
        assert_eq!(ring(count), KotaRing::Madhya);
    }
    for count in [2, 5, 9, 12, 16, 19, 23, 26] {
        assert_eq!(ring(count), KotaRing::Prakara);
    }
    for count in [1, 6, 7, 8, 13, 14, 15, 20, 21, 22, 27, 28] {
        assert_eq!(ring(count), KotaRing::Bahya);
    }
}

#[test]
fn kota_heading_reverses_for_retrograde_planets() {
    assert_eq!(kota_position(1).1.heading(false), KotaHeading::Inward);
    assert_eq!(kota_position(1).1.heading(true), KotaHeading::Outward);
    assert_eq!(kota_position(5).1.heading(false), KotaHeading::Outward);
    assert_eq!(kota_position(11).1.heading(true), KotaHeading::AtPillar);
}

#[test]
fn kota_counts_from_the_janma_nakshatra() {
    let calc = VedicChartCalculator::new();
    let natal = calc
        .calculate_natal(
            Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap(),
            37.5665,
            126.978,
        )
        .unwrap();
    let kota = KotaChakra::calculate(&natal, &natal);
    let moon = kota
        .transits
        .iter()
        .find(|t| format!("{:?}", t.planet) == "Moon")
        .unwrap();
    assert_eq!(moon.count, 1);
    assert_eq!(moon.nakshatra, kota.janma_nakshatra);
}
