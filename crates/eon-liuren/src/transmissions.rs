//! 三傳 by the nine methods (九宗門), after 《六壬大全》 卷一 and 卷七.

use eon_saju::{EarthlyBranch, GanZi, Polarity};

use crate::core::{lodge, named_enum, post_horse, punishes, shift, SheHaiRule};
use crate::lessons::{Lesson, LessonRelation};
use crate::plate::Plate;

named_enum! {
    /// The method that gave the transmissions.
    Method {
        #[default]
        ZeiKe => "賊剋",
        BiYong => "比用",
        SheHai => "涉害",
        YaoKe => "遙剋",
        MaoXing => "昴星",
        BieZe => "別責",
        BaZhuan => "八專",
        FuYin => "伏吟",
        FanYin => "返吟",
    }
}

named_enum! {
    /// The pattern name within a method.
    Pattern {
        #[default]
        ChongShen => "重審",
        YuanShou => "元首",
        ZhiYi => "知一",
        SheHai => "涉害",
        JianJi => "見機",
        ChaWei => "察微",
        ZhuiXia => "綴瑕",
        HaoShi => "蒿矢",
        TanShe => "彈射",
        HuShi => "虎視",
        DongShe => "冬蛇掩目",
        BieZe => "別責",
        BaZhuan => "八專",
        DuZu => "獨足",
        ZiRen => "自任",
        ZiXin => "自信",
        JingLan => "井欄射",
    }
}

pub(crate) struct Selection {
    pub method: Method,
    pub pattern: Pattern,
    /// 杜傳: the first transmission of a 伏吟 board punishes itself.
    pub blocked: bool,
    pub branches: [EarthlyBranch; 3],
}

fn found(method: Method, pattern: Pattern, branches: [EarthlyBranch; 3]) -> Selection {
    Selection {
        method,
        pattern,
        blocked: false,
        branches,
    }
}

/// Initial, middle and final, each riding the one before it.
fn chain(plate: &Plate, first: EarthlyBranch) -> [EarthlyBranch; 3] {
    let middle = plate.heaven(first);
    [first, middle, plate.heaven(middle)]
}

fn is_yang_day(day: GanZi) -> bool {
    day.stem.polarity() == Polarity::Yang
}

/// 比: the parity of `branch` matches that of the day stem.
fn matches_day(branch: EarthlyBranch, day: GanZi) -> bool {
    branch.polarity() == day.stem.polarity()
}

fn unique(branches: impl Iterator<Item = EarthlyBranch>) -> Vec<EarthlyBranch> {
    let mut out = Vec::new();
    for b in branches {
        if !out.contains(&b) {
            out.push(b);
        }
    }
    out
}

/// The elements met at a ground position: its branch and the stems lodged there.
fn elements_at(position: EarthlyBranch) -> impl Iterator<Item = eon_saju::Element> {
    std::iter::once(position.element()).chain(
        eon_saju::HeavenlyStem::ALL
            .into_iter()
            .filter(move |&s| lodge(s) == position)
            .map(|s| s.element()),
    )
}

/// Harm met walking forward from the ground of `x` to its home, both ends excluded.
fn depth(plate: &Plate, x: EarthlyBranch, kind: LessonRelation) -> usize {
    let start = plate.under(x);
    let distance = (i32::from(x.index()) - i32::from(start.index())).rem_euclid(12);
    (1..distance)
        .flat_map(|step| elements_at(shift(start, step)))
        .filter(|&e| {
            if kind == LessonRelation::LowerControls {
                e.controls() == x.element()
            } else {
                x.element().controls() == e
            }
        })
        .count()
}

/// 涉害 among `candidates`.
fn she_hai(
    plate: &Plate,
    day: GanZi,
    lessons: &[Lesson; 4],
    candidates: &[EarthlyBranch],
    kind: LessonRelation,
    rule: SheHaiRule,
) -> (EarthlyBranch, Pattern) {
    let mut pool = candidates.to_vec();
    if rule == SheHaiRule::Depth {
        let deepest = pool.iter().map(|&x| depth(plate, x, kind)).max();
        pool.retain(|&x| Some(depth(plate, x, kind)) == deepest);
        if let [only] = pool[..] {
            return (only, Pattern::SheHai);
        }
    }
    // 孟 (index % 3 == 2) before 仲 (0) before 季 (1), by the ground below.
    for (class, pattern) in [
        (2, Pattern::JianJi),
        (0, Pattern::ChaWei),
        (1, Pattern::ZhuiXia),
    ] {
        let kept: Vec<EarthlyBranch> = pool
            .iter()
            .copied()
            .filter(|&x| plate.under(x).index() % 3 == class)
            .collect();
        if let [only] = kept[..] {
            return (only, pattern);
        }
        if !kept.is_empty() {
            pool = kept;
            break;
        }
    }
    let order: [usize; 4] = if is_yang_day(day) {
        [0, 1, 2, 3]
    } else {
        [2, 3, 0, 1]
    };
    let first = order
        .iter()
        .map(|&i| lessons[i])
        .find(|l| l.relation == kind && pool.contains(&l.upper))
        .map_or(pool[0], |l| l.upper);
    (first, Pattern::ZhuiXia)
}

/// 賊剋, 比用 and 涉害: the choice among overcoming lessons; `None` without any.
fn direct(
    plate: &Plate,
    day: GanZi,
    lessons: &[Lesson; 4],
    rule: SheHaiRule,
) -> Option<(Method, Pattern, EarthlyBranch)> {
    // 下賊上 always wins over 上剋下.
    let kind = [LessonRelation::LowerControls, LessonRelation::UpperControls]
        .into_iter()
        .find(|&kind| lessons.iter().any(|l| l.relation == kind))?;
    let candidates = unique(
        lessons
            .iter()
            .filter(|l| l.relation == kind)
            .map(|l| l.upper),
    );
    if let [only] = candidates[..] {
        let pattern = if kind == LessonRelation::LowerControls {
            Pattern::ChongShen
        } else {
            Pattern::YuanShou
        };
        return Some((Method::ZeiKe, pattern, only));
    }
    let matching: Vec<EarthlyBranch> = candidates
        .iter()
        .copied()
        .filter(|&x| matches_day(x, day))
        .collect();
    if let [only] = matching[..] {
        return Some((Method::BiYong, Pattern::ZhiYi, only));
    }
    let pool = if matching.is_empty() {
        &candidates
    } else {
        &matching
    };
    let (chosen, pattern) = she_hai(plate, day, lessons, pool, kind, rule);
    Some((Method::SheHai, pattern, chosen))
}

/// 遙剋 over lessons 2, 3 and 4.
fn remote(day: GanZi, lessons: &[Lesson; 4]) -> Option<(Pattern, EarthlyBranch)> {
    let stem = day.stem.element();
    let uppers = || lessons[1..].iter().map(|l| l.upper);
    let mut pattern = Pattern::HaoShi;
    let mut candidates = unique(uppers().filter(|u| u.element().controls() == stem));
    if candidates.is_empty() {
        pattern = Pattern::TanShe;
        candidates = unique(uppers().filter(|u| stem.controls() == u.element()));
    }
    if candidates.len() > 1 {
        candidates.retain(|&c| matches_day(c, day));
        debug_assert_eq!(candidates.len(), 1, "one remote candidate matches the day");
    }
    candidates.first().map(|&c| (pattern, c))
}

/// 伏吟 (offset 0): 刑 and 沖 replace the chain.
fn fu_yin(
    day: GanZi,
    lessons: &[Lesson; 4],
    direct: Option<(Method, Pattern, EarthlyBranch)>,
) -> Selection {
    let (on_stem, on_branch) = (lessons[0].upper, lessons[2].upper);
    let (pattern, first, from_stem) = match direct {
        Some((_, pattern, _)) => (pattern, on_stem, true),
        None if is_yang_day(day) => (Pattern::ZiRen, on_stem, true),
        None => (Pattern::ZiXin, on_branch, false),
    };
    let blocked = punishes(first) == first;
    let middle = if !blocked {
        punishes(first)
    } else if from_stem {
        on_branch
    } else {
        on_stem
    };
    let last = if punishes(middle) == middle || punishes(middle) == first {
        shift(middle, 6)
    } else {
        punishes(middle)
    };
    Selection {
        blocked,
        ..found(Method::FuYin, pattern, [first, middle, last])
    }
}

pub(crate) fn select(
    plate: &Plate,
    day: GanZi,
    lessons: &[Lesson; 4],
    rule: SheHaiRule,
) -> Selection {
    let direct = direct(plate, day, lessons, rule);
    let [first, _, third, fourth] = lessons.map(|l| l.upper);

    if plate.offset == 0 {
        return fu_yin(day, lessons, direct);
    }
    if plate.offset == 6 {
        return match direct {
            Some((_, pattern, x)) => found(Method::FanYin, pattern, chain(plate, x)),
            None => found(
                Method::FanYin,
                Pattern::JingLan,
                [post_horse(day.branch), third, first],
            ),
        };
    }
    if let Some((method, pattern, x)) = direct {
        return found(method, pattern, chain(plate, x));
    }

    let eight_day = lodge(day.stem) == day.branch;
    if !eight_day {
        if let Some((pattern, x)) = remote(day, lessons) {
            return found(Method::YaoKe, pattern, chain(plate, x));
        }
    }
    if eight_day {
        let initial = if is_yang_day(day) {
            shift(first, 2)
        } else {
            shift(fourth, -2)
        };
        let pattern = if initial == first {
            Pattern::DuZu
        } else {
            Pattern::BaZhuan
        };
        return found(Method::BaZhuan, pattern, [initial, first, first]);
    }

    let distinct = (0..4)
        .filter(|&i| {
            !lessons[..i]
                .iter()
                .any(|l| l.upper == lessons[i].upper && l.ground == lessons[i].ground)
        })
        .count();
    if distinct == 3 {
        let initial = if is_yang_day(day) {
            let partner = eon_saju::HeavenlyStem::from_index(i32::from(day.stem.index()) + 5);
            plate.heaven(lodge(partner))
        } else {
            // The next member of the day branch's 三合.
            shift(day.branch, 4)
        };
        return found(Method::BieZe, Pattern::BieZe, [initial, first, first]);
    }
    let you = EarthlyBranch::You;
    if is_yang_day(day) {
        found(
            Method::MaoXing,
            Pattern::HuShi,
            [plate.heaven(you), third, first],
        )
    } else {
        found(
            Method::MaoXing,
            Pattern::DongShe,
            [plate.under(you), first, third],
        )
    }
}
