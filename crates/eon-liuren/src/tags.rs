//! 課體: structural predicates on a cast board, in a fixed order.

use eon_saju::{EarthlyBranch, GanZi, Polarity};

use crate::core::{lodge, named_enum, shift, xun_head, General};
use crate::lessons::{Lesson, LessonRelation};
use crate::plate::Plate;
use crate::stars::{ding_spirit, heavenly_horse};
use crate::transmissions::{Method, Selection};

named_enum! {
    /// A structural name of the board. None of them is a judgment.
    Tag {
        #[default]
        YuanTai => "元胎",
        JiaSe => "稼穡",
        YanShang => "炎上",
        QuZhi => "曲直",
        CongGe => "從革",
        RunXia => "潤下",
        JinLianRu => "進連茹",
        TuiLianRu => "退連茹",
        ShunJianZhuan => "順間傳",
        NiJianZhuan => "逆間傳",
        LiuYang => "六陽",
        LiuYin => "六陰",
        WuLu => "無祿",
        JueSi => "絕嗣",
        ZhanGuan => "斬關",
        BiKou => "閉口",
        XuanGai => "軒蓋",
        ZhuoLun => "斫輪",
        ZhuYin => "鑄印",
        YouZi => "游子",
        SanJiao => "三交",
        LiDe => "勵德",
        TianWang => "天網",
        SanQi => "三奇",
        LiuYi => "六儀",
        HuiHuan => "回環",
        WeiBoBuXiu => "帷薄不修",
        WuYi => "無依",
    }
}

pub(crate) struct Board<'a> {
    pub day: GanZi,
    pub hour: EarthlyBranch,
    pub month: EarthlyBranch,
    pub plate: &'a Plate,
    pub lessons: &'a [Lesson; 4],
    pub selection: &'a Selection,
}

pub(crate) fn tags(board: &Board<'_>) -> Vec<Tag> {
    use EarthlyBranch as B;

    let Board {
        day,
        hour,
        month,
        plate,
        lessons,
        selection,
    } = *board;
    let transmissions = selection.branches;
    let [first, middle, last] = transmissions;
    let generals = transmissions.map(|b| plate.general(b));
    let head = xun_head(day);
    let tail = shift(head, 9);

    let every = |class: fn(EarthlyBranch) -> bool| transmissions.iter().all(|&b| class(b));
    // 孟 寅申巳亥, 仲 子午卯酉, 季 辰戌丑未.
    let meng = |b: EarthlyBranch| matches!(b.index(), 2 | 5 | 8 | 11);
    let zhong = |b: EarthlyBranch| matches!(b.index(), 0 | 3 | 6 | 9);
    let ji = |b: EarthlyBranch| matches!(b.index(), 1 | 4 | 7 | 10);
    let distinct = first != middle && first != last && middle != last;
    // Three different members of one trine.
    let trine = |member: EarthlyBranch| {
        distinct
            && transmissions
                .iter()
                .all(|b| b.index() % 4 == member.index() % 4)
    };
    let steps = |step: i32| middle == shift(first, step) && last == shift(middle, step);
    let parity = |polarity: Polarity| {
        lessons
            .iter()
            .map(|l| l.upper)
            .chain(transmissions)
            .all(|b| b.polarity() == polarity)
    };
    let all_lessons = |relation: LessonRelation| lessons.iter().all(|l| l.relation == relation);
    let stem = day.stem.element();
    // The 奇 of the 旬: 丑 for 甲子 and 甲戌, 子 for 甲申 and 甲午, 亥 for 甲辰 and 甲寅.
    let wonder = match head {
        B::Zi | B::Xu => B::Chou,
        B::Shen | B::Wu => B::Zi,
        _ => B::Hai,
    };
    let table = [
        (Tag::YuanTai, every(meng)),
        (Tag::JiaSe, every(ji) && distinct),
        (Tag::YanShang, trine(B::Yin)),
        (Tag::QuZhi, trine(B::Mao)),
        (Tag::CongGe, trine(B::Chou)),
        (Tag::RunXia, trine(B::Zi)),
        (Tag::JinLianRu, steps(1)),
        (Tag::TuiLianRu, steps(-1)),
        (Tag::ShunJianZhuan, steps(2)),
        (Tag::NiJianZhuan, steps(-2)),
        (Tag::LiuYang, parity(Polarity::Yang)),
        (Tag::LiuYin, parity(Polarity::Yin)),
        (Tag::WuLu, all_lessons(LessonRelation::UpperControls)),
        (Tag::JueSi, all_lessons(LessonRelation::LowerControls)),
        (
            Tag::ZhanGuan,
            matches!(first, B::Chen | B::Xu)
                && (plate.under(first) == lodge(day.stem) || plate.under(first) == day.branch),
        ),
        (
            Tag::BiKou,
            (first == tail && plate.under(first) == head)
                || (generals[0] == General::XuanWu
                    && (first == head || plate.under(first) == head)),
        ),
        (
            Tag::XuanGai,
            first == B::Wu && matches!((middle, last), (B::Mao, B::Zi) | (B::Zi, B::Mao)),
        ),
        (
            Tag::ZhuoLun,
            first == B::Mao && matches!(plate.under(first), B::Shen | B::Xu),
        ),
        (
            Tag::ZhuYin,
            transmissions.contains(&B::Xu) && plate.under(B::Xu) == B::Si,
        ),
        (
            Tag::YouZi,
            every(ji) && (first == ding_spirit(day) || first == heavenly_horse(month)),
        ),
        (
            Tag::SanJiao,
            zhong(day.branch)
                && zhong(lessons[2].upper)
                && every(zhong)
                && generals
                    .iter()
                    .any(|g| matches!(g, General::TaiYin | General::LiuHe)),
        ),
        (Tag::LiDe, matches!(plate.nobleman.ground, B::Mao | B::You)),
        (
            Tag::TianWang,
            hour.element().controls() == stem && first.element().controls() == stem,
        ),
        (Tag::SanQi, transmissions.contains(&wonder)),
        (Tag::LiuYi, transmissions.contains(&head)),
        (
            Tag::HuiHuan,
            transmissions
                .iter()
                .all(|&b| lessons.iter().any(|l| l.upper == b)),
        ),
        (
            Tag::WeiBoBuXiu,
            selection.method == Method::BaZhuan
                && generals
                    .iter()
                    .any(|g| matches!(g, General::TianHou | General::LiuHe | General::XuanWu)),
        ),
        (
            Tag::WuYi,
            selection.method == Method::FanYin
                && lessons.iter().any(|l| {
                    matches!(
                        l.relation,
                        LessonRelation::UpperControls | LessonRelation::LowerControls
                    )
                }),
        ),
    ];
    table
        .into_iter()
        .filter_map(|(tag, holds)| holds.then_some(tag))
        .collect()
}
