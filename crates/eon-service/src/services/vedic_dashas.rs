//! The Vedic dashas calculated only on request.

use crate::dto::{
    ConditionalDashaApplicability, ConditionalDashaTimeline, VedicAnalysisInput, VedicExtraDashas,
};
use crate::error::ServiceError;
use chrono::{DateTime, Utc};
use eon_vedic::core::chart::VedicChart;
use eon_vedic::core::config::VedicYearType;
use eon_vedic::core::planets::VedicPlanet;
use eon_vedic::prediction::conditional::ConditionalDashaSystem;
use eon_vedic::prediction::sudarshana;
use eon_vedic::rasi_dashas::{self, DrigYears, RasiDashaPeriod};

const SIGN_DASHAS: [&str; 6] = [
    "sthira",
    "drig",
    "sudasa",
    "narayana",
    "shoola",
    "sudarshana",
];

/// The validated dasha options of an input.
pub(crate) struct DashaRequest {
    /// Trimmed, lower-case names.
    names: Vec<String>,
    levels: u8,
    drig_years: DrigYears,
    brahma_sign: Option<u8>,
}

impl DashaRequest {
    pub(crate) fn parse(input: &VedicAnalysisInput) -> Result<Self, ServiceError> {
        let invalid = |message: String| Err(ServiceError::InvalidInput(message));
        let names: Vec<String> = input
            .dashas
            .iter()
            .map(|name| name.trim().to_ascii_lowercase())
            .collect();
        let systems = ConditionalDashaSystem::ALL.map(ConditionalDashaSystem::id);
        if let Some(unknown) = names.iter().find(|name| {
            let name = name.as_str();
            !(systems.contains(&name)
                || SIGN_DASHAS.contains(&name)
                || name == "applicable"
                || name == "all")
        }) {
            return invalid(format!(
                "Invalid Vedic dasha: {unknown}. Expected {}, {}, applicable, or all",
                systems.join(", "),
                SIGN_DASHAS.join(", ")
            ));
        }
        let levels = input.dasha_levels.unwrap_or(2);
        if !(1..=3).contains(&levels) {
            return invalid(format!(
                "Invalid Vedic dasha_levels: {levels}. Expected 1, 2, or 3"
            ));
        }
        let drig_years = match input.drig_years.as_deref() {
            None => DrigYears::Sthira,
            Some(value) => match value.trim().to_ascii_lowercase().as_str() {
                "sthira" => DrigYears::Sthira,
                "chara" => DrigYears::Chara,
                _ => {
                    return invalid(format!(
                        "Invalid Vedic drig_years: {value}. Expected sthira or chara"
                    ))
                }
            },
        };
        if let Some(sign) = input.brahma_sign {
            if !(1..=12).contains(&sign) {
                return invalid(format!(
                    "Invalid Vedic brahma_sign: {sign}. Expected 1 to 12"
                ));
            }
        }
        let wants = |id: &str| names.iter().any(|name| name == id || name == "all");
        for (given, used, option, needs) in [
            (
                input.dasha_levels.is_some(),
                !names.is_empty(),
                "dasha_levels",
                "a dasha",
            ),
            (
                input.drig_years.is_some(),
                wants("drig"),
                "drig_years",
                "the drig dasha",
            ),
            (
                input.brahma_sign.is_some(),
                wants("sthira"),
                "brahma_sign",
                "the sthira dasha",
            ),
        ] {
            if given && !used {
                return invalid(format!("Vedic {option} needs {needs}"));
            }
        }
        Ok(Self {
            names,
            levels,
            drig_years,
            brahma_sign: input.brahma_sign,
        })
    }

    fn wants(&self, id: &str) -> bool {
        self.names.iter().any(|name| name == id || name == "all")
    }

    /// The requested dashas, or `None` when the input names none.
    pub(crate) fn calculate(
        &self,
        chart: &VedicChart,
        birth: DateTime<Utc>,
        evaluation: DateTime<Utc>,
        year_type: VedicYearType,
    ) -> Option<VedicExtraDashas> {
        if self.names.is_empty() {
            return None;
        }
        let applicable = self.names.iter().any(|name| name == "applicable");
        let moon = chart
            .planets
            .iter()
            .find(|p| p.planet == VedicPlanet::Moon)
            .map(|p| p.sidereal_deg);
        let conditional = ConditionalDashaSystem::ALL
            .into_iter()
            .filter_map(|system| {
                let applies = system.applies(chart);
                if !(self.wants(system.id()) || (applicable && applies)) {
                    return None;
                }
                Some(ConditionalDashaTimeline {
                    system,
                    applies,
                    periods: system.calculate(moon?, birth, self.levels, year_type),
                })
            })
            .collect();

        // Sign dashas have two levels: periods and their antardashas.
        let trimmed = |mut periods: Vec<RasiDashaPeriod>| {
            if self.levels < 2 {
                periods.iter_mut().for_each(|p| p.sub_periods.clear());
            }
            periods
        };
        let sthira = self.wants("sthira").then(|| {
            let mut dasha =
                rasi_dashas::calculate_sthira_dasha(chart, birth, year_type, self.brahma_sign);
            dasha.periods = trimmed(dasha.periods);
            dasha
        });
        let drig = self.wants("drig").then(|| {
            trimmed(rasi_dashas::calculate_drig_dasha(
                chart,
                birth,
                year_type,
                self.drig_years,
            ))
        });
        let sudasa = self.wants("sudasa").then(|| {
            let mut dasha = rasi_dashas::calculate_sudasa(chart, birth, year_type);
            dasha.periods = trimmed(dasha.periods);
            dasha
        });
        let narayana = self
            .wants("narayana")
            .then(|| rasi_dashas::calculate_narayana_dasha_for_year_type(chart, birth, year_type));
        let shoola = self
            .wants("shoola")
            .then(|| rasi_dashas::calculate_shoola_dasha_for_year_type(chart, birth, year_type));
        let sudarshana = self
            .wants("sudarshana")
            .then(|| sudarshana::completed_dasha_years(birth, evaluation, year_type))
            .flatten()
            .map(|age| {
                let mut year = sudarshana::sudarshana_year(chart, birth, age, year_type);
                match self.levels {
                    1 => year.months.clear(),
                    2 => year.months.iter_mut().for_each(|m| m.sub_periods.clear()),
                    _ => {}
                }
                year
            });

        Some(VedicExtraDashas {
            conditional,
            sthira,
            drig,
            sudasa,
            narayana,
            shoola,
            sudarshana,
        })
    }
}

/// The birth condition of every conditional dasha.
pub(crate) fn applicability(chart: &VedicChart) -> Vec<ConditionalDashaApplicability> {
    ConditionalDashaSystem::ALL
        .into_iter()
        .map(|system| ConditionalDashaApplicability {
            system,
            applies: system.applies(chart),
        })
        .collect()
}
