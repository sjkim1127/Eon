//! Muhurta windows against the vectors of the panchanga/muhurta specification.
//!
//! Provenance: as in `day_panchanga`; the Varjya/Amrit windows of July 2024 and
//! the Panchaka Rahita lists are drikpanchang.com values for New Delhi.

use super::day_panchanga::{close, date, query, utc, DELHI};
use chrono::{DateTime, Duration, FixedOffset, TimeZone, Utc};
use eon_vedic::day_panchanga::{DayPanchangaEngine, Span};
use eon_vedic::muhurta::{
    Choghadiya, MuhurtaEngine, Muhurtas, NakshatraWindow, NatalMoon, PanchakaKind,
    PanchakaRahitaKind,
};
use eon_vedic::VedicError;

fn muhurtas_with(day: &str, natal: Option<&NatalMoon>) -> Muhurtas {
    let q = query(DELHI, day);
    let p = DayPanchangaEngine::calculate(&q).unwrap();
    MuhurtaEngine::calculate(&p, &q, natal).unwrap()
}

fn muhurtas(day: &str) -> Muhurtas {
    muhurtas_with(day, None)
}

/// `HH:MM[:SS]` UTC on `day`, or a full `YYYY-MM-DDTHH:MM:SS`.
fn on(day: &str, time: &str) -> DateTime<Utc> {
    if time.contains('T') {
        utc(&format!("{time}Z"))
    } else {
        utc(&format!("{day}T{time}Z"))
    }
}

/// `HH:MM` India time on `day`; hours before 05:00 belong to the next date.
fn ist(day: &str, time: &str) -> DateTime<Utc> {
    let (h, m) = time.split_once(':').unwrap();
    let (h, m): (u32, u32) = (h.parse().unwrap(), m.parse().unwrap());
    let mut d = date(day);
    if h < 5 {
        d = d.succ_opt().unwrap();
    }
    FixedOffset::east_opt(19_800)
        .unwrap()
        .from_local_datetime(&d.and_hms_opt(h, m, 0).unwrap())
        .unwrap()
        .with_timezone(&Utc)
}

#[track_caller]
fn span_is(span: Span, day: &str, expected: (&str, &str), what: &str) {
    close(span.start, on(day, expected.0), 15, what);
    close(span.end, on(day, expected.1), 15, what);
}

#[test]
fn rahu_yama_gulika_abhijit_brahma_durmuhurta() {
    type P = (&'static str, &'static str);
    struct Row {
        day: &'static str,
        rahu: P,
        yama: P,
        gulika: P,
        abhijit: P,
        brahma: P,
        durmuhurta: &'static [P],
    }
    let rows = [
        Row {
            day: "2024-06-16",
            rahu: ("12:06:05", "13:50:48"),
            yama: ("06:51:55", "08:36:38"),
            gulika: ("10:21:22", "12:06:05"),
            abhijit: ("06:23:59", "07:19:50"),
            brahma: ("2024-06-15T22:32:41", "2024-06-15T23:12:51"),
            durmuhurta: &[("11:59:06", "12:54:57")],
        },
        Row {
            day: "2024-07-22",
            rahu: ("01:49:39", "03:32:15"),
            yama: ("05:14:51", "06:57:27"),
            gulika: ("08:40:02", "10:22:38"),
            abhijit: ("06:30:05", "07:24:48"),
            brahma: ("2024-07-21T22:44:34", "2024-07-21T23:25:49"),
            durmuhurta: &[("07:24:48", "08:19:31"), ("10:08:57", "11:03:40")],
        },
        Row {
            day: "2023-08-01",
            rahu: ("10:19:51", "12:01:06"),
            yama: ("03:34:47", "05:16:03"),
            gulika: ("06:57:19", "08:38:35"),
            abhijit: ("06:30:19", "07:24:19"),
            brahma: ("2023-07-31T22:48:22", "2023-07-31T23:30:19"),
            durmuhurta: &[("02:54:17", "03:48:17"), ("17:54:33", "18:36:35")],
        },
        Row {
            day: "2024-05-15",
            rahu: ("06:47:37", "08:29:29"),
            yama: ("01:42:03", "03:23:54"),
            gulika: ("05:05:46", "06:47:37"),
            abhijit: ("06:20:28", "07:14:47"),
            brahma: ("2024-05-14T22:36:45", "2024-05-14T23:18:28"),
            durmuhurta: &[("06:20:28", "07:14:47")],
        },
        Row {
            day: "2024-07-25",
            rahu: ("08:39:41", "10:21:52"),
            yama: ("00:08:43", "01:50:55"),
            gulika: ("03:33:06", "05:15:18"),
            abhijit: ("06:30:14", "07:24:44"),
            brahma: ("2024-07-24T22:45:48", "2024-07-24T23:27:16"),
            durmuhurta: &[("04:41:14", "05:35:44"), ("10:08:14", "11:02:45")],
        },
        Row {
            day: "2024-07-19",
            rahu: ("05:14:21", "06:57:19"),
            yama: ("10:23:15", "12:06:14"),
            gulika: ("01:48:24", "03:31:22"),
            abhijit: ("06:29:51", "07:24:46"),
            brahma: ("2024-07-18T22:43:19", "2024-07-18T23:24:23"),
            durmuhurta: &[("02:50:11", "03:45:06"), ("07:24:46", "08:19:42")],
        },
        Row {
            day: "2024-07-27",
            rahu: ("03:33:39", "05:15:34"),
            yama: ("08:39:22", "10:21:17"),
            gulika: ("00:09:51", "01:51:45"),
            abhijit: ("06:30:17", "07:24:38"),
            brahma: ("2024-07-26T22:46:37", "2024-07-26T23:28:14"),
            durmuhurta: &[("00:09:51", "01:04:12"), ("01:04:12", "01:58:33")],
        },
    ];
    for row in rows {
        let m = muhurtas(row.day);
        span_is(m.rahu_kalam, row.day, row.rahu, "rahu");
        span_is(m.yamaganda, row.day, row.yama, "yama");
        span_is(m.gulika, row.day, row.gulika, "gulika");
        span_is(m.abhijit.span, row.day, row.abhijit, "abhijit");
        // Not used on Wednesday.
        assert_eq!(m.abhijit.observed, row.day != "2024-05-15", "{}", row.day);
        span_is(m.brahma, row.day, row.brahma, "brahma");
        assert_eq!(m.durmuhurta.len(), row.durmuhurta.len(), "{}", row.day);
        for (span, expected) in m.durmuhurta.iter().zip(row.durmuhurta) {
            span_is(*span, row.day, *expected, "durmuhurta");
        }
    }
}

#[test]
fn varjya_and_amrit_kala() {
    // (nakshatra, start, end); `None`: not evaluated by the vector.
    type W = (u8, &'static str, &'static str);
    type Row = (&'static str, Option<&'static [W]>, Option<&'static [W]>);
    let rows: [Row; 7] = [
        (
            "2024-05-15",
            Some(&[(10, "2024-05-15T23:19:41Z", "2024-05-16T01:06:56Z")]),
            Some(&[(9, "2024-05-15T08:09:58Z", "2024-05-15T09:55:19Z")]),
        ),
        (
            "2024-07-19",
            Some(&[
                (19, "2024-07-19T05:45:22Z", "2024-07-19T07:19:21Z"),
                (19, "2024-07-19T19:51:16Z", "2024-07-19T21:25:16Z"),
            ]),
            Some(&[(19, "2024-07-19T15:09:18Z", "2024-07-19T16:43:17Z")]),
        ),
        (
            "2024-07-27",
            Some(&[]),
            Some(&[
                (27, "2024-07-27T05:14:53Z", "2024-07-27T06:44:51Z"),
                (1, "2024-07-27T23:27:21Z", "2024-07-28T00:58:32Z"),
            ]),
        ),
        (
            "2024-07-28",
            Some(&[
                (1, "2024-07-28T02:29:44Z", "2024-07-28T04:00:55Z"),
                (2, "2024-07-28T15:32:45Z", "2024-07-28T17:05:16Z"),
            ]),
            Some(&[]),
        ),
        (
            "2024-07-05",
            Some(&[(6, "2024-07-05T06:52:50Z", "2024-07-05T08:29:37Z")]),
            Some(&[(6, "2024-07-05T12:31:35Z", "2024-07-05T14:08:22Z")]),
        ),
        (
            "2023-08-01",
            Some(&[(22, "2023-08-01T14:02:18Z", "2023-08-01T15:25:59Z")]),
            Some(&[
                (21, "2023-08-01T04:55:53Z", "2023-08-01T06:20:12Z"),
                (22, "2023-08-01T22:24:23Z", "2023-08-01T23:48:03Z"),
            ]),
        ),
        (
            "2023-09-05",
            Some(&[(3, "2023-09-05T15:39:56Z", "2023-09-05T17:17:16Z")]),
            None,
        ),
    ];
    let check = |actual: &[NakshatraWindow], expected: &[W], what: &str| {
        assert_eq!(actual.len(), expected.len(), "{what}: {actual:?}");
        for (window, (nakshatra, start, end)) in actual.iter().zip(expected) {
            assert_eq!(window.nakshatra, *nakshatra, "{what}");
            close(window.span.start, utc(start), 15, what);
            close(window.span.end, utc(end), 15, what);
        }
    };
    for (day, varjya, amrit) in rows {
        let m = muhurtas(day);
        if let Some(expected) = varjya {
            check(&m.varjya, expected, &format!("{day} varjya"));
        }
        if let Some(expected) = amrit {
            check(&m.amrit_kala, expected, &format!("{day} amrit"));
        }
    }
}

/// July 2024 windows as published (India time, minute precision). Together
/// with the rows above they cover all 27 Varjya and all 27 Amrit offsets.
#[test]
fn varjya_and_amrit_kala_tables() {
    const V: bool = true;
    const A: bool = false;
    type W = (bool, &'static str, &'static str);
    let rows: [(u32, &[W]); 24] = [
        (3, &[(V, "20:18", "21:52"), (A, "01:00", "02:33")]),
        (4, &[(V, "09:40", "11:15"), (A, "19:11", "20:46")]),
        (6, &[(V, "16:27", "18:06"), (A, "02:20", "03:58")]),
        (7, &[(V, "13:13", "14:54"), (A, "23:19", "01:00")]),
        (8, &[(V, "19:49", "21:32")]),
        (10, &[(A, "07:37", "09:22"), (V, "19:11", "20:59")]),
        (11, &[(A, "05:55", "07:42"), (V, "21:11", "23:00")]),
        (12, &[(A, "08:01", "09:50"), (V, "01:38", "03:26")]),
        (13, &[(A, "12:28", "14:17"), (V, "04:12", "05:59")]),
        (14, &[(A, "14:57", "16:44"), (V, "04:16", "06:01")]),
        (15, &[(A, "14:49", "16:35")]),
        (16, &[(V, "06:30", "08:13"), (A, "16:48", "18:31")]),
        (17, &[(V, "06:24", "08:04"), (A, "16:23", "18:03")]),
        (18, &[(V, "08:52", "10:28"), (A, "18:33", "20:09")]),
        (20, &[(V, "12:04", "13:36"), (A, "21:14", "22:45")]),
        (
            21,
            &[
                (V, "09:17", "10:47"),
                (V, "03:55", "05:24"),
                (A, "18:15", "19:45"),
            ],
        ),
        (22, &[(A, "12:46", "14:14"), (V, "02:00", "03:28")]),
        (23, &[(A, "10:47", "12:15"), (V, "02:53", "04:21")]),
        (24, &[(A, "11:39", "13:07"), (V, "00:07", "01:35")]),
        (25, &[(A, "08:55", "10:24"), (V, "01:10", "02:39")]),
        (26, &[(A, "10:03", "11:32"), (V, "01:45", "03:15")]),
        (29, &[(A, "06:17", "07:50"), (V, "22:39", "00:13")]),
        (30, &[(A, "08:02", "09:36"), (V, "02:16", "03:51")]),
        (19, &[(V, "11:15", "12:49"), (A, "20:39", "22:13")]),
    ];
    for (dom, windows) in rows {
        let day = format!("2024-07-{dom:02}");
        let m = muhurtas(&day);
        for (varjya, start, end) in windows {
            // The 19th repeats the O row above in India time.
            let list = if *varjya { &m.varjya } else { &m.amrit_kala };
            let mut expected_end = ist(&day, end);
            let expected_start = ist(&day, start);
            if expected_end < expected_start {
                expected_end += Duration::days(1);
            }
            assert!(
                list.iter().any(|w| {
                    (w.span.start - expected_start).abs() <= Duration::seconds(90)
                        && (w.span.end - expected_end).abs() <= Duration::seconds(90)
                }),
                "{day} {} {start}-{end} not in {list:?}",
                if *varjya { "varjya" } else { "amrit" }
            );
        }
        if dom == 15 {
            assert!(m.varjya.is_empty(), "{:?}", m.varjya);
        }
    }
}

#[test]
fn choghadiya_and_hora() {
    let m = muhurtas("2024-05-15");
    assert_eq!((m.choghadiya.len(), m.hora.len()), (16, 24));
    let day = "2024-05-15";
    let names = [
        "Labh 05:30",
        "Amrit 07:12",
        "Kaal 08:54",
        "Shubh 10:36",
        "Rog 12:18",
        "Udveg 14:00",
        "Char 15:41",
        "Labh 17:23",
        "Udveg 19:05",
        "Shubh 20:23",
        "Amrit 21:41",
        "Char 22:59",
        "Rog 00:17",
        "Kaal 01:35",
        "Labh 02:53",
        "Udveg 04:12",
    ];
    for (i, (slot, expected)) in m.choghadiya.iter().zip(names).enumerate() {
        let (name, time) = expected.split_once(' ').unwrap();
        assert_eq!(slot.kind.name(), name, "slot {i}");
        assert_eq!(slot.night, i >= 8);
        assert_eq!(usize::from(slot.index), i % 8 + 1);
        close(slot.span.start, ist(day, time), 90, expected);
        assert_eq!(slot.kaal_vela, i == 2, "slot {i}");
        assert_eq!(slot.vaar_vela, i == 4, "slot {i}");
        assert_eq!(slot.kaal_ratri, i == 14, "slot {i}");
    }
    close(m.choghadiya[7].span.end, ist(day, "19:05"), 90, "day end");
    close(
        m.choghadiya[15].span.end,
        ist("2024-05-16", "05:30"),
        90,
        "night end",
    );
    for pair in m.choghadiya.windows(2) {
        assert_eq!(pair[0].span.end, pair[1].span.start);
    }

    let horas = [
        "Mercury 05:30",
        "Moon 06:38",
        "Saturn 07:46",
        "Jupiter 08:54",
        "Mars 10:02",
        "Sun 11:10",
        "Venus 12:18",
        "Mercury 13:26",
        "Moon 14:33",
        "Saturn 15:41",
        "Jupiter 16:49",
        "Mars 17:57",
        "Sun 19:05",
        "Venus 19:57",
        "Mercury 20:49",
        "Moon 21:41",
        "Saturn 22:33",
        "Jupiter 23:25",
        "Mars 00:17",
        "Sun 01:09",
        "Venus 02:01",
        "Mercury 02:53",
        "Moon 03:46",
        "Saturn 04:38",
    ];
    for (i, (slot, expected)) in m.hora.iter().zip(horas).enumerate() {
        let (lord, time) = expected.split_once(' ').unwrap();
        assert_eq!(format!("{:?}", slot.lord), lord, "hora {i}");
        assert_eq!(slot.night, i >= 12);
        assert_eq!(usize::from(slot.index), i % 12 + 1);
        close(slot.span.start, ist(day, time), 90, expected);
    }

    for (day, first, night_first) in [
        ("2024-07-27", "Saturn 05:39", "Mercury 19:15"),
        ("2024-07-04", "Jupiter 05:28", "Moon 19:23"),
    ] {
        let m = muhurtas(day);
        for (slot, expected) in [(&m.hora[0], first), (&m.hora[12], night_first)] {
            let (lord, time) = expected.split_once(' ').unwrap();
            assert_eq!(format!("{:?}", slot.lord), lord, "{day}");
            close(slot.span.start, ist(day, time), 90, expected);
        }
    }

    // day, first day slot, first night slot, Kaal Vela, Vaar Vela, Kaal Ratri (1-based).
    type Row = (
        &'static str,
        &'static str,
        &'static str,
        &'static [u8],
        u8,
        &'static [u8],
    );
    let rows: [Row; 6] = [
        ("2024-07-21", "Udveg", "Shubh", &[5], 4, &[6]),
        ("2024-07-22", "Amrit", "Char", &[2], 7, &[4]),
        ("2024-07-23", "Rog", "Kaal", &[6], 2, &[2]),
        ("2024-07-25", "Shubh", "Amrit", &[7], 8, &[5]),
        ("2024-07-19", "Char", "Rog", &[4], 3, &[3]),
        ("2024-07-27", "Kaal", "Labh", &[1, 8], 6, &[1, 8]),
    ];
    for (day, first, night, kaal_vela, vaar_vela, kaal_ratri) in rows {
        let m = muhurtas(day);
        assert_eq!(m.choghadiya[0].kind.name(), first, "{day}");
        assert_eq!(m.choghadiya[8].kind.name(), night, "{day}");
        let flagged = |f: fn(&eon_vedic::muhurta::ChoghadiyaSlot) -> bool| -> Vec<u8> {
            m.choghadiya
                .iter()
                .filter(|s| f(s))
                .map(|s| s.index)
                .collect()
        };
        assert_eq!(flagged(|s| s.kaal_vela), kaal_vela, "{day} kaal vela");
        assert_eq!(flagged(|s| s.vaar_vela), [vaar_vela], "{day} vaar vela");
        assert_eq!(flagged(|s| s.kaal_ratri), kaal_ratri, "{day} kaal ratri");
    }
    assert_eq!(muhurtas("2024-07-27").choghadiya[0].kind, Choghadiya::Kaal);
}

#[test]
fn panchaka_periods() {
    use PanchakaKind::{Agni, Raja, Roga};
    let rows = [
        (
            "2024-05-04",
            "2024-05-02T09:02:42Z",
            "2024-05-06T12:13:08Z",
            None,
        ),
        (
            "2024-05-30",
            "2024-05-29T14:36:16Z",
            "2024-06-02T20:10:25Z",
            None,
        ),
        (
            "2024-06-25",
            "2024-06-25T20:19:20Z",
            "2024-06-30T02:04:13Z",
            Some(Agni),
        ),
        (
            "2024-06-27",
            "2024-06-25T20:19:20Z",
            "2024-06-30T02:04:13Z",
            Some(Agni),
        ),
        (
            "2024-07-23",
            "2024-07-23T03:50:27Z",
            "2024-07-27T07:29:50Z",
            Some(Agni),
        ),
        (
            "2024-07-27",
            "2024-07-23T03:50:27Z",
            "2024-07-27T07:29:50Z",
            Some(Agni),
        ),
        (
            "2024-08-20",
            "2024-08-19T13:29:52Z",
            "2024-08-23T14:24:19Z",
            Some(Raja),
        ),
        (
            "2024-09-16",
            "2024-09-16T00:14:39Z",
            "2024-09-19T23:45:09Z",
            Some(Roga),
        ),
    ];
    for (day, start, end, kind) in rows {
        let m = muhurtas(day);
        assert_eq!(m.panchaka.len(), 1, "{day}: {:?}", m.panchaka);
        close(m.panchaka[0].span.start, utc(start), 15, day);
        close(m.panchaka[0].span.end, utc(end), 15, day);
        assert_eq!(m.panchaka[0].kind, kind, "{day}");
    }
    assert!(muhurtas("2024-07-19").panchaka.is_empty());
}

/// Rows: start (India time), tithi, nakshatra, lagna, remainder.
fn check_rahita(day: &str, seconds: i64, rows: &str) {
    let m = muhurtas(day);
    let slots = m.panchaka_rahita.unwrap();
    let rows: Vec<&str> = rows
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(slots.len(), rows.len(), "{day}: {slots:#?}");
    let mut first = None;
    for (slot, row) in slots.iter().zip(&rows) {
        let fields: Vec<&str> = row.split_whitespace().collect();
        let number = |i: usize| -> u8 { fields[i].parse().unwrap() };
        let time = fields[0];
        let (hm, sec) = if time.len() > 5 {
            (&time[..5], time[6..].parse().unwrap())
        } else {
            (time, 0)
        };
        // Times before the first row's are on the next date.
        let mut start = ist(day, hm) + Duration::seconds(sec);
        if start < *first.get_or_insert(start) {
            start += Duration::days(1);
        }
        close(slot.span.start, start, seconds, row);
        assert_eq!(
            (slot.tithi, slot.nakshatra, slot.lagna, slot.remainder),
            (number(1), number(2), number(3), number(4)),
            "{day} {row}"
        );
        let kind = match fields[5] {
            "Good" => PanchakaRahitaKind::Good,
            "Mrityu" => PanchakaRahitaKind::Mrityu,
            "Agni" => PanchakaRahitaKind::Agni,
            "Raja" => PanchakaRahitaKind::Raja,
            "Chora" => PanchakaRahitaKind::Chora,
            "Roga" => PanchakaRahitaKind::Roga,
            other => panic!("{other}"),
        };
        assert_eq!(slot.kind, kind, "{day} {row}");
    }
    for pair in slots.windows(2) {
        assert_eq!(pair[0].span.end, pair[1].span.start);
    }
}

#[test]
fn panchaka_rahita() {
    check_rahita(
        "2024-07-23",
        10,
        "
        05:37:37 17 23  4  2 Agni
        07:31:52 17 23  5  3 Good
        09:49:10 17 23  6  4 Raja
        10:23:50 18 23  6  5 Good
        12:05:28 18 23  7  6 Chora
        14:24:58 18 23  8  7 Good
        16:43:31 18 23  9  8 Roga
        18:47:30 18 23 10  0 Good
        20:18:26 18 24 10  1 Mrityu
        20:29:48 18 24 11  2 Agni
        21:57:14 18 24 12  3 Good
        23:22:12 18 24  1  1 Mrityu
        00:57:26 18 24  2  2 Agni
        02:52:59 18 24  3  3 Good
        05:07:37 18 24  4  4 Raja",
    );
}

#[test]
fn panchaka_rahita_friday_and_sunday() {
    check_rahita(
        "2024-07-19",
        10,
        "
        05:35:26 13 19  4  6 Chora
        07:47:36 13 19  5  7 Good
        10:04:53 13 19  6  8 Roga
        12:21:11 13 19  7  0 Good
        14:40:41 13 19  8  1 Mrityu
        16:59:15 13 19  9  2 Agni
        19:03:14 13 19 10  3 Good
        19:41:53 14 19 10  4 Raja
        20:45:31 14 19 11  5 Good
        22:12:58 14 19 12  6 Chora
        23:37:55 14 19  1  4 Raja
        01:13:09 14 19  2  5 Good
        02:55:16 14 20  2  6 Chora
        03:08:43 14 20  3  7 Good
        05:23:21 14 20  4  8 Roga",
    );
    check_rahita(
        "2024-06-16",
        90,
        "
        05:23 10 13  3  0 Good
        07:36 10 13  4  1 Mrityu
        09:57 10 13  5  2 Agni
        11:13 10 14  5  3 Good
        12:14 10 14  6  4 Raja
        14:30 10 14  7  5 Good
        16:50 10 14  8  6 Chora
        19:08 10 14  9  7 Good
        21:12 10 14 10  8 Roga
        22:54 10 14 11  0 Good
        00:22 10 14 12  1 Mrityu
        01:47 10 14  1  8 Roga
        03:22 10 14  2  0 Good
        04:43 11 14  2  1 Mrityu
        05:18 11 14  3  2 Agni",
    );
}

#[test]
fn panchaka_rahita_is_undefined_above_66_degrees() {
    use super::day_panchanga::TROMSO;
    let q = query(TROMSO, "2024-09-24");
    let p = DayPanchangaEngine::calculate(&q).unwrap();
    let m = MuhurtaEngine::calculate(&p, &q, None).unwrap();
    assert_eq!(m.panchaka_rahita, None);
    assert_eq!(m.choghadiya.len(), 16);
}

#[test]
fn tarabala_and_chandrabala() {
    let day = "2024-07-23";
    let natal = |nakshatra, rasi| NatalMoon { nakshatra, rasi };
    for (janma, expected) in [
        (1, ["Pratyak (no)", "Sadhana (yes)"]),
        (2, ["Kshema (yes)", "Pratyak (no)"]),
        (23, ["Janma (no)", "Sampat (yes)"]),
        (24, ["AtiMitra (yes)", "Janma (no)"]),
    ] {
        let m = muhurtas_with(day, Some(&natal(Some(janma), None)));
        let actual: Vec<String> = m
            .tarabala
            .iter()
            .map(|t| format!("{:?} ({})", t.tara, if t.favourable { "yes" } else { "no" }))
            .collect();
        assert_eq!(actual, expected, "janma {janma}");
        assert!(m.chandrabala.is_empty());
        close(
            m.tarabala[0].span.start,
            utc("2024-07-23T00:07:37Z"),
            15,
            "clipped start",
        );
        close(
            m.tarabala[0].span.end,
            utc("2024-07-23T14:48:26Z"),
            15,
            "nakshatra change",
        );
        close(
            m.tarabala[1].span.end,
            utc("2024-07-24T00:08:10Z"),
            15,
            "clipped end",
        );
        assert_eq!(
            [
                m.tarabala[0].transit_nakshatra,
                m.tarabala[1].transit_nakshatra
            ],
            [23, 24]
        );
    }
    for (janma, expected) in [
        (1, ["house 10 yes", "house 11 yes"]),
        (3, ["house 8 ashtama", "house 9 no"]),
        (4, ["house 7 yes", "house 8 ashtama"]),
        (10, ["house 1 yes", "house 2 no"]),
    ] {
        let m = muhurtas_with(day, Some(&natal(None, Some(janma))));
        let actual: Vec<String> = m
            .chandrabala
            .iter()
            .map(|c| {
                let verdict = match (c.ashtama, c.favourable) {
                    (true, false) => "ashtama",
                    (false, true) => "yes",
                    (false, false) => "no",
                    (true, true) => "?",
                };
                format!("house {} {verdict}", c.house)
            })
            .collect();
        assert_eq!(actual, expected, "janma rasi {janma}");
        assert!(m.tarabala.is_empty());
        close(
            m.chandrabala[0].span.end,
            utc("2024-07-23T03:50:27Z"),
            15,
            "rasi change",
        );
    }
    let m = muhurtas(day);
    assert!(m.tarabala.is_empty() && m.chandrabala.is_empty());

    let q = query(DELHI, day);
    let p = DayPanchangaEngine::calculate(&q).unwrap();
    for bad in [
        natal(Some(0), None),
        natal(Some(28), None),
        natal(None, Some(13)),
    ] {
        assert!(matches!(
            MuhurtaEngine::calculate(&p, &q, Some(&bad)),
            Err(VedicError::InvalidParameters(_))
        ));
    }
}
