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
    /// Calculate Muntha (Annual Progressed Point)
    pub fn calculate_muntha(birth_lagna_rasi: u8, age_years: u32) -> u8 {
        let rasi_0 = (birth_lagna_rasi as u32 + 11 + age_years - 1) % 12;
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

        let calc_saham = |a: f64, b: f64, ref_pt: f64, day_mode: bool| -> f64 {
            if day_mode == is_day {
                (a - b + ref_pt + 360.0) % 360.0
            } else {
                (b - a + ref_pt + 360.0) % 360.0
            }
        };

        let sahams_def = vec![
            (
                "Punya",
                "Fortune / Prosperity (Punya)",
                "Moon - Sun + Lagna",
                moon,
                sun,
                lagna,
                true,
            ),
            (
                "Vidya",
                "Learning / Wisdom (Vidya)",
                "Sun - Moon + Lagna",
                sun,
                moon,
                lagna,
                true,
            ),
            (
                "Yash",
                "Honor / Fame (Yash)",
                "Jupiter - Punya + Lagna",
                jup,
                (moon - sun + lagna + 360.0) % 360.0,
                lagna,
                true,
            ),
            (
                "Mitra",
                "Friendship / Allies (Mitra)",
                "Jupiter - Punya + Lagna",
                jup,
                (moon - sun + lagna + 360.0) % 360.0,
                lagna,
                false,
            ),
            (
                "Mahatmya",
                "Dignity / Greatness (Mahatmya)",
                "Punya - Mars + Lagna",
                (moon - sun + lagna + 360.0) % 360.0,
                mars,
                lagna,
                true,
            ),
            (
                "Asha",
                "Hope / Aspirations (Asha)",
                "Saturn - Venus + Lagna",
                sat,
                ven,
                lagna,
                true,
            ),
            (
                "Samartha",
                "Capability / Power (Samartha)",
                "Mars - LagnaLord + Lagna",
                mars,
                lagna_lord,
                lagna,
                true,
            ),
            (
                "Bhratri",
                "Siblings / Kinship (Bhratri)",
                "Jupiter - Saturn + Lagna",
                jup,
                sat,
                lagna,
                true,
            ),
            (
                "Gaurava",
                "Self-Esteem / Respect (Gaurava)",
                "Sun - Moon + Lagna",
                sun,
                moon,
                lagna,
                true,
            ),
            (
                "Pitri",
                "Father (Pitri)",
                "Saturn - Sun + Lagna",
                sat,
                sun,
                lagna,
                true,
            ),
            (
                "Matri",
                "Mother (Matri)",
                "Moon - Venus + Lagna",
                moon,
                ven,
                lagna,
                true,
            ),
            (
                "Putra",
                "Children / Offspring (Putra)",
                "Jupiter - Moon + Lagna",
                jup,
                moon,
                lagna,
                true,
            ),
            (
                "Jeeva",
                "Vitality / Life Force (Jeeva)",
                "Saturn - Jupiter + Lagna",
                sat,
                jup,
                lagna,
                true,
            ),
            (
                "Karma",
                "Profession / Calling (Karma)",
                "Mars - Sun + Lagna",
                mars,
                sun,
                lagna,
                true,
            ),
            (
                "Roga",
                "Health / Sickness (Roga)",
                "Lagna - Moon + Lagna",
                lagna,
                moon,
                lagna,
                true,
            ),
            (
                "Kali",
                "Conflict / Strife (Kali)",
                "Jupiter - Mars + Lagna",
                jup,
                mars,
                lagna,
                true,
            ),
            (
                "Shastru",
                "Enemies / Competitors (Shastru)",
                "Mars - Saturn + Lagna",
                mars,
                sat,
                lagna,
                true,
            ),
            (
                "Bandhu",
                "Relatives / Community (Bandhu)",
                "Mercury - Moon + Lagna",
                merc,
                moon,
                lagna,
                true,
            ),
            (
                "Mrityu",
                "Vulnerability / Risk (Mrityu)",
                "H8 - Moon + Lagna",
                h8_cusp,
                moon,
                lagna,
                true,
            ),
            (
                "Paradesa",
                "Foreign Lands / Travel (Paradesa)",
                "H9 - H9Lord + Lagna",
                h9_cusp,
                h9_lord,
                lagna,
                true,
            ),
            (
                "Vivaha",
                "Marriage / Union (Vivaha)",
                "Venus - Sun + Lagna",
                ven,
                sun,
                lagna,
                true,
            ),
            (
                "Santana",
                "Lineage / Progeny (Santana)",
                "Saturn - Moon + Lagna",
                sat,
                moon,
                lagna,
                true,
            ),
            (
                "Strishraddha",
                "Partner Devotion (Strishraddha)",
                "Venus - Mercury + Lagna",
                ven,
                merc,
                lagna,
                true,
            ),
            (
                "Vyaya",
                "Expenditure / Loss (Vyaya)",
                "H12 - H12Lord + Lagna",
                h12_cusp,
                h12_lord,
                lagna,
                true,
            ),
            (
                "Labha",
                "Gains / Attainment (Labha)",
                "H11 - H11Lord + Lagna",
                h11_cusp,
                h11_lord,
                lagna,
                true,
            ),
            (
                "Karyasiddhi",
                "Enterprise Success (Karyasiddhi)",
                "Saturn - Sun + Lagna",
                sat,
                sun,
                lagna,
                false,
            ),
            (
                "Vanik",
                "Trade / Commerce (Vanik)",
                "Mercury - Moon + Lagna",
                merc,
                moon,
                lagna,
                false,
            ),
            (
                "Preeti",
                "Affection / Love (Preeti)",
                "Punya - Vidya + Lagna",
                (moon - sun + lagna + 360.0) % 360.0,
                (sun - moon + lagna + 360.0) % 360.0,
                lagna,
                true,
            ),
            (
                "Jadatha",
                "Stagnation / Delays (Jadatha)",
                "Mars - Saturn + Lagna",
                mars,
                sat,
                lagna,
                false,
            ),
            (
                "Dainya",
                "Poverty / Lack (Dainya)",
                "H9Lord - LagnaLord + Lagna",
                h9_lord,
                lagna_lord,
                lagna,
                true,
            ),
            (
                "Rajya",
                "Power / Kingdom (Rajya)",
                "Saturn - Sun + Lagna",
                sat,
                sun,
                lagna,
                true,
            ),
            (
                "SantanaSukha",
                "Joy of Children (SantanaSukha)",
                "Jupiter - Venus + Lagna",
                jup,
                ven,
                lagna,
                true,
            ),
            (
                "Desanthara",
                "Relocation / Emigration (Desanthara)",
                "H9 - Lagna + Lagna",
                h9_cusp,
                lagna,
                lagna,
                true,
            ),
            (
                "Dharma",
                "Righteousness / Ethics (Dharma)",
                "Jupiter - Sun + Lagna",
                jup,
                sun,
                lagna,
                true,
            ),
            (
                "Svami",
                "Sovereign / Leadership (Svami)",
                "LagnaLord - Sun + Lagna",
                lagna_lord,
                sun,
                lagna,
                true,
            ),
            (
                "Gurubhaktu",
                "Devotion / Faith (Gurubhaktu)",
                "Sun - Jupiter + Lagna",
                sun,
                jup,
                lagna,
                true,
            ),
        ];

        for (name, name_kr, formula, a, b, ref_pt, day_mode) in sahams_def {
            let long = calc_saham(a, b, ref_pt, day_mode);
            let rasi = (long / 30.0).floor() as u8 + 1;
            let house = ((rasi as i16 - chart.ascendant.rasi as i16 + 12) % 12 + 1) as u8;
            let lord = VedicPlanet::get_ruler_of(rasi);

            results.push(Saham {
                name: name.to_string(),
                name_kr: name_kr.to_string(),
                formula: formula.to_string(),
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

    /// Tri-Rashi Pati Selection Table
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
            (9, false) => VedicPlanet::Mercury,
            (10, true) => VedicPlanet::Mars,
            (10, false) => VedicPlanet::Moon,
            (11, true) => VedicPlanet::Jupiter,
            (11, false) => VedicPlanet::Sun,
            (12, true) => VedicPlanet::Moon,
            (12, false) => VedicPlanet::Mars,
            _ => VedicPlanet::Sun,
        }
    }

    /// Selection of Year Lord (Varsheshwara) - Full Orthodox Tajika Implementation
    pub fn select_year_lord(
        chart: &VedicChart,
        birth_lagna_rasi: u8,
        age_years: u32,
    ) -> VedicPlanet {
        let annual_lagna_rasi = chart.ascendant.rasi;
        let muntha_rasi = Self::calculate_muntha(birth_lagna_rasi, age_years);
        let is_day = chart.panchanga.is_day_birth;

        let mut candidates = Vec::new();
        candidates.push(VedicPlanet::get_ruler_of(muntha_rasi));
        candidates.push(VedicPlanet::get_ruler_of(birth_lagna_rasi));
        candidates.push(VedicPlanet::get_ruler_of(annual_lagna_rasi));

        if is_day {
            if let Some(sun) = chart.planets.iter().find(|p| p.planet == VedicPlanet::Sun) {
                candidates.push(VedicPlanet::get_ruler_of(sun.rasi));
            }
        } else {
            if let Some(moon) = chart.planets.iter().find(|p| p.planet == VedicPlanet::Moon) {
                candidates.push(VedicPlanet::get_ruler_of(moon.rasi));
            }
        }

        candidates.push(Self::get_tri_rashi_pati(annual_lagna_rasi, is_day));

        let eligible: Vec<VedicPlanet> = candidates
            .into_iter()
            .filter(|&p| {
                if let Some(pos) = chart.planets.iter().find(|pos| pos.planet == p) {
                    let dist = (pos.rasi as i16 - annual_lagna_rasi as i16 + 12) % 12;
                    let aspect = Self::get_aspect_type((dist + 1) as u8);
                    !matches!(aspect, TajikaAspectType::Sama)
                        || p == VedicPlanet::get_ruler_of(annual_lagna_rasi)
                } else {
                    false
                }
            })
            .collect();

        if eligible.is_empty() {
            return VedicPlanet::get_ruler_of(muntha_rasi);
        }

        let mut strongest = eligible[0];
        let mut max_bala = 0;

        for p in eligible {
            let bala = TajikaBala::calculate_harsha_bala(chart, p);
            if bala >= max_bala {
                max_bala = bala;
                strongest = p;
            }
        }

        strongest
    }
}

pub struct TajikaBala;

impl TajikaBala {
    /// Harsha Bala (4 factors of Joy)
    pub fn calculate_harsha_bala(chart: &VedicChart, planet: VedicPlanet) -> u32 {
        let mut score = 0;
        let p_pos = chart.planets.iter().find(|p| p.planet == planet);

        if let Some(p) = p_pos {
            let h = p.house_index;
            match planet {
                VedicPlanet::Sun if h == 9 => score += 1,
                VedicPlanet::Moon if h == 4 => score += 1,
                VedicPlanet::Mars if h == 6 => score += 1,
                VedicPlanet::Mercury if h == 1 => score += 1,
                VedicPlanet::Jupiter if h == 11 => score += 1,
                VedicPlanet::Venus if h == 5 => score += 1,
                VedicPlanet::Saturn if h == 12 => score += 1,
                _ => {}
            }

            let lord = VedicPlanet::get_ruler_of(p.rasi);
            if lord == planet || p.rasi == planet.exaltation_rasi() {
                score += 1;
            }

            let is_day = chart.panchanga.is_day_birth;
            match planet {
                VedicPlanet::Sun | VedicPlanet::Mars | VedicPlanet::Jupiter if is_day => score += 1,
                VedicPlanet::Moon | VedicPlanet::Venus | VedicPlanet::Saturn if !is_day => {
                    score += 1
                }
                _ => {}
            }

            if [1, 4, 7, 10].contains(&h) {
                score += 1;
            }
        }
        score
    }
}
