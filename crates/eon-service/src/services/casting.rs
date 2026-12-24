//! I Ching casting: option checks, the calendar of the casting moment and assembly of the
//! `eon-iching` results.

use crate::birth::prepare_birth_context;
use crate::dto::{
    AnalysisInput, AnalysisMeta, BirthTimePrecision, CastMethod, CastingAnalysisInput,
    CastingAnalysisOutput, CastingCalendarInfo, CastingLunarDate, HexagramReference,
    HexagramSummary, HexagramText, TextSelection,
};
use crate::error::ServiceError;
use chrono::Datelike;
use eon_data::LunarCalendar;
use eon_iching::{
    build_chart, cast_meihua, legge, palace_of, select_use, topic_targets, Cast, CastingCalendar,
    Hexagram, MeihuaCast, MeihuaSource, Topic, UseTarget,
};
use eon_saju::analysis::void::calculate_void_branches;
use eon_saju::core::pillars::{FourPillars, SajuInput};
use eon_saju::EarthlyBranch;

fn invalid(message: impl Into<String>) -> ServiceError {
    ServiceError::InvalidInput(message.into())
}

fn iching_error(e: eon_iching::IChingError) -> ServiceError {
    invalid(e.to_string())
}

/// Rejects missing, conflicting and ineffective options. Returns whether Liu Yao is wanted.
fn check(input: &CastingAnalysisInput) -> Result<bool, ServiceError> {
    let time = matches!(input.method, CastMethod::Time);
    let needs_hour = match input.method {
        CastMethod::Numbers {
            second: None,
            add_hour: true,
            ..
        } => {
            return Err(invalid(
                "add_hour has no effect with one number: the hour is already used",
            ))
        }
        CastMethod::Numbers {
            second, add_hour, ..
        } => second.is_none() || add_hour,
        CastMethod::Sound(_) | CastMethod::Time => true,
        CastMethod::Lines(_) | CastMethod::Coins(_) | CastMethod::Seed(_) => false,
    };
    let liuyao = input.liuyao || input.topic.is_some() || input.use_target.is_some();

    let explicit = match (input.month_branch, input.day) {
        (Some(_), Some(_)) => true,
        (None, None) => false,
        _ => return Err(invalid("give the month branch and the day together")),
    };
    if explicit && !liuyao {
        return Err(invalid(
            "the month branch and day are only used by Liu Yao; ask for it or drop them",
        ));
    }
    if explicit && input.at.is_some() {
        return Err(invalid(
            "give either a moment or a month branch and day, not both",
        ));
    }
    if let Some(day) = input.day {
        if day.stem.index() % 2 != day.branch.index() % 2 {
            return Err(invalid(format!(
                "{} is not a day of the cycle",
                day.hanja()
            )));
        }
    }
    if input.hour_branch.is_some() {
        if input.at.is_some() {
            return Err(invalid("give either a moment or an hour branch, not both"));
        }
        if time || !needs_hour {
            return Err(invalid("the hour branch has no effect on this method"));
        }
    }

    match &input.at {
        None => {
            if time {
                return Err(invalid("casting by time needs a moment"));
            }
            if needs_hour && input.hour_branch.is_none() {
                return Err(invalid("this method needs a moment or an hour branch"));
            }
            if liuyao && !explicit {
                return Err(invalid(
                    "Liu Yao needs a moment, or a month branch and a day",
                ));
            }
            if input.use_night_rat_hour || !input.true_solar_time {
                return Err(invalid(
                    "the night rat hour and civil time options have no effect without a moment",
                ));
            }
        }
        Some(at) => {
            if at.unknown_time {
                return Err(invalid("casting needs the time of day of the moment"));
            }
            if !needs_hour && !liuyao {
                return Err(invalid(
                    "the moment has no effect: this method uses no calendar without Liu Yao",
                ));
            }
            // The day boundary only matters to the day pillar and the lunar date.
            if input.use_night_rat_hour && !time && !liuyao {
                return Err(invalid("the night rat hour option has no effect here"));
            }
        }
    }

    if input.gender.is_some() && (input.topic != Some(Topic::Spouse) || input.use_target.is_some())
    {
        return Err(invalid(
            "gender has no effect: only the spouse topic without an explicit target uses it",
        ));
    }
    Ok(liuyao)
}

/// The calendar of a moment, mirroring the QiMen service.
fn calendar_of(
    at: &AnalysisInput,
    input: &CastingAnalysisInput,
) -> Result<(AnalysisMeta, CastingCalendarInfo), ServiceError> {
    let context = prepare_birth_context(at, None, input.true_solar_time)?;
    let utc = context
        .birth_info
        .to_utc()
        .map_err(|e| invalid(e.to_string()))?;

    let mut local = chrono::NaiveDate::from_ymd_opt(
        context.corrected_year,
        context.corrected_month,
        context.corrected_day,
    )
    .and_then(|d| d.and_hms_opt(context.corrected_hour, context.corrected_minute, 0))
    .ok_or_else(|| invalid("the date is out of range"))?;
    // True solar time already removes daylight saving time; civil time must do so here.
    if !input.true_solar_time {
        local -= chrono::Duration::minutes(i64::from(context.birth_info.dst_offset_minutes()));
    }

    use chrono::Timelike;
    let saju_input = SajuInput::new_solar(
        local.year(),
        local.month(),
        local.day(),
        local.hour(),
        local.minute(),
    )
    .with_birth_utc(utc)
    .with_night_rat_hour(input.use_night_rat_hour);
    let pillars = FourPillars::calculate(&saju_input)
        .map_err(|e| ServiceError::Saju(format!("Four Pillars calculation failed: {e}")))?;
    let hour = pillars
        .hour
        .ok_or_else(|| ServiceError::BirthTimeRequired("I Ching casting".to_string()))?;

    // The lunar date changes day where the day pillar does.
    let mut date = local.date();
    if local.hour() == 23 && !input.use_night_rat_hour {
        date = date
            .succ_opt()
            .ok_or_else(|| invalid("the date is out of range"))?;
    }
    let (year, month, day, is_leap_month) = LunarCalendar::from_solar(date)
        .map_err(|e| invalid(format!("Cannot convert to a lunar date: {e}")))?;

    let meta = AnalysisMeta {
        precision: BirthTimePrecision::Exact,
        input_time: context.input_time_string,
        corrected_time: local.format("%Y-%m-%d %H:%M").to_string(),
        is_dst: context.is_dst,
        dst_offset_hours: context.dst_offset_hours,
        analysis_timezone: at.timezone.clone(),
        input_calendar: context.input_calendar,
    };
    let calendar = CastingCalendarInfo {
        lunar: Some(CastingLunarDate {
            year,
            month,
            day,
            is_leap_month,
            year_branch: EarthlyBranch::from_index((year - 4).rem_euclid(12)),
        }),
        month_branch: Some(pillars.month.branch),
        day: Some(pillars.day),
        hour_branch: Some(hour.branch),
        void_branches: Some(calculate_void_branches(pillars.day).0),
    };
    Ok((meta, calendar))
}

fn meihua_source(
    method: &CastMethod,
    calendar: Option<&CastingCalendarInfo>,
) -> Result<Option<MeihuaSource>, ServiceError> {
    let hour = || {
        calendar
            .and_then(|c| c.hour_branch)
            .ok_or_else(|| invalid("this method needs a moment or an hour branch"))
    };
    Ok(Some(match *method {
        CastMethod::Numbers {
            first,
            second: None,
            ..
        } => MeihuaSource::Object {
            count: first,
            hour_branch: hour()?,
        },
        CastMethod::Numbers {
            first,
            second: Some(second),
            add_hour,
        } => MeihuaSource::Pair {
            upper: first,
            lower: second,
            hour_branch: if add_hour { Some(hour()?) } else { None },
        },
        CastMethod::Sound(count) => MeihuaSource::Sound {
            count,
            hour_branch: hour()?,
        },
        CastMethod::Time => {
            let lunar = calendar
                .and_then(|c| c.lunar.as_ref())
                .ok_or_else(|| invalid("casting by time needs a moment"))?;
            MeihuaSource::Calendar {
                year_branch: lunar.year_branch,
                lunar_month: lunar.month as u8,
                lunar_day: lunar.day as u8,
                hour_branch: hour()?,
            }
        }
        CastMethod::Lines(_) | CastMethod::Coins(_) | CastMethod::Seed(_) => return Ok(None),
    }))
}

fn text_of(hexagram: Hexagram, texts: TextSelection) -> Option<HexagramText> {
    let (zh, en) = match texts {
        TextSelection::None => return None,
        TextSelection::Zh => (true, false),
        TextSelection::En => (false, true),
        TextSelection::Both => (true, true),
    };
    Some(HexagramText {
        number: hexagram.king_wen(),
        name: hexagram.name().to_string(),
        zh: zh.then(|| eon_iching::zhouyi(hexagram).clone()),
        en: en.then(|| legge(hexagram).clone()),
    })
}

pub fn analyze(input: CastingAnalysisInput) -> Result<CastingAnalysisOutput, ServiceError> {
    let liuyao = check(&input)?;

    let (meta, calendar) = match &input.at {
        Some(at) => {
            let (meta, calendar) = calendar_of(at, &input)?;
            (Some(meta), Some(calendar))
        }
        None => {
            let calendar = CastingCalendarInfo {
                month_branch: input.month_branch,
                day: input.day,
                hour_branch: input.hour_branch,
                void_branches: input.day.map(|d| calculate_void_branches(d).0),
                lunar: None,
            };
            let given = calendar.day.is_some() || calendar.hour_branch.is_some();
            (None, given.then_some(calendar))
        }
    };

    let meihua: Option<MeihuaCast> = meihua_source(&input.method, calendar.as_ref())?
        .map(cast_meihua)
        .transpose()
        .map_err(iching_error)?;
    let (method, cast) = match &input.method {
        CastMethod::Lines(text) => ("lines", Cast::parse_lines(text).map_err(iching_error)?),
        CastMethod::Coins(text) => ("coins", Cast::parse_coins(text).map_err(iching_error)?),
        CastMethod::Seed(seed) => ("seed", Cast::from_seed(*seed)),
        method => {
            let name = match method {
                CastMethod::Numbers { .. } => "numbers",
                CastMethod::Sound(_) => "sound",
                _ => "time",
            };
            let meihua = meihua.as_ref().ok_or_else(|| invalid("no cast"))?;
            (name, meihua.cast)
        }
    };

    let chart = if liuyao {
        let (month_branch, day) = calendar
            .as_ref()
            .and_then(|c| c.month_branch.zip(c.day))
            .ok_or_else(|| invalid("Liu Yao needs a moment, or a month branch and a day"))?;
        Some(build_chart(&cast, CastingCalendar { month_branch, day }))
    } else {
        None
    };

    let targets: Option<(UseTarget, Vec<UseTarget>)> = match (input.topic, input.use_target) {
        (None, None) => None,
        (None, Some(target)) => Some((target, Vec::new())),
        (Some(topic), None) => Some(topic_targets(topic, input.gender).map_err(iching_error)?),
        // An explicit target replaces the primary one; the topic keeps its secondaries,
        // which do not depend on the gender.
        (Some(topic), Some(target)) => {
            let (_, secondary) =
                topic_targets(topic, Some(eon_core::Gender::Male)).map_err(iching_error)?;
            Some((target, secondary))
        }
    };
    let selection = chart
        .as_ref()
        .zip(targets)
        .map(|(chart, (target, secondary))| select_use(chart, target, &secondary));

    let primary = cast.primary();
    let changed = cast.changed();
    let texts = std::iter::once(primary)
        .chain(changed)
        .filter_map(|h| text_of(h, input.texts))
        .collect();

    Ok(CastingAnalysisOutput {
        meta,
        calendar,
        method: method.to_string(),
        lines: cast.lines().map(|l| l.value()),
        primary: primary.into(),
        moving_lines: cast.moving(),
        changed: changed.map(HexagramSummary::from),
        nuclear: primary.nuclear().into(),
        opposite: primary.opposite().into(),
        reverse: primary.reverse().into(),
        meihua,
        liuyao: chart,
        selection,
        texts,
    })
}

pub fn reference(query: &str, texts: TextSelection) -> Result<HexagramReference, ServiceError> {
    let hexagram = Hexagram::find(query)
        .ok_or_else(|| iching_error(eon_iching::IChingError::UnknownHexagram(query.to_string())))?;
    let (palace, generation) = palace_of(hexagram);
    Ok(HexagramReference {
        hexagram: hexagram.into(),
        palace,
        generation,
        shi: generation.shi(),
        ying: generation.ying(),
        nuclear: hexagram.nuclear().into(),
        opposite: hexagram.opposite().into(),
        reverse: hexagram.reverse().into(),
        text: text_of(hexagram, texts),
    })
}
