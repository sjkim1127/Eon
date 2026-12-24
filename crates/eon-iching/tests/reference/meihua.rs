use eon_iching::{cast_meihua, IChingError, MeihuaSource, TiYong, Trigram};
use eon_saju::EarthlyBranch;

fn hour(number: u8) -> EarthlyBranch {
    EarthlyBranch::from_index(i32::from(number) - 1)
}

fn calendar(y: u8, m: u8, d: u8, h: u8) -> MeihuaSource {
    MeihuaSource::Calendar {
        year_branch: hour(y),
        lunar_month: m,
        lunar_day: d,
        hour_branch: hour(h),
    }
}

fn pair(upper: u64, lower: u64, h: Option<u8>) -> MeihuaSource {
    MeihuaSource::Pair {
        upper,
        lower,
        hour_branch: h.map(hour),
    }
}

fn object(count: u64, h: u8) -> MeihuaSource {
    MeihuaSource::Object {
        count,
        hour_branch: hour(h),
    }
}

fn sound(count: u64, h: u8) -> MeihuaSource {
    MeihuaSource::Sound {
        count,
        hour_branch: hour(h),
    }
}

/// (primary, moving line, changed, mutual)
fn run(source: MeihuaSource) -> (u8, u8, u8, u8) {
    let cast = cast_meihua(source).expect("cast");
    (
        cast.cast.primary().king_wen(),
        cast.moving_line,
        cast.cast.changed().expect("one moving line").king_wen(),
        cast.mutual.king_wen(),
    )
}

#[test]
fn printed_examples() {
    use Trigram::{Dui, Gen, Kan, Kun, Li, Qian, Xun};
    for (id, source, sums, result, ti, yong) in [
        (
            "M1",
            calendar(5, 12, 17, 9),
            (34, 43, 43),
            (49, 1, 31, 44),
            Dui,
            Li,
        ),
        (
            "M2",
            calendar(6, 3, 16, 4),
            (25, 29, 29),
            (44, 5, 50, 1),
            Xun,
            Qian,
        ),
        (
            "M3",
            pair(1, 5, Some(10)),
            (1, 5, 16),
            (44, 4, 57, 1),
            Xun,
            Qian,
        ),
        (
            "M4",
            pair(8, 5, None),
            (8, 5, 13),
            (46, 1, 11, 54),
            Kun,
            Xun,
        ),
        ("M5", pair(7, 8, None), (7, 8, 15), (23, 3, 52, 2), Gen, Kun),
        (
            "M6",
            pair(7, 10, None),
            (7, 10, 17),
            (41, 5, 61, 24),
            Dui,
            Gen,
        ),
        (
            "M7",
            pair(1, 5, Some(4)),
            (1, 5, 10),
            (44, 4, 57, 1),
            Xun,
            Qian,
        ),
        (
            "M8",
            pair(7, 3, Some(7)),
            (7, 3, 17),
            (22, 5, 37, 40),
            Li,
            Gen,
        ),
        (
            "M9",
            pair(8, 6, Some(7)),
            (8, 6, 21),
            (7, 3, 46, 24),
            Kun,
            Kan,
        ),
        (
            "M10",
            pair(5, 1, Some(4)),
            (5, 1, 10),
            (9, 4, 1, 38),
            Qian,
            Xun,
        ),
        (
            "M11",
            pair(3, 2, Some(5)),
            (3, 2, 10),
            (38, 4, 41, 63),
            Dui,
            Li,
        ),
    ] {
        let cast = cast_meihua(source.clone()).expect(id);
        assert_eq!(
            (cast.upper_sum, cast.lower_sum, cast.moving_sum),
            sums,
            "{id}"
        );
        assert_eq!(run(source), result, "{id}");
        assert_eq!((cast.ti, cast.yong), (ti, yong), "{id}");
    }
}

#[test]
fn number_variants() {
    for (id, source, upper, lower, result) in [
        ("N1", object(10, 4), 2, 4, (17, 2, 58, 53)),
        ("N2", object(1, 1), 1, 1, (1, 2, 13, 44)),
        ("N3", object(8, 12), 8, 4, (24, 2, 19, 2)),
        ("N4", object(100, 7), 4, 7, (62, 5, 31, 28)),
        ("S1", sound(10, 4), 2, 6, (47, 2, 45, 37)),
        ("S2", sound(1, 1), 1, 2, (10, 2, 25, 37)),
        ("S3", sound(16, 8), 8, 8, (2, 6, 23, 2)),
        ("P1", pair(3, 5, None), 3, 5, (50, 2, 56, 43)),
        ("P2", pair(3, 5, Some(9)), 3, 5, (50, 5, 44, 43)),
        ("P3", pair(16, 24, None), 8, 8, (2, 4, 16, 39)),
        ("P4", pair(16, 24, Some(1)), 8, 8, (2, 5, 8, 23)),
        ("P5", pair(123, 456, None), 3, 8, (35, 3, 56, 39)),
        ("P6", pair(123, 456, Some(11)), 3, 8, (35, 2, 64, 39)),
    ] {
        let cast = cast_meihua(source.clone()).expect(id);
        let primary = cast.cast.primary();
        assert_eq!(
            (
                primary.upper().xiantian_number(),
                primary.lower().xiantian_number()
            ),
            (upper, lower),
            "{id}"
        );
        assert_eq!(run(source), result, "{id}");
    }
}

#[test]
fn mutual_of_qian_and_kun_comes_from_the_changed_hexagram() {
    for (source, expected) in [
        (object(1, 1), true),
        (sound(16, 8), true),
        (pair(16, 24, None), true),
        (object(10, 4), false),
    ] {
        assert_eq!(
            cast_meihua(source).expect("cast").mutual_from_changed,
            expected
        );
    }
}

#[test]
fn body_and_use_relations() {
    let p1 = cast_meihua(pair(3, 5, None)).expect("P1");
    assert_eq!((p1.yong, p1.ti), (Trigram::Xun, Trigram::Li));
    assert_eq!(p1.relation, TiYong::YongGeneratesTi);
    let p2 = cast_meihua(pair(3, 5, Some(9))).expect("P2");
    assert_eq!((p2.yong, p2.ti), (Trigram::Li, Trigram::Xun));
    assert_eq!(p2.relation, TiYong::TiGeneratesYong);
    // P1 is 鼎 (巽 under 離), changing to 旅 (艮 under 離); 互 is 夬 (乾 under 兌).
    assert_eq!(p1.mutual_lower.trigram, Trigram::Qian);
    assert_eq!(p1.mutual_lower.relation, TiYong::TiControlsYong);
    assert_eq!(p1.mutual_upper.trigram, Trigram::Dui);
    assert_eq!(p1.mutual_upper.relation, TiYong::TiControlsYong);
    assert_eq!(p1.changed_yong.trigram, Trigram::Gen);
    assert_eq!(p1.changed_yong.relation, TiYong::TiGeneratesYong);
    // M1: 體 兌金, 用 離火.
    let m1 = cast_meihua(calendar(5, 12, 17, 9)).expect("M1");
    assert_eq!(m1.relation, TiYong::YongControlsTi);
    let harmony = cast_meihua(pair(1, 2, None)).expect("金 金");
    assert_eq!(harmony.relation, TiYong::Harmony);
}

#[test]
fn zero_and_overflow_are_rejected() {
    for source in [
        object(0, 1),
        sound(0, 1),
        pair(0, 1, None),
        pair(1, 0, None),
        object(u64::MAX, 1),
        sound(u64::MAX, 1),
        pair(u64::MAX, 1, None),
        calendar(1, 13, 1, 1),
        calendar(1, 0, 1, 1),
        calendar(1, 1, 31, 1),
    ] {
        assert!(
            matches!(
                cast_meihua(source.clone()),
                Err(IChingError::InvalidNumber(_))
            ),
            "{source:?}"
        );
    }
}
