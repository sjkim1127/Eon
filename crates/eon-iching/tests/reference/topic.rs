use crate::support::calendar;
use eon_core::Gender;
use eon_iching::{
    build_chart, select_use, topic_targets, Cast, IChingError, Relative, Topic, UseSource,
    UseTarget,
};

#[test]
fn selection_vectors() {
    use Relative::{Officer, Offspring, Parent, Sibling, Wealth};
    use UseSource::{Calendar, Hidden, Visible};
    type Gods<'a> = [(Relative, &'a [u8]); 3];
    #[allow(clippy::type_complexity)]
    let cases: [(
        &str,
        [&str; 3],
        Relative,
        UseSource,
        &[u8],
        &[u8],
        (bool, bool),
        &[u8],
        Gods,
    ); 7] = [
        (
            "U1",
            ["777977", "辰", "戊申"],
            Parent,
            Visible,
            &[3, 6],
            &[4],
            (true, false),
            &[],
            [(Officer, &[4]), (Wealth, &[2]), (Offspring, &[1])],
        ),
        (
            "U2",
            ["877768", "申", "癸卯"],
            Officer,
            Visible,
            &[3, 5],
            &[5],
            (true, false),
            &[],
            [(Wealth, &[1, 6]), (Offspring, &[4]), (Sibling, &[])],
        ),
        (
            "U3",
            ["887777", "丑", "壬子"],
            Offspring,
            Calendar,
            &[],
            &[],
            (false, true),
            &[1],
            [(Sibling, &[3, 5]), (Parent, &[1, 6]), (Officer, &[2, 4])],
        ),
        (
            "U4",
            ["787887", "卯", "壬辰"],
            Parent,
            Hidden,
            &[],
            &[],
            (false, false),
            &[2],
            [(Officer, &[1, 6]), (Wealth, &[3, 5]), (Offspring, &[])],
        ),
        (
            "U5",
            ["877777", "午", "丙辰"],
            Wealth,
            Hidden,
            &[],
            &[],
            (false, false),
            &[2],
            [(Offspring, &[2]), (Sibling, &[3, 5]), (Parent, &[1, 6])],
        ),
        (
            "U6",
            ["877777", "寅", "甲辰"],
            Wealth,
            Calendar,
            &[],
            &[],
            (true, false),
            &[2],
            [(Offspring, &[2]), (Sibling, &[3, 5]), (Parent, &[1, 6])],
        ),
        (
            "U7",
            ["696888", "酉", "甲辰"],
            Sibling,
            Visible,
            &[5],
            &[3],
            (false, false),
            &[],
            [(Parent, &[6]), (Officer, &[2, 4]), (Wealth, &[3])],
        ),
    ];
    for (id, [values, month, day], relative, source, visible, changed, (m, d), hidden, gods) in
        cases
    {
        let chart = build_chart(
            &Cast::parse_lines(values).expect("values"),
            calendar(month, day),
        );
        let s = select_use(&chart, UseTarget::Relative(relative), &[]);
        assert_eq!(s.relative, relative, "{id}");
        assert_eq!(s.source, source, "{id}");
        assert_eq!(s.visible, visible, "{id}");
        assert_eq!(s.changed, changed, "{id}");
        assert_eq!((s.month, s.day), (m, d), "{id}");
        assert_eq!(s.hidden, hidden, "{id}");
        for (god, (relative, positions)) in [&s.yuan, &s.ji, &s.chou].into_iter().zip(gods) {
            assert_eq!(god.relative, relative, "{id}");
            assert_eq!(god.positions, positions, "{id}");
        }
    }
}

#[test]
fn subject_and_object_select_their_line() {
    // V-E1: 世 is line 3 (官鬼), 應 is line 6 (妻財).
    let chart = build_chart(
        &Cast::parse_lines("877768").expect("values"),
        calendar("申", "癸卯"),
    );
    let s = select_use(
        &chart,
        UseTarget::Subject,
        &[UseTarget::Object, UseTarget::Relative(Relative::Officer)],
    );
    assert_eq!(s.relative, Relative::Officer);
    assert_eq!(s.source, UseSource::Visible);
    assert_eq!(s.visible, [3]);
    assert!(s.changed.is_empty() && s.hidden.is_empty());
    assert_eq!(
        s.secondary,
        [
            (UseTarget::Object, vec![6]),
            (UseTarget::Relative(Relative::Officer), vec![3, 5]),
        ]
    );
    let o = select_use(&chart, UseTarget::Object, &[]);
    assert_eq!((o.relative, o.visible), (Relative::Wealth, vec![6]));
}

#[test]
fn topic_table() {
    use Relative::{Officer, Offspring, Parent, Sibling, Wealth};
    let r = UseTarget::Relative;
    let (s, o) = (UseTarget::Subject, UseTarget::Object);
    let male = Some(Gender::Male);
    let female = Some(Gender::Female);
    for (topic, gender, primary, secondary) in [
        (Topic::Oneself, None, s, vec![]),
        (Topic::Parents, None, r(Parent), vec![]),
        (Topic::Siblings, None, r(Sibling), vec![]),
        (Topic::Children, None, r(Offspring), vec![]),
        (Topic::Spouse, male, r(Wealth), vec![o]),
        (Topic::Spouse, female, r(Officer), vec![o]),
        (Topic::Wealth, None, r(Wealth), vec![]),
        (Topic::LostProperty, None, r(Wealth), vec![]),
        (Topic::Career, None, r(Officer), vec![r(Parent)]),
        (Topic::Exam, None, r(Officer), vec![r(Parent)]),
        (Topic::Documents, None, r(Parent), vec![]),
        (Topic::Residence, None, r(Parent), vec![]),
        (Topic::Travel, None, s, vec![o]),
        (Topic::Illness, None, s, vec![r(Officer)]),
        (Topic::Medicine, None, r(Offspring), vec![]),
        (Topic::Pregnancy, None, r(Offspring), vec![]),
        (Topic::Litigation, None, s, vec![o, r(Officer)]),
    ] {
        assert_eq!(
            topic_targets(topic, gender).expect("targets"),
            (primary, secondary),
            "{topic:?}"
        );
    }
    assert!(matches!(
        topic_targets(Topic::Spouse, None),
        Err(IChingError::MissingGender)
    ));
}
