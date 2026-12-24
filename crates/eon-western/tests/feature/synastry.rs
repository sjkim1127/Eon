//! House overlays, contacts with the angles and relocation.

use crate::{n1, utc, wrap180, N1_LAT, N1_LON};
use eon_western::{calculate_synastry, calculate_western, is_angle_between, AspectType};

#[test]
fn overlay_and_angle_contacts_match_the_cusps() {
    let a = calculate_western(n1(), N1_LAT, N1_LON, 'P').unwrap();
    let b = calculate_western(utc("1992-11-02T23:00:00Z"), 51.5, -0.12, 'P').unwrap();
    let syn = calculate_synastry(&a, &b, "A", "B");

    for (overlay, person, other) in [(&syn.a_in_b_houses, &a, &b), (&syn.b_in_a_houses, &b, &a)] {
        assert_eq!(overlay.len(), person.planets.len());
        for (entry, planet) in overlay.iter().zip(&person.planets) {
            assert_eq!(entry.planet, planet.name);
            let h = usize::from(entry.house_number) - 1;
            assert!(is_angle_between(
                planet.longitude,
                other.houses[h].cusp_longitude,
                other.houses[(h + 1) % 12].cusp_longitude
            ));
        }
    }

    // Every major contact with an angle, in orb, and no others.
    let majors = [
        AspectType::Conjunction,
        AspectType::Sextile,
        AspectType::Square,
        AspectType::Trine,
        AspectType::Opposition,
    ];
    let count = |person: &eon_western::WesternResult, other: &eon_western::WesternResult| {
        let mut n = 0;
        for p in &person.planets {
            for angle in [other.ascendant, other.midheaven] {
                let sep = wrap180(p.longitude - angle).abs();
                n += majors
                    .iter()
                    .filter(|x| (sep - x.angle()).abs() <= x.standard_orb())
                    .count();
            }
        }
        n
    };
    assert_eq!(syn.angle_contacts.len(), count(&a, &b) + count(&b, &a));
    assert!(syn
        .angle_contacts
        .iter()
        .all(|c| c.body_a_name.starts_with("A's ") && c.body_b_name.starts_with("B's ")));
}

#[test]
fn a_chart_overlaid_on_itself_keeps_its_houses() {
    let a = calculate_western(n1(), N1_LAT, N1_LON, 'W').unwrap();
    let syn = calculate_synastry(&a, &a, "A", "B");
    for (entry, planet) in syn.a_in_b_houses.iter().zip(&a.planets) {
        assert_eq!(usize::from(entry.house_number), planet.house_number);
    }
}

#[test]
fn relocation_moves_the_angles_and_not_the_planets() {
    let natal = calculate_western(n1(), N1_LAT, N1_LON, 'P').unwrap();
    let moved = calculate_western(n1(), N1_LAT, N1_LON - 90.0, 'P').unwrap();
    assert!(wrap180(natal.midheaven - moved.midheaven).abs() > 45.0);
    assert!(natal
        .planets
        .iter()
        .zip(&moved.planets)
        .all(|(x, y)| x.longitude == y.longitude));
}
