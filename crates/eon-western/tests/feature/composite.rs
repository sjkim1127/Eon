//! The point lists of a composite chart are those of its own longitudes.

use crate::{n1, utc, N1_LAT, N1_LON};
use eon_astro::Ayanamsa;
use eon_western::{
    calculate_antiscia, calculate_composite_in, calculate_midpoints, calculate_mutual_receptions,
    ChartFrame, Zodiac,
};

#[test]
fn composite_carries_antiscia_midpoints_and_receptions() {
    let a = (n1(), N1_LAT, N1_LON);
    let b = (utc("1992-11-02T23:00:00Z"), 51.5, -0.12);
    for zodiac in [Zodiac::Tropical, Zodiac::Sidereal(Ayanamsa::Lahiri)] {
        let frame = ChartFrame {
            house_system: 'P',
            zodiac,
        };
        let c = calculate_composite_in(a, b, frame).unwrap().composite_chart;
        // Antiscia mirror across the tropical solstice axis in either zodiac.
        let offset = c.sidereal.map_or(0.0, |s| s.value_deg);
        let mut tropical = c.planets.clone();
        for p in &mut tropical {
            p.longitude = (p.longitude + offset).rem_euclid(360.0);
        }
        let asc = (c.ascendant + offset).rem_euclid(360.0);
        let mc = (c.midheaven + offset).rem_euclid(360.0);
        let pairs = |x: &[eon_western::AntisciaContact]| {
            x.iter()
                .map(|k| (k.body_a.clone(), k.body_b.clone(), k.kind))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            pairs(&c.antiscia),
            pairs(&calculate_antiscia(&tropical, asc, mc))
        );
        assert_eq!(c.mutual_receptions, calculate_mutual_receptions(&c.planets));
        let expected = calculate_midpoints(&c.planets, c.ascendant, c.midheaven);
        assert!(!expected.is_empty());
        assert_eq!(c.midpoints.len(), expected.len());
        for found in &c.midpoints {
            assert!(expected.iter().any(|e| e.body_a == found.body_a
                && e.body_b == found.body_b
                && e.contact_body == found.contact_body
                && crate::wrap180(e.midpoint_longitude - found.midpoint_longitude).abs() < 1e-6));
        }
    }
}
