//! The exhaustive 720-board tables: rows are the sixty days, columns the offsets 0..11.

use eon_liuren::{LiurenOptions, Method, SheHaiRule};

use crate::sha256;
use crate::support::{board, board_with, day, sixty_days, transmissions};

const TRANSMISSIONS: &str = include_str!("data/transmissions.txt");
const METHODS: &str = include_str!("data/methods.txt");
const MENG_ZHONG_JI: &str = include_str!("data/meng_zhong_ji_changes.txt");
const START_INCLUSIVE: &str = include_str!("data/start_inclusive_regressions.txt");

fn letter(method: Method) -> char {
    match method {
        Method::ZeiKe => 'Z',
        Method::BiYong => 'B',
        Method::SheHai => 'S',
        Method::YaoKe => 'Y',
        Method::MaoXing => 'M',
        Method::BieZe => 'E',
        Method::BaZhuan => '8',
        Method::FuYin => 'F',
        Method::FanYin => 'R',
    }
}

fn transmission_table(options: LiurenOptions) -> String {
    sixty_days()
        .map(|d| {
            let cells: Vec<String> = (0..12)
                .map(|offset| transmissions(&board_with(d, offset, options)))
                .collect();
            format!(
                "{}{} {}\n",
                d.stem.hanja(),
                d.branch.hanja(),
                cells.join(" ")
            )
        })
        .collect()
}

fn meng_zhong_ji() -> LiurenOptions {
    LiurenOptions {
        she_hai: SheHaiRule::MengZhongJi,
        ..LiurenOptions::default()
    }
}

/// `(day, offset, first, second)` quadruples of the two difference lists.
fn changes(text: &str) -> Vec<(&str, usize, &str, &str)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .chunks(4)
        .map(|w| (w[0], w[1].parse().expect("offset"), w[2], w[3]))
        .collect()
}

#[test]
fn data_files_match_their_published_hashes() {
    assert_eq!(
        sha256::hex(TRANSMISSIONS.as_bytes()),
        "073c9556b679e97000ec376c1511ed0eb7df1505627cac4af0a7dc288d3f8f0a"
    );
    assert_eq!(
        sha256::hex(METHODS.as_bytes()),
        "740541b737463d7491ef17b45956f79b21df95b8a0692a0c0e0bd73037996a85"
    );
}

#[test]
fn every_board_has_the_tabulated_transmissions() {
    for (actual, expected) in transmission_table(LiurenOptions::default())
        .lines()
        .zip(TRANSMISSIONS.lines())
    {
        assert_eq!(actual, expected);
    }
    assert_eq!(transmission_table(LiurenOptions::default()), TRANSMISSIONS);
}

#[test]
fn every_board_has_the_tabulated_method() {
    let table: String = sixty_days()
        .map(|d| {
            let row: String = (0..12).map(|o| letter(board(d, o).method)).collect();
            format!("{}{} {row}\n", d.stem.hanja(), d.branch.hanja())
        })
        .collect();
    for (actual, expected) in table.lines().zip(METHODS.lines()) {
        assert_eq!(actual, expected);
    }
    assert_eq!(table, METHODS);
}

#[test]
fn method_totals() {
    let mut totals = std::collections::BTreeMap::new();
    for d in sixty_days() {
        for offset in 0..12 {
            *totals.entry(letter(board(d, offset).method)).or_insert(0) += 1;
        }
    }
    let expected = [
        ('Z', 337),
        ('B', 81),
        ('S', 76),
        ('Y', 65),
        ('F', 60),
        ('R', 60),
        ('M', 16),
        ('8', 16),
        ('E', 9),
    ];
    assert_eq!(totals, expected.into_iter().collect());
}

#[test]
fn meng_zhong_ji_changes_exactly_seventeen_boards() {
    let mut rows: Vec<Vec<String>> = TRANSMISSIONS
        .lines()
        .map(|line| line.split(' ').map(str::to_string).collect())
        .collect();
    let list = changes(MENG_ZHONG_JI);
    assert_eq!(list.len(), 17);
    for (name, offset, default, alternative) in list {
        let row = rows.iter_mut().find(|r| r[0] == name).expect("day row");
        assert_eq!(row[offset + 1], default, "{name} {offset}");
        row[offset + 1] = alternative.to_string();
    }
    let expected: String = rows.iter().map(|r| r.join(" ") + "\n").collect();
    assert_eq!(
        sha256::hex(expected.as_bytes()),
        "31b7b3e08ef2e11b859c30c60125ec6f48415503c1371815cf38905ab4a0864c"
    );
    assert_eq!(transmission_table(meng_zhong_ji()), expected);
}

#[test]
fn the_she_hai_count_excludes_the_start_position() {
    let list = changes(START_INCLUSIVE);
    assert_eq!(list.len(), 6);
    for (name, offset, correct, wrong) in list {
        let got = transmissions(&board(day(name), offset as i32));
        assert_eq!(got, correct, "{name} {offset}");
        assert_ne!(got, wrong, "{name} {offset}");
    }
}
