//! The complete small sets: 伏吟, 別責, 井欄射, 昴星, 八專 and 杜傳.

use eon_liuren::{Method, Pattern};

use crate::support::{board, branch_str, day, offset_of, sixty_days, transmissions};

const FU_YIN: &str = include_str!("data/fu_yin.txt");
const BIE_ZE: &str = include_str!("data/bie_ze.txt");
const JING_LAN: &str = include_str!("data/jing_lan.txt");
const MAO_XING: &str = include_str!("data/mao_xing.txt");
const BA_ZHUAN_REMOTE: &str = include_str!("data/ba_zhuan_remote.txt");

#[test]
fn fu_yin_of_all_sixty_days() {
    let mut expected = std::collections::BTreeMap::new();
    for line in FU_YIN.lines() {
        let line = line.split('#').next().expect("text");
        // Day names (or `X*` for every day of a stem) followed by their transmissions.
        let words: Vec<&str> = line.split_whitespace().collect();
        let mut pending: Vec<&str> = Vec::new();
        for word in words {
            if word.chars().count() == 3 {
                for name in pending.drain(..) {
                    let days: Vec<_> = match name.strip_suffix('*') {
                        Some(stem) => sixty_days().filter(|d| d.stem.hanja() == stem).collect(),
                        None => vec![day(name)],
                    };
                    for d in days {
                        let key = format!("{}{}", d.stem.hanja(), d.branch.hanja());
                        assert!(expected.insert(key, word).is_none(), "{name}");
                    }
                }
            } else {
                pending.push(word);
            }
        }
        assert!(pending.is_empty(), "{line}");
    }
    assert_eq!(expected.len(), 60);
    for (name, result) in expected {
        let chart = board(day(&name), 0);
        assert_eq!(chart.method, Method::FuYin);
        assert_eq!(transmissions(&chart), result, "{name}");
    }
}

/// Rows of `day 干上X transmissions` triples.
fn triples(text: &str) -> Vec<(&str, &str, &str)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .chunks(3)
        .map(|w| (w[0], w[1].strip_prefix("干上").expect("干上"), w[2]))
        .collect()
}

fn check_complete(text: &str, count: usize, member: impl Fn(&eon_liuren::LiurenChart) -> bool) {
    let list = triples(text);
    assert_eq!(list.len(), count);
    for &(name, top, result) in &list {
        let d = day(name);
        let chart = board(d, offset_of(d, branch_str(top)));
        assert!(member(&chart), "{name} 干上{top}: {:?}", chart.pattern);
        assert_eq!(transmissions(&chart), result, "{name} 干上{top}");
    }
    let total = sixty_days()
        .flat_map(|d| (0..12).map(move |o| board(d, o)))
        .filter(member)
        .count();
    assert_eq!(total, count);
}

#[test]
fn all_nine_bie_ze_boards() {
    check_complete(BIE_ZE, 9, |c| c.method == Method::BieZe);
}

#[test]
fn all_six_jing_lan_boards() {
    check_complete(JING_LAN, 6, |c| c.pattern == Pattern::JingLan);
}

#[test]
fn all_sixteen_mao_xing_boards() {
    check_complete(MAO_XING, 16, |c| c.method == Method::MaoXing);
}

#[test]
fn ba_zhuan_ignores_remote_overcoming() {
    let list = triples(BA_ZHUAN_REMOTE);
    assert_eq!(list.len(), 7);
    for (name, top, result) in list {
        let d = day(name);
        let chart = board(d, offset_of(d, branch_str(top)));
        assert_eq!(chart.method, Method::BaZhuan, "{name} 干上{top}");
        assert_eq!(transmissions(&chart), result, "{name} 干上{top}");
    }
}

#[test]
fn blocked_transmission_marks_eighteen_fu_yin_boards() {
    let blocked: Vec<i32> = sixty_days()
        .flat_map(|d| (0..12).map(move |o| (d, o)))
        .filter(|&(d, o)| board(d, o).blocked_transmission)
        .map(|(_, o)| o)
        .collect();
    assert_eq!(blocked.len(), 18);
    assert!(blocked.iter().all(|&o| o == 0));
}
