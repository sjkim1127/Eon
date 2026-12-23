use crate::dto::*;
use crate::error::ServiceError;
use chrono::{DateTime, Utc};

pub fn analyze_saju(input: SajuAnalysisInput) -> Result<SajuAnalysisOutput, ServiceError> {
    crate::services::saju::analyze(input)
}

/// Vedic analysis evaluated at `input.current.now_utc`; deterministic for a
/// given input.
pub fn analyze_vedic(input: VedicAnalysisInput) -> Result<VedicAnalysisOutput, ServiceError> {
    crate::services::vedic::analyze(input)
}

pub fn analyze_vedic_compatibility(
    input: VedicCompatibilityInput,
) -> Result<VedicCompatibilityOutput, ServiceError> {
    crate::services::vedic::analyze_compatibility(input)
}

/// Zi Wei Dou Shu analysis; a missing `target_year` reads the system clock.
/// Use [`analyze_zwds_at`] for a deterministic result.
pub fn analyze_zwds(input: ZwdsAnalysisInput) -> Result<ZwdsAnalysisOutput, ServiceError> {
    analyze_zwds_at(input, Utc::now())
}

/// Zi Wei Dou Shu analysis; a missing `target_year` defaults to the UTC year of
/// `evaluation_time`.
pub fn analyze_zwds_at(
    input: ZwdsAnalysisInput,
    evaluation_time: DateTime<Utc>,
) -> Result<ZwdsAnalysisOutput, ServiceError> {
    crate::services::zwds::analyze_at(input, evaluation_time)
}

/// Two-person Zi Wei Dou Shu 合盤 (cross-chart 四化 flights and star overlaps; heuristic score).
pub fn analyze_zwds_compatibility(
    a: ZwdsAnalysisInput,
    b: ZwdsAnalysisInput,
) -> Result<ZwdsCompatibilityOutput, ServiceError> {
    crate::services::zwds::analyze_compatibility(a, b)
}

pub fn analyze_qimen(input: QimenAnalysisInput) -> Result<QimenAnalysisOutput, ServiceError> {
    crate::services::qimen::analyze_qimen(input)
}

/// QiMen plate for the moment in `input` (birth chart, or a divination chart for any moment)
/// plus a reading of the palaces that stand for `question`.
pub fn analyze_qimen_question(
    input: QimenAnalysisInput,
    question: eon_qimen::analysis::question::QimenQuestion,
) -> Result<QimenQuestionOutput, ServiceError> {
    let is_male = input.is_male;
    let output = crate::services::qimen::analyze_qimen(input)?;
    let reading = eon_qimen::analysis::question::read_question(
        &output.report.pan,
        &output.report.insights,
        question,
        is_male,
    );
    Ok(QimenQuestionOutput {
        meta: output.meta,
        report: output.report,
        reading,
    })
}

pub fn analyze_transit(input: TransitAnalysisInput) -> Result<TransitAnalysisOutput, ServiceError> {
    crate::services::transit::analyze(input)
}

/// Entry of `skipped_engines` for an engine that failed with `error`.
fn skipped_engine(engine: &str, error: &ServiceError) -> SkippedEngine {
    let reason = match error {
        ServiceError::BirthTimeRequired(_) => "Birth time of day is unknown; this engine depends on the ascendant, houses or hour-based chart and is not evaluated.".to_string(),
        other => other.to_string(),
    };
    SkippedEngine {
        engine: engine.to_string(),
        reason,
    }
}

/// The engine's output, or `None` with the failure recorded in `skipped`.
fn or_skip<T>(
    engine: &str,
    result: Result<T, ServiceError>,
    skipped: &mut Vec<SkippedEngine>,
) -> Option<T> {
    result
        .map_err(|error| skipped.push(skipped_engine(engine, &error)))
        .ok()
}

/// All-engine synthesis evaluated at the system clock.
/// Use [`analyze_all_synthesized_at`] for a deterministic result.
pub fn analyze_all_synthesized(
    input: AnalysisInput,
    is_male: bool,
    name: Option<String>,
) -> Result<SynthesizedOmniAnalysis, ServiceError> {
    analyze_all_synthesized_at(input, is_male, name, Utc::now())
}

/// All-engine synthesis with every time-dependent part evaluated at
/// `evaluation_time`: the Vedic dasha focus, gochara and solar return, the ZWDS
/// annual palace and the numerology personal cycles.
///
/// Pure: the same input and evaluation instant always give the same result.
pub fn analyze_all_synthesized_at(
    input: AnalysisInput,
    is_male: bool,
    name: Option<String>,
    evaluation_time: DateTime<Utc>,
) -> Result<SynthesizedOmniAnalysis, ServiceError> {
    let saju_in = SajuAnalysisInput::new(input.clone(), is_male, false, Some(input.unknown_time));
    let vedic_in = VedicAnalysisInput::new(
        input.clone(),
        Some(input.unknown_time),
        Some(evaluation_time),
    );
    let western_in = WesternAnalysisInput::new(input.clone(), "Placidus".to_string());
    let zwds_in = ZwdsAnalysisInput::new(input.clone(), is_male, None);
    let hd_in = HumanDesignAnalysisInput::new(input.clone());
    let qimen_in = QimenAnalysisInput::new(input.clone(), is_male);
    let num_in = NumerologyAnalysisInput::new(input.clone(), name, None);

    let unknown_time = input.unknown_time;

    // Run sequentially on the calling thread: every astronomy engine is sub-millisecond
    // and shares the thread-local ephemeris frame cache for the same birth UTC instant,
    // whereas spawning 7 OS threads pays thread-creation cost and starts cold caches.
    let saju = analyze_saju(saju_in)?;
    // Vedic is mandatory for a known birth time, but intentionally skipped without one.
    let vedic = match analyze_vedic(vedic_in) {
        Ok(v) => Some(v),
        Err(ServiceError::BirthTimeRequired(_)) if unknown_time => None,
        Err(e) => return Err(e),
    };
    let mut skipped_engines = Vec::new();
    if vedic.is_none() {
        skipped_engines.push(skipped_engine(
            "Vedic astrology",
            &ServiceError::BirthTimeRequired("Vedic astrology".to_string()),
        ));
    }
    let western_res = or_skip(
        "Western astrology",
        analyze_western(western_in),
        &mut skipped_engines,
    );
    let zwds_res = or_skip(
        "Zi Wei Dou Shu",
        analyze_zwds_at(zwds_in, evaluation_time),
        &mut skipped_engines,
    );
    let hd_res = or_skip(
        "Human Design",
        analyze_human_design(hd_in),
        &mut skipped_engines,
    );
    let qimen_res = or_skip(
        "QiMen DunJia",
        analyze_qimen(qimen_in),
        &mut skipped_engines,
    );
    let num_res = or_skip(
        "Numerology",
        analyze_numerology_at(num_in, evaluation_time),
        &mut skipped_engines,
    );

    let handbook = crate::lexicon::build_handbook(
        &saju,
        vedic.as_ref(),
        western_res.as_ref(),
        zwds_res.as_ref(),
        hd_res.as_ref(),
        qimen_res.as_ref(),
        num_res.as_ref(),
    );

    Ok(SynthesizedOmniAnalysis {
        input,
        saju,
        vedic,
        western: western_res,
        zwds: zwds_res,
        human_design: hd_res,
        qimen: qimen_res,
        numerology: num_res,
        handbook,
        skipped_engines,
    })
}

pub fn analyze_iching(input: SajuAnalysisInput) -> Result<IChingAnalysisOutput, ServiceError> {
    let saju_res = analyze_saju(input.clone())?;
    let pillars = &saju_res.report.pillars;
    let birth_year = input.base.year;
    let hour_pillar = pillars
        .hour
        .ok_or_else(|| ServiceError::BirthTimeRequired("I Ching HeLuo".to_string()))?;

    let res = eon_saju::analysis::heluo::calculate_heluo(
        birth_year,
        input.is_male,
        &pillars.year,
        &pillars.month,
        &pillars.day,
        &hour_pillar,
    );

    Ok(IChingAnalysisOutput {
        meta: saju_res.meta,
        result: res,
    })
}

pub fn analyze_western(input: WesternAnalysisInput) -> Result<WesternAnalysisOutput, ServiceError> {
    crate::services::western::analyze(input)
}

pub fn analyze_human_design(
    input: HumanDesignAnalysisInput,
) -> Result<HumanDesignAnalysisOutput, ServiceError> {
    crate::services::human_design::analyze(input)
}

pub fn analyze_hd_connection(
    input1: HumanDesignAnalysisInput,
    input2: HumanDesignAnalysisInput,
) -> Result<eon_human_design::connection::HumanDesignConnectionResult, ServiceError> {
    crate::services::human_design::analyze_connection(input1, input2)
}

pub fn analyze_hd_transit(
    natal_input: HumanDesignAnalysisInput,
    transit_time: chrono::DateTime<chrono::Utc>,
) -> Result<eon_human_design::transit::HumanDesignTransitResult, ServiceError> {
    crate::services::human_design::analyze_transit(natal_input, transit_time)
}

pub fn analyze_hd_return(
    natal_input: HumanDesignAnalysisInput,
    return_type: eon_human_design::transit::ReturnType,
    target_year: i32,
) -> Result<eon_human_design::transit::HumanDesignTransitResult, ServiceError> {
    crate::services::human_design::calculate_return(natal_input, return_type, target_year)
}

pub fn analyze_hd_penta(
    inputs: Vec<HumanDesignAnalysisInput>,
) -> Result<eon_human_design::penta::PentaResult, ServiceError> {
    crate::services::human_design::analyze_penta(inputs)
}

/// Numerology; a missing target date reads the system clock.
/// Use [`analyze_numerology_at`] for a deterministic result.
pub fn analyze_numerology(
    input: NumerologyAnalysisInput,
) -> Result<NumerologyAnalysisOutput, ServiceError> {
    analyze_numerology_at(input, Utc::now())
}

/// Numerology; a missing target date defaults to the UTC date of `evaluation_time`.
pub fn analyze_numerology_at(
    input: NumerologyAnalysisInput,
    evaluation_time: DateTime<Utc>,
) -> Result<NumerologyAnalysisOutput, ServiceError> {
    crate::services::numerology::analyze_at(input, evaluation_time)
}

/// Two-person numerology compatibility (Life Path, Expression and Soul Urge pairs; heuristic).
/// A missing target date reads the system clock; use
/// [`analyze_numerology_compatibility_at`] for a deterministic result.
pub fn analyze_numerology_compatibility(
    a: NumerologyAnalysisInput,
    b: NumerologyAnalysisInput,
) -> Result<NumerologyCompatibilityOutput, ServiceError> {
    analyze_numerology_compatibility_at(a, b, Utc::now())
}

/// Two-person numerology compatibility; a missing target date defaults to the
/// UTC date of `evaluation_time`.
pub fn analyze_numerology_compatibility_at(
    a: NumerologyAnalysisInput,
    b: NumerologyAnalysisInput,
    evaluation_time: DateTime<Utc>,
) -> Result<NumerologyCompatibilityOutput, ServiceError> {
    crate::services::numerology::analyze_compatibility_at(a, b, evaluation_time)
}

/// Synastry and composite chart of two people (Western astrology).
pub fn analyze_western_synastry(
    a: WesternAnalysisInput,
    b: WesternAnalysisInput,
    name_a: &str,
    name_b: &str,
) -> Result<WesternSynastryOutput, ServiceError> {
    crate::services::western::analyze_synastry(a, b, name_a, name_b)
}

/// Secondary progression of a natal chart to `target_time` (Western astrology).
pub fn analyze_western_progression(
    input: WesternAnalysisInput,
    target_time: chrono::DateTime<chrono::Utc>,
) -> Result<WesternProgressionOutput, ServiceError> {
    crate::services::western::analyze_progression(input, target_time)
}

/// Two-person Saju compatibility from classical stem and branch relations.
pub fn analyze_saju_compatibility(
    a: SajuAnalysisInput,
    b: SajuAnalysisInput,
) -> Result<SajuCompatibilityOutput, ServiceError> {
    crate::services::saju::analyze_compatibility(a, b)
}

/// Transits: the sky at `target_time` over the natal chart (Western astrology).
pub fn analyze_western_transit(
    input: WesternAnalysisInput,
    target_time: chrono::DateTime<chrono::Utc>,
) -> Result<WesternTransitOutput, ServiceError> {
    crate::services::western::analyze_transit(input, target_time)
}

/// Solar return of calendar `year`; `relocation` is an optional (lat, lon) for the return chart.
pub fn analyze_western_solar_return(
    input: WesternAnalysisInput,
    year: i32,
    relocation: Option<(f64, f64)>,
) -> Result<WesternReturnOutput, ServiceError> {
    crate::services::western::analyze_solar_return(input, year, relocation)
}

/// First lunar return on or after `after`; `relocation` is an optional (lat, lon).
pub fn analyze_western_lunar_return(
    input: WesternAnalysisInput,
    after: chrono::DateTime<chrono::Utc>,
    relocation: Option<(f64, f64)>,
) -> Result<WesternReturnOutput, ServiceError> {
    crate::services::western::analyze_lunar_return(input, after, relocation)
}

/// Solar arc directions to `target_time`.
pub fn analyze_western_solar_arc(
    input: WesternAnalysisInput,
    target_time: chrono::DateTime<chrono::Utc>,
) -> Result<WesternSolarArcOutput, ServiceError> {
    crate::services::western::analyze_solar_arc(input, target_time)
}

/// Annual profection at `target_time`.
pub fn analyze_western_profection(
    input: WesternAnalysisInput,
    target_time: chrono::DateTime<chrono::Utc>,
) -> Result<WesternProfectionOutput, ServiceError> {
    crate::services::western::analyze_profection(input, target_time)
}
