use crate::core::types::{JuDetail, JuState};
use chrono::{DateTime, Duration, Utc};
use eon_astro::{AstroEngine, AstroError};
use eon_saju::core::ganzi::GanZi;

/// QiMen DunJia Yin/Yang Ju classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JuType {
    Yang, // Yang Ju (Winter Solstice to Summer Solstice)
    Yin,  // Yin Ju (Summer Solstice to Winter Solstice)
}

/// 24 solar terms to Ju number mapping.
/// Array of Ju numbers for Upper, Middle, and Lower Yuan (size 3).
#[derive(Debug, Clone, Copy)]
pub struct TermJu(pub u8, pub u8, pub u8);

/// QiMen DunJia Ju table for 24 solar terms (starting from Lichun: 0=Lichun, 1=Yushui, ...).
pub const JU_TABLE: [(JuType, TermJu); 24] = [
    // --- Yang Ju ---
    // 0: Lichun
    (JuType::Yang, TermJu(8, 5, 2)),
    // 1: Yushui
    (JuType::Yang, TermJu(9, 6, 3)),
    // 2: Jingzhe
    (JuType::Yang, TermJu(1, 7, 4)),
    // 3: Chunfen
    (JuType::Yang, TermJu(3, 9, 6)),
    // 4: Qingming
    (JuType::Yang, TermJu(4, 1, 7)),
    // 5: Guyu
    (JuType::Yang, TermJu(5, 2, 8)),
    // 6: Lixia
    (JuType::Yang, TermJu(4, 1, 7)),
    // 7: Xiaoman
    (JuType::Yang, TermJu(5, 2, 8)),
    // 8: Mangzhong
    (JuType::Yang, TermJu(6, 3, 9)),
    // 9: Xiazhi - Yin Ju begins here
    (JuType::Yin, TermJu(9, 3, 6)),
    // 10: Xiaoshu
    (JuType::Yin, TermJu(8, 2, 5)),
    // 11: Dashu
    (JuType::Yin, TermJu(7, 1, 4)),
    // 12: Liqiu
    (JuType::Yin, TermJu(2, 5, 8)),
    // 13: Chushu
    (JuType::Yin, TermJu(1, 4, 7)),
    // 14: Bailu
    (JuType::Yin, TermJu(9, 3, 6)),
    // 15: Qiufen
    (JuType::Yin, TermJu(7, 1, 4)),
    // 16: Hanlu
    (JuType::Yin, TermJu(6, 9, 3)),
    // 17: Shuangjiang
    (JuType::Yin, TermJu(5, 8, 2)),
    // 18: Lidong
    (JuType::Yin, TermJu(6, 9, 3)),
    // 19: Xiaoxue
    (JuType::Yin, TermJu(5, 8, 2)),
    // 20: Daxue
    (JuType::Yin, TermJu(4, 7, 1)),
    // 21: Dongzhi - Yang Ju resumes here
    (JuType::Yang, TermJu(1, 7, 4)),
    // 22: Xiaohan
    (JuType::Yang, TermJu(2, 8, 5)),
    // 23: Dahan
    (JuType::Yang, TermJu(3, 9, 6)),
];

/// Compute the Yuan (Upper=0, Middle=1, Lower=2) for a given Day Pillar using Chai Bu method.
pub fn get_yuan_index(day_pillar: GanZi) -> usize {
    // In Chai Bu method, the Yuan changes based on the Earthly Branch of the Jia or Ji day.
    // Find the Fu Tou (leader stem: Jia or Ji).
    let stem_idx = day_pillar.stem.index();

    // Fu Tou offset calculation
    let offset = stem_idx % 5;

    // Fu Tou Earthly Branch index
    let branch_idx = (day_pillar.branch.index() as i32 - offset as i32).rem_euclid(12) as u8;

    // Yuan determined by branch index:
    // Zi(0), Wu(6), Mao(3), You(9) -> Upper Yuan (0)
    // Yin(2), Shen(8), Si(5), Hai(11) -> Middle Yuan (1)
    // Chen(4), Xu(10), Chou(1), Wei(7) -> Lower Yuan (2)
    match branch_idx {
        0 | 3 | 6 | 9 => 0,  // Upper Yuan
        2 | 5 | 8 | 11 => 1, // Middle Yuan
        1 | 4 | 7 | 10 => 2, // Lower Yuan
        _ => unreachable!(),
    }
}

/// Compute 24 solar term index (0: Lichun, 1: Yushui, ... 23: Dahan) from UTC time.
pub fn get_24_solar_term_index(dt: DateTime<Utc>) -> Result<u8, eon_astro::AstroError> {
    let engine = AstroEngine::new();
    let sun_long = engine.get_sun_longitude(dt)?;
    let adjusted = (sun_long - 315.0 + 360.0) % 360.0;
    Ok((adjusted / 15.0).floor() as u8 % 24)
}

/// Calculate Ju number and Yin/Yang classification using Chai Bu method.
pub fn calculate_ju(
    dt: DateTime<Utc>,
    day_pillar: GanZi,
) -> Result<(bool, u8), eon_astro::AstroError> {
    let term_idx = get_24_solar_term_index(dt)?;
    let yuan_idx = get_yuan_index(day_pillar);

    let (ju_type, term_ju) = JU_TABLE[term_idx as usize];
    let is_yin_ju = ju_type == JuType::Yin;

    let ju_number = match yuan_idx {
        0 => term_ju.0,
        1 => term_ju.1,
        2 => term_ju.2,
        _ => unreachable!(),
    };

    Ok((is_yin_ju, ju_number))
}

/// Julian day number of 1970-01-01.
const UNIX_EPOCH_JDN: i64 = 2_440_588;
const XIA_ZHI: u8 = 9;
const DONG_ZHI: u8 = 21;
/// Backward walk limit of the 置閏 anchor search (the observed maximum is 70 terms).
const MAX_ANCHOR_TERMS: usize = 240;

/// The clock and day boundary of the day pillar, so solar terms fall on the same days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayClock {
    /// Corrected (true solar) local time minus UTC
    pub offset_minutes: i32,
    /// A new day starts at 23:00 (no night rat hour)
    pub day_starts_at_23: bool,
}

impl DayClock {
    /// Julian day number of the day-pillar date of `instant`.
    pub fn day_number(&self, instant: DateTime<Utc>) -> i64 {
        let boundary = if self.day_starts_at_23 { 3_600 } else { 0 };
        let local = instant.timestamp() + i64::from(self.offset_minutes) * 60 + boundary;
        local.div_euclid(86_400) + UNIX_EPOCH_JDN
    }
}

/// Sexagenary index of a Julian day number (甲子 = 0).
fn day_index(day: i64) -> i64 {
    (day + 49).rem_euclid(60)
}

/// A solar term and the day-pillar date it falls on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermDay {
    /// 0 = 立春
    pub term_index: u8,
    /// Julian day number
    pub day: i64,
}

/// The 置閏 slot of one day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZhiRunSlot {
    /// The scheduled term; may differ from the term in force
    pub term_index: u8,
    /// 0 上元, 1 中元, 2 下元
    pub yuan: u8,
    /// First day of the 15-day cycle
    pub cycle_start: i64,
    /// Term day minus `cycle_start`: positive 超神, negative 接氣, zero 正授
    pub lead_days: i32,
    /// The cycle repeats 芒種 or 大雪 (閏奇)
    pub leap: bool,
}

#[derive(Debug)]
pub enum JuError {
    Astro(AstroError),
    /// No term day with an 上元 符頭 (正授) was found to start the schedule from
    NoZhengShou,
}

impl std::fmt::Display for JuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JuError::Astro(e) => write!(f, "{e}"),
            JuError::NoZhengShou => write!(f, "no 正授 term found to anchor the 置閏 schedule"),
        }
    }
}

impl std::error::Error for JuError {}

impl From<AstroError> for JuError {
    fn from(value: AstroError) -> Self {
        JuError::Astro(value)
    }
}

/// An 上元 符頭 day: 甲子, 己卯, 甲午 or 己酉.
fn is_upper_fu_tou(day: i64) -> bool {
    day_index(day) % 15 == 0
}

/// Pure 置閏 scheduling. `terms` must be ascending and consecutive and reach one term past the
/// term scheduled for `today`. `None` without an anchor or when `terms` ends too early.
pub fn schedule_zhirun(terms: &[TermDay], today: i64) -> Option<ZhiRunSlot> {
    let mut t = terms.iter().rposition(|term| term.day <= today)?;
    while !is_upper_fu_tou(terms[t].day) {
        t = t.checked_sub(1)?;
    }
    let mut start = terms[t].day;
    let mut leap = false;
    while start + 15 <= today {
        let next = start + 15;
        // Only the cycle of 芒種 or 大雪 is repeated, once, when the following term is at least
        // eight days past the would-be 上元.
        let do_leap = !leap
            && matches!(terms.get(t)?.term_index, 8 | 20)
            && terms.get(t + 1)?.day - next >= 8;
        start = next;
        if !do_leap {
            t += 1;
        }
        leap = do_leap;
    }
    let term = terms.get(t)?;
    Some(ZhiRunSlot {
        term_index: term.term_index,
        yuan: ((today - start) / 5) as u8,
        cycle_start: start,
        lead_days: i32::try_from(term.day - start).ok()?,
        leap,
    })
}

/// The Yin/Yang Dun and ju of a term and yuan in the 24-term table.
fn table_ju(term_index: u8, yuan: u8) -> (bool, u8) {
    let (ju_type, term_ju) = JU_TABLE[usize::from(term_index)];
    let ju = [term_ju.0, term_ju.1, term_ju.2][usize::from(yuan)];
    (ju_type == JuType::Yin, ju)
}

/// The 甲 or 己 day heading the five-day yuan that holds `day`.
fn yuan_head(day: i64) -> GanZi {
    let index = day_index(day);
    GanZi::from_index((index - index % 5) as i32)
}

fn lead_state(lead: i32) -> JuState {
    match lead.signum() {
        1 => JuState::ChaoShen,
        -1 => JuState::JieQi,
        _ => JuState::ZhengShou,
    }
}

/// Ju of the hour plate by 置閏.
pub fn calculate_ju_zhirun(
    reference: DateTime<Utc>,
    clock: DayClock,
) -> Result<(bool, u8, JuDetail), JuError> {
    let engine = AstroEngine::new();
    let today = clock.day_number(reference);
    let one_day = Duration::days(1);

    let current = engine.get_solar_term_index(reference)?;
    let first = engine.find_previous_solar_term_time(reference, current)?;
    let term_day = |index: u8, instant: DateTime<Utc>| TermDay {
        term_index: index,
        day: clock.day_number(instant),
    };

    // Forward to two terms past the last one whose day has come.
    let mut terms = vec![term_day(current, first)];
    let (mut index, mut instant, mut later) = (current, first, 0);
    while later < 2 {
        index = (index + 1) % 24;
        instant = engine.find_solar_term_time(instant + one_day, index)?;
        terms.push(term_day(index, instant));
        if clock.day_number(instant) > today {
            later += 1;
        }
    }

    // Back to the latest 正授 whose day has come.
    let (mut index, mut instant) = (current, first);
    let mut earlier = Vec::new();
    let anchored = |t: &TermDay| t.day <= today && is_upper_fu_tou(t.day);
    let mut found = terms.iter().any(anchored);
    while !found {
        if earlier.len() >= MAX_ANCHOR_TERMS {
            return Err(JuError::NoZhengShou);
        }
        index = (index + 23) % 24;
        instant = engine.find_previous_solar_term_time(instant - one_day, index)?;
        let term = term_day(index, instant);
        found = anchored(&term);
        earlier.push(term);
    }
    earlier.reverse();
    earlier.append(&mut terms);

    let slot = schedule_zhirun(&earlier, today).ok_or(JuError::NoZhengShou)?;
    let (is_yin_ju, ju) = table_ju(slot.term_index, slot.yuan);
    Ok((
        is_yin_ju,
        ju,
        JuDetail {
            solar_term_index: slot.term_index,
            yuan: slot.yuan,
            fu_tou: yuan_head(today),
            lead_days: Some(slot.lead_days),
            state: Some(lead_state(slot.lead_days)),
            leap: slot.leap,
        },
    ))
}

/// Ju of the day plate (統宗 又法日奇門起例): 60-day yuan counted from the 甲子 nearest to each
/// solstice; a fourth 60-day block repeats the 下元.
pub fn calculate_day_ju(
    reference: DateTime<Utc>,
    clock: DayClock,
) -> Result<(bool, u8, JuDetail), JuError> {
    let engine = AstroEngine::new();
    let today = clock.day_number(reference);

    // (cycle start, lead, solstice term) of the latest cycle that has begun. The 甲子 of a cycle
    // can precede its solstice, so the next solstices are candidates too.
    let mut active: Option<(i64, i64, u8)> = None;
    for term in [DONG_ZHI, XIA_ZHI] {
        for instant in [
            engine.find_previous_solar_term_time(reference, term)?,
            engine.find_solar_term_time(reference, term)?,
        ] {
            let solstice = clock.day_number(instant);
            let x = day_index(solstice);
            let lead = if x <= 30 { x } else { x - 60 };
            let start = solstice - lead;
            if start <= today && active.is_none_or(|(latest, _, _)| start > latest) {
                active = Some((start, lead, term));
            }
        }
    }
    let (start, lead, term) = active.ok_or(JuError::NoZhengShou)?;

    let elapsed = today - start;
    let yuan = (elapsed / 60).min(2) as u8;
    let is_yin_ju = term == XIA_ZHI;
    let ju = if is_yin_ju { [9, 3, 6] } else { [1, 7, 4] }[usize::from(yuan)];
    let lead = lead as i32;
    Ok((
        is_yin_ju,
        ju,
        JuDetail {
            solar_term_index: term,
            yuan,
            fu_tou: GanZi::from_index(0),
            lead_days: Some(lead),
            state: Some(lead_state(lead)),
            leap: elapsed >= 180,
        },
    ))
}

/// 陰遁 ju of a year plate. `solar_year` starts at 立春; 1864 opened an 上元.
pub fn year_ju(solar_year: i32) -> u8 {
    let yuan = (i64::from(solar_year) - 1864).rem_euclid(180) / 60;
    [1, 4, 7][yuan as usize]
}

/// 陰遁 ju of a month plate (演義): a five-year yuan headed by each 甲/己 year.
pub fn month_ju(year_pillar: GanZi) -> u8 {
    [7, 1, 4][usize::from(year_pillar.index() / 5) % 3]
}
