//! Computes a Four Pillars (Saju) chart and a Vedic chart for one birth
//! through the `eon-service` façade.
//!
//! Run with `cargo run -p eon-service --example basic`.

use eon_service::dto::{AnalysisInput, SajuAnalysisInput, VedicAnalysisInput};
use eon_service::facade;

fn main() {
    // 1990-05-15 10:00 local time in Seoul.
    let birth = AnalysisInput::new(1990, 5, 15, 10, 0, "Asia/Seoul", 37.5665, 126.9780);

    let saju = facade::analyze_saju(SajuAnalysisInput::new(
        birth.clone(),
        true,        // is_male
        false,       // use_night_rat_hour
        Some(false), // unknown_time
    ))
    .expect("saju analysis failed");

    println!("Four Pillars");
    println!("  year:  {:?}", saju.report.pillars.year);
    println!("  month: {:?}", saju.report.pillars.month);
    println!("  day:   {:?}", saju.report.pillars.day);
    println!("  hour:  {:?}", saju.report.pillars.hour);
    if let Some(luck) = saju.report.major_luck {
        println!(
            "  major luck: {} from age {}",
            luck.direction, luck.start_age
        );
    }

    // `None` evaluates the chart without a dasha focus date.
    let vedic = facade::analyze_vedic(VedicAnalysisInput::new(birth, Some(false), None))
        .expect("vedic analysis failed");

    println!("\nVedic D1 (Lahiri ayanamsa)");
    for p in &vedic.chart.planets {
        println!(
            "  {:?}: {:.2}° (rasi {}, navamsa rasi {})",
            p.planet, p.sidereal_deg, p.rasi, p.navamsa_rasi
        );
    }
    println!(
        "  Ascendant: {:.2}° (rasi {})",
        vedic.chart.ascendant.sidereal_deg, vedic.chart.ascendant.rasi
    );
}
