use chrono::{Duration, TimeZone, Utc};
use eon_astro::AstroEngine;
use eon_vedic::analysis::dashakoota::calculate_dashakoota;
use eon_vedic::calc::upagrahas::{
    calculate_non_luminous_upagrahas, calculate_special_lagnas, calculate_special_sphutas,
    calculate_time_based_upagrahas,
};
use eon_vedic::core::chart::VedicChartCalculator;
use eon_vedic::core::config::VedicConfig;
use eon_vedic::prediction::ashtottari::AshtottariDasha;
use eon_vedic::prediction::rasi_dashas::{calculate_narayana_dasha, calculate_shoola_dasha};

#[test]
fn non_luminous_and_time_based_upagrahas_follow_bphs_identities() {
    let sun = 45.0;
    let u = calculate_non_luminous_upagrahas(sun);
    // Classical identity: Upaketu ≡ Sun - 30° (mod 360°).
    assert!((u.upaketu.longitude - 15.0).abs() < 1e-9);
    // Parivesha is always opposite Vyatipata.
    assert!(
        ((u.parivesha.longitude - u.vyatipata.longitude).rem_euclid(360.0) - 180.0).abs() < 1e-9
    );

    let astro = AstroEngine::new();
    let sr = Utc.with_ymd_and_hms(2024, 5, 15, 20, 20, 0).unwrap();
    let ss = sr + Duration::hours(14);
    let t = calculate_time_based_upagrahas(&astro, sr, ss, true, 37.5665, 126.978, 24.2).unwrap();
    for p in [
        &t.gulika,
        &t.mandi,
        &t.kala,
        &t.mrityu,
        &t.ardhaprahara,
        &t.yamaghantaka,
    ] {
        assert!((0.0..360.0).contains(&p.longitude));
        assert!((1..=12).contains(&p.rasi));
    }
    // Mandi sits at the midpoint of Saturn's part, distinct from Gulika (start of part).
    assert_ne!(t.gulika.longitude, t.mandi.longitude);
}

#[test]
fn special_sphutas_and_special_lagnas_compute_canonical_values() {
    let s = calculate_special_sphutas(10.0, 40.0, 100.0, 200.0, 70.0);
    // Bhrigu Bindu: forward midpoint from Rahu (200°) to Moon (100°): arc = 260°, half = 130° -> 330°.
    assert!((s.bhrigu_bindu.longitude - 330.0).abs() < 1e-9);
    // Trisphuta: 10 + 100 + 70 = 180°.
    assert!((s.trisphuta.longitude - 180.0).abs() < 1e-9);
    // Kunda: 81 * 10 = 810 mod 360 = 90°.
    assert!((s.kunda.longitude - 90.0).abs() < 1e-9);

    let sr = Utc.with_ymd_and_hms(2024, 5, 15, 0, 0, 0).unwrap();
    let birth = sr + Duration::hours(2); // 5 ghatis after sunrise
    let l = calculate_special_lagnas(birth, sr, 30.0, 60.0, 120.0);
    // Bhava Lagna advances 1 sign (30°) in 2h -> 60°.
    assert!((l.bhava_lagna.longitude - 60.0).abs() < 1e-9);
    // Hora Lagna advances 2 signs (60°) in 2h -> 90°.
    assert!((l.hora_lagna.longitude - 90.0).abs() < 1e-9);
    // Ghati Lagna advances 5 signs (150°) in 2h -> 180°.
    assert!((l.ghati_lagna.longitude - 180.0).abs() < 1e-9);
}

#[test]
fn ashtottari_dasha_covers_108_years_and_checks_applicability() {
    let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
    // Exact start of Ardra (66°40') -> Sun full 6 yrs first, total 108 yrs.
    let ardra_start = 5.0 * (360.0 / 27.0);
    let ds = AshtottariDasha::calculate(ardra_start, birth);
    assert_eq!(ds.len(), 8);
    let total: f64 = ds.iter().map(|p| p.duration_years).sum();
    assert!((total - 108.0).abs() < 1e-6);
    assert_eq!(ds[0].sub_periods.len(), 8);

    // Applicability: Rahu in 1st fails; Rahu in 7th from lagna lord (in 1st) passes.
    assert!(!AshtottariDasha::is_applicable(1, 1));
    assert!(AshtottariDasha::is_applicable(7, 1));
}

#[test]
fn narayana_shoola_dashas_and_dashakoota_work_end_to_end() {
    let birth = Utc.with_ymd_and_hms(1990, 5, 15, 1, 30, 0).unwrap();
    let cfg = VedicConfig::default();
    let calc = VedicChartCalculator::with_config(cfg);
    let chart = calc.calculate_natal(birth, 37.5665, 126.978).unwrap();

    let narayana = calculate_narayana_dasha(&chart, birth);
    assert_eq!(narayana.len(), 12);
    assert!(narayana
        .iter()
        .all(|p| (1..=12).contains(&p.duration_years)));

    let shoola = calculate_shoola_dasha(&chart, birth);
    assert_eq!(shoola.len(), 12);
    assert_eq!(shoola.iter().map(|p| p.duration_years).sum::<u32>(), 108);

    // Ashwini (1, Aries 1) vs Jyeshtha (18, Scorpio 8) -> known Vedha pair!
    let vedha = calculate_dashakoota(1, 1, 18, 8);
    assert_eq!(vedha.kootas.len(), 10);
    assert!(!vedha.vedha_clear);
    assert!(!vedha.rajju_clear); // both Pada Rajju
    assert!(!vedha.compatible);

    // Rohini (4, Taurus 2) vs Hasta (13, Virgo 6) -> different Rajju? Both Kantha -> dosha.
    // Rohini (4, Taurus 2) vs Punarvasu (7, Gemini 3) -> clear Rajju & clear Vedha.
    let ok = calculate_dashakoota(4, 2, 7, 3);
    assert!(ok.rajju_clear);
    assert!(ok.vedha_clear);
}
