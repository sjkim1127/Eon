use crate::support::hex;
use eon_iching::{najia, palace_of, Hexagram, Trigram};
use eon_saju::analysis::heluo::{get_king_wen_index, get_najia_for_line, get_se_ying_yao};

const TABLE: &str = include_str!("vectors/hexagrams.csv");

fn bits_text(h: Hexagram) -> String {
    (1..=6)
        .map(|p| if h.is_yang(p) { '1' } else { '0' })
        .collect()
}

#[test]
fn trigram_table() {
    let rows = [
        (Trigram::Qian, "乾", "111", 7, 1, "金", '\u{2630}'),
        (Trigram::Dui, "兌", "110", 3, 2, "金", '\u{2631}'),
        (Trigram::Li, "離", "101", 5, 3, "火", '\u{2632}'),
        (Trigram::Zhen, "震", "100", 1, 4, "木", '\u{2633}'),
        (Trigram::Xun, "巽", "011", 6, 5, "木", '\u{2634}'),
        (Trigram::Kan, "坎", "010", 2, 6, "水", '\u{2635}'),
        (Trigram::Gen, "艮", "001", 4, 7, "土", '\u{2636}'),
        (Trigram::Kun, "坤", "000", 0, 8, "土", '\u{2637}'),
    ];
    for (i, (t, name, bits, raw, number, element, symbol)) in rows.into_iter().enumerate() {
        assert_eq!(Trigram::ALL[i], t);
        assert_eq!(t.name(), name);
        let shown: String = (0..3)
            .map(|b| if t.bits() >> b & 1 == 1 { '1' } else { '0' })
            .collect();
        assert_eq!(shown, bits, "{name}");
        assert_eq!(t.bits(), raw, "{name}");
        assert_eq!(Trigram::from_bits(raw), t);
        assert_eq!(t.xiantian_number(), number, "{name}");
        assert_eq!(Trigram::from_count(u64::from(number)), t);
        assert_eq!(Trigram::from_count(u64::from(number) + 8), t);
        assert_eq!(t.element().hanja(), element, "{name}");
        assert_eq!(t.symbol(), symbol, "{name}");
    }
}

#[test]
fn all_64_hexagrams_match_the_table() {
    let mut rows = 0;
    for line in TABLE.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let kw: u8 = f[0].parse().expect("kw");
        let h = hex(kw);
        rows += 1;
        assert_eq!(h.king_wen(), kw);
        assert_eq!(h.symbol().to_string(), f[1], "{kw}");
        assert_eq!(h.name(), f[2], "{kw}");
        assert_eq!(bits_text(h), f[4], "{kw}");
        assert_eq!(h.lower().name(), f[5], "{kw}");
        assert_eq!(h.upper().name(), f[6], "{kw}");
        assert_eq!(Hexagram::new(h.lower(), h.upper()), h, "{kw}");
        assert_eq!(Hexagram::from_bits(h.bits()), Some(h), "{kw}");
        let (palace, generation) = palace_of(h);
        assert_eq!(palace.name(), f[7], "{kw}");
        assert_eq!(generation.hanja(), f[8], "{kw}");
        assert_eq!(generation.shi().to_string(), f[9], "{kw}");
        assert_eq!(generation.ying().to_string(), f[10], "{kw}");
    }
    assert_eq!(rows, 64);
    assert_eq!(Hexagram::from_king_wen(0), None);
    assert_eq!(Hexagram::from_king_wen(65), None);
    assert_eq!(Hexagram::from_bits(64), None);
}

#[test]
fn palace_rows_follow_the_generation_order() {
    let rows: [(&str, [u8; 8]); 8] = [
        ("乾", [1, 44, 33, 12, 20, 23, 35, 14]),
        ("坎", [29, 60, 3, 63, 49, 55, 36, 7]),
        ("艮", [52, 22, 26, 41, 38, 10, 61, 53]),
        ("震", [51, 16, 40, 32, 46, 48, 28, 17]),
        ("巽", [57, 9, 37, 42, 25, 21, 27, 18]),
        ("離", [30, 56, 50, 64, 4, 59, 6, 13]),
        ("坤", [2, 24, 19, 11, 34, 43, 5, 8]),
        ("兌", [58, 47, 45, 31, 39, 15, 62, 54]),
    ];
    let generations = [
        "本宮", "一世", "二世", "三世", "四世", "五世", "遊魂", "歸魂",
    ];
    for (palace, numbers) in rows {
        for (kw, generation) in numbers.into_iter().zip(generations) {
            let (p, g) = palace_of(hex(kw));
            assert_eq!((p.name(), g.hanja()), (palace, generation), "{kw}");
        }
    }
}

#[test]
fn agrees_with_the_heluo_tables() {
    let luoshu = |t: Trigram| match t {
        Trigram::Kan => 1,
        Trigram::Kun => 2,
        Trigram::Zhen => 3,
        Trigram::Xun => 4,
        Trigram::Qian => 6,
        Trigram::Dui => 7,
        Trigram::Gen => 8,
        Trigram::Li => 9,
    };
    for kw in 1..=64 {
        let h = hex(kw);
        let (lower, upper) = (luoshu(h.lower()), luoshu(h.upper()));
        assert_eq!(get_king_wen_index(upper, lower), kw);
        for (i, line) in najia(h).iter().enumerate() {
            let (stem, branch) = get_najia_for_line(upper, lower, i as u8 + 1);
            assert_eq!(
                (line.stem, line.branch),
                (stem, branch),
                "{kw} line {}",
                i + 1
            );
        }
        let generation = palace_of(h).1;
        assert_eq!(get_se_ying_yao(kw), (generation.shi(), generation.ying()));
    }
}

#[test]
fn derived_hexagram_vectors() {
    // (input, nuclear, opposite, reverse)
    for (input, nuclear, opposite, reverse) in [
        (3, 23, 50, 4),
        (63, 64, 64, 64),
        (1, 1, 2, 1),
        (2, 2, 1, 2),
        (5, 38, 35, 6),
        (17, 53, 18, 18),
        (49, 44, 4, 50),
        (37, 64, 40, 38),
        (61, 27, 62, 61),
        (50, 43, 3, 49),
    ] {
        let h = hex(input);
        assert_eq!(h.nuclear().king_wen(), nuclear, "nuclear of {input}");
        assert_eq!(h.opposite().king_wen(), opposite, "opposite of {input}");
        assert_eq!(h.reverse().king_wen(), reverse, "reverse of {input}");
    }
}

#[test]
fn derived_hexagram_invariants() {
    let nuclear = [1, 2, 23, 24, 27, 28, 37, 38, 39, 40, 43, 44, 53, 54, 63, 64];
    for kw in 1..=64 {
        let h = hex(kw);
        assert_eq!(h.opposite().opposite(), h);
        assert_eq!(h.reverse().reverse(), h);
        assert!(nuclear.contains(&h.nuclear().king_wen()), "{kw}");
    }
}

#[test]
fn lookup_accepts_numbers_names_symbols_and_variants() {
    for (query, kw) in [("恆", 32), ("無妄", 25), ("遁", 33), ("49", 49), ("䷰", 49)] {
        assert_eq!(Hexagram::find(query), Some(hex(kw)), "{query}");
    }
    for kw in 1..=64 {
        let h = hex(kw);
        assert_eq!(Hexagram::find(&kw.to_string()), Some(h));
        assert_eq!(Hexagram::find(h.name()), Some(h));
        assert_eq!(Hexagram::find(&h.symbol().to_string()), Some(h));
    }
    let variants = "兑:兌 剥:剝 晋:晉 讼:訟 师:師 谦:謙 随:隨 蛊:蠱 临:臨 观:觀 贲:賁 复:復 颐:頤 \
                    大过:大過 小过:小過 离:離 大壮:大壯 损:損 渐:漸 归妹:歸妹 丰:豐 节:節 涣:渙 \
                    既济:既濟 未济:未濟";
    for pair in variants.split_whitespace() {
        let (input, canonical) = pair.split_once(':').expect("pair");
        assert_eq!(Hexagram::find(input), Hexagram::find(canonical), "{input}");
        assert!(Hexagram::find(input).is_some(), "{input}");
    }
    for query in ["Ko", "Khien", "qian", "0", "65", "+1", "", "乾坤"] {
        assert_eq!(Hexagram::find(query), None, "{query}");
    }
}

#[test]
fn a_hexagram_serialises_as_its_king_wen_number() {
    assert_eq!(serde_json::to_string(&hex(63)).expect("json"), "63");
    let back: Hexagram = serde_json::from_str("63").expect("json");
    assert_eq!(back, hex(63));
    assert!(serde_json::from_str::<Hexagram>("65").is_err());
}
