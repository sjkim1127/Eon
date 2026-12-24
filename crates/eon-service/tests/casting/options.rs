use eon_core::Gender;
use eon_saju::{EarthlyBranch, GanZi};
use eon_service::dto::{
    AnalysisInput, CastMethod, CastingAnalysisInput, TextSelection, Topic, UseTarget,
};
use eon_service::facade::{analyze_casting, hexagram_reference};
use eon_service::ServiceError;

fn lines() -> CastingAnalysisInput {
    CastingAnalysisInput::new(CastMethod::Lines("789678".to_string()))
}

fn numbers(first: u64, second: Option<u64>, add_hour: bool) -> CastingAnalysisInput {
    CastingAnalysisInput::new(CastMethod::Numbers {
        first,
        second,
        add_hour,
    })
}

fn moment() -> AnalysisInput {
    AnalysisInput::new(2024, 3, 15, 10, 0, "Asia/Seoul", 37.5665, 126.978)
}

/// 卯月 戊寅日.
fn with_calendar(input: CastingAnalysisInput) -> CastingAnalysisInput {
    input
        .with_month_branch(EarthlyBranch::Mao)
        .with_day(GanZi::from_index(14))
}

fn rejected(input: CastingAnalysisInput, word: &str) {
    match analyze_casting(input.clone()) {
        Err(ServiceError::InvalidInput(message)) => {
            assert!(message.contains(word), "{message:?} lacks {word:?}")
        }
        other => panic!("{input:?}: expected an error, got {other:?}"),
    }
}

#[test]
fn a_cast_without_calendar() {
    let out = analyze_casting(lines()).expect("cast");
    assert_eq!(out.method, "lines");
    assert_eq!(out.lines, [7, 8, 9, 6, 7, 8]);
    assert_eq!(out.moving_lines, [3, 4]);
    let numbers = [
        out.primary.number,
        out.changed.as_ref().expect("changed").number,
        out.nuclear.number,
        out.opposite.number,
        out.reverse.number,
    ];
    assert_eq!(numbers, [63, 17, 64, 64, 64]);
    assert_eq!(out.primary.bits, "101010");
    assert!(out.meta.is_none() && out.calendar.is_none() && out.meihua.is_none());
    assert!(out.liuyao.is_none() && out.selection.is_none());
    // Chinese texts by default: primary, then changed.
    assert_eq!(out.texts.len(), 2);
    assert!(out.texts[0].zh.is_some() && out.texts[0].en.is_none());
    assert_eq!(out.texts[1].number, 17);
    for (selection, expected) in [
        (TextSelection::None, (0, false, false)),
        (TextSelection::En, (2, false, true)),
        (TextSelection::Both, (2, true, true)),
    ] {
        let out = analyze_casting(lines().with_texts(selection)).expect("cast");
        let first = out.texts.first();
        assert_eq!(
            (
                out.texts.len(),
                first.is_some_and(|t| t.zh.is_some()),
                first.is_some_and(|t| t.en.is_some())
            ),
            expected,
            "{selection:?}"
        );
    }
}

#[test]
fn liu_yao_from_an_explicit_month_and_day() {
    let out = analyze_casting(with_calendar(lines()).with_topic(Topic::Career)).expect("chart");
    let chart = out.liuyao.expect("liuyao");
    assert_eq!(chart.palace.name(), "坎");
    assert_eq!((chart.shi, chart.ying), (3, 6));
    assert!(out.meta.is_none());
    let calendar = out.calendar.expect("calendar");
    assert!(calendar.lunar.is_none() && calendar.hour_branch.is_none());
    assert_eq!(calendar.void_branches.expect("void")[0].hanja(), "申");
    let selection = out.selection.expect("selection");
    assert_eq!(selection.secondary.len(), 1);
    // An explicit target implies Liu Yao and replaces the primary target of the topic.
    let out = analyze_casting(
        with_calendar(lines())
            .with_topic(Topic::Spouse)
            .with_use_target(UseTarget::Subject),
    )
    .expect("chart");
    let selection = out.selection.expect("selection");
    assert_eq!(selection.target, UseTarget::Subject);
    assert_eq!(selection.secondary, [(UseTarget::Object, vec![6])]);
    let out = analyze_casting(
        with_calendar(lines())
            .with_topic(Topic::Spouse)
            .with_gender(Gender::Female),
    )
    .expect("chart");
    assert_eq!(out.selection.expect("selection").relative.hanja(), "官鬼");
}

#[test]
fn hour_branch_replaces_the_moment_for_number_methods() {
    let out = analyze_casting(numbers(10, None, false).with_hour_branch(EarthlyBranch::Mao))
        .expect("cast");
    assert_eq!((out.method.as_str(), out.primary.number), ("numbers", 17));
    assert_eq!(out.meihua.expect("meihua").moving_line, 2);
    assert_eq!(
        out.calendar.expect("calendar").hour_branch,
        Some(EarthlyBranch::Mao)
    );
    let out = analyze_casting(
        CastingAnalysisInput::new(CastMethod::Sound(10)).with_hour_branch(EarthlyBranch::Mao),
    )
    .expect("cast");
    assert_eq!((out.method.as_str(), out.primary.number), ("sound", 47));
    // 丈尺占 needs no hour.
    let out = analyze_casting(numbers(3, Some(5), false)).expect("cast");
    assert_eq!(out.primary.number, 50);
    assert!(out.calendar.is_none());
    // The number methods can take a Liu Yao calendar too.
    let out =
        analyze_casting(with_calendar(numbers(3, Some(5), false)).with_liuyao(true)).expect("cast");
    assert!(out.liuyao.is_some() && out.meihua.is_some());
}

#[test]
fn seeded_and_coin_casts() {
    let out = analyze_casting(CastingAnalysisInput::new(CastMethod::Seed(42))).expect("seed");
    assert_eq!((out.method.as_str(), out.primary.number), ("seed", 43));
    let out = analyze_casting(CastingAnalysisInput::new(CastMethod::Coins(
        "322,332,333,222,333,332".to_string(),
    )))
    .expect("coins");
    assert_eq!((out.method.as_str(), out.primary.number), ("coins", 63));
}

#[test]
fn missing_conflicting_and_ineffective_options_are_errors() {
    rejected(
        CastingAnalysisInput::new(CastMethod::Lines("78967".to_string())),
        "invalid lines",
    );
    rejected(numbers(0, Some(1), false), "1 or more");
    rejected(CastingAnalysisInput::new(CastMethod::Time), "moment");
    rejected(numbers(10, None, false), "hour");
    rejected(numbers(1, Some(2), true), "hour");
    rejected(CastingAnalysisInput::new(CastMethod::Sound(1)), "hour");
    rejected(numbers(10, None, true), "add_hour");
    rejected(lines().with_liuyao(true), "month");
    rejected(lines().with_topic(Topic::Wealth), "month");
    rejected(lines().with_month_branch(EarthlyBranch::Mao), "together");
    rejected(with_calendar(lines()), "Liu Yao");
    rejected(
        with_calendar(lines()).with_liuyao(true).with_at(moment()),
        "not both",
    );
    rejected(lines().with_at(moment()), "no effect");
    rejected(numbers(1, Some(2), false).with_at(moment()), "no effect");
    rejected(
        numbers(1, None, false)
            .with_at(moment())
            .with_hour_branch(EarthlyBranch::Zi),
        "not both",
    );
    rejected(lines().with_hour_branch(EarthlyBranch::Zi), "no effect");
    rejected(lines().with_night_rat_hour(true), "no effect");
    rejected(lines().with_true_solar_time(false), "no effect");
    rejected(
        CastingAnalysisInput::new(CastMethod::Sound(1))
            .with_at(moment())
            .with_night_rat_hour(true),
        "no effect",
    );
    rejected(lines().with_gender(Gender::Male), "gender");
    rejected(with_calendar(lines()).with_topic(Topic::Spouse), "gender");
    rejected(
        CastingAnalysisInput::new(CastMethod::Time).with_at(moment().with_unknown_time(true)),
        "time of day",
    );
}

#[test]
fn hexagram_references() {
    let r = hexagram_reference("恆", TextSelection::Both).expect("恒");
    assert_eq!((r.hexagram.number, r.hexagram.name.as_str()), (32, "恒"));
    assert_eq!((r.palace.name(), r.shi, r.ying), ("震", 3, 6));
    let text = r.text.expect("text");
    assert!(text.zh.is_some() && text.en.is_some());
    assert!(hexagram_reference("1", TextSelection::None)
        .expect("乾")
        .text
        .is_none());
    assert!(matches!(
        hexagram_reference("Ko", TextSelection::Zh),
        Err(ServiceError::InvalidInput(_))
    ));
}
