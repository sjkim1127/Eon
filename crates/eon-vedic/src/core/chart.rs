use crate::core::config::{NodeCalculation, VedicConfig};
use crate::core::error::VedicError;
use crate::planets::VedicPlanet;
use chrono::{DateTime, Datelike, TimeZone, Timelike, Utc};
use eon_astro::AstroEngine;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicPosition {
    pub planet: VedicPlanet,
    pub tropical_deg: f64,
    pub sidereal_deg: f64,
    pub nakshatra: u8, // 1~27
    pub pada: u8,      // 1~4
    pub rasi: u8,      // 1~12 (Sign) - D1

    // Additional Info
    pub house_index: u8, // 1~12 (Bhava) - Calculated from Lagna
    pub speed: f64,      // Degrees per day
    pub is_retrograde: bool,
    pub is_combust: bool,
    pub declination: f64, // Equatorial declination

    // Varga Positions (Sign Index 1~12)
    pub hora_rasi: u8,             // D2
    pub drekkana_rasi: u8,         // D3
    pub chaturthamsha_rasi: u8,    // D4
    pub panchamsa_rasi: u8,        // D5
    pub saptamsa_rasi: u8,         // D7
    pub ashtamsa_rasi: u8,         // D8
    pub navamsa_rasi: u8,          // D9
    pub dasamsa_rasi: u8,          // D10
    pub shashtamsa_rasi: u8,       // D6
    pub rudramsa_rasi: u8,         // D11
    pub dwadasamsa_rasi: u8,       // D12
    pub shodashamsa_rasi: u8,      // D16
    pub vimsamsa_rasi: u8,         // D20
    pub chaturvimshamsa_rasi: u8,  // D24
    pub saptavimsamsa_rasi: u8,    // D27
    pub trimsamsa_rasi: u8,        // D30
    pub khavedamsa_rasi: u8,       // D40
    pub akshavedamsa_rasi: u8,     // D45
    pub shashtyamsa_rasi: u8,      // D60
    pub navanavamsa_rasi: u8,      // D81
    pub ashtottaramsa_rasi: u8,    // D108
    pub dwadasdwadasamsa_rasi: u8, // D144
}

impl VedicPosition {
    /// Sidereal sign name for a 1..=12 rasi index (`"Unknown"` otherwise)
    pub fn rasi_name(rasi: u8) -> &'static str {
        const NAMES: [&str; 12] = [
            "Aries",
            "Taurus",
            "Gemini",
            "Cancer",
            "Leo",
            "Virgo",
            "Libra",
            "Scorpio",
            "Sagittarius",
            "Capricorn",
            "Aquarius",
            "Pisces",
        ];
        match rasi {
            1..=12 => NAMES[rasi as usize - 1],
            _ => "Unknown",
        }
    }

    /// Compact human/LLM-readable form, e.g. `Cancer 12°34' (Pushya Pada 2)`
    pub fn describe(&self) -> String {
        let deg = if self.sidereal_deg.is_finite() {
            self.sidereal_deg.rem_euclid(30.0)
        } else {
            0.0
        };
        let whole = deg.floor();
        let minutes = ((deg - whole) * 60.0).floor();
        format!(
            "{} {:.0}°{:02.0}' ({} Pada {})",
            Self::rasi_name(self.rasi),
            whole,
            minutes,
            crate::analysis::nakshatra::NakshatraEngine::get_name(self.nakshatra),
            self.pada
        )
    }

    /// Get rasi (1..12) for the given varga chart type
    pub fn varga_rasi(&self, vt: crate::calc::varga::VargaType) -> u8 {
        use crate::calc::varga::VargaType;
        match vt {
            VargaType::D1 => self.rasi,
            VargaType::D2 => self.hora_rasi,
            VargaType::D3 => self.drekkana_rasi,
            VargaType::D4 => self.chaturthamsha_rasi,
            VargaType::D5 => self.panchamsa_rasi,
            VargaType::D6 => self.shashtamsa_rasi,
            VargaType::D7 => self.saptamsa_rasi,
            VargaType::D8 => self.ashtamsa_rasi,
            VargaType::D9 => self.navamsa_rasi,
            VargaType::D10 => self.dasamsa_rasi,
            VargaType::D11 => self.rudramsa_rasi,
            VargaType::D12 => self.dwadasamsa_rasi,
            VargaType::D16 => self.shodashamsa_rasi,
            VargaType::D20 => self.vimsamsa_rasi,
            VargaType::D24 => self.chaturvimshamsa_rasi,
            VargaType::D27 => self.saptavimsamsa_rasi,
            VargaType::D30 => self.trimsamsa_rasi,
            VargaType::D40 => self.khavedamsa_rasi,
            VargaType::D45 => self.akshavedamsa_rasi,
            VargaType::D60 => self.shashtyamsa_rasi,
            VargaType::D81 => self.navanavamsa_rasi,
            VargaType::D108 => self.ashtottaramsa_rasi,
            VargaType::D144 => self.dwadasdwadasamsa_rasi,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VedicChart {
    pub ascendant: VedicPosition,
    pub planets: Vec<VedicPosition>,
    pub aspects: Vec<crate::analysis::aspects::AspectRelation>,
    pub sav: crate::analysis::ashtakavarga::Sarvashtakavarga,
    pub bav: Vec<crate::analysis::ashtakavarga::AshtakavargaPoints>, // Planetary BAV
    pub house_cusps: Vec<f64>,
    /// Sidereal longitude of the midheaven (the culminating degree, not a house
    /// boundary). `None` for a chart that was not computed from a time and place.
    #[serde(default)]
    pub midheaven_deg: Option<f64>,
    pub karakas: Vec<crate::analysis::jaimini::KarakaAssignment>,
    pub arudha_padas: Vec<crate::analysis::jaimini::ArudhaPada>,
    pub special_lagnas: Vec<crate::analysis::jaimini::SpecialLagna>,
    pub bhava_strengths: Vec<crate::analysis::bhava::BhavaStrength>,
    pub vimshopaka_scores: Vec<(VedicPlanet, crate::analysis::vimshopaka::VimshopakaScore)>,
    pub avasthas: Vec<crate::analysis::avasthas::PlanetAvastha>,
    pub panchanga: crate::panchanga::Panchanga,
    pub analysis_report: Option<crate::analysis::report::VedicAnalysisReport>,
    pub ayanamsa: f64,
    #[serde(default)]
    pub shadbalas: Vec<crate::analysis::strength::PlanetStrength>,
}

pub struct VedicChartCalculator {
    engine: AstroEngine,
    config: VedicConfig,
}

impl Default for VedicChartCalculator {
    fn default() -> Self {
        Self::new()
    }
}

impl VedicChartCalculator {
    pub fn engine(&self) -> &AstroEngine {
        &self.engine
    }

    fn calculate_nakshatra_and_pada(sidereal: f64) -> (u8, u8) {
        let sidereal = if sidereal.is_finite() {
            sidereal.rem_euclid(360.0)
        } else {
            0.0
        };
        let nak_pos = sidereal / (360.0 / 27.0);
        let nakshatra = (nak_pos.floor() as u8) + 1;

        let pada_pos = (sidereal % (360.0 / 27.0)) / (360.0 / 108.0);
        let pada = (pada_pos.floor() as u8) + 1;

        (nakshatra, pada)
    }

    pub fn new() -> Self {
        Self {
            engine: AstroEngine::new(),
            config: VedicConfig::default(),
        }
    }

    pub fn with_config(config: VedicConfig) -> Self {
        Self {
            engine: AstroEngine::new(),
            config,
        }
    }

    /// Dasha year length (days) for the configured [`crate::core::config::VedicYearType`].
    fn year_days(&self) -> f64 {
        match self.config.year_type {
            crate::core::config::VedicYearType::Savana => 360.0,
            crate::core::config::VedicYearType::Sidereal => 365.256363,
            crate::core::config::VedicYearType::Gregorian => 365.2425,
        }
    }

    /// Full chart for `time`, with the analysis report evaluated at the system clock.
    ///
    /// Reads `Utc::now()` to pick the report's current dasha period, so
    /// `analysis_report.dasha_focus` changes as time passes. Use
    /// [`Self::calculate_at`] for a deterministic chart and report, or
    /// [`Self::calculate_natal`] for the natal geometry alone.
    pub fn calculate(
        &self,
        time: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
    ) -> Result<VedicChart, VedicError> {
        self.calculate_at(time, latitude, longitude, Utc::now())
    }

    /// Full chart for `time`, with the analysis report evaluated at `evaluation_time`.
    ///
    /// `evaluation_time` only selects the report's current dasha period; the
    /// natal geometry is the same as [`Self::calculate_natal`]. Pure: the same
    /// birth input, configuration and evaluation instant always give the same chart.
    pub fn calculate_at(
        &self,
        time: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
        evaluation_time: DateTime<Utc>,
    ) -> Result<VedicChart, VedicError> {
        let mut chart = self.calculate_natal(time, latitude, longitude)?;
        chart.analysis_report = Some(
            crate::analysis::report::VedicAnalysisReport::generate_with_year_days_at(
                &chart,
                time,
                chart.ascendant.rasi,
                self.year_days(),
                evaluation_time,
            ),
        );
        Ok(chart)
    }

    /// Natal geometry and strengths for `time`, without the analysis report.
    ///
    /// Neither reads the clock nor generates report text: `analysis_report` is
    /// `None`. Every other field matches [`Self::calculate_at`].
    pub fn calculate_natal(
        &self,
        time: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
    ) -> Result<VedicChart, VedicError> {
        let ayanamsa =
            crate::calc::ayanamsa::get_ayanamsa(&self.engine, time, self.config.ayanamsa);

        let hsys = match self.config.house_system {
            crate::core::config::HouseSystem::WholeSign => b'W' as i32,
            crate::core::config::HouseSystem::Sripati => b'S' as i32,
        };

        let (cusps, ascmc) = self.engine.get_houses(time, latitude, longitude, hsys)?;

        let asc_sidereal = (ascmc[0] - ayanamsa + 360.0) % 360.0;
        let sidereal_cusps: Vec<f64> = match self.config.house_system {
            // Sign boundaries do not move with the ayanamsa: they are those of the
            // sidereal zodiac, counted from the sign of the sidereal ascendant.
            crate::core::config::HouseSystem::WholeSign => {
                let first = (asc_sidereal / 30.0).floor() * 30.0;
                (0..12)
                    .map(|i| (first + f64::from(i) * 30.0) % 360.0)
                    .collect()
            }
            // Quadrant cusps are built from the angles, so they rotate with them.
            crate::core::config::HouseSystem::Sripati => cusps
                .iter()
                .map(|c| (c - ayanamsa + 360.0) % 360.0)
                .collect(),
        };

        let asc_rasi = (asc_sidereal / 30.0).floor() as u8 + 1;

        let create_position = |planet: VedicPlanet,
                               sidereal: f64,
                               tropical: f64,
                               speed: f64,
                               declination: f64,
                               sun_sidereal: Option<f64>|
         -> VedicPosition {
            let (nakshatra, pada) = Self::calculate_nakshatra_and_pada(sidereal);
            let rasi = (sidereal / 30.0).floor() as u8 + 1;

            let house_index = match self.config.house_system {
                crate::core::config::HouseSystem::WholeSign => {
                    ((rasi as i32 - asc_rasi as i32 + 12) % 12) as u8 + 1
                }
                crate::core::config::HouseSystem::Sripati => {
                    // A Sripati cusp is where its house starts.
                    let mut h = 0;
                    for i in 0..12 {
                        let s_start = sidereal_cusps[i];
                        let s_end = sidereal_cusps[(i + 1) % 12];

                        let in_house = if s_start < s_end {
                            sidereal >= s_start && sidereal < s_end
                        } else {
                            sidereal >= s_start || sidereal < s_end
                        };

                        if in_house {
                            h = i + 1;
                            break;
                        }
                    }
                    h as u8
                }
            };

            VedicPosition {
                planet,
                tropical_deg: tropical,
                sidereal_deg: sidereal,
                nakshatra,
                pada,
                rasi,
                house_index,
                speed,
                is_retrograde: speed < 0.0,
                is_combust: if let Some(sun_long) = sun_sidereal {
                    if planet == VedicPlanet::Sun {
                        false
                    } else {
                        let diff = (sidereal - sun_long).abs();
                        let d = if diff > 180.0 { 360.0 - diff } else { diff };
                        let limit = match planet {
                            VedicPlanet::Moon => 12.0,
                            VedicPlanet::Mars => 17.0,
                            VedicPlanet::Mercury => {
                                if speed < 0.0 {
                                    12.0
                                } else {
                                    14.0
                                }
                            }
                            VedicPlanet::Jupiter => 11.0,
                            VedicPlanet::Venus => 10.0,
                            VedicPlanet::Saturn => 15.0,
                            _ => 0.0,
                        };
                        d < limit
                    }
                } else {
                    false
                },
                declination,
                hora_rasi: crate::calc::varga::VargaType::D2.calculate_rasi(sidereal),
                drekkana_rasi: crate::calc::varga::VargaType::D3.calculate_rasi(sidereal),
                chaturthamsha_rasi: crate::calc::varga::VargaType::D4.calculate_rasi(sidereal),
                panchamsa_rasi: crate::calc::varga::VargaType::D5.calculate_rasi(sidereal),
                saptamsa_rasi: crate::calc::varga::VargaType::D7.calculate_rasi(sidereal),
                ashtamsa_rasi: crate::calc::varga::VargaType::D8.calculate_rasi(sidereal),
                navamsa_rasi: crate::calc::varga::VargaType::D9.calculate_rasi(sidereal),
                dasamsa_rasi: crate::calc::varga::VargaType::D10.calculate_rasi(sidereal),
                shashtamsa_rasi: crate::calc::varga::VargaType::D6.calculate_rasi(sidereal),
                rudramsa_rasi: crate::calc::varga::VargaType::D11.calculate_rasi(sidereal),
                dwadasamsa_rasi: crate::calc::varga::VargaType::D12.calculate_rasi(sidereal),
                shodashamsa_rasi: crate::calc::varga::VargaType::D16.calculate_rasi(sidereal),
                vimsamsa_rasi: crate::calc::varga::VargaType::D20.calculate_rasi(sidereal),
                chaturvimshamsa_rasi: crate::calc::varga::VargaType::D24.calculate_rasi(sidereal),
                saptavimsamsa_rasi: crate::calc::varga::VargaType::D27.calculate_rasi(sidereal),
                trimsamsa_rasi: crate::calc::varga::VargaType::D30.calculate_rasi(sidereal),
                khavedamsa_rasi: crate::calc::varga::VargaType::D40.calculate_rasi(sidereal),
                akshavedamsa_rasi: crate::calc::varga::VargaType::D45.calculate_rasi(sidereal),
                shashtyamsa_rasi: crate::calc::varga::VargaType::D60.calculate_rasi(sidereal),
                navanavamsa_rasi: crate::calc::varga::VargaType::D81.calculate_rasi(sidereal),
                ashtottaramsa_rasi: crate::calc::varga::VargaType::D108.calculate_rasi(sidereal),
                dwadasdwadasamsa_rasi: crate::calc::varga::VargaType::D144.calculate_rasi(sidereal),
            }
        };

        let planets_names = [
            VedicPlanet::Sun,
            VedicPlanet::Moon,
            VedicPlanet::Mars,
            VedicPlanet::Mercury,
            VedicPlanet::Jupiter,
            VedicPlanet::Venus,
            VedicPlanet::Saturn,
            VedicPlanet::Rahu,
        ];

        let mut planets = Vec::with_capacity(planets_names.len() + 1);
        let mut sun_sidereal = 0.0_f64;
        for p in &planets_names {
            let se_id = if *p == VedicPlanet::Rahu {
                match self.config.node_calc {
                    NodeCalculation::MeanNode => 10,
                    NodeCalculation::TrueNode => 11,
                }
            } else {
                p.se_id()
            };
            let flag = 256 | 2;
            let (trop, speed, _ra, dec) = self
                .engine
                .get_planet_full_and_equatorial(time, se_id, flag)?;
            let sidereal = (trop - ayanamsa + 360.0) % 360.0;
            if *p == VedicPlanet::Sun {
                sun_sidereal = sidereal;
            }
            planets.push(create_position(
                *p,
                sidereal,
                trop,
                speed,
                dec,
                Some(sun_sidereal),
            ));

            if *p == VedicPlanet::Rahu {
                let ketu_sidereal = (sidereal + 180.0) % 360.0;
                let ketu_tropical = (trop + 180.0) % 360.0;
                let ketu_dec = -dec;
                planets.push(create_position(
                    VedicPlanet::Ketu,
                    ketu_sidereal,
                    ketu_tropical,
                    speed,
                    ketu_dec,
                    Some(sun_sidereal),
                ));
            }
        }

        let asc_position = create_position(
            VedicPlanet::Ascendant,
            asc_sidereal,
            ascmc[0],
            0.0,
            0.0,
            Some(sun_sidereal),
        );

        let sun_deg = planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Sun)
            .map(|p| p.sidereal_deg)
            .unwrap_or(0.0);
        let moon_deg = planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Moon)
            .map(|p| p.sidereal_deg)
            .unwrap_or(0.0);

        let panchanga = crate::panchanga::PanchangaEngine::calculate(
            sun_deg, moon_deg, time, latitude, longitude,
        );

        let mut chart = VedicChart {
            ascendant: asc_position,
            planets,
            aspects: Vec::new(),
            sav: crate::analysis::ashtakavarga::Sarvashtakavarga { points: [0; 12] },
            bav: Vec::new(),
            house_cusps: sidereal_cusps,
            midheaven_deg: Some((ascmc[1] - ayanamsa + 360.0) % 360.0),
            karakas: Vec::new(),
            arudha_padas: Vec::new(),
            special_lagnas: Vec::new(),
            bhava_strengths: Vec::new(),
            vimshopaka_scores: Vec::new(),
            avasthas: Vec::new(),
            panchanga,
            analysis_report: None,
            ayanamsa,
            shadbalas: Vec::new(),
        };

        chart.aspects = crate::analysis::aspects::AspectEngine::calculate_aspects(&chart);

        let bav_planets = [
            VedicPlanet::Sun,
            VedicPlanet::Moon,
            VedicPlanet::Mars,
            VedicPlanet::Mercury,
            VedicPlanet::Jupiter,
            VedicPlanet::Venus,
            VedicPlanet::Saturn,
        ];
        let mut bav = Vec::with_capacity(bav_planets.len());
        let mut sav_points = [0u8; 12];
        for &p in &bav_planets {
            let entry = crate::analysis::ashtakavarga::AshtakavargaEngine::calculate_bav(p, &chart);
            for (dst, &src) in sav_points.iter_mut().zip(&entry.points) {
                *dst += src;
            }
            bav.push(entry);
        }
        chart.sav = crate::analysis::ashtakavarga::Sarvashtakavarga { points: sav_points };
        chart.bav = bav;

        chart.karakas = crate::analysis::jaimini::JaiminiEngine::calculate_karakas(&chart, true);
        chart.arudha_padas =
            crate::analysis::jaimini::JaiminiEngine::calculate_arudha_padas(&chart);
        chart.special_lagnas =
            crate::analysis::jaimini::JaiminiEngine::calculate_special_lagnas(&chart);
        chart.shadbalas = crate::analysis::strength::StrengthEngine::calculate_all(&chart);
        chart.bhava_strengths = crate::analysis::bhava::BhavaEngine::calculate_all(&chart);

        let mut avasthas = Vec::with_capacity(chart.planets.len());
        for p in &chart.planets {
            avasthas.push(crate::analysis::avasthas::AvasthaEngine::calculate(
                p, &chart,
            ));
        }
        chart.avasthas = avasthas;

        let mut v_scores = Vec::with_capacity(chart.planets.len());
        for p in &chart.planets {
            v_scores.push((
                p.planet,
                crate::analysis::vimshopaka::VimshopakaEngine::calculate(p, &chart),
            ));
        }
        chart.vimshopaka_scores = v_scores;

        Ok(chart)
    }

    /// Solar Return (Varshaphala) chart for `target_year`, with the analysis
    /// report evaluated at the system clock.
    ///
    /// Reads `Utc::now()` to pick the report's current dasha period. Use
    /// [`Self::calculate_solar_return_at`] for a deterministic result.
    pub fn calculate_solar_return(
        &self,
        birth_time: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
        target_year: i32,
    ) -> Result<VedicChart, VedicError> {
        self.calculate_solar_return_at(birth_time, latitude, longitude, target_year, Utc::now())
    }

    /// Solar Return (Varshaphala) chart for `target_year`, with the analysis
    /// report evaluated at `evaluation_time`.
    ///
    /// Pure: the same birth input, configuration, target year and evaluation
    /// instant always give the same chart.
    pub fn calculate_solar_return_at(
        &self,
        birth_time: DateTime<Utc>,
        latitude: f64,
        longitude: f64,
        target_year: i32,
        evaluation_time: DateTime<Utc>,
    ) -> Result<VedicChart, VedicError> {
        // 1. Get birth Sun sidereal longitude
        let birth_chart = self.calculate_natal(birth_time, latitude, longitude)?;
        let birth_sun_sidereal = birth_chart
            .planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Sun)
            .map(|p| p.sidereal_deg)
            .unwrap_or(0.0);

        // 2. Find time when Sun returns to this sidereal longitude in the target year
        // Handle Feb 29 leap year birthday for non-leap years
        let (m, d) = if birth_time.month() == 2 && birth_time.day() == 29 {
            let is_leap =
                (target_year % 4 == 0 && target_year % 100 != 0) || (target_year % 400 == 0);
            if is_leap {
                (2, 29)
            } else {
                (3, 1)
            }
        } else {
            (birth_time.month(), birth_time.day())
        };

        let approx_time = Utc
            .with_ymd_and_hms(target_year, m, d, birth_time.hour(), birth_time.minute(), 0)
            .single()
            .ok_or_else(|| VedicError::CalculationError("Invalid approx time".to_string()))?;

        let mut current_guess = approx_time;
        for _ in 0..3 {
            let ayanamsa = crate::calc::ayanamsa::get_ayanamsa(
                &self.engine,
                current_guess,
                self.config.ayanamsa,
            );
            let target_tropical = (birth_sun_sidereal + ayanamsa) % 360.0;
            if let Ok(exact_time) = self
                .engine
                .find_time_for_longitude(current_guess, target_tropical)
            {
                current_guess = exact_time;
            }
        }

        // 3. Natal geometry at the exact return time
        let mut annual_chart = self.calculate_natal(current_guess, latitude, longitude)?;

        // Report with the birth lagna context and the exact return time
        annual_chart.analysis_report = Some(
            crate::analysis::report::VedicAnalysisReport::generate_with_year_days_at(
                &annual_chart,
                current_guess,
                birth_chart.ascendant.rasi,
                self.year_days(),
                evaluation_time,
            ),
        );

        Ok(annual_chart)
    }
}

#[cfg(test)]
mod tests {
    use super::VedicChartCalculator;
    use crate::core::config::{VedicConfig, VedicYearType};
    use chrono::{TimeZone, Utc};

    #[test]
    fn nakshatra_and_pada_start_boundary_is_correct() {
        let (nak, pada) = VedicChartCalculator::calculate_nakshatra_and_pada(0.0);
        assert_eq!(nak, 1);
        assert_eq!(pada, 1);
    }

    #[test]
    fn nakshatra_and_pada_transition_boundary_is_correct() {
        let segment = 360.0 / 27.0;

        let (nak_before, pada_before) =
            VedicChartCalculator::calculate_nakshatra_and_pada(segment - 1e-9);
        assert_eq!(nak_before, 1);
        assert_eq!(pada_before, 4);

        let (nak_after, pada_after) = VedicChartCalculator::calculate_nakshatra_and_pada(segment);
        assert_eq!(nak_after, 2);
        assert_eq!(pada_after, 1);
    }

    #[test]
    fn nakshatra_and_pada_normalizes_wrapped_angles() {
        assert_eq!(
            VedicChartCalculator::calculate_nakshatra_and_pada(360.0),
            VedicChartCalculator::calculate_nakshatra_and_pada(0.0)
        );
        assert_eq!(
            VedicChartCalculator::calculate_nakshatra_and_pada(-0.001),
            VedicChartCalculator::calculate_nakshatra_and_pada(359.999)
        );
        assert_eq!(
            VedicChartCalculator::calculate_nakshatra_and_pada(f64::NAN),
            (1, 1)
        );
    }

    #[test]
    fn configured_dasha_year_type_changes_report_timeline() {
        let birth = Utc.with_ymd_and_hms(1990, 5, 15, 10, 30, 0).unwrap();
        let mut savana = VedicConfig::default();
        savana.year_type = VedicYearType::Savana;
        let gregorian = VedicConfig::default();

        let savana_chart = VedicChartCalculator::with_config(savana)
            .calculate(birth, 37.5665, 126.978)
            .unwrap();
        let gregorian_chart = VedicChartCalculator::with_config(gregorian)
            .calculate(birth, 37.5665, 126.978)
            .unwrap();
        let savana_end = savana_chart
            .analysis_report
            .as_ref()
            .unwrap()
            .dasha_timeline[0]
            .end_date;
        let gregorian_end = gregorian_chart
            .analysis_report
            .as_ref()
            .unwrap()
            .dasha_timeline[0]
            .end_date;

        assert!(savana_end < gregorian_end);
    }
}

#[cfg(test)]
mod describe_tests {
    use super::*;

    #[test]
    fn rasi_name_is_bounds_checked() {
        assert_eq!(VedicPosition::rasi_name(1), "Aries");
        assert_eq!(VedicPosition::rasi_name(12), "Pisces");
        assert_eq!(VedicPosition::rasi_name(0), "Unknown");
        assert_eq!(VedicPosition::rasi_name(13), "Unknown");
    }
}
