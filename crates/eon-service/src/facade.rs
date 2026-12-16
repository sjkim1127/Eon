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

/// Destiny tier; without a transit the age reads the system clock.
/// Use [`analyze_destiny_tier_at`] for a deterministic result.
pub fn analyze_destiny_tier(
    saju: SajuAnalysisOutput,
    vedic: VedicAnalysisOutput,
    transit: Option<TransitAnalysisOutput>,
) -> Result<TierResult, ServiceError> {
    analyze_destiny_tier_at(saju, vedic, transit, Utc::now())
}

/// Destiny tier; without a transit the age is taken at `evaluation_time`.
pub fn analyze_destiny_tier_at(
    saju: SajuAnalysisOutput,
    vedic: VedicAnalysisOutput,
    transit: Option<TransitAnalysisOutput>,
    evaluation_time: DateTime<Utc>,
) -> Result<TierResult, ServiceError> {
    Ok(crate::services::tier::analyze_at(
        saju,
        Some(vedic),
        transit,
        evaluation_time,
    ))
}

/// Omni destiny tier; without a transit the age reads the system clock.
/// Use [`analyze_destiny_tier_omni_at`] for a deterministic result.
pub fn analyze_destiny_tier_omni(
    input: crate::dto::OmniDestinyTierInput,
) -> Result<TierResult, ServiceError> {
    analyze_destiny_tier_omni_at(input, Utc::now())
}

/// Omni destiny tier; without a transit the age is taken at `evaluation_time`.
pub fn analyze_destiny_tier_omni_at(
    input: crate::dto::OmniDestinyTierInput,
    evaluation_time: DateTime<Utc>,
) -> Result<TierResult, ServiceError> {
    Ok(crate::services::tier::analyze_omni_at(
        input,
        evaluation_time,
    ))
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
/// annual palace, the numerology personal cycles and the tier age.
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

    let (saju_res, vedic_res, western_res, zwds_res, hd_res, qimen_res, num_res) =
        std::thread::scope(|s| {
            let saju_handle = s.spawn(|| analyze_saju(saju_in));
            let vedic_handle = s.spawn(|| analyze_vedic(vedic_in));
            let western_handle = s.spawn(|| analyze_western(western_in).ok());
            let zwds_handle = s.spawn(|| analyze_zwds_at(zwds_in, evaluation_time).ok());
            let hd_handle = s.spawn(|| analyze_human_design(hd_in).ok());
            let qimen_handle = s.spawn(|| analyze_qimen(qimen_in).ok());
            let num_handle = s.spawn(|| analyze_numerology_at(num_in, evaluation_time).ok());

            let saju = saju_handle
                .join()
                .unwrap_or_else(|_| Err(ServiceError::Saju("thread panicked".to_string())));
            let vedic = vedic_handle
                .join()
                .unwrap_or_else(|_| Err(ServiceError::Vedic("thread panicked".to_string())));
            let western = western_handle.join().unwrap_or(None);
            let zwds = zwds_handle.join().unwrap_or(None);
            let hd = hd_handle.join().unwrap_or(None);
            let qimen = qimen_handle.join().unwrap_or(None);
            let num = num_handle.join().unwrap_or(None);

            (saju, vedic, western, zwds, hd, qimen, num)
        });

    let saju = saju_res?;
    // Vedic is mandatory for a known birth time, but intentionally skipped without one.
    let vedic = match vedic_res {
        Ok(v) => Some(v),
        Err(ServiceError::BirthTimeRequired(_)) if unknown_time => None,
        Err(e) => return Err(e),
    };

    let skipped_engines = if unknown_time {
        [
            ("Vedic astrology", vedic.is_none()),
            ("Western astrology", western_res.is_none()),
            ("Zi Wei Dou Shu", zwds_res.is_none()),
            ("Human Design", hd_res.is_none()),
            ("QiMen DunJia", qimen_res.is_none()),
        ]
        .into_iter()
        .filter(|(_, skipped)| *skipped)
        .map(|(engine, _)| SkippedEngine {
            engine: engine.to_string(),
            reason: "Birth time of day is unknown; this engine depends on the ascendant, houses or hour-based chart and is not evaluated.".to_string(),
        })
        .collect()
    } else {
        Vec::new()
    };

    let omni_input = OmniDestinyTierInput {
        saju: saju.clone(),
        vedic: vedic.clone(),
        western: western_res.clone(),
        zwds: zwds_res.clone(),
        human_design: hd_res.clone(),
        qimen: qimen_res.clone(),
        numerology: num_res.clone(),
        transit: None,
    };

    let tier = analyze_destiny_tier_omni_at(omni_input, evaluation_time)?;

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
        tier,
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

/// Themed report; the love report's year window reads the system clock.
/// Use [`generate_themed_report_at`] for a deterministic result.
pub fn generate_themed_report(
    input: ThemedReportInput,
) -> Result<ThemedReportOutput, ServiceError> {
    generate_themed_report_at(input, Utc::now())
}

/// Themed report; the love report's year window starts at the UTC year of
/// `evaluation_time`.
pub fn generate_themed_report_at(
    input: ThemedReportInput,
    evaluation_time: DateTime<Utc>,
) -> Result<ThemedReportOutput, ServiceError> {
    crate::services::report::generate_at(input, evaluation_time)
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
