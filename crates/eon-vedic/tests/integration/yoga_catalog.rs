//! The classical yoga catalog: focused vectors, full-chart regression sets and the
//! corrections to the older rules.

use crate::spec_charts::{chart, chart_born, CHART_A};
use eon_core::Gender;
use eon_vedic::core::chart::VedicChart;
use eon_vedic::core::planets::VedicPlanet::{
    self, Jupiter as Ju, Ketu as Ke, Mars as Ma, Mercury as Me, Moon as Mo, Rahu as Ra,
    Saturn as Sa, Sun as Su, Venus as Ve,
};
use eon_vedic::yogas::{YogaCategory, YogaContext, YogaEngine, YogaQuality, YogaResult, YogaType};
use std::collections::BTreeSet;

const K: (&str, &str) = (
    "Ar",
    "Su Ta10, Mo Ta20, Ma Ge5, Me Ge15, Ju Cn5, Ve Cn15, Sa Le10, Ra Pi10, Ke Vi10",
);
const Y1: (&str, &str) = (
    "Cn",
    "Su Ar10, Mo Ta3, Ma Cp28, Me Ar25, Ju Cn5, Ve Pi27, Sa Li20, Ra Ge15, Ke Sg15",
);
const Y2: (&str, &str) = (
    "Ar",
    "Su Cp5, Mo Cn20, Ma Ar12, Me Cp18, Ju Cn8, Ve Li15, Sa Li22, Ra Ge10, Ke Sg10",
);
const Y3: (&str, &str) = (
    "Le",
    "Su Sc5, Mo Sc7, Ma Sc9, Me Sc11, Ju Sc13, Ve Sc15, Sa Sc17, Ra Ta10, Ke Sc10",
);
const Y4: (&str, &str) = (
    "Li",
    "Su Li10, Mo Sc3, Ma Sg12, Me Cp28, Ju Aq5, Ve Pi20, Sa Ar25, Ra Ta15, Ke Sc15",
);
const Y5: (&str, &str) = (
    "Ge",
    "Su Ta10, Mo Pi15, Ma Pi5, Me Ar20, Ju Sg25, Ve Ge5, Sa Vi10, Ra Aq4, Ke Le4",
);
const W1: (&str, &str) = (
    "Le",
    "Su Le10, Mo Cp5, Ma Le12, Me Vi8, Ju Le20, Ve Li3, Sa Ar15, Ra Ta10, Ke Sc10",
);
const W2: (&str, &str) = (
    "Ar",
    "Su Ar10, Mo Cn5, Ma Ta12, Me Sc8, Ju Sg20, Ve Ar3, Sa Ta15, Ra Le10, Ke Aq10",
);
const W3: (&str, &str) = (
    "Cn",
    "Su Ta10, Mo Vi15, Ma Ta12, Me Ge8, Ju Ta20, Ve Ta3, Sa Pi15, Ra Aq10, Ke Le10",
);

fn build(spec: (&str, &str)) -> VedicChart {
    chart(spec.0, spec.1)
}

fn find<'a>(yogas: &'a [YogaResult], id: &str) -> Option<&'a YogaResult> {
    yogas.iter().find(|y| y.id == id)
}

/// Ids of the results that come from the rule table.
fn table_ids(yogas: &[YogaResult]) -> BTreeSet<String> {
    yogas
        .iter()
        .filter(|y| y.category != YogaCategory::Legacy)
        .map(|y| y.id.clone())
        .collect()
}

#[track_caller]
fn assert_formed(spec: (&str, &str), ids: &[&str]) {
    let yogas = YogaEngine::check_yogas(&build(spec));
    for id in ids {
        assert!(
            find(&yogas, id).is_some(),
            "{id} missing in {:?}",
            table_ids(&yogas)
        );
    }
}

#[track_caller]
fn assert_absent(spec: (&str, &str), ids: &[&str]) {
    let yogas = YogaEngine::check_yogas(&build(spec));
    for id in ids {
        assert!(find(&yogas, id).is_none(), "{id} formed");
    }
}

#[test]
fn nabhasa_vectors() {
    // K: four signs, no Ashraya and no Akriti (counting the nodes would give six).
    assert_formed(K, &["kedara"]);
    assert_absent(K, &["dama", "rajju", "musala", "nala"]);

    let y2 = YogaEngine::check_yogas(&build(Y2));
    assert!(find(&y2, "rajju").unwrap().superseded);
    assert!(!find(&y2, "kamala").unwrap().superseded);
    assert_absent(
        Y2,
        &[
            "vajra", "yava", "mala", "sarpa", "gola", "yuga", "shoola", "kedara",
        ],
    );

    assert_formed(Y3, &["musala"]);
    assert_absent(Y3, &["gola"]);
    assert!(
        !find(&YogaEngine::check_yogas(&build(Y3)), "musala")
            .unwrap()
            .superseded
    );

    assert_formed(Y4, &["nauka"]);
    assert_absent(Y4, &["ardha_chandra", "veena"]);
}

#[test]
fn ashraya_names_are_classical_with_the_old_types() {
    let y2 = YogaEngine::check_yogas(&build(Y2));
    let rajju = find(&y2, "rajju").unwrap();
    assert_eq!(rajju.name, "Rajju Yoga");
    assert_eq!(rajju.yoga_type, YogaType::NabhasaAshrita);
    let y3 = YogaEngine::check_yogas(&build(Y3));
    let musala = find(&y3, "musala").unwrap();
    assert_eq!(musala.name, "Musala Yoga");
    assert_eq!(musala.yoga_type, YogaType::NabhasaSthira);
    assert_eq!(musala.planets_involved, [Su, Mo, Ma, Me, Ju, Ve, Sa]);
}

#[test]
fn lunar_and_solar_vectors() {
    assert_formed(K, &["sunapha", "vesi", "adhama", "dhana_moon"]);
    assert_absent(K, &["adhi_moon", "anapha", "durudhara", "kemadruma"]);
    assert_formed(W3, &["kemadruma"]);
    assert_formed(Y5, &["sunapha", "chandra_mangala", "ubhayachari"]);
    assert_absent(Y5, &["anapha", "durudhara", "vesi", "vosi"]);
    // Jupiter in the 7th from the lagna cancels Kemadruma.
    let m4 = (
        "Cn",
        "Su Ta, Mo Vi, Ma Ta, Me Ge, Ju Cp, Ve Ta, Sa Pi, Ra Aq, Ke Le",
    );
    assert_absent(m4, &["kemadruma"]);
    assert_formed(Y1, &["vosi"]);
    assert_absent(Y1, &["vesi", "ubhayachari"]);
}

#[test]
fn lagna_vectors() {
    assert_formed(Y1, &["shubha_lagna"]);
    assert_absent(Y1, &["ashubha_lagna"]);
    assert_formed(Y2, &["ashubha_lagna"]);
    assert_absent(Y2, &["shubha_lagna"]);
    let shubha = (
        "Ar",
        "Su Cn, Mo Cn, Ma Le, Me Le, Ju Ta, Ve Pi, Sa Li, Ra Sg, Ke Ge",
    );
    assert_formed(shubha, &["shubha_kartari"]);
    assert_absent(shubha, &["papa_kartari"]);
    let papa = (
        "Ar",
        "Su Cn, Mo Cn, Ma Pi, Me Le, Ju Li, Ve Vi, Sa Ta, Ra Sg, Ke Ge",
    );
    assert_formed(papa, &["papa_kartari"]);
    assert_absent(papa, &["shubha_kartari"]);
}

#[test]
fn named_vectors() {
    assert_formed(Y3, &["gaja_kesari"]);
    assert_absent(Y1, &["gaja_kesari"]);
    assert_formed(Y1, &["parvata_phal", "kahala_phal", "kalpadruma"]);
    assert_formed(Y1, &["lakshmi_bphs", "sarasvati", "virinchi"]);
    let y1 = YogaEngine::check_yogas(&build(Y1));
    assert_eq!(
        find(&y1, "kalpadruma").unwrap().planets_involved,
        [Su, Mo, Ju, Ve]
    );
    assert_eq!(
        find(&y1, "lakshmi_bphs").unwrap().planets_involved,
        [Mo, Ju]
    );
    assert_eq!(
        find(&y1, "virinchi").unwrap().planets_involved,
        [Ma, Ju, Sa]
    );
    // The Sun at Leo 10°00' is in the Cancer navamsa, so Kalpadruma does not form.
    assert_absent(W1, &["kalpadruma"]);
}

#[test]
fn raja_vectors() {
    assert_formed(
        Y1,
        &[
            "kendra_dignity_raja",
            "exalted_four_raja",
            "exalted_six_raja",
            "digbala_raja",
        ],
    );
    let y1 = YogaEngine::check_yogas(&build(Y1));
    assert_eq!(
        find(&y1, "digbala_raja").unwrap().planets_involved,
        [Su, Ju]
    );
    assert_formed(Y3, &["sun_venus_4_raja"]);
}

#[test]
fn wealth_and_penury_vectors() {
    assert_formed(W1, &["dhana_sun_lagna"]);
    let dh2 = (
        "Cn",
        "Su Ar, Mo Cn, Ma Vi, Me Cn, Ju Cn, Ve Ta, Sa Sg, Ra Aq, Ke Le",
    );
    assert_formed(dh2, &["dhana_moon_lagna"]);
    let dh3 = (
        "Cp",
        "Su Ar, Mo Ge, Ma Sc, Me Pi, Ju Le, Ve Ta, Sa Cp, Ra Aq, Ke Le",
    );
    assert_formed(dh3, &["dhana_venus_5"]);
    let da1 = (
        "Ar",
        "Su Cn, Mo Vi, Ma Ta, Me Ge, Ju Sg, Ve Cn, Sa Ta, Ra Aq, Ke Le",
    );
    assert_formed(da1, &["daridra_mars_saturn"]);
    // Mercury aspects Saturn, which cancels it.
    assert_absent(W2, &["daridra_mars_saturn"]);
    assert_formed(K, &["daridra_sun"]);
    let da3 = (
        "Ar",
        "Su Cn, Mo Vi, Ma Pi, Me Ge, Ju Ar, Ve Li, Sa Cp, Ra Aq, Ke Le",
    );
    assert_formed(da3, &["daridra_lagna_vyaya"]);
}

#[test]
fn bhava_vectors() {
    assert_formed(Y4, &["ava", "sarala"]);
    assert_formed(W1, &["vimala"]);
    assert_formed(Y1, &["chamara"]);

    let y4 = YogaEngine::check_yogas(&build(Y4));
    let sarala = find(&y4, "sarala").unwrap();
    assert_eq!(sarala.yoga_type, YogaType::Sarala);
    assert_eq!(sarala.planets_involved, [Ve]);
    assert!(sarala.afflicted.is_some());
    assert!(find(&y4, "ava").unwrap().afflicted.is_some());
    // Facts that are not bhava yogas carry no affliction flag.
    assert!(find(&y4, "nauka").unwrap().afflicted.is_none());
}

/// The full result of each regression chart, one `;`-separated group per category.
const SETS: [(&str, (&str, &str), &str); 9] = [
    ("Y1", Y1, "dama; anapha, dhana_moon, sama; vosi; shubha_lagna; parvata_phal, kahala_phal, shankha_bphs, mridanga, lakshmi_bphs, lakshmi_phal, kalpadruma, sarasvati, virinchi; kendra_dignity_raja, digbala_raja, exalted_four_raja, exalted_six_raja; chamara, saurya, chhatra, kama, bhagya, parijata"),
    ("Y2", Y2, "rajju(superseded), kamala; adhi_moon, adhama; ashubha_lagna; kesari, parvata_phal, kahala_bphs, kahala_phal, shankha_bphs, bheri, mridanga, lakshmi_bphs, lakshmi_phal, kalpadruma, sarasvati; kendra_dignity_raja, digbala_raja, exalted_four_raja; chamara, jaladhi, kama, asura, khyati, musala_bhava"),
    ("Y3", Y3, "musala; adhama, chandra_mangala; kesari, gaja_kesari, parvata_phal, kahala_bphs, kahala_phal, bheri, kalpadruma, sarasvati; digbala_raja, sun_venus_4_raja; jaladhi, asura, khyati, musala_bhava"),
    ("Y4", Y4, "nauka; sunapha, dhana_moon, sama; ashubha_lagna; kesari; jaladhi, chhatra, astra, bhagya, parijata, musala_bhava; ava, sarala"),
    ("Y5", Y5, "dama; sunapha, dhana_moon, sama, chandra_mangala; ubhayachari; shubha_lagna, lagnadhi; kesari, gaja_kesari, amala, kahala_phal, virinchi; chhatra, kama, parijata; mriti"),
    ("K", K, "kedara; sunapha, dhana_moon, adhama; vesi; gaja_kesari, parvata_bphs; daridra_sun; dhenu, jaladhi, khyati, musala_bhava"),
    ("W1", W1, "pasha; adhi_moon, dhana_moon, varishtha; vesi; susubha; amala, parvata_phal, kahala_bphs, kahala_phal, sakata; dhana_sun_lagna; chamara, dhenu, saurya, chhatra, astra, kama, asura, bhagya; vimala"),
    ("W2", W2, "pasha; adhi_moon, dhana_moon, adhama; vesi; dhenu, jaladhi, chhatra, kama, bhagya; mriti, harsha"),
    ("W3", W3, "kedara; kemadruma, dhana_moon, sama; vesi; amala, kahala_bphs, sharada; kama, parijata; mriti, vimala"),
];

#[test]
fn full_charts_form_exactly_the_listed_yogas() {
    let mut failures = Vec::new();
    for (name, spec, listed) in SETS {
        // Y1 is a male day birth, Y5 a female night birth.
        let (day, gender) = match name {
            "Y1" => (true, Some(Gender::Male)),
            "Y5" => (false, Some(Gender::Female)),
            _ => (true, None),
        };
        let chart = chart_born(spec.0, spec.1, day);
        let yogas = YogaEngine::check_yogas_with(&chart, YogaContext { gender });
        let mut expected = BTreeSet::new();
        let mut superseded = BTreeSet::new();
        for item in listed.split([';', ',']).map(str::trim) {
            match item.strip_suffix("(superseded)") {
                Some(id) => {
                    superseded.insert(id.to_string());
                    expected.insert(id.to_string());
                }
                None => {
                    expected.insert(item.to_string());
                }
            }
        }
        let actual = table_ids(&yogas);
        if actual != expected {
            failures.push(format!(
                "{name}: missing {:?}, unexpected {:?}",
                expected.difference(&actual).collect::<Vec<_>>(),
                actual.difference(&expected).collect::<Vec<_>>()
            ));
        }
        let flagged: BTreeSet<String> = yogas
            .iter()
            .filter(|y| y.superseded)
            .map(|y| y.id.clone())
            .collect();
        if flagged != superseded {
            failures.push(format!("{name}: superseded {flagged:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn mahabhagya_needs_a_gender_and_the_matching_birth() {
    // Sun, Moon and lagna in odd signs.
    let grahas = "Su Le, Mo Li, Ma Ta, Me Vi, Ju Cn, Ve Le, Sa Pi, Ra Aq, Ke Le";
    let formed = |day, gender| {
        let chart = chart_born("Ar", grahas, day);
        find(
            &YogaEngine::check_yogas_with(&chart, YogaContext { gender }),
            "mahabhagya",
        )
        .is_some()
    };
    assert!(formed(true, Some(Gender::Male)));
    assert!(!formed(false, Some(Gender::Male)));
    assert!(!formed(true, Some(Gender::Female)));
    assert!(!formed(true, None));
    let default = YogaEngine::check_yogas(&chart("Ar", grahas));
    assert!(find(&default, "mahabhagya").is_none());

    let even = "Su Ta, Mo Sc, Ma Ta, Me Vi, Ju Cn, Ve Le, Sa Pi, Ra Aq, Ke Le";
    let chart = chart_born("Cn", even, false);
    let context = YogaContext {
        gender: Some(Gender::Female),
    };
    let yogas = YogaEngine::check_yogas_with(&chart, context);
    assert_eq!(
        find(&yogas, "mahabhagya").unwrap().planets_involved,
        [Su, Mo]
    );
}

#[test]
fn sakata_is_cancelled_by_a_moon_in_a_kendra() {
    let grahas = "Su Ta, Mo Sc, Ma Ge, Me Ta, Ju Ar, Ve Ge, Sa Aq, Ra Cp, Ke Cn";
    assert_absent(("Sc", grahas), &["sakata"]);
    assert_formed(("Ge", grahas), &["sakata"]);
    let yogas = YogaEngine::check_yogas(&build(("Ge", grahas)));
    assert_eq!(find(&yogas, "sakata").unwrap().yoga_type, YogaType::Sakata);
}

#[test]
fn both_flanks_of_the_moon_are_durudhara_only() {
    let spec = (
        "Ar",
        "Su Cn, Mo Ta, Ma Ge, Me Cn, Ju Le, Ve Le, Sa Ar, Ra Aq, Ke Le",
    );
    assert_formed(spec, &["durudhara"]);
    assert_absent(spec, &["sunapha", "anapha"]);
}

#[test]
fn vasumat_needs_all_three_benefics() {
    let spec = (
        "Ar",
        "Su Cn, Mo Ar, Ma Le, Me Ar, Ju Ge, Ve Ar, Sa Vi, Ra Aq, Ke Le",
    );
    assert_absent(spec, &["vasumat"]);
}

/// Existing results keep their place; new catalog entries follow them in table order.
#[test]
fn older_results_come_first_and_keep_their_scores() {
    let yogas = YogaEngine::check_yogas(&build(Y2));
    let first_new = yogas
        .iter()
        .position(|y| y.yoga_type == YogaType::Classical)
        .expect("new catalog entries");
    assert!(yogas[..first_new]
        .iter()
        .all(|y| y.quality.is_some() && y.strength_percentage.is_some()));
    assert!(yogas[first_new..].iter().all(|y| {
        y.yoga_type == YogaType::Classical && y.quality.is_none() && y.strength_percentage.is_none()
    }));
    // The older Jupiter-Moon kendra rule is the Phaladeepika Kesari.
    assert_eq!(yogas[0].id, "kesari");
    assert_eq!(yogas[0].name, "Gaja Kesari Yoga");
    assert_eq!(yogas[0].yoga_type, YogaType::GajaKesari);
    for yoga in &yogas {
        assert!(!yoga.id.is_empty() && !yoga.source.is_empty() && !yoga.description.is_empty());
        let mut planets = yoga.planets_involved.clone();
        planets.dedup();
        assert_eq!(planets, yoga.planets_involved, "{}", yoga.id);
    }
    let ids: BTreeSet<_> = yogas.iter().map(|y| y.id.clone()).collect();
    assert_eq!(ids.len(), yogas.len(), "ids must be unique per chart");
}

#[test]
fn planets_are_listed_in_the_fixed_order() {
    let order: [VedicPlanet; 9] = [Su, Mo, Ma, Me, Ju, Ve, Sa, Ra, Ke];
    let rank = |p: &VedicPlanet| order.iter().position(|o| o == p).unwrap();
    for (_, spec, _) in SETS {
        for yoga in YogaEngine::check_yogas(&build(spec)) {
            if yoga.category != YogaCategory::Legacy {
                assert!(
                    yoga.planets_involved
                        .windows(2)
                        .all(|w| rank(&w[0]) < rank(&w[1])),
                    "{}: {:?}",
                    yoga.id,
                    yoga.planets_involved
                );
            }
        }
    }
}

/// Activation periods stay limited to the older rules and the raja and dhana entries.
#[test]
fn only_older_raja_and_dhana_results_get_activation_periods() {
    let chart = build(Y1);
    let mut yogas = YogaEngine::check_yogas(&chart);
    YogaEngine::attach_dasha_activations(&chart, &mut yogas, crate::spec_charts::birth());
    for yoga in &yogas {
        let limited = yoga.yoga_type == YogaType::Classical
            && !matches!(yoga.category, YogaCategory::Raja | YogaCategory::Dhana);
        assert_eq!(yoga.activation_periods.is_empty(), limited, "{}", yoga.id);
    }
}

#[test]
fn old_json_without_the_new_fields_still_reads() {
    let json = r#"{"name":"Budhaditya Yoga","yogaType":"budhaditya","description":"d",
        "planetsInvolved":["Sun","Mercury"],"quality":"high","strengthPercentage":50.0}"#;
    let yoga: YogaResult = serde_json::from_str(json).unwrap();
    assert_eq!(yoga.quality, Some(YogaQuality::High));
    assert_eq!(yoga.category, YogaCategory::Legacy);
    assert!(!yoga.superseded && yoga.afflicted.is_none());

    let chart = chart("Ar", CHART_A);
    let text = serde_json::to_string(&YogaEngine::check_yogas(&chart)).unwrap();
    let back: Vec<YogaResult> = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_string(&back).unwrap(), text);
}
