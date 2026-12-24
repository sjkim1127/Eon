use eon_numerology::{
    birth_grid, calculate_numerology, calculate_numerology_ext, compare_numerology, essence_years,
    reduce_number, EssenceYear, GridLineKind, GridLineStatus, LetterTransit, NumerologyResult,
    NumerologySystem, TargetDate, TransitNameParts,
};

#[test]
fn life_period_cycles_follow_canonical_ages_and_preserve_masters() {
    // 1990-05-15 -> LP = 3 (m=5, d=6, y=1), age1 = 36 - 3 = 33, cycle2_end = 60.
    let res = calculate_numerology(1990, 5, 15, None, 2026);
    assert_eq!(res.life_period_cycles.len(), 3);
    assert_eq!(res.life_period_cycles[0].name, "Formative");
    assert_eq!(res.life_period_cycles[0].number, 5);
    assert_eq!(res.life_period_cycles[0].start_age, 0);
    assert_eq!(res.life_period_cycles[0].end_age, 33);

    assert_eq!(res.life_period_cycles[1].name, "Productive");
    assert_eq!(res.life_period_cycles[1].number, 6);
    assert_eq!(res.life_period_cycles[1].start_age, 33);
    assert_eq!(res.life_period_cycles[1].end_age, 60);

    assert_eq!(res.life_period_cycles[2].name, "Harvest");
    assert_eq!(res.life_period_cycles[2].number, 1);
    assert_eq!(res.life_period_cycles[2].start_age, 60);
    assert_eq!(res.life_period_cycles[2].end_age, 100);

    // Master month/day preserved: 1990-11-22 -> m=11, d=22, y=1 -> LP sum 34 -> 7, age1 = 29.
    let master = calculate_numerology(1990, 11, 22, None, 2026);
    assert_eq!(master.core.life_path, 7);
    assert_eq!(master.life_period_cycles[0].number, 11);
    assert_eq!(master.life_period_cycles[1].number, 22);
    assert_eq!(master.life_period_cycles[0].end_age, 29);
    assert_eq!(master.life_period_cycles[1].end_age, 56);
    assert_eq!(master.life_period_cycles[2].start_age, 56);
}

#[test]
fn planes_of_expression_and_subconscious_self_match_pythagorean_and_chaldean() {
    // JOHN DOE (Pythagorean): J1 O6 H8 N5 | D4 O6 E5
    // Mental {1,8}: J,H -> 2
    // Physical {4,5}: N,D,E -> 3
    // Emotional {2,3,6}: O,O -> 2
    // Intuitive {7,9}: none -> 0
    let pyth = calculate_numerology(1990, 5, 15, Some("John Doe"), 2026);
    let ni = pyth.name_insights.as_ref().unwrap();
    assert_eq!(ni.planes.mental, 2);
    assert_eq!(ni.planes.physical, 3);
    assert_eq!(ni.planes.emotional, 2);
    assert_eq!(ni.planes.intuitive, 0);
    assert_eq!(ni.planes.dominant, vec!["Physical"]);
    // Distinct values present: {1,4,5,6,8} -> 5
    assert_eq!(ni.subconscious_self, 5);

    // Pangram contains all 26 letters -> subconscious self = 9 (Pythagorean) or 8 (Chaldean).
    let pangram = "The quick brown fox jumps over the lazy dog";
    let p_pyth = calculate_numerology_ext(
        1990,
        5,
        15,
        Some(pangram),
        TargetDate::year_only(2026),
        NumerologySystem::Pythagorean,
    );
    let p_ni = p_pyth.name_insights.as_ref().unwrap();
    assert_eq!(p_ni.subconscious_self, 9);
    let total_letters: u32 =
        p_ni.planes.physical + p_ni.planes.mental + p_ni.planes.emotional + p_ni.planes.intuitive;
    assert_eq!(total_letters, 35); // alphabetic count of pangram

    let p_chal = calculate_numerology_ext(
        1990,
        5,
        15,
        Some(pangram),
        TargetDate::year_only(2026),
        NumerologySystem::Chaldean,
    );
    assert_eq!(p_chal.name_insights.as_ref().unwrap().subconscious_self, 8);
}

#[test]
fn bridge_numbers_use_reduced_single_digit_differences() {
    // 1990-05-15, "John Doe":
    // LP=3, Birthday=6, Expression=8, Soul Urge=8, Personality=9
    let res = calculate_numerology(1990, 5, 15, Some("John Doe"), 2026);
    assert_eq!(res.bridges.life_path_expression, Some(5)); // |3-8|
    assert_eq!(res.bridges.soul_urge_personality, Some(1)); // |8-9|
    assert_eq!(res.bridges.life_path_birthday, 3); // |3-6|

    // Master numbers reduce to single digits before diffing: 1990-11-22 -> LP=7, Birthday=22->4
    let no_name = calculate_numerology(1990, 11, 22, None, 2026);
    assert_eq!(no_name.bridges.life_path_expression, None);
    assert_eq!(no_name.bridges.soul_urge_personality, None);
    assert_eq!(no_name.bridges.life_path_birthday, 3); // |7-4|
}

#[test]
fn result_is_deterministic_and_roundtrips_json() {
    let a = calculate_numerology_ext(
        1988,
        12,
        29,
        Some("Ada Lovelace"),
        TargetDate::full(2026, 7, 4),
        NumerologySystem::Pythagorean,
    );
    let b = calculate_numerology_ext(
        1988,
        12,
        29,
        Some("Ada Lovelace"),
        TargetDate::full(2026, 7, 4),
        NumerologySystem::Pythagorean,
    );
    assert_eq!(a, b);
    let json = serde_json::to_string(&a).unwrap();
    let parsed: NumerologyResult = serde_json::from_str(&json).unwrap();
    assert_eq!(a, parsed);
    assert!(parsed.essence.is_some());
    assert_eq!(parsed.birth_grid.lines.len(), 8);
    assert!(json.contains("\"universalDay\"") && json.contains("\"birthGrid\""));

    // JSON written before the new fields existed stays readable.
    let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
    for key in [
        "universalYear",
        "universalMonth",
        "universalDay",
        "essence",
        "birthGrid",
    ] {
        old.as_object_mut().unwrap().remove(key);
    }
    let old: NumerologyResult = serde_json::from_value(old).unwrap();
    assert_eq!(old.universal_year, 0);
    assert_eq!(old.essence, None);
    assert!(old.birth_grid.lines.is_empty());

    let other = calculate_numerology(1990, 5, 15, Some("John Doe"), 2026);
    assert_eq!(
        compare_numerology(&a, &other).life_path.relation,
        compare_numerology(&other, &a).life_path.relation
    );
}

fn with_name(name: &str, system: NumerologySystem) -> NumerologyResult {
    calculate_numerology_ext(1990, 5, 15, Some(name), TargetDate::year_only(2026), system)
}

fn assert_same_as(name: &str, plain: &str) {
    for system in [NumerologySystem::Pythagorean, NumerologySystem::Chaldean] {
        assert_eq!(
            with_name(name, system),
            with_name(plain, system),
            "{name:?} must count like {plain:?} ({system})"
        );
    }
}

#[test]
fn accented_letters_count_as_their_base_letter() {
    // JOSE GARCIA: 1+6+1+5 + 7+1+9+3+9+1 = 43 -> 7; vowels O6 E5 A1 I9 A1 = 22.
    let res = with_name("Jos\u{e9} Garc\u{ed}a", NumerologySystem::Pythagorean);
    assert_eq!(res.core.expression, Some(7));
    assert_eq!(res.core.soul_urge, Some(22));

    assert_same_as("Jos\u{e9} Garc\u{ed}a", "Jose Garcia"); // precomposed
    assert_same_as("Jose\u{301} Garci\u{301}a", "Jose Garcia"); // decomposed
    assert_same_as("\u{c9}lodie \u{c5}str\u{f6}m", "Elodie Astrom"); // accented initials
    assert_same_as("Nguy\u{1ec5}n", "Nguyen"); // two stacked marks
}

#[test]
fn latin_letters_without_a_decomposition_are_transliterated() {
    assert_same_as("S\u{f8}ren \u{d8}rsted", "Soren Orsted");
    assert_same_as("\u{141}ukasz Paw\u{142}owski", "Lukasz Pawlowski");
    assert_same_as("\u{110}or\u{111}e", "Dorde");
    assert_same_as("Wei\u{df} WEI\u{1e9e}", "Weiss WEISS");
    assert_same_as("\u{c6}gir L\u{e6}rke", "AEgir Laerke");
    assert_same_as("\u{152}uvre C\u{153}ur", "OEuvre Coeur");
    assert_same_as("\u{de}\u{f3}r Haf\u{fe}\u{f3}r", "THor Hafthor");
    assert_same_as("Gu\u{f0}r\u{fa}n \u{d0}", "Gudrun D");
    assert_same_as("I\u{15f}\u{131}k", "Isik");
}

#[test]
fn non_latin_scripts_still_carry_no_letters() {
    let res = with_name("\u{d64d}\u{ae38}\u{b3d9}", NumerologySystem::Pythagorean);
    assert_eq!(res.core.expression, None);
    assert_eq!(res.name_insights, None);
    // Mixed input: only the Latin word counts.
    assert_same_as("\u{d64d} Jos\u{e9}", "Jose");
}

// Letter transits and essence. Rows are written as in the published tables:
// `physical | mental | spiritual | sum -> number (karmic debt)`.

fn row(e: &EssenceYear, ranges: bool) -> String {
    let cell = |t: &LetterTransit| {
        if ranges {
            format!("{}{}[{},{})", t.letter, t.value, t.start_age, t.end_age)
        } else {
            format!("{}{}", t.letter, t.value)
        }
    };
    let opt = |t: &Option<LetterTransit>| t.as_ref().map_or("-".to_string(), cell);
    let debt = e.karmic_debt.map_or(String::new(), |d| format!(" ({d})"));
    format!(
        "{} | {} | {} | {} -> {}{debt}",
        cell(&e.physical),
        opt(&e.mental),
        opt(&e.spiritual),
        e.sum,
        e.number
    )
}

fn parts(name: &str) -> TransitNameParts {
    TransitNameParts::from_full_name(name).expect("a Latin name")
}

fn assert_rows(name: &str, system: NumerologySystem, ranges: bool, expected: &[(u32, &str)]) {
    let parts = parts(name);
    for &(age, want) in expected {
        let rows = essence_years(&parts, system, 1990, age..=age);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].age, age);
        assert_eq!(rows[0].start_year, 1990 + age);
        assert_eq!(row(&rows[0], ranges), want, "{name} at age {age}");
    }
}

fn assert_parts(name: &str, first: &str, middle: Option<&str>, last: Option<&str>) {
    let p = parts(name);
    assert_eq!(p.first, first, "{name}");
    assert_eq!(p.middle.as_deref(), middle, "{name}");
    assert_eq!(p.last.as_deref(), last, "{name}");
}

const PY: NumerologySystem = NumerologySystem::Pythagorean;

#[test]
fn name_is_split_into_first_middle_and_last() {
    assert_parts(
        "Thomas Cruise Mapother",
        "THOMAS",
        Some("CRUISE"),
        Some("MAPOTHER"),
    );
    assert_parts("Elizabeth Bhueren", "ELIZABETH", None, Some("BHUEREN"));
    assert_parts("Cher", "CHER", None, None);
    assert_parts("A Bo Cy Dee", "A", Some("BOCY"), Some("DEE"));
    assert_parts(
        "Mary-Jo Elizabeth Hancock-Johnson",
        "MARYJO",
        Some("ELIZABETH"),
        Some("HANCOCKJOHNSON"),
    );
    assert_parts(
        "Jos\u{e9} N\u{fa}\u{f1}ez Garc\u{ed}a",
        "JOSE",
        Some("NUNEZ"),
        Some("GARCIA"),
    );
    // Words without a Latin letter are dropped.
    assert_parts("\u{d64d} 3 Jos\u{e9}", "JOSE", None, None);
    assert_eq!(
        TransitNameParts::from_full_name("\u{ae40}\u{c218}\u{c9c4}"),
        None
    );
    assert_eq!(TransitNameParts::from_full_name("  "), None);
}

#[test]
fn transits_thomas_cruise_mapother() {
    assert_rows(
        "Thomas Cruise Mapother",
        PY,
        true,
        &[
            (0, "T2[0,2) | C3[0,3) | M4[0,4) | 9 -> 9"),
            (20, "A1[20,21) | I9[15,24) | H8[20,28) | 18 -> 9"),
            (22, "T2[22,24) | I9[15,24) | H8[20,28) | 19 -> 1 (19)"),
            (23, "T2[22,24) | I9[15,24) | H8[20,28) | 19 -> 1 (19)"),
            (40, "M4[38,42) | R9[33,42) | R9[33,42) | 22 -> 22"),
            (41, "M4[38,42) | R9[33,42) | R9[33,42) | 22 -> 22"),
        ],
    );
}

#[test]
fn transits_published_sample_names() {
    assert_rows(
        "Jonathan Livingston Seagull",
        PY,
        true,
        &[
            (34, "O6[30,36) | G7[30,37) | G7[30,37) | 20 -> 2"),
            (35, "O6[30,36) | G7[30,37) | G7[30,37) | 20 -> 2"),
            (36, "N5[36,41) | G7[30,37) | G7[30,37) | 19 -> 1 (19)"),
        ],
    );
    assert_rows(
        "Markus Theodore Johansson",
        PY,
        false,
        &[
            (27, "R9 | O6 | O6 | 21 -> 3"),
            (28, "R9 | O6 | O6 | 21 -> 3"),
            (29, "R9 | O6 | N5 | 20 -> 2"),
            (30, "R9 | O6 | N5 | 20 -> 2"),
            (31, "R9 | R9 | N5 | 23 -> 5"),
            (32, "R9 | R9 | N5 | 23 -> 5"),
            (33, "R9 | R9 | N5 | 23 -> 5"),
            (34, "K2 | R9 | J1 | 12 -> 3"),
            (35, "K2 | R9 | O6 | 17 -> 8"),
            (36, "U3 | R9 | O6 | 18 -> 9"),
        ],
    );
    assert_rows(
        "Jennifer Elizabeth Broadstreet",
        PY,
        false,
        &[
            (27, "F6 | B2 | R9 | 17 -> 8"),
            (28, "F6 | E5 | R9 | 20 -> 2"),
        ],
    );
    assert_rows(
        "Elizabeth Bhueren",
        PY,
        true,
        &[
            (21, "Z8[17,25) | - | R9[18,27) | 17 -> 8"),
            (24, "Z8[17,25) | - | R9[18,27) | 17 -> 8"),
            (25, "A1[25,26) | - | R9[18,27) | 10 -> 1"),
            (26, "B2[26,28) | - | R9[18,27) | 11 -> 11"),
            (27, "B2[26,28) | - | E5[27,32) | 7 -> 7"),
            (28, "E5[28,33) | - | E5[27,32) | 10 -> 1"),
            (31, "E5[28,33) | - | E5[27,32) | 10 -> 1"),
        ],
    );
}

#[test]
fn essence_table_of_sue_ann_dunn() {
    let rows = essence_years(&parts("Sue Ann Dunn"), PY, 1960, 0..=20);
    let sums = [
        6, 12, 12, 12, 13, 13, 13, 15, 15, 11, 13, 9, 13, 15, 15, 15, 15, 14, 10, 12, 12,
    ];
    assert_eq!(rows.iter().map(|e| e.sum).collect::<Vec<_>>(), sums);
    let numbers: Vec<(u8, Option<u8>)> = rows.iter().map(|e| (e.number, e.karmic_debt)).collect();
    let d13 = Some(13);
    assert_eq!(
        numbers,
        [
            (6, None),
            (3, None),
            (3, None),
            (3, None),
            (4, d13),
            (4, d13),
            (4, d13),
            (6, None),
            (6, None),
            (11, None),
            (4, d13),
            (9, None),
            (4, d13),
            (6, None),
            (6, None),
            (6, None),
            (6, None),
            (5, Some(14)),
            (1, None),
            (3, None),
            (3, None),
        ]
    );
}

#[test]
fn transits_mononym_hyphenated_and_accented_names() {
    assert_rows(
        "Mary Elizabeth Johnson",
        PY,
        false,
        &[(0, "M4 | E5 | J1 | 10 -> 1")],
    );
    assert_rows(
        "Cher",
        PY,
        true,
        &[
            (0, "C3[0,3) | - | - | 3 -> 3"),
            (3, "H8[3,11) | - | - | 8 -> 8"),
            (11, "E5[11,16) | - | - | 5 -> 5"),
            (16, "R9[16,25) | - | - | 9 -> 9"),
            (25, "C3[25,28) | - | - | 3 -> 3"),
        ],
    );
    assert_rows(
        "Mary-Jo Elizabeth Hancock-Johnson",
        PY,
        true,
        &[
            (0, "M4[0,4) | E5[0,5) | H8[0,8) | 17 -> 8"),
            (5, "R9[5,14) | L3[5,8) | H8[0,8) | 20 -> 2"),
            (12, "R9[5,14) | I9[8,17) | N5[9,14) | 23 -> 5"),
        ],
    );
    assert_rows(
        "Jos\u{e9} N\u{fa}\u{f1}ez Garc\u{ed}a",
        PY,
        true,
        &[
            (0, "J1[0,1) | N5[0,5) | G7[0,7) | 13 -> 4 (13)"),
            (7, "S1[7,8) | U3[5,8) | A1[7,8) | 5 -> 5"),
            (8, "E5[8,13) | N5[8,13) | R9[8,17) | 19 -> 1 (19)"),
        ],
    );
}

#[test]
fn transits_follow_the_chaldean_table_when_asked() {
    assert_rows(
        "John Doe",
        NumerologySystem::Chaldean,
        false,
        &[
            (0, "J1 | - | D4 | 5 -> 5"),
            (4, "O7 | - | O7 | 14 -> 5 (14)"),
            (8, "H5 | - | O7 | 12 -> 3"),
            (11, "H5 | - | E5 | 10 -> 1"),
            (16, "N5 | - | D4 | 9 -> 9"),
            (18, "J1 | - | D4 | 5 -> 5"),
        ],
    );
}

fn target_ages(birth: (u32, u32, u32), target: TargetDate) -> Vec<u32> {
    let res = calculate_numerology_ext(birth.0, birth.1, birth.2, Some("John Doe"), target, PY);
    let essence = res.essence.expect("name given");
    assert!(essence.table.is_empty());
    essence.target.iter().map(|e| e.age).collect()
}

#[test]
fn ages_advance_on_the_birthday() {
    let leap = (2000, 2, 29);
    assert!(target_ages(leap, TargetDate::full(2000, 2, 28)).is_empty());
    assert_eq!(target_ages(leap, TargetDate::full(2001, 2, 28)), [0]);
    assert_eq!(target_ages(leap, TargetDate::full(2001, 3, 1)), [1]);
    assert_eq!(target_ages(leap, TargetDate::full(2004, 2, 29)), [4]);

    let july = (1991, 7, 25);
    assert_eq!(target_ages(july, TargetDate::full(2026, 7, 24)), [34]);
    assert_eq!(target_ages(july, TargetDate::full(2026, 7, 25)), [35]);

    assert_eq!(target_ages(july, TargetDate::year_only(2026)), [34, 35]);
    assert_eq!(target_ages((1990, 1, 1), TargetDate::year_only(2026)), [36]);
    let may = (1990, 5, 15);
    assert_eq!(target_ages(may, TargetDate::year_only(1990)), [0]);
    assert!(target_ages(may, TargetDate::year_only(1989)).is_empty());
    // A month without a day counts as a year-only target.
    let month_only = TargetDate {
        year: 2026,
        month: Some(3),
        day: None,
    };
    assert_eq!(target_ages(july, month_only), [34, 35]);
}

#[test]
fn universal_cycles() {
    let at = |target| calculate_numerology_ext(1990, 5, 15, None, target, PY);
    for (year, want) in [(1969, 7), (2008, 1), (2017, 1), (2026, 1), (2027, 2)] {
        let res = at(TargetDate::year_only(year));
        assert_eq!(res.universal_year, want, "{year}");
        assert_eq!(res.universal_month, None);
        assert_eq!(res.universal_day, None);
    }
    for ((y, m, d), want) in [
        ((2005, 9, 20), (7, 7, 9)),
        ((2009, 1, 1), (2, 3, 4)),
        ((2027, 2, 9), (2, 4, 4)),
        ((2026, 11, 20), (1, 3, 5)),
        ((2026, 12, 23), (1, 4, 9)),
        ((1999, 9, 19), (1, 1, 2)),
        ((2000, 1, 1), (2, 3, 4)),
        ((2003, 7, 4), (5, 3, 7)),
        ((2025, 6, 25), (9, 6, 4)),
    ] {
        let res = at(TargetDate::full(y, m, d));
        let got = (
            res.universal_year,
            res.universal_month.unwrap(),
            res.universal_day.unwrap(),
        );
        assert_eq!(got, want, "{y}-{m}-{d}");
    }
    // Personal year = reduced birth month and day plus the universal year.
    for birth_day in 1..=28 {
        for year in 1990..2030 {
            let res = calculate_numerology_ext(
                1990,
                11,
                birth_day,
                None,
                TargetDate::year_only(year),
                PY,
            );
            let base = reduce_number(11 + birth_day, false) as u32;
            assert_eq!(
                res.personal_year,
                reduce_number(base + res.universal_year as u32, false)
            );
        }
    }
}

#[test]
fn birth_grid_counts_and_line_status() {
    type Case = (
        (u32, u32, u32),
        [u32; 9],
        &'static [&'static str],
        &'static [&'static str],
    );
    let cases: [Case; 13] = [
        ((1990, 5, 15), [2, 0, 0, 0, 2, 0, 0, 0, 2], &["159"], &[]),
        (
            (1959, 7, 31),
            [2, 0, 1, 0, 1, 0, 1, 0, 2],
            &["159", "357"],
            &[],
        ),
        (
            (1968, 12, 23),
            [2, 2, 1, 0, 0, 1, 0, 1, 1],
            &["369", "123"],
            &[],
        ),
        (
            (1964, 5, 4),
            [1, 0, 0, 2, 1, 1, 0, 0, 1],
            &["456", "159"],
            &[],
        ),
        (
            (1985, 2, 28),
            [1, 2, 0, 0, 1, 0, 0, 2, 1],
            &["258", "159"],
            &[],
        ),
        (
            (1987, 1, 7),
            [2, 0, 0, 0, 0, 0, 2, 1, 1],
            &["789"],
            &["456"],
        ),
        ((1988, 4, 4), [1, 0, 0, 2, 0, 0, 0, 2, 1], &[], &["357"]),
        (
            (2000, 6, 6),
            [0, 1, 0, 0, 0, 2, 0, 0, 0],
            &[],
            &["147", "789", "159", "357"],
        ),
        (
            (2002, 2, 22),
            [0, 5, 0, 0, 0, 0, 0, 0, 0],
            &[],
            &["369", "147", "456", "789", "159", "357"],
        ),
        (
            (2009, 9, 9),
            [0, 1, 0, 0, 0, 0, 0, 0, 3],
            &[],
            &["147", "456", "357"],
        ),
        (
            (1999, 9, 19),
            [2, 0, 0, 0, 0, 0, 0, 0, 5],
            &[],
            &["258", "456", "357"],
        ),
        ((2003, 4, 7), [0, 1, 1, 1, 0, 0, 1, 0, 0], &[], &["159"]),
        (
            (444, 4, 4),
            [0, 0, 0, 5, 0, 0, 0, 0, 0],
            &[],
            &["369", "258", "123", "789", "159", "357"],
        ),
    ];
    for ((y, m, d), counts, present, absent) in cases {
        let grid = birth_grid(y, m, d);
        assert_eq!(grid.counts, counts, "{y}-{m}-{d}");
        let with = |status| -> Vec<String> {
            grid.lines
                .iter()
                .filter(|l| l.status == status)
                .map(|l| l.digits.iter().map(u8::to_string).collect())
                .collect()
        };
        assert_eq!(with(GridLineStatus::Present), present, "{y}-{m}-{d}");
        assert_eq!(with(GridLineStatus::Absent), absent, "{y}-{m}-{d}");
    }
}

#[test]
fn birth_grid_lines_are_ordered_and_labelled() {
    use GridLineKind::{Column, Diagonal, Row};
    let grid = birth_grid(1987, 1, 7);
    let order: Vec<([u8; 3], GridLineKind)> =
        grid.lines.iter().map(|l| (l.digits, l.kind)).collect();
    assert_eq!(
        order,
        [
            ([3, 6, 9], Row),
            ([2, 5, 8], Row),
            ([1, 4, 7], Row),
            ([1, 2, 3], Column),
            ([4, 5, 6], Column),
            ([7, 8, 9], Column),
            ([1, 5, 9], Diagonal),
            ([3, 5, 7], Diagonal),
        ]
    );
    let labels = |i: usize| {
        (
            grid.lines[i].arrow_en.clone(),
            grid.lines[i].arrow_ko.clone(),
        )
    };
    let some = |en: &str, ko: &str| (Some(en.to_string()), Some(ko.to_string()));
    assert_eq!(labels(5), some("Activity", "\u{d65c}\u{b3d9}")); // 789 present
    assert_eq!(labels(4), some("Frustration", "\u{c88c}\u{c808}")); // 456 absent
    assert_eq!(labels(0), (None, None)); // 369 partial
                                         // The empty 1-2-3 column has no label.
    let empty = birth_grid(444, 4, 4);
    assert_eq!(empty.lines[3].status, GridLineStatus::Absent);
    assert_eq!(empty.lines[3].arrow_en, None);
    assert_eq!(empty.lines[3].arrow_ko, None);
}
