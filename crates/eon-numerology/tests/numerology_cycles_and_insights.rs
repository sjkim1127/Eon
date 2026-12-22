use eon_numerology::{
    calculate_numerology, calculate_numerology_ext, compare_numerology, NumerologyResult,
    NumerologySystem, TargetDate,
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

    let other = calculate_numerology(1990, 5, 15, Some("John Doe"), 2026);
    assert_eq!(
        compare_numerology(&a, &other).total_score,
        compare_numerology(&other, &a).total_score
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
