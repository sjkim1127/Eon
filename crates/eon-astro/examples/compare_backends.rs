//! Compare the `swisseph` and `xalen` ephemeris backends.
//!
//! Draws deterministic pseudo-random instants (fixed-seed splitmix64) and
//! reports the differences between the two backends as a markdown table.
//!
//! ```text
//! cargo run --release -p eon-astro --features xalen --example compare_backends -- \
//!     [samples] [seed] [start_year] [end_year]
//! ```

use chrono::{DateTime, Datelike, TimeZone, Utc};
use eon_astro::{AstroEngine, Backend};

/// splitmix64: tiny deterministic PRNG, so runs are reproducible.
struct Rng {
    state: u64,
    start_year: i32,
    end_year: i32,
}

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    fn time(&mut self) -> DateTime<Utc> {
        let start = Utc
            .with_ymd_and_hms(self.start_year, 1, 1, 0, 0, 0)
            .unwrap();
        let end = Utc
            .with_ymd_and_hms(self.end_year, 12, 31, 23, 59, 59)
            .unwrap();
        let span = (end - start).num_seconds() as f64;
        start + chrono::Duration::seconds(self.range(0.0, span) as i64)
    }
}

/// Smallest absolute angular difference in degrees.
fn angle(a: f64, b: f64) -> f64 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

#[derive(Default)]
struct Stat {
    values: Vec<f64>,
    failed: usize,
    failure: Option<String>,
}

impl Stat {
    fn record<T, E: std::fmt::Display>(
        &mut self,
        a: Result<T, E>,
        b: Result<T, E>,
        diff: impl Fn(&T, &T) -> f64,
    ) {
        match (a, b) {
            (Ok(a), Ok(b)) => self.values.push(diff(&a, &b)),
            (a, b) => {
                self.failed += 1;
                if self.failure.is_none() {
                    let who = match (&a, &b) {
                        (Err(e), Ok(_)) => format!("swisseph: {e}"),
                        (Ok(_), Err(e)) => format!("xalen: {e}"),
                        (Err(e), Err(_)) => format!("both: {e}"),
                        _ => unreachable!(),
                    };
                    self.failure = Some(who);
                }
            }
        }
    }

    fn row(&mut self, name: &str, unit: &str) -> String {
        if self.values.is_empty() {
            return format!(
                "| {name} | {unit} | 0 | - | - | - | - | {} {} |",
                self.failed,
                self.failure.as_deref().unwrap_or("")
            );
        }
        self.values.sort_by(f64::total_cmp);
        let n = self.values.len();
        let pct = |p: f64| self.values[((n - 1) as f64 * p).round() as usize];
        let mean = self.values.iter().sum::<f64>() / n as f64;
        let note = match (&self.failure, self.failed) {
            (Some(f), k) => format!("{k} ({f})"),
            (None, _) => "0".to_string(),
        };
        format!(
            "| {name} | {unit} | {n} | {mean:.2} | {:.2} | {:.2} | {:.2} | {note} |",
            pct(0.5),
            pct(0.99),
            self.values[n - 1],
        )
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let samples: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let seed: u64 = args
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0xE0_2026);
    let start_year: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1900);
    let end_year: i32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2099);

    let swe = AstroEngine::with_backend(Backend::Swisseph);
    let xal = AstroEngine::with_backend(Backend::Xalen);
    let mut rng = Rng {
        state: seed,
        start_year,
        end_year,
    };
    let mut rows = Vec::new();

    println!(
        "# swisseph vs xalen — {samples} samples, seed {seed}, years {start_year}-{end_year}\n"
    );
    println!("| quantity | unit | n | mean | p50 | p99 | max | failures |");
    println!("|---|---|---|---|---|---|---|---|");

    // 1. Ecliptic longitude and speed per body.
    let bodies = [
        (0, "Sun"),
        (1, "Moon"),
        (2, "Mercury"),
        (3, "Venus"),
        (4, "Mars"),
        (5, "Jupiter"),
        (6, "Saturn"),
        (7, "Uranus"),
        (8, "Neptune"),
        (9, "Pluto"),
        (10, "Mean Node"),
        (11, "True Node"),
        (12, "Mean Lilith"),
        (13, "Osc. Lilith"),
        (15, "Chiron"),
        (16, "Pholus"),
        (17, "Ceres"),
        (18, "Pallas"),
        (19, "Juno"),
        (20, "Vesta"),
    ];
    let times: Vec<_> = (0..samples).map(|_| rng.time()).collect();
    for (id, name) in bodies {
        let (mut lon, mut speed) = (Stat::default(), Stat::default());
        for &t in &times {
            let a = swe.get_planet_full(t, id, 256);
            let b = xal.get_planet_full(t, id, 256);
            lon.record(a.clone(), b.clone(), |a, b| angle(a.0, b.0) * 3600.0);
            speed.record(a, b, |a, b| (a.1 - b.1).abs() * 3600.0);
        }
        rows.push(lon.row(&format!("{name} longitude"), "arcsec"));
        rows.push(speed.row(&format!("{name} speed"), "arcsec/day"));
    }

    // 2. Equatorial coordinates.
    let (mut ra, mut dec) = (Stat::default(), Stat::default());
    for &t in &times {
        for id in 0..=8 {
            let a = swe.get_planet_equatorial(t, id);
            let b = xal.get_planet_equatorial(t, id);
            ra.record(a.clone(), b.clone(), |a, b| angle(a.0, b.0) * 3600.0);
            dec.record(a, b, |a, b| (a.1 - b.1).abs() * 3600.0);
        }
    }
    rows.push(ra.row("RA (Sun..Neptune)", "arcsec"));
    rows.push(dec.row("Declination (Sun..Neptune)", "arcsec"));

    // 3. Houses at random geographic positions (|lat| <= 60).
    for hsys in *b"PKOEWS" {
        let (mut cusps, mut asc, mut mc) = (Stat::default(), Stat::default(), Stat::default());
        for &t in &times {
            let lat = rng.range(-60.0, 60.0);
            let lon = rng.range(-180.0, 180.0);
            let a = swe.get_houses(t, lat, lon, hsys as i32);
            let b = xal.get_houses(t, lat, lon, hsys as i32);
            cusps.record(a.clone(), b.clone(), |a, b| {
                a.0.iter()
                    .zip(&b.0)
                    .map(|(x, y)| angle(*x, *y) * 3600.0)
                    .fold(0.0, f64::max)
            });
            asc.record(a.clone(), b.clone(), |a, b| angle(a.1[0], b.1[0]) * 3600.0);
            mc.record(a, b, |a, b| angle(a.1[1], b.1[1]) * 3600.0);
        }
        let h = hsys as char;
        rows.push(cusps.row(&format!("Houses {h}: worst cusp"), "arcsec"));
        if hsys == b'P' {
            rows.push(asc.row("Ascendant", "arcsec"));
            rows.push(mc.row("MC", "arcsec"));
        }
    }

    // 4. Ayanamsa per sidereal mode.
    for (mode, name) in [
        (1, "Lahiri"),
        (0, "Fagan-Bradley"),
        (3, "Raman"),
        (5, "Krishnamurti"),
    ] {
        let mut stat = Stat::default();
        for &t in &times {
            let a: Result<f64, String> = Ok(swe.get_ayanamsa_ut_for_mode(t, mode, 0.0, 0.0));
            let b: Result<f64, String> = Ok(xal.get_ayanamsa_ut_for_mode(t, mode, 0.0, 0.0));
            stat.record(a, b, |a, b| (a - b).abs() * 3600.0);
        }
        rows.push(stat.row(&format!("Ayanamsa {name}"), "arcsec"));
    }

    // 5. Event timings (root finding is costlier, so use a tenth of the samples).
    let events = (samples / 10).max(20);
    let secs =
        |a: &DateTime<Utc>, b: &DateTime<Utc>| (*a - *b).num_milliseconds().abs() as f64 / 1000.0;
    let (mut terms, mut moons, mut sun_in, mut moon_in) = (
        Stat::default(),
        Stat::default(),
        Stat::default(),
        Stat::default(),
    );
    let mut terms_over_minute = 0;
    for &t in times.iter().take(events) {
        let year_start = Utc.with_ymd_and_hms(t.year(), 1, 1, 0, 0, 0).unwrap();
        let idx = (rng.next_u64() % 24) as u8;
        let (a, b) = (
            swe.find_solar_term_time(year_start, idx),
            xal.find_solar_term_time(year_start, idx),
        );
        if let (Ok(a), Ok(b)) = (&a, &b) {
            if secs(a, b) > 60.0 {
                terms_over_minute += 1;
            }
        }
        terms.record(a, b, secs);
        moons.record(
            swe.find_new_moon_before(t),
            xal.find_new_moon_before(t),
            secs,
        );
        sun_in.record(
            swe.find_next_planet_sign_entry(t, 0),
            xal.find_next_planet_sign_entry(t, 0),
            secs,
        );
        moon_in.record(
            swe.find_next_planet_sign_entry(t, 1),
            xal.find_next_planet_sign_entry(t, 1),
            secs,
        );
    }
    rows.push(terms.row("Solar term (절기) time", "s"));
    rows.push(moons.row("New moon (삭) time", "s"));
    rows.push(sun_in.row("Sun sign ingress time", "s"));
    rows.push(moon_in.row("Moon sign ingress time", "s"));

    for row in rows {
        println!("{row}");
    }
    println!("\nSolar terms differing by more than 60 s: {terms_over_minute} / {events}");

    // 6. Coverage outside the analytical Pluto window.
    println!("\n## Pluto coverage\n");
    for year in [1850, 1884, 1885, 2099, 2100, 2200] {
        let t = Utc.with_ymd_and_hms(year, 6, 1, 0, 0, 0).unwrap();
        let fmt = |r: Result<(f64, f64), eon_astro::AstroError>| match r {
            Ok((lon, _)) => format!("{lon:.4}°"),
            Err(e) => format!("error: {e}"),
        };
        println!(
            "- {year}: swisseph {} / xalen {}",
            fmt(swe.get_planet_full(t, 9, 256)),
            fmt(xal.get_planet_full(t, 9, 256))
        );
    }

    // 7. Per-call cost (release build recommended).
    println!("\n## Per-call cost\n");
    println!("| call | swisseph | xalen |");
    println!("|---|---|---|");
    type Call = dyn Fn(&AstroEngine, DateTime<Utc>);
    let bench = |engine: &AstroEngine, f: &Call| {
        let started = std::time::Instant::now();
        for &t in &times {
            f(engine, t);
        }
        started.elapsed().as_secs_f64() * 1e6 / times.len() as f64
    };
    let calls: [(&str, &Call); 4] = [
        ("Sun longitude+speed", &|e, t| {
            let _ = e.get_planet_full(t, 0, 256);
        }),
        ("Moon longitude+speed", &|e, t| {
            let _ = e.get_planet_full(t, 1, 256);
        }),
        ("Placidus houses", &|e, t| {
            let _ = e.get_houses(t, 37.5, 127.0, b'P' as i32);
        }),
        ("Lahiri ayanamsa", &|e, t| {
            let _ = e.get_ayanamsa_ut_for_mode(t, 1, 0.0, 0.0);
        }),
    ];
    for (name, f) in calls {
        println!(
            "| {name} | {:.1} µs | {:.1} µs |",
            bench(&swe, f),
            bench(&xal, f)
        );
    }
}
