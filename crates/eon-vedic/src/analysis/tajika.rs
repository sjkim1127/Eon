use crate::core::chart::VedicChart;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TajikaAspectType {
    Mitra(bool),  // Friend (true = Very Friendly 5/9, false = Friendly 3/11)
    Shatru(bool), // Enemy (true = Very Hostile 1/7, false = Hostile 4/10)
    Sama,         // Neutral
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Saham {
    pub name: String,
    pub name_kr: String,
    pub formula: String,
    pub longitude: f64,
    pub rasi: u8,
    pub house: u8,
    pub lord: VedicPlanet,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MuddaDashaPeriod {
    pub planet: VedicPlanet,
    pub planet_kr: String,
    pub duration_days: f64,
    pub start_day_offset: f64,
    pub end_day_offset: f64,
}

/// A period of the Patyayini annual dasha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatyayiniPeriod {
    /// [`VedicPlanet::Ascendant`] stands for the lagna of the annual chart.
    pub lord: VedicPlanet,
    pub patyamsha_deg: f64,
    pub duration_days: f64,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_periods: Vec<PatyayiniPeriod>,
}

/// Patyayini dasha of an annual chart, starting at the solar return
/// (`annual_chart.panchanga.current_time`) and lasting `year_days`.
///
/// The lagna and the seven grahas are ordered by their degree within their
/// signs (ties in the order lagna, Sun, Moon, Mars, Mercury, Jupiter, Venus,
/// Saturn). Each gets the share of the year that its distance from the previous
/// degree bears to the highest one, and its antardashas run through the same
/// order starting with itself (K.S. Charak, *A Textbook of Varshaphala*).
/// The result is empty when every degree is zero.
#[must_use]
pub fn calculate_patyayini(annual_chart: &VedicChart, year_days: f64) -> Vec<PatyayiniPeriod> {
    let degree = |longitude: f64| longitude.rem_euclid(30.0);
    let mut order = vec![(
        VedicPlanet::Ascendant,
        degree(annual_chart.ascendant.sidereal_deg),
    )];
    order.extend(VedicPlanet::GRAHAS[..7].iter().filter_map(|&planet| {
        annual_chart
            .planets
            .iter()
            .find(|p| p.planet == planet)
            .map(|p| (planet, degree(p.sidereal_deg)))
    }));
    // A stable sort keeps the order above for equal degrees.
    order.sort_by(|a, b| a.1.total_cmp(&b.1));

    let highest = order.last().map_or(0.0, |entry| entry.1);
    if highest <= 0.0 {
        return Vec::new();
    }
    let shares: Vec<f64> = order
        .iter()
        .scan(0.0, |previous, &(_, degree)| {
            let share = degree - *previous;
            *previous = degree;
            Some(share)
        })
        .collect();

    let birth = annual_chart.panchanga.current_time;
    let after = |days: f64| birth + Duration::milliseconds((days * 86_400_000.0).round() as i64);
    let period = |lord, share, days, from: f64, to: f64| PatyayiniPeriod {
        lord,
        patyamsha_deg: share,
        duration_days: days,
        start_time: after(from),
        end_time: after(to),
        sub_periods: Vec::new(),
    };

    let mut elapsed = 0.0;
    order
        .iter()
        .enumerate()
        .map(|(index, &(lord, degree))| {
            let days = year_days * shares[index] / highest;
            let end = year_days * degree / highest;
            let mut main = period(lord, shares[index], days, elapsed, end);

            let mut run = 0.0;
            main.sub_periods = (0..order.len())
                .map(|step| {
                    let other = (index + step) % order.len();
                    let part = days * shares[other] / highest;
                    let from = elapsed + run;
                    run += part;
                    // The last antardasha closes the main period exactly.
                    let to = if step + 1 == order.len() {
                        end
                    } else {
                        elapsed + run
                    };
                    period(order[other].0, shares[other], part, from, to)
                })
                .collect();
            elapsed = end;
            main
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanchaVargeeyaBala {
    pub planet: VedicPlanet,
    pub kshetra_bala: f64,
    pub uchcha_bala: f64,
    pub hadda_bala: f64,
    pub drekkana_bala: f64,
    pub navamsha_bala: f64,
    pub total_virupas: f64,
    pub grade: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TajikaYogaInfo {
    pub name: String,
    pub name_kr: String,
    pub description: String,
    pub planets_involved: Vec<VedicPlanet>,
    pub is_benefic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MunthaAnalysis {
    pub muntha_rasi: u8,
    pub muntha_house: u8,
    pub muntha_lord: VedicPlanet,
    pub summary: String,
    pub details: String,
}

pub struct TajikaEngine;

impl TajikaEngine {
    /// Muntha: the natal ascendant's sign, advanced one sign for every completed year of
    /// life (Samjnatantra 1.66). In the first year it is the natal ascendant's own sign.
    pub fn calculate_muntha(birth_lagna_rasi: u8, completed_years: u32) -> u8 {
        let rasi_0 = (u32::from(birth_lagna_rasi) + 11 + completed_years % 12) % 12;
        (rasi_0 + 1) as u8
    }

    /// Muntha Analysis for 12 Houses
    pub fn analyze_muntha(
        chart: &VedicChart,
        birth_lagna_rasi: u8,
        age_years: u32,
    ) -> MunthaAnalysis {
        let muntha_rasi = Self::calculate_muntha(birth_lagna_rasi, age_years);
        let annual_lagna_rasi = chart.ascendant.rasi;
        let muntha_house = ((muntha_rasi as i16 - annual_lagna_rasi as i16 + 12) % 12 + 1) as u8;
        let muntha_lord = VedicPlanet::get_ruler_of(muntha_rasi);

        let (summary, details) = match muntha_house {
            1 => (
                "Muntha in House 1 (Ascendant): Vitality Boost & Initiative".to_string(),
                "Physical vitality peaks with rising honor and prominence; exceptionally favorable for initiating major endeavors.".to_string(),
            ),
            2 => (
                "Muntha in House 2 (Wealth): Asset Accumulation & Financial Harvest".to_string(),
                "Smooth wealth accumulation and domestic tranquility with diversification of income streams.".to_string(),
            ),
            3 => (
                "Muntha in House 3 (Courage/Siblings): Decisive Action & Short Journeys".to_string(),
                "Strong support from peers and siblings; decisive action and active mobility yield solid achievements.".to_string(),
            ),
            4 => (
                "Muntha in House 4 (Home/Mother): Domestic Changes & Inner Stability".to_string(),
                "Changes in residence or property emerge; a period to build inner foundations and emotional security.".to_string(),
            ),
            5 => (
                "Muntha in House 5 (Wisdom/Creativity): Intellect Flourishing & Creative Returns".to_string(),
                "Intellectual creativity reaches its height; auspicious for children, speculative gains, and strategic planning.".to_string(),
            ),
            6 => (
                "Muntha in House 6 (Overcoming Obstacles): Victory over Competition & Health Discipline".to_string(),
                "Overcomes adversaries and obstacles effectively; vigilant health management and stress balance are essential.".to_string(),
            ),
            7 => (
                "Muntha in House 7 (Partnership): Alliances & Relational Dynamic".to_string(),
                "Business collaborations and marriage dynamics take center stage; careful interpersonal diplomacy is key.".to_string(),
            ),
            8 => (
                "Muntha in House 8 (Transformation): Prudent Risk Management & Internal Overhaul".to_string(),
                "Sudden shifts or unexpected expenditures may arise; avoid reckless expansion and cultivate patient endurance.".to_string(),
            ),
            9 => (
                "Muntha in House 9 (Fortune/Dharma): Spiritual Insight, Travel & Auspicious Guidance".to_string(),
                "Fortune smiles through mentors and benefactors; notable growth in philosophical depth and higher learning.".to_string(),
            ),
            10 => (
                "Muntha in House 10 (Career/Karma): Professional Distinction & Elevated Status".to_string(),
                "Remarkable achievements in career with rising authority, promotion, and professional recognition.".to_string(),
            ),
            11 => (
                "Muntha in House 11 (Gains/Aspirations): Manifestation of Goals & Major Profits".to_string(),
                "Long-held aspirations are realized; substantial income surge fueled by influential networks.".to_string(),
            ),
            12 => (
                "Muntha in House 12 (Recalibration/Rest): Outflow Management & Spiritual Retreat".to_string(),
                "Elevated expenditures or inner restlessness call for mindful introspection, rest, and meditation.".to_string(),
            ),
            _ => (
                "Muntha Alignment Calculated".to_string(),
                "Standard interpretation based on Muntha house placement.".to_string(),
            ),
        };

        MunthaAnalysis {
            muntha_rasi,
            muntha_house,
            muntha_lord,
            summary,
            details,
        }
    }

    /// Tajika Aspects (Drishti)
    pub fn get_aspect_type(house_diff_1_indexed: u8) -> TajikaAspectType {
        match house_diff_1_indexed {
            3 | 11 => TajikaAspectType::Mitra(false),
            5 | 9 => TajikaAspectType::Mitra(true),
            1 | 7 => TajikaAspectType::Shatru(true),
            4 | 10 => TajikaAspectType::Shatru(false),
            _ => TajikaAspectType::Sama,
        }
    }

    /// Ithasala Yoga (Applying Aspect within Orb)
    pub fn check_ithasala(
        p1_long: f64,
        p1_speed: f64,
        p2_long: f64,
        p2_speed: f64,
        orb: f64,
    ) -> bool {
        let (faster_long, _faster_speed, slower_long, _slower_speed) = if p1_speed > p2_speed {
            (p1_long, p1_speed, p2_long, p2_speed)
        } else {
            (p2_long, p2_speed, p1_long, p1_speed)
        };

        let diff = (slower_long - faster_long + 360.0) % 360.0;
        diff > 0.0 && diff <= orb
    }

    /// Legacy alias for 36 Sahams
    pub fn calculate_sahams(chart: &VedicChart) -> Vec<Saham> {
        Self::calculate_all_sahams(chart)
    }

    /// 36 Complete Classical Tajika Sahams
    pub fn calculate_all_sahams(chart: &VedicChart) -> Vec<Saham> {
        let mut results = Vec::new();
        let lagna = chart.ascendant.sidereal_deg;
        let is_day = chart.panchanga.is_day_birth;

        let get_p = |p: VedicPlanet| {
            chart
                .planets
                .iter()
                .find(|pos| pos.planet == p)
                .map(|pos| pos.sidereal_deg)
                .unwrap_or(0.0)
        };

        let sun = get_p(VedicPlanet::Sun);
        let moon = get_p(VedicPlanet::Moon);
        let mars = get_p(VedicPlanet::Mars);
        let merc = get_p(VedicPlanet::Mercury);
        let jup = get_p(VedicPlanet::Jupiter);
        let ven = get_p(VedicPlanet::Venus);
        let sat = get_p(VedicPlanet::Saturn);

        let h8_cusp = chart
            .house_cusps
            .get(7)
            .copied()
            .unwrap_or((lagna + 210.0) % 360.0);
        let h9_cusp = chart
            .house_cusps
            .get(8)
            .copied()
            .unwrap_or((lagna + 240.0) % 360.0);
        let h11_cusp = chart
            .house_cusps
            .get(10)
            .copied()
            .unwrap_or((lagna + 300.0) % 360.0);
        let h12_cusp = chart
            .house_cusps
            .get(11)
            .copied()
            .unwrap_or((lagna + 330.0) % 360.0);

        let lagna_lord_pos = VedicPlanet::get_ruler_of(chart.ascendant.rasi);
        let lagna_lord = get_p(lagna_lord_pos);
        let h9_lord = get_p(VedicPlanet::get_ruler_of(
            (chart.ascendant.rasi + 7) % 12 + 1,
        ));
        let h11_lord = get_p(VedicPlanet::get_ruler_of(
            (chart.ascendant.rasi + 9) % 12 + 1,
        ));
        let h12_lord = get_p(VedicPlanet::get_ruler_of(
            (chart.ascendant.rasi + 10) % 12 + 1,
        ));

        // A term of a saham: its name in the formula and its longitude.
        type Term = (&'static str, f64);
        // `a - b + c`, the order in which the classical rules give a saham.
        let project = |[a, b, c]: [Term; 3]| (a.1 - b.1 + c.1).rem_euclid(360.0);

        let asc: Term = ("Lagna", lagna);
        let su: Term = ("Sun", sun);
        let mo: Term = ("Moon", moon);
        let ma: Term = ("Mars", mars);
        let me: Term = ("Mercury", merc);
        let ju: Term = ("Jupiter", jup);
        let ve: Term = ("Venus", ven);
        let sa: Term = ("Saturn", sat);
        let ll: Term = ("LagnaLord", lagna_lord);
        let h8: Term = ("H8", h8_cusp);
        let h9: Term = ("H9", h9_cusp);
        let h11: Term = ("H11", h11_cusp);
        let h12: Term = ("H12", h12_cusp);
        let l9: Term = ("H9Lord", h9_lord);
        let l11: Term = ("H11Lord", h11_lord);
        let l12: Term = ("H12Lord", h12_lord);
        let sign_lord =
            |longitude: f64| get_p(VedicPlanet::get_ruler_of((longitude / 30.0) as u8 + 1));
        let sun_lord: Term = ("SunSignLord", sign_lord(sun));
        let moon_lord: Term = ("MoonSignLord", sign_lord(moon));

        // The formula for this chart: by day as written, by night as written for the night.
        let by = |day: [Term; 3], night: [Term; 3]| if is_day { day } else { night };
        // By night the two terms of the arc change places.
        let reversed = |[a, b, c]: [Term; 3]| by([a, b, c], [b, a, c]);

        let punya: Term = ("Punya", project(reversed([mo, su, asc])));
        let vidya: Term = ("Vidya", project(reversed([su, mo, asc])));
        // Mars cannot be measured from himself when he rules the ascendant.
        let samartha = if lagna_lord_pos == VedicPlanet::Mars {
            [ju, ma, asc]
        } else {
            reversed([ma, ll, asc])
        };

        // Samjnatantra 3.5-3.22, as quoted in Balabhadra's Hayanaratna 4.2-4.3; Labha is
        // the Hillajatajika's. Those without "reversed" hold by day and night alike. The
        // sahams that neither text defines keep the day-and-night reversal.
        let sahams_def: [(&str, &str, [Term; 3]); 36] = [
            (
                "Punya",
                "Fortune / Prosperity (Punya)",
                reversed([mo, su, asc]),
            ),
            (
                "Vidya",
                "Learning / Wisdom (Vidya)",
                reversed([su, mo, asc]),
            ),
            ("Yash", "Honor / Fame (Yash)", reversed([ju, punya, asc])),
            (
                "Mitra",
                "Friendship / Allies (Mitra)",
                reversed([vidya, punya, ve]),
            ),
            (
                "Mahatmya",
                "Dignity / Greatness (Mahatmya)",
                reversed([punya, ma, asc]),
            ),
            ("Asha", "Hope / Aspirations (Asha)", reversed([sa, ve, asc])),
            ("Samartha", "Capability / Power (Samartha)", samartha),
            ("Bhratri", "Siblings / Kinship (Bhratri)", [ju, sa, asc]),
            (
                "Gaurava",
                "Self-Esteem / Respect (Gaurava)",
                by([ju, mo, su], [ju, su, mo]),
            ),
            ("Pitri", "Father (Pitri)", reversed([sa, su, asc])),
            ("Matri", "Mother (Matri)", reversed([mo, ve, asc])),
            ("Putra", "Children / Offspring (Putra)", [ju, mo, asc]),
            (
                "Jeeva",
                "Vitality / Life Force (Jeeva)",
                reversed([sa, ju, asc]),
            ),
            (
                "Karma",
                "Profession / Calling (Karma)",
                reversed([ma, me, asc]),
            ),
            ("Roga", "Health / Sickness (Roga)", [asc, mo, asc]),
            ("Kali", "Conflict / Strife (Kali)", reversed([ju, ma, asc])),
            (
                "Shastru",
                "Enemies / Competitors (Shastru)",
                reversed([ma, sa, asc]),
            ),
            ("Bandhu", "Relatives / Community (Bandhu)", [me, mo, asc]),
            ("Mrityu", "Vulnerability / Risk (Mrityu)", [h8, mo, sa]),
            (
                "Paradesa",
                "Foreign Lands / Travel (Paradesa)",
                [h9, l9, asc],
            ),
            ("Vivaha", "Marriage / Union (Vivaha)", [ve, sa, asc]),
            (
                "Santana",
                "Lineage / Progeny (Santana)",
                reversed([sa, mo, asc]),
            ),
            (
                "Strishraddha",
                "Partner Devotion (Strishraddha)",
                reversed([ve, me, asc]),
            ),
            (
                "Vyaya",
                "Expenditure / Loss (Vyaya)",
                reversed([h12, l12, asc]),
            ),
            ("Labha", "Gains / Attainment (Labha)", [h11, l11, asc]),
            (
                "Karyasiddhi",
                "Enterprise Success (Karyasiddhi)",
                by([sa, su, sun_lord], [sa, mo, moon_lord]),
            ),
            ("Vanik", "Trade / Commerce (Vanik)", [mo, me, asc]),
            ("Preeti", "Affection / Love (Preeti)", [vidya, punya, asc]),
            (
                "Jadatha",
                "Stagnation / Delays (Jadatha)",
                reversed([ma, sa, me]),
            ),
            ("Dainya", "Poverty / Lack (Dainya)", reversed([l9, ll, asc])),
            ("Rajya", "Power / Kingdom (Rajya)", reversed([sa, su, asc])),
            (
                "SantanaSukha",
                "Joy of Children (SantanaSukha)",
                reversed([ju, ve, asc]),
            ),
            (
                "Desanthara",
                "Relocation / Emigration (Desanthara)",
                reversed([h9, asc, asc]),
            ),
            (
                "Dharma",
                "Righteousness / Ethics (Dharma)",
                reversed([ju, su, asc]),
            ),
            (
                "Svami",
                "Sovereign / Leadership (Svami)",
                reversed([ll, su, asc]),
            ),
            (
                "Gurubhaktu",
                "Devotion / Faith (Gurubhaktu)",
                reversed([su, ju, asc]),
            ),
        ];

        for (name, name_kr, terms) in sahams_def {
            let long = project(terms);
            let rasi = (long / 30.0).floor() as u8 + 1;
            let house = ((rasi as i16 - chart.ascendant.rasi as i16 + 12) % 12 + 1) as u8;
            let lord = VedicPlanet::get_ruler_of(rasi);
            let [a, b, c] = terms;

            results.push(Saham {
                name: name.to_string(),
                name_kr: name_kr.to_string(),
                formula: format!("{} - {} + {}", a.0, b.0, c.0),
                longitude: long,
                rasi,
                house,
                lord,
            });
        }

        results
    }

    /// Pancha-Vargeeya Bala (5-Fold Strength in Tajika)
    pub fn calculate_pancha_vargeeya_bala(chart: &VedicChart) -> Vec<PanchaVargeeyaBala> {
        let mut results = Vec::new();
        let planets = [
            VedicPlanet::Sun,
            VedicPlanet::Moon,
            VedicPlanet::Mars,
            VedicPlanet::Mercury,
            VedicPlanet::Jupiter,
            VedicPlanet::Venus,
            VedicPlanet::Saturn,
        ];

        for &planet in &planets {
            let pos = match chart.planets.iter().find(|p| p.planet == planet) {
                Some(p) => p,
                None => continue,
            };

            // Friendship with a division's lord is positional: counted from the planet, the
            // lord in the 3rd, 5th, 9th or 11th is a friend, in the 1st, 4th, 7th or 10th an
            // enemy, otherwise neutral.
            let points = |lord: VedicPlanet, [own, friend, neutral, enemy]: [f64; 4]| {
                if lord == planet {
                    return own;
                }
                match chart.planets.iter().find(|p| p.planet == lord) {
                    Some(l) => match (l.rasi + 12 - pos.rasi) % 12 + 1 {
                        3 | 5 | 9 | 11 => friend,
                        1 | 4 | 7 | 10 => enemy,
                        _ => neutral,
                    },
                    None => neutral,
                }
            };
            let degrees = pos.sidereal_deg.rem_euclid(30.0);

            // 1. Kshetra Bala (Max 30)
            let kshetra = points(VedicPlanet::get_ruler_of(pos.rasi), [30.0, 22.5, 15.0, 7.5]);

            // 2. Uchcha Bala (Max 20): the arc from the debilitation point over 9.
            let debilitation = (Self::deep_exaltation(planet) + 180.0) % 360.0;
            let mut dist = (pos.sidereal_deg - debilitation).rem_euclid(360.0);
            if dist > 180.0 {
                dist = 360.0 - dist;
            }
            let uchcha = dist / 9.0;

            // 3. Hadda Bala (Max 15)
            let hadda = points(
                Self::hadda_lord(pos.rasi, degrees),
                [15.0, 11.25, 7.5, 3.75],
            );

            // 4. Drekkana Bala (Max 10)
            let drekkana = points(
                Self::tajika_drekkana_lord(pos.rasi, degrees),
                [10.0, 7.5, 5.0, 2.5],
            );

            // 5. Navamsha Bala (Max 5)
            let navamsha = points(
                VedicPlanet::get_ruler_of(Self::navamsha_rasi(pos.sidereal_deg)),
                [5.0, 3.75, 2.5, 1.25],
            );

            let total_virupas = (kshetra + uchcha + hadda + drekkana + navamsha) / 4.0;
            let grade = if total_virupas > 15.0 {
                "Parakrami (Very Strong)".to_string()
            } else if total_virupas >= 10.0 {
                "Poorna Bali (Strong)".to_string()
            } else if total_virupas >= 5.0 {
                "Madhya Bala (Moderate)".to_string()
            } else {
                "Alpa Bala (Weak)".to_string()
            };

            results.push(PanchaVargeeyaBala {
                planet,
                kshetra_bala: kshetra,
                uchcha_bala: uchcha,
                hadda_bala: hadda,
                drekkana_bala: drekkana,
                navamsha_bala: navamsha,
                total_virupas,
                grade,
            });
        }

        results
    }

    /// Mudda Dasha of the first year of life, read from the Moon of `chart`, which must be
    /// the natal chart. For an annual chart use [`TajikaEngine::calculate_mudda_dasha_for`].
    pub fn calculate_mudda_dasha(chart: &VedicChart) -> Vec<MuddaDashaPeriod> {
        let moon = chart
            .planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Moon)
            .map_or(0.0, |p| p.sidereal_deg);
        Self::calculate_mudda_dasha_for(moon, 0, 365.25)
    }

    /// Mudda Dasha of the year that begins after `completed_years`, for a natal Moon at
    /// `natal_moon_deg` (sidereal), with the periods scaled to `year_days`.
    ///
    /// The first lord is `(completed_years + natal nakshatra - 2) mod 9` in the order Sun,
    /// Moon, Mars, Rahu, Jupiter, Saturn, Mercury, Ketu, Venus (K. S. Charak). Only the
    /// untraversed part of its period opens the year; the rest closes it.
    pub fn calculate_mudda_dasha_for(
        natal_moon_deg: f64,
        completed_years: u32,
        year_days: f64,
    ) -> Vec<MuddaDashaPeriod> {
        // Days out of 360.
        const LORDS: [(VedicPlanet, &str, f64); 9] = [
            (VedicPlanet::Sun, "Sun", 18.0),
            (VedicPlanet::Moon, "Moon", 30.0),
            (VedicPlanet::Mars, "Mars", 21.0),
            (VedicPlanet::Rahu, "Rahu", 54.0),
            (VedicPlanet::Jupiter, "Jupiter", 48.0),
            (VedicPlanet::Saturn, "Saturn", 57.0),
            (VedicPlanet::Mercury, "Mercury", 51.0),
            (VedicPlanet::Ketu, "Ketu", 21.0),
            (VedicPlanet::Venus, "Venus", 60.0),
        ];

        let nakshatras = natal_moon_deg.rem_euclid(360.0) / (360.0 / 27.0);
        let nakshatra = nakshatras.floor() as u32 + 1;
        let traversed = nakshatras.fract();
        // `nakshatra - 3` is the 0-based index of the rule's 1-based result.
        let first = (completed_years % 9 + nakshatra + 6) as usize % 9;

        let mut parts: Vec<(usize, f64)> = vec![(first, LORDS[first].2 * (1.0 - traversed))];
        parts.extend((1..9).map(|i| {
            let index = (first + i) % 9;
            (index, LORDS[index].2)
        }));
        if traversed > 0.0 {
            parts.push((first, LORDS[first].2 * traversed));
        }

        let mut offset = 0.0;
        parts
            .into_iter()
            .map(|(index, days)| {
                let (planet, planet_kr, _) = LORDS[index];
                let duration_days = days / 360.0 * year_days;
                let start = offset;
                offset += duration_days;
                MuddaDashaPeriod {
                    planet,
                    planet_kr: planet_kr.to_string(),
                    duration_days,
                    start_day_offset: start,
                    end_day_offset: offset,
                }
            })
            .collect()
    }

    /// Deep exaltation point as a sidereal longitude.
    fn deep_exaltation(planet: VedicPlanet) -> f64 {
        match planet {
            VedicPlanet::Sun => 10.0,
            VedicPlanet::Moon => 33.0,
            VedicPlanet::Mars => 298.0,
            VedicPlanet::Mercury => 165.0,
            VedicPlanet::Jupiter => 95.0,
            VedicPlanet::Venus => 357.0,
            VedicPlanet::Saturn => 200.0,
            _ => 0.0,
        }
    }

    /// Lord of the Tajika Hadda (term) at `degrees` of sign `rasi`.
    fn hadda_lord(rasi: u8, degrees: f64) -> VedicPlanet {
        use VedicPlanet::{Jupiter as Ju, Mars as Ma, Mercury as Me, Saturn as Sa, Venus as Ve};
        // Upper bound of each term, Aries to Pisces.
        const TERMS: [[(f64, VedicPlanet); 5]; 12] = [
            [(6.0, Ju), (12.0, Ve), (20.0, Me), (25.0, Ma), (30.0, Sa)],
            [(8.0, Ve), (14.0, Me), (22.0, Ju), (27.0, Sa), (30.0, Ma)],
            [(6.0, Me), (12.0, Ve), (17.0, Ju), (24.0, Ma), (30.0, Sa)],
            [(7.0, Ma), (13.0, Ve), (19.0, Me), (26.0, Ju), (30.0, Sa)],
            [(6.0, Ju), (11.0, Ve), (18.0, Sa), (24.0, Me), (30.0, Ma)],
            [(7.0, Me), (17.0, Ve), (21.0, Ju), (28.0, Ma), (30.0, Sa)],
            [(6.0, Sa), (14.0, Me), (21.0, Ju), (28.0, Ve), (30.0, Ma)],
            [(7.0, Ma), (11.0, Ve), (19.0, Me), (24.0, Ju), (30.0, Sa)],
            [(12.0, Ju), (17.0, Ve), (21.0, Me), (26.0, Ma), (30.0, Sa)],
            [(7.0, Me), (14.0, Ju), (22.0, Ve), (26.0, Sa), (30.0, Ma)],
            [(7.0, Ve), (13.0, Me), (20.0, Ju), (25.0, Ma), (30.0, Sa)],
            [(12.0, Ve), (16.0, Ju), (19.0, Me), (28.0, Ma), (30.0, Sa)],
        ];
        let terms = &TERMS[usize::from((rasi + 11) % 12)];
        terms
            .iter()
            .find(|(end, _)| degrees < *end)
            .unwrap_or(&terms[4])
            .1
    }

    /// Lord of the Tajika drekkana: the weekday order, running on from Mars at 0 Aries.
    fn tajika_drekkana_lord(rasi: u8, degrees: f64) -> VedicPlanet {
        const WEEK: [VedicPlanet; 7] = [
            VedicPlanet::Sun,
            VedicPlanet::Moon,
            VedicPlanet::Mars,
            VedicPlanet::Mercury,
            VedicPlanet::Jupiter,
            VedicPlanet::Venus,
            VedicPlanet::Saturn,
        ];
        let sign = usize::from((rasi + 11) % 12);
        let decan = (degrees / 10.0) as usize;
        WEEK[(2 + sign + 5 * decan) % 7]
    }

    fn navamsha_rasi(longitude: f64) -> u8 {
        ((longitude / (360.0 / 108.0)).floor() as u32 % 12 + 1) as u8
    }

    /// Ithasala, Esharapha, Kamboola and Khallasara yogas among the seven planets, as
    /// K. S. Charak's *A Textbook of Varshaphala* gives them. The other Tajika yogas are not
    /// computed.
    pub fn detect_tajika_yogas(chart: &VedicChart) -> Vec<TajikaYogaInfo> {
        // Fastest first: a fixed rank, not the speed of the day.
        const PLANETS: [VedicPlanet; 7] = [
            VedicPlanet::Moon,
            VedicPlanet::Mercury,
            VedicPlanet::Venus,
            VedicPlanet::Sun,
            VedicPlanet::Mars,
            VedicPlanet::Jupiter,
            VedicPlanet::Saturn,
        ];

        let mut pairs = Vec::new();
        for (i, &fast) in PLANETS.iter().enumerate() {
            for &slow in &PLANETS[i + 1..] {
                if let Some(applying) = Self::tajika_contact(chart, fast, slow) {
                    pairs.push((fast, slow, applying));
                }
            }
        }

        let yoga =
            |name: &str, label: &str, description: String, planets, is_benefic| TajikaYogaInfo {
                name: name.to_string(),
                name_kr: label.to_string(),
                description,
                planets_involved: planets,
                is_benefic,
            };

        let mut yogas: Vec<TajikaYogaInfo> = pairs
            .iter()
            .map(|&(fast, slow, applying)| {
                if applying {
                    yoga(
                        "Ithasala Yoga",
                        "Ithasala Yoga (Applying Aspect)",
                        format!("{fast:?} applies to {slow:?} within their Deeptamsha orbs, symbolizing cooperative achievement and task fulfillment."),
                        vec![fast, slow],
                        true,
                    )
                } else {
                    yoga(
                        "Esharapha Yoga",
                        "Isharafa Yoga (Separating Aspect)",
                        format!("{fast:?} has passed {slow:?}: the aspect is separating, so the matter has already culminated or passed."),
                        vec![fast, slow],
                        false,
                    )
                }
            })
            .collect();

        // Kamboola and Khallasara judge an Ithasala of the lagna lord, and what the Moon adds.
        let lagna_lord = VedicPlanet::get_ruler_of(chart.ascendant.rasi);
        let moon_applies_to =
            |other| Self::tajika_contact(chart, VedicPlanet::Moon, other) == Some(true);
        let moon = chart.planets.iter().find(|p| p.planet == VedicPlanet::Moon);
        for &(fast, slow, applying) in &pairs {
            let of_lagna_lord = fast == lagna_lord || slow == lagna_lord;
            let Some(moon) = moon else { break };
            if !applying || !of_lagna_lord || fast == VedicPlanet::Moon || slow == VedicPlanet::Moon
            {
                continue;
            }
            if moon_applies_to(fast) || moon_applies_to(slow) {
                yogas.push(yoga(
                    "Kamboola Yoga",
                    "Kamboola Yoga (Lunar Benefic Assurance)",
                    format!("The Moon joins the Ithasala of {fast:?} and {slow:?}, strengthening the annual success it promises."),
                    vec![fast, slow, VedicPlanet::Moon],
                    true,
                ));
            } else if moon.rasi
                != chart
                    .planets
                    .iter()
                    .find(|p| p.planet == fast)
                    .map_or(0, |p| p.rasi)
                && moon.rasi
                    != chart
                        .planets
                        .iter()
                        .find(|p| p.planet == slow)
                        .map_or(0, |p| p.rasi)
                && Self::is_unqualified_moon(chart, moon)
            {
                yogas.push(yoga(
                    "Khallasara Yoga",
                    "Khallasara Yoga (Isolation & Prematurity)",
                    format!("The Moon neither supports the Ithasala of {fast:?} and {slow:?} nor has any strength of its own."),
                    vec![fast, slow, VedicPlanet::Moon],
                    false,
                ));
            }
        }

        yogas
    }

    /// `Some(true)` for an Ithasala of `fast` to `slow`, `Some(false)` for an Esharapha,
    /// `None` when their signs have no aspect or the degrees within them are out of orb.
    fn tajika_contact(chart: &VedicChart, fast: VedicPlanet, slow: VedicPlanet) -> Option<bool> {
        let orb = |planet| match planet {
            VedicPlanet::Sun => 15.0,
            VedicPlanet::Moon => 12.0,
            VedicPlanet::Mars => 8.0,
            VedicPlanet::Mercury | VedicPlanet::Venus => 7.0,
            _ => 9.0,
        };
        let find = |planet| chart.planets.iter().find(|p| p.planet == planet);
        let (f, s) = (find(fast)?, find(slow)?);

        let mut fast_rasi = f.rasi;
        let mut fast_deg = f.sidereal_deg.rem_euclid(30.0);
        // In the last degree the faster planet already acts from the next sign.
        if fast_deg >= 29.0 {
            fast_rasi = fast_rasi % 12 + 1;
            fast_deg -= 30.0;
        }
        let houses = (s.rasi + 12 - fast_rasi) % 12 + 1;
        if matches!(Self::get_aspect_type(houses), TajikaAspectType::Sama) {
            return None;
        }
        let ahead = s.sidereal_deg.rem_euclid(30.0) - fast_deg;
        if ahead.abs() > (orb(fast) + orb(slow)) / 2.0 {
            return None;
        }
        // A retrograde faster planet moves away from the conjunction of degrees.
        // Up to one degree past still counts as a complete Ithasala.
        (!f.is_retrograde).then_some(ahead > -1.0)
    }

    /// A Moon with no dignity and no aspect: not exalted or debilitated, neither aspected nor
    /// joined by a planet, and in neither its own drekkana nor navamsha (it has no Hadda).
    fn is_unqualified_moon(chart: &VedicChart, moon: &crate::chart::VedicPosition) -> bool {
        let degrees = moon.sidereal_deg.rem_euclid(30.0);
        let has_dignity = moon.rasi == VedicPlanet::Moon.exaltation_rasi()
            || moon.rasi == VedicPlanet::Moon.debilitation_rasi()
            || Self::tajika_drekkana_lord(moon.rasi, degrees) == VedicPlanet::Moon
            || Self::navamsha_rasi(moon.sidereal_deg) == 4;
        let aspected = chart.planets.iter().any(|p| {
            !matches!(
                p.planet,
                VedicPlanet::Moon | VedicPlanet::Rahu | VedicPlanet::Ketu
            ) && !matches!(
                Self::get_aspect_type((p.rasi + 12 - moon.rasi) % 12 + 1),
                TajikaAspectType::Sama
            )
        });
        !has_dignity && !aspected
    }

    /// Triplicity ruler of the annual ascendant (Hayanaratna 5.7). Sagittarius to Pisces
    /// have the same ruler by day and by night.
    fn get_tri_rashi_pati(lagna_rasi: u8, is_day: bool) -> VedicPlanet {
        match (lagna_rasi, is_day) {
            (1, true) => VedicPlanet::Sun,
            (1, false) => VedicPlanet::Jupiter,
            (2, true) => VedicPlanet::Venus,
            (2, false) => VedicPlanet::Moon,
            (3, true) => VedicPlanet::Saturn,
            (3, false) => VedicPlanet::Mercury,
            (4, true) => VedicPlanet::Venus,
            (4, false) => VedicPlanet::Mars,
            (5, true) => VedicPlanet::Jupiter,
            (5, false) => VedicPlanet::Sun,
            (6, true) => VedicPlanet::Moon,
            (6, false) => VedicPlanet::Venus,
            (7, true) => VedicPlanet::Mercury,
            (7, false) => VedicPlanet::Saturn,
            (8, true) => VedicPlanet::Mars,
            (8, false) => VedicPlanet::Venus,
            (9, true) => VedicPlanet::Saturn,
            (9, false) => VedicPlanet::Saturn,
            (10, true) => VedicPlanet::Mars,
            (10, false) => VedicPlanet::Mars,
            (11, true) => VedicPlanet::Jupiter,
            (11, false) => VedicPlanet::Jupiter,
            (12, true) => VedicPlanet::Moon,
            (12, false) => VedicPlanet::Moon,
            _ => VedicPlanet::Sun,
        }
    }

    /// The year lord (Varshesha), chosen from five office-bearers: the lords of the
    /// Muntha, of the natal and the annual ascendant, of the Sun's sign by day or the
    /// Moon's by night, and the triplicity ruler (Hayanaratna 5.8-5.9).
    ///
    /// Only a candidate that aspects the annual ascendant qualifies; the strongest in
    /// Pancha-vargiya Bala wins. Equals are separated by the strength of the aspect, then
    /// by the number of offices held, then in the order: lord of the Sun's or Moon's sign,
    /// triplicity ruler, planet in Ithasala with the Moon, annual ascendant lord. With no
    /// aspecting candidate the Muntha lord rules (the authorities differ here; this is
    /// Yadava's). A winning Moon keeps the year only as triplicity ruler; otherwise it
    /// passes to the planet in Ithasala with her, or else to the lord of her sign.
    pub fn select_year_lord(
        chart: &VedicChart,
        birth_lagna_rasi: u8,
        completed_years: u32,
    ) -> VedicPlanet {
        let annual_lagna_rasi = chart.ascendant.rasi;
        let muntha_rasi = Self::calculate_muntha(birth_lagna_rasi, completed_years);
        let is_day = chart.panchanga.is_day_birth;
        let find = |planet| chart.planets.iter().find(|p| p.planet == planet);

        let muntha_lord = VedicPlanet::get_ruler_of(muntha_rasi);
        let annual_lord = VedicPlanet::get_ruler_of(annual_lagna_rasi);
        let luminary = if is_day {
            VedicPlanet::Sun
        } else {
            VedicPlanet::Moon
        };
        let luminary_lord = find(luminary).map(|p| VedicPlanet::get_ruler_of(p.rasi));
        let triplicity_lord = Self::get_tri_rashi_pati(annual_lagna_rasi, is_day);
        let offices: Vec<VedicPlanet> = [
            Some(muntha_lord),
            Some(VedicPlanet::get_ruler_of(birth_lagna_rasi)),
            Some(annual_lord),
            luminary_lord,
            Some(triplicity_lord),
        ]
        .into_iter()
        .flatten()
        .collect();

        let strengths = Self::calculate_pancha_vargeeya_bala(chart);
        let strength = |planet| {
            strengths
                .iter()
                .find(|b| b.planet == planet)
                .map_or(0.0, |b| b.total_virupas)
        };
        let with_moon =
            |planet| Self::tajika_contact(chart, VedicPlanet::Moon, planet) == Some(true);
        let tie_rank = |planet| {
            [
                Some(planet) == luminary_lord,
                planet == triplicity_lord,
                with_moon(planet),
                planet == annual_lord,
            ]
        };

        let winner = offices
            .iter()
            .filter_map(|&planet| {
                let position = find(planet)?;
                let houses = (annual_lagna_rasi + 12 - position.rasi) % 12 + 1;
                if matches!(Self::get_aspect_type(houses), TajikaAspectType::Sama) {
                    return None;
                }
                let aspect =
                    Self::aspect_points(chart.ascendant.sidereal_deg - position.sidereal_deg);
                let claims = offices.iter().filter(|&&p| p == planet).count();
                Some((planet, strength(planet), aspect, claims))
            })
            .max_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then(a.2.total_cmp(&b.2))
                    .then(a.3.cmp(&b.3))
                    .then_with(|| tie_rank(a.0).cmp(&tie_rank(b.0)))
            })
            .map_or(muntha_lord, |candidate| candidate.0);

        if winner != VedicPlanet::Moon || triplicity_lord == VedicPlanet::Moon {
            return winner;
        }
        strengths
            .iter()
            .filter(|b| b.planet != VedicPlanet::Moon && with_moon(b.planet))
            .max_by(|a, b| a.total_virupas.total_cmp(&b.total_virupas))
            .map(|b| b.planet)
            .or_else(|| find(VedicPlanet::Moon).map(|p| VedicPlanet::get_ruler_of(p.rasi)))
            .unwrap_or(winner)
    }

    /// Points (of 60) of a Tajika aspect, for the arc from the aspecting planet to the
    /// aspected point (Samjnatantra 2.11-2.12): fixed at whole signs, linear between.
    fn aspect_points(arc: f64) -> f64 {
        const POINTS: [f64; 12] = [
            60.0, 0.0, 40.0, 15.0, 45.0, 0.0, 60.0, 0.0, 45.0, 15.0, 10.0, 0.0,
        ];
        let signs = arc.rem_euclid(360.0) / 30.0;
        let from = signs as usize % 12;
        let to = (from + 1) % 12;
        POINTS[from] + (POINTS[to] - POINTS[from]) * signs.fract()
    }
}

pub struct TajikaBala;

impl TajikaBala {
    /// Harsha Bala: five points for each of the four places of joy, 0 to 20
    /// (Hayanaratna 2.9).
    ///
    /// The places are a fixed house of each planet; its own sign or exaltation; day for
    /// the male planets (Sun, Mars, Jupiter) and night for the female (Moon, Mercury,
    /// Venus, Saturn); and houses 1-3 and 7-9 for the female, 4-6 and 10-12 for the male.
    pub fn calculate_harsha_bala(chart: &VedicChart, planet: VedicPlanet) -> u32 {
        let Some(p) = chart.planets.iter().find(|p| p.planet == planet) else {
            return 0;
        };
        let (joy_house, female) = match planet {
            VedicPlanet::Sun => (9, false),
            VedicPlanet::Moon => (3, true),
            VedicPlanet::Mars => (6, false),
            VedicPlanet::Mercury => (1, true),
            VedicPlanet::Jupiter => (11, false),
            VedicPlanet::Venus => (5, true),
            VedicPlanet::Saturn => (12, true),
            _ => return 0,
        };
        let h = p.house_index;
        let places = [
            h == joy_house,
            VedicPlanet::get_ruler_of(p.rasi) == planet || p.rasi == planet.exaltation_rasi(),
            chart.panchanga.is_day_birth != female,
            matches!(h, 1..=3 | 7..=9) == female,
        ];
        places.into_iter().map(|joy| u32::from(joy) * 5).sum()
    }
}
