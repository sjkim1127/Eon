use eon_iching::{Cast, IChingError, LineValue};

fn summary(cast: &Cast) -> (u8, Vec<u8>, Option<u8>) {
    (
        cast.primary().king_wen(),
        cast.moving(),
        cast.changed().map(|h| h.king_wen()),
    )
}

fn values(cast: &Cast) -> Vec<u8> {
    cast.lines().iter().map(|l| l.value()).collect()
}

#[test]
fn line_vectors() {
    for (input, primary, moving, changed) in [
        ("789678", 63, vec![3, 4], Some(17)),
        ("999999", 1, vec![1, 2, 3, 4, 5, 6], Some(2)),
        ("888888", 2, vec![], None),
        ("777776", 43, vec![6], Some(1)),
        ("987698", 63, vec![1, 4, 5], Some(62)),
    ] {
        let cast = Cast::parse_lines(input).expect(input);
        assert_eq!(summary(&cast), (primary, moving, changed), "{input}");
    }
    let spaced = Cast::parse_lines("7, 8, 9, 6, 7, 8").expect("separators");
    assert_eq!(values(&spaced), [7, 8, 9, 6, 7, 8]);
}

#[test]
fn coin_vectors() {
    for (input, lines, primary, moving, changed) in [
        (
            "322,332,333,222,333,332",
            [7, 8, 9, 6, 9, 8],
            63,
            vec![3, 4, 5],
            Some(51),
        ),
        (
            "332,333,332,322,222,322",
            [8, 9, 8, 7, 6, 7],
            64,
            vec![2, 5],
            Some(12),
        ),
        (
            "223 233 333 222 232 323",
            [7, 8, 9, 6, 7, 8],
            63,
            vec![3, 4],
            Some(17),
        ),
        (
            "222,222,222,222,222,222",
            [6; 6],
            2,
            vec![1, 2, 3, 4, 5, 6],
            Some(1),
        ),
    ] {
        let cast = Cast::parse_coins(input).expect(input);
        assert_eq!(values(&cast), lines, "{input}");
        assert_eq!(summary(&cast), (primary, moving, changed), "{input}");
    }
}

#[test]
fn invalid_input_is_rejected() {
    for input in ["78967", "789675", "7896789", "", "78967a"] {
        assert!(
            matches!(Cast::parse_lines(input), Err(IChingError::InvalidLines(_))),
            "{input}"
        );
    }
    for input in [
        "322,332",
        "322,332,333,222,333,334",
        "322,332,333,222,333,33",
        "322,332,333,222,333,332,332",
        "",
    ] {
        assert!(
            matches!(Cast::parse_coins(input), Err(IChingError::InvalidCoins(_))),
            "{input}"
        );
    }
}

#[test]
fn seeded_casts() {
    // The PRNG itself: splitmix.c, compiled.
    let mut x = 1_234_567u64;
    let outputs: Vec<u64> = (0..5).map(|_| eon_iching::splitmix64(&mut x)).collect();
    assert_eq!(
        outputs,
        [
            6457827717110365317,
            3203168211198807973,
            9817491932198370423,
            4593380528125082431,
            16408922859458223821
        ]
    );
    assert_eq!(eon_iching::splitmix64(&mut 0), 0xE220A8397B1DCDAF);

    for (seed, lines, primary, moving, changed) in [
        (0, [7, 7, 7, 8, 9, 8], 5, vec![5], Some(11)),
        (1, [9, 7, 8, 8, 7, 8], 60, vec![1], Some(29)),
        (42, [7, 7, 7, 7, 9, 6], 43, vec![5, 6], Some(14)),
        (1_234_567, [7; 6], 1, vec![], None),
    ] {
        let cast = Cast::from_seed(seed);
        assert_eq!(values(&cast), lines, "seed {seed}");
        assert_eq!(summary(&cast), (primary, moving, changed), "seed {seed}");
    }
}

#[test]
fn single_moving_line() {
    let h = eon_iching::Hexagram::from_king_wen(63).expect("63");
    let cast = Cast::single_moving(h, 3).expect("line 3");
    assert_eq!(values(&cast), [7, 8, 9, 8, 7, 8]);
    let cast = Cast::single_moving(h, 2).expect("line 2");
    assert_eq!(cast.lines()[1], LineValue::OldYin);
    for line in [0, 7] {
        assert!(Cast::single_moving(h, line).is_err());
    }
}
