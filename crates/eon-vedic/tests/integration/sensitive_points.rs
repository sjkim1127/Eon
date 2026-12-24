use eon_vedic::core::planets::VedicPlanet;
use eon_vedic::sensitive_points::{
    drekkana_22, mrityu_bhaga_check, mrityu_bhaga_degree, navamsa_64,
};

#[test]
fn moon_degrees_follow_phaladeepika_13_10() {
    let expected = [26, 12, 13, 25, 24, 11, 26, 14, 13, 25, 5, 12];
    for (i, degree) in expected.into_iter().enumerate() {
        let rasi = i as u8 + 1;
        assert_eq!(mrityu_bhaga_degree(VedicPlanet::Moon, rasi), Some(degree));
    }
}

#[test]
fn table_rows_for_the_sun_and_the_lagna() {
    assert_eq!(mrityu_bhaga_degree(VedicPlanet::Sun, 1), Some(20));
    assert_eq!(mrityu_bhaga_degree(VedicPlanet::Saturn, 9), Some(28));
    assert_eq!(mrityu_bhaga_degree(VedicPlanet::Ascendant, 1), Some(8));
    assert_eq!(mrityu_bhaga_degree(VedicPlanet::Ascendant, 6), Some(14));
    assert_eq!(mrityu_bhaga_degree(VedicPlanet::Sun, 0), None);
    assert_eq!(mrityu_bhaga_degree(VedicPlanet::Sun, 13), None);
}

#[test]
fn the_nth_degree_spans_n_minus_one_to_n() {
    // Moon in Aries: the 26th degree is 25°00' up to 26°00'.
    assert!(
        !mrityu_bhaga_check(VedicPlanet::Moon, 24.999)
            .unwrap()
            .within
    );
    assert!(mrityu_bhaga_check(VedicPlanet::Moon, 25.0).unwrap().within);
    assert!(
        mrityu_bhaga_check(VedicPlanet::Moon, 25.999)
            .unwrap()
            .within
    );
    assert!(!mrityu_bhaga_check(VedicPlanet::Moon, 26.0).unwrap().within);
    assert!(mrityu_bhaga_check(VedicPlanet::Moon, f64::NAN).is_none());
}

#[test]
fn sixty_fourth_navamsa_and_twenty_second_drekkana_lie_210_degrees_ahead() {
    // 0° Aries: the first navamsa and drekkana of Scorpio, both of Mars / Cancer.
    let n = navamsa_64(0.0);
    assert_eq!((n.rasi, n.sign, n.lord), (8, 4, VedicPlanet::Moon));
    let d = drekkana_22(0.0);
    assert_eq!((d.rasi, d.sign, d.lord), (8, 8, VedicPlanet::Mars));
    // Second drekkana of Aries: second drekkana of Scorpio belongs to Pisces.
    let d = drekkana_22(15.0);
    assert_eq!((d.rasi, d.sign, d.lord), (8, 12, VedicPlanet::Jupiter));
    // Longitudes wrap.
    assert_eq!(navamsa_64(360.0), navamsa_64(0.0));
}
