//! 梅花易數 casting (卷一) and 體用 (卷三).

use eon_saju::{EarthlyBranch, Element};
use serde::{Deserialize, Serialize};

use crate::cast::Cast;
use crate::error::IChingError;
use crate::hexagram::{Hexagram, Trigram};

/// What the numbers of a cast are taken from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum MeihuaSource {
    /// 年月日時: the lunar year branch, lunar month and day, and hour branch. A leap month
    /// keeps its own number.
    Calendar {
        year_branch: EarthlyBranch,
        lunar_month: u8,
        lunar_day: u8,
        hour_branch: EarthlyBranch,
    },
    /// 物數占: a count of things and the hour.
    Object {
        count: u64,
        hour_branch: EarthlyBranch,
    },
    /// 聲音占: a count of sounds and the hour.
    Sound {
        count: u64,
        hour_branch: EarthlyBranch,
    },
    /// Two numbers: 丈尺占 without the hour, 尺寸占 with it.
    Pair {
        upper: u64,
        lower: u64,
        hour_branch: Option<EarthlyBranch>,
    },
}

/// Relation of 用 (or another trigram) to 體 by element, with no judgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TiYong {
    /// 比和
    Harmony,
    /// 用生體
    YongGeneratesTi,
    /// 體生用
    TiGeneratesYong,
    /// 用剋體
    YongControlsTi,
    /// 體剋用
    TiControlsYong,
}

impl TiYong {
    /// The relation of an element standing for 用 to the element of 體.
    pub fn between(other: Element, ti: Element) -> Self {
        if other == ti {
            Self::Harmony
        } else if other.generates() == ti {
            Self::YongGeneratesTi
        } else if ti.generates() == other {
            Self::TiGeneratesYong
        } else if other.controls() == ti {
            Self::YongControlsTi
        } else {
            Self::TiControlsYong
        }
    }

    pub const fn hanja(self) -> &'static str {
        match self {
            Self::Harmony => "比和",
            Self::YongGeneratesTi => "用生體",
            Self::TiGeneratesYong => "體生用",
            Self::YongControlsTi => "用剋體",
            Self::TiControlsYong => "體剋用",
        }
    }
}

/// A trigram read against 體.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrigramRelation {
    pub trigram: Trigram,
    pub element: Element,
    pub relation: TiYong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeihuaCast {
    pub source: MeihuaSource,
    /// The sum before it is reduced by 8 to the upper trigram.
    pub upper_sum: u64,
    /// The sum before it is reduced by 8 to the lower trigram.
    pub lower_sum: u64,
    /// The sum before it is reduced by 6 to the moving line.
    pub moving_sum: u64,
    pub cast: Cast,
    pub moving_line: u8,
    /// 互卦 as 梅花易數 reads it: of the changed hexagram when the primary is 乾 or 坤.
    pub mutual: Hexagram,
    pub mutual_from_changed: bool,
    pub ti: Trigram,
    pub yong: Trigram,
    pub relation: TiYong,
    pub mutual_lower: TrigramRelation,
    pub mutual_upper: TrigramRelation,
    /// The 用 trigram after the change.
    pub changed_yong: TrigramRelation,
}

/// (upper, lower, moving) sums before reduction.
fn sums(source: &MeihuaSource) -> Result<(u64, u64, u64), IChingError> {
    let hour = |branch: EarthlyBranch| u64::from(branch.index()) + 1;
    let add = |a: u64, b: u64| {
        a.checked_add(b)
            .ok_or_else(|| IChingError::InvalidNumber("the numbers are too large".to_string()))
    };
    let positive = |n: u64| {
        if n == 0 {
            Err(IChingError::InvalidNumber(
                "numbers must be 1 or more".to_string(),
            ))
        } else {
            Ok(n)
        }
    };
    Ok(match *source {
        MeihuaSource::Calendar {
            year_branch,
            lunar_month,
            lunar_day,
            hour_branch,
        } => {
            if !(1..=12).contains(&lunar_month) || !(1..=30).contains(&lunar_day) {
                return Err(IChingError::InvalidNumber(format!(
                    "lunar month {lunar_month} day {lunar_day} is out of range"
                )));
            }
            let date = hour(year_branch) + u64::from(lunar_month) + u64::from(lunar_day);
            let total = date + hour(hour_branch);
            (date, total, total)
        }
        MeihuaSource::Object { count, hour_branch } => {
            let count = positive(count)?;
            let total = add(count, hour(hour_branch))?;
            (count, hour(hour_branch), total)
        }
        MeihuaSource::Sound { count, hour_branch } => {
            let count = positive(count)?;
            let total = add(count, hour(hour_branch))?;
            (count, total, total)
        }
        MeihuaSource::Pair {
            upper,
            lower,
            hour_branch,
        } => {
            let (upper, lower) = (positive(upper)?, positive(lower)?);
            let total = add(add(upper, lower)?, hour_branch.map_or(0, hour))?;
            (upper, lower, total)
        }
    })
}

pub fn cast_meihua(source: MeihuaSource) -> Result<MeihuaCast, IChingError> {
    let (upper_sum, lower_sum, moving_sum) = sums(&source)?;
    let primary = Hexagram::new(
        Trigram::from_count(lower_sum),
        Trigram::from_count(upper_sum),
    );
    // 爻以六除: the remainder by 6, where 0 means 6.
    let moving_line = ((moving_sum % 6 + 5) % 6) as u8 + 1;
    let cast = Cast::single_moving(primary, moving_line)?;
    let changed = cast.changed().unwrap_or(primary);

    // 乾坤無互，互其變卦.
    let mutual_from_changed = matches!(primary.king_wen(), 1 | 2);
    let mutual = if mutual_from_changed {
        changed.nuclear()
    } else {
        primary.nuclear()
    };

    // 動者為用，靜者為體.
    let lower_moves = moving_line <= 3;
    let (yong, ti, changed_yong) = if lower_moves {
        (primary.lower(), primary.upper(), changed.lower())
    } else {
        (primary.upper(), primary.lower(), changed.upper())
    };
    let against_ti = |trigram: Trigram| TrigramRelation {
        trigram,
        element: trigram.element(),
        relation: TiYong::between(trigram.element(), ti.element()),
    };

    Ok(MeihuaCast {
        source,
        upper_sum,
        lower_sum,
        moving_sum,
        cast,
        moving_line,
        mutual,
        mutual_from_changed,
        ti,
        yong,
        relation: TiYong::between(yong.element(), ti.element()),
        mutual_lower: against_ti(mutual.lower()),
        mutual_upper: against_ti(mutual.upper()),
        changed_yong: against_ti(changed_yong),
    })
}
