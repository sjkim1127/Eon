//! Muhurta windows of a panchanga day: Rahu Kalam, Yamaganda, Gulika, Abhijit,
//! Brahma muhurta, Durmuhurta, Varjya, Amrit Kala, Choghadiya, Hora, Panchaka,
//! Panchaka Rahita, Tarabala and Chandrabala.
//!
//! The tables are traditional facts; they were taken from and checked against
//! jyotisha (MIT, <https://github.com/jyotisham/jyotisha>) and panchang-ts 5.5.0
//! (MIT, <https://github.com/ishankgupta95/panchang>).

use crate::analysis::nakshatra::{NakshatraEngine, TarabalaCategory};
use crate::calc::day_panchanga::{
    add_days, vara_index, Angle, DayPanchanga, DayQuery, Element, Sky, Span,
};
use crate::core::error::VedicError;
use crate::core::planets::VedicPlanet;
use chrono::{DateTime, TimeDelta, Utc};
use eon_astro::{Observer, RiseBody};
use serde::{Deserialize, Serialize};

/// Chaldean order in which the grahas rule the Hora and Choghadiya slots.
pub(crate) const HORA_ORDER: [VedicPlanet; 7] = [
    VedicPlanet::Sun,
    VedicPlanet::Venus,
    VedicPlanet::Mercury,
    VedicPlanet::Moon,
    VedicPlanet::Saturn,
    VedicPlanet::Jupiter,
    VedicPlanet::Mars,
];
/// Index into [`HORA_ORDER`] of the first day slot, Sunday..Saturday.
/// Shortest Panchaka Rahita slot.
const SLIVER: TimeDelta = TimeDelta::seconds(2);
const DAY_LORD: [usize; 7] = [0, 3, 6, 2, 5, 1, 4];

// Eighth of the daytime, 1-based, Sunday..Saturday.
// Source: jyotisha temporal/interval.py EightFoldDivision (MIT).
const RAHU_PART: [u8; 7] = [8, 2, 7, 5, 6, 4, 3];
const YAMA_PART: [u8; 7] = [5, 4, 3, 2, 1, 7, 6];
const GULIKA_PART: [u8; 7] = [7, 6, 5, 4, 3, 2, 1];

// (night, 0-based muhurta), Sunday..Saturday.
// Sources: jyotisha temporal/interval.py DURMUHURTA1/2 (MIT) and panchang-ts
// 5.5.0 DUR_MUHURTA_ORDINALS (MIT).
const DURMUHURTA: [&[(bool, u8)]; 7] = [
    &[(false, 13)],
    &[(false, 8), (false, 11)],
    &[(false, 3), (true, 6)],
    &[(false, 7)],
    &[(false, 5), (false, 11)],
    &[(false, 3), (false, 8)],
    &[(false, 0), (false, 1)],
];

// Start of the window in ghatikas (of 60 per nakshatra), Ashwini..Revati.
// Sources: jyotisha temporal/nakshatra.py (MIT); panchang-ts 5.5.0
// VARJYAM_OFFSET_GHATIKAS / AMRIT_KALA_OFFSET_GHATIKAS (MIT).
const VARJYA_OFFSET: [u8; 27] = [
    50, 24, 30, 40, 14, 21, 30, 20, 32, 30, 20, 18, 21, 20, 14, 14, 10, 14, 56, 24, 20, 10, 10, 18,
    16, 24, 30,
];
/// Mula has a second Varjya: (nakshatra, offset).
const VARJYA_SECOND: (u8, u8) = (19, 20);
const AMRIT_OFFSET: [u8; 27] = [
    42, 48, 54, 52, 38, 35, 54, 44, 56, 54, 44, 42, 45, 44, 38, 38, 34, 38, 44, 48, 44, 34, 34, 42,
    40, 48, 54,
];

/// One day slot, 1-based, Sunday..Saturday.
const VAAR_VELA_SLOT: [u8; 7] = [4, 7, 2, 5, 8, 3, 6];

// Source: panchang-ts 5.5.0 PANCHAKA_TYPE_BY_ONSET_VARA (MIT). Sunday..Saturday.
const PANCHAKA_TYPE: [Option<PanchakaKind>; 7] = [
    Some(PanchakaKind::Roga),
    Some(PanchakaKind::Raja),
    Some(PanchakaKind::Agni),
    None,
    None,
    Some(PanchakaKind::Chora),
    Some(PanchakaKind::Mrityu),
];

/// Latitude from which the ascendant is not monotonic.
const POLAR_CIRCLE_DEG: f64 = 66.0;

/// The natal Moon, for Tarabala and Chandrabala.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NatalMoon {
    /// 1..=27.
    pub nakshatra: Option<u8>,
    /// 1..=12, 1 = Mesha.
    pub rasi: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Abhijit {
    pub span: Span,
    /// False on Wednesday, when it is traditionally not used.
    pub observed: bool,
}

/// A Varjya or Amrit Kala window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NakshatraWindow {
    pub nakshatra: u8,
    pub span: Span,
}

/// Choghadiya names, in the order of [`HORA_ORDER`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Choghadiya {
    Udveg,
    Char,
    Labh,
    Amrit,
    Kaal,
    Shubh,
    Rog,
}

const CHOGHADIYA: [Choghadiya; 7] = [
    Choghadiya::Udveg,
    Choghadiya::Char,
    Choghadiya::Labh,
    Choghadiya::Amrit,
    Choghadiya::Kaal,
    Choghadiya::Shubh,
    Choghadiya::Rog,
];

impl Choghadiya {
    pub fn name(self) -> &'static str {
        match self {
            Self::Udveg => "Udveg",
            Self::Char => "Char",
            Self::Labh => "Labh",
            Self::Amrit => "Amrit",
            Self::Kaal => "Kaal",
            Self::Shubh => "Shubh",
            Self::Rog => "Rog",
        }
    }

    pub fn quality(self) -> ChoghadiyaQuality {
        match self {
            Self::Labh | Self::Amrit | Self::Shubh => ChoghadiyaQuality::Auspicious,
            Self::Udveg | Self::Kaal | Self::Rog => ChoghadiyaQuality::Inauspicious,
            Self::Char => ChoghadiyaQuality::Neutral,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChoghadiyaQuality {
    Auspicious,
    Inauspicious,
    Neutral,
}

/// One of the 8 day or 8 night slots.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoghadiyaSlot {
    pub night: bool,
    /// 1..=8 within the day or night.
    pub index: u8,
    pub kind: Choghadiya,
    pub ruler: VedicPlanet,
    pub quality: ChoghadiyaQuality,
    pub span: Span,
    pub kaal_vela: bool,
    pub vaar_vela: bool,
    pub kaal_ratri: bool,
}

/// One of the 12 day or 12 night horas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoraSlot {
    pub night: bool,
    /// 1..=12 within the day or night.
    pub index: u8,
    pub lord: VedicPlanet,
    pub span: Span,
}

/// Panchaka type by the weekday on which the period began (one school's
/// naming).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PanchakaKind {
    Roga,
    Raja,
    Agni,
    Chora,
    Mrityu,
}

/// The Moon's passage through sidereal 300..360 degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanchakaPeriod {
    pub span: Span,
    /// None for periods starting on a Wednesday or Thursday.
    pub kind: Option<PanchakaKind>,
}

/// Result of the Panchaka Rahita remainder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PanchakaRahitaKind {
    Good,
    Mrityu,
    Agni,
    Raja,
    Chora,
    Roga,
}

/// A stretch of the day with one tithi, nakshatra and lagna.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanchakaRahitaSlot {
    pub span: Span,
    pub kind: PanchakaRahitaKind,
    /// `(tithi + weekday + nakshatra + lagna) mod 9`, Sunday = 1.
    pub remainder: u8,
    pub tithi: u8,
    pub nakshatra: u8,
    pub lagna: u8,
}

/// Tarabala while the Moon is in one nakshatra, clipped to the day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TarabalaSpan {
    pub span: Span,
    pub transit_nakshatra: u8,
    pub tara: TarabalaCategory,
    pub favourable: bool,
}

/// Chandrabala while the Moon is in one rasi, clipped to the day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChandrabalaSpan {
    pub span: Span,
    pub transit_rasi: u8,
    /// Transit rasi counted from the natal rasi, 1..=12.
    pub house: u8,
    pub favourable: bool,
    /// The eighth house.
    pub ashtama: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Muhurtas {
    pub rahu_kalam: Span,
    pub yamaganda: Span,
    pub gulika: Span,
    pub abhijit: Abhijit,
    pub brahma: Span,
    pub durmuhurta: Vec<Span>,
    /// Windows that start inside the day.
    pub varjya: Vec<NakshatraWindow>,
    /// Windows that start inside the day.
    pub amrit_kala: Vec<NakshatraWindow>,
    /// 8 day slots, then 8 night slots.
    pub choghadiya: Vec<ChoghadiyaSlot>,
    /// 12 day horas, then 12 night horas.
    pub hora: Vec<HoraSlot>,
    pub panchaka: Vec<PanchakaPeriod>,
    /// None at latitudes of 66 degrees and above.
    pub panchaka_rahita: Option<Vec<PanchakaRahitaSlot>>,
    /// Empty without a natal nakshatra.
    pub tarabala: Vec<TarabalaSpan>,
    /// Empty without a natal rasi.
    pub chandrabala: Vec<ChandrabalaSpan>,
}

/// The `index`-th (0-based) of `count` equal parts of `[start, end)`.
/// Neighbouring parts share their boundary exactly.
fn part(start: DateTime<Utc>, end: DateTime<Utc>, index: u8, count: u8) -> Span {
    let length = (end - start).num_milliseconds();
    let at = |i: u8| start + TimeDelta::milliseconds(length * i64::from(i) / i64::from(count));
    Span {
        start: at(index),
        end: at(index + 1),
    }
}

fn clip(span: Span, start: DateTime<Utc>, end: DateTime<Utc>) -> Span {
    Span {
        start: span.start.max(start),
        end: span.end.min(end),
    }
}

/// Windows of 4 ghatikas at `offset` within each nakshatra that start in the
/// day.
fn nakshatra_windows(
    day: &DayPanchanga,
    offsets: &[u8; 27],
    second: Option<(u8, u8)>,
) -> Vec<NakshatraWindow> {
    let mut out: Vec<NakshatraWindow> = day
        .nakshatras
        .iter()
        .flat_map(|n: &Element| {
            let extra = second.filter(|s| s.0 == n.index).map(|s| s.1);
            std::iter::once(offsets[usize::from(n.index - 1)])
                .chain(extra)
                .map(move |offset| {
                    let length = (n.span.end - n.span.start).num_milliseconds();
                    let start =
                        n.span.start + TimeDelta::milliseconds(length * i64::from(offset) / 60);
                    NakshatraWindow {
                        nakshatra: n.index,
                        span: Span {
                            start,
                            end: start + TimeDelta::milliseconds(length * 4 / 60),
                        },
                    }
                })
        })
        .filter(|w| w.span.start >= day.sunrise && w.span.start < day.next_sunrise)
        .collect();
    out.sort_by_key(|w| w.span.start);
    out
}

fn choghadiya(day: &DayPanchanga, vara: usize) -> Vec<ChoghadiyaSlot> {
    let mut out = Vec::with_capacity(16);
    for night in [false, true] {
        let (start, end) = if night {
            (day.sunset, day.next_sunrise)
        } else {
            (day.sunrise, day.sunset)
        };
        for i in 0..8u8 {
            let order = if night {
                (DAY_LORD[vara] + 5 + 5 * usize::from(i)) % 7
            } else {
                (DAY_LORD[vara] + usize::from(i)) % 7
            };
            let kind = CHOGHADIYA[order];
            out.push(ChoghadiyaSlot {
                night,
                index: i + 1,
                kind,
                ruler: HORA_ORDER[order],
                quality: kind.quality(),
                span: part(start, end, i, 8),
                kaal_vela: !night && kind == Choghadiya::Kaal,
                vaar_vela: !night && i + 1 == VAAR_VELA_SLOT[vara],
                kaal_ratri: night && kind == Choghadiya::Labh,
            });
        }
    }
    out
}

fn hora(day: &DayPanchanga, vara: usize) -> Vec<HoraSlot> {
    (0..24u8)
        .map(|i| {
            let night = i >= 12;
            let (start, end) = if night {
                (day.sunset, day.next_sunrise)
            } else {
                (day.sunrise, day.sunset)
            };
            HoraSlot {
                night,
                index: i % 12 + 1,
                lord: HORA_ORDER[(DAY_LORD[vara] + usize::from(i)) % 7],
                span: part(start, end, i % 12, 12),
            }
        })
        .collect()
}

fn panchaka(
    sky: &Sky,
    day: &DayPanchanga,
    query: &DayQuery,
) -> Result<Vec<PanchakaPeriod>, VedicError> {
    let at_sunrise = sky.angle(Angle::Moon, day.sunrise)?;
    let guess_start = if at_sunrise >= 300.0 {
        add_days(day.sunrise, -(at_sunrise - 300.0) / 13.18)?
    } else if sky.angle(Angle::Moon, day.next_sunrise)? >= 300.0 {
        add_days(day.sunrise, (300.0 - at_sunrise) / 13.18)?
    } else {
        return Ok(Vec::new());
    };
    let start = sky.crossing(Angle::Moon, 300.0, guess_start)?;
    let end = sky.crossing(Angle::Moon, 0.0, add_days(start, 60.0 / 13.18)?)?;

    // Weekday of the panchanga day holding the onset: step back one day for
    // each sunrise between the onset and this day's sunrise.
    let days_back = if start >= day.sunrise {
        0
    } else {
        sky.astro
            .find_horizon_crossings(
                RiseBody::Sun,
                query.rise_convention.sun(),
                Observer::new(query.latitude, query.longitude),
                start,
                day.sunrise + TimeDelta::seconds(1),
            )?
            .crossings
            .iter()
            .filter(|c| c.rising && c.at > start)
            .count()
    };
    let onset_vara = (vara_index(query.civil_date) + 7 - days_back % 7) % 7;
    Ok(vec![PanchakaPeriod {
        span: Span { start, end },
        kind: PANCHAKA_TYPE[onset_vara],
    }])
}

/// Sidereal rasi of the ascendant, 1..=12.
fn lagna(sky: &Sky, query: &DayQuery, time: DateTime<Utc>) -> Result<u8, VedicError> {
    // Whole-sign houses: no quadrant system can fail.
    let (_, ascmc) =
        sky.astro
            .get_houses(time, query.latitude, query.longitude, i32::from(b'W'))?;
    let sidereal = (ascmc[0] - sky.ayanamsa_at(time)?).rem_euclid(360.0);
    Ok((sidereal / 30.0) as u8 % 12 + 1)
}

fn panchaka_rahita(
    sky: &Sky,
    day: &DayPanchanga,
    query: &DayQuery,
) -> Result<Option<Vec<PanchakaRahitaSlot>>, VedicError> {
    if query.latitude.abs() >= POLAR_CIRCLE_DEG {
        return Ok(None);
    }
    let (from, to) = (day.sunrise, day.next_sunrise);

    // (start, rasi) of every lagna in the day.
    let mut lagnas = vec![(from, lagna(sky, query, from)?)];
    let mut low = from;
    while low < to {
        let high = (low + TimeDelta::minutes(10)).min(to);
        let previous = lagnas.last().map_or(0, |l| l.1);
        if lagna(sky, query, high)? == previous {
            low = high;
            continue;
        }
        let (mut a, mut b) = (low, high);
        while b - a > TimeDelta::milliseconds(500) {
            let mid = a + (b - a) / 2;
            if lagna(sky, query, mid)? == previous {
                a = mid;
            } else {
                b = mid;
            }
        }
        // Resume from the change, so that a second one in the same step is
        // not skipped.
        lagnas.push((b, lagna(sky, query, b)?));
        low = b;
    }

    let mut cuts: Vec<DateTime<Utc>> = day
        .tithis
        .iter()
        .chain(&day.nakshatras)
        .map(|e| e.span.end)
        .chain(lagnas.iter().map(|l| l.0))
        // Cuts closer than this differ only by rounding and would leave slivers.
        .filter(|&t| t - from >= SLIVER && to - t >= SLIVER)
        .collect();
    cuts.push(from);
    cuts.push(to);
    cuts.sort_unstable();
    cuts.dedup_by(|next, kept| *next - *kept < SLIVER);

    let index_at = |list: &[Element], t: DateTime<Utc>| {
        list.iter()
            .rev()
            .find(|e| e.span.start <= t)
            .or_else(|| list.first())
            .map_or(1, |e| e.index)
    };
    let weekday = vara_index(query.civil_date) as u8 + 1;
    Ok(Some(
        cuts.windows(2)
            .map(|cut| {
                let span = Span {
                    start: cut[0],
                    end: cut[1],
                };
                let middle = span.start + (span.end - span.start) / 2;
                let tithi = index_at(&day.tithis, middle);
                let nakshatra = index_at(&day.nakshatras, middle);
                let rasi = lagnas
                    .iter()
                    .rev()
                    .find(|l| l.0 <= middle)
                    .map_or(lagnas[0].1, |l| l.1);
                let remainder = (tithi + weekday + nakshatra + rasi) % 9;
                let kind = match remainder {
                    1 => PanchakaRahitaKind::Mrityu,
                    2 => PanchakaRahitaKind::Agni,
                    4 => PanchakaRahitaKind::Raja,
                    6 => PanchakaRahitaKind::Chora,
                    8 => PanchakaRahitaKind::Roga,
                    _ => PanchakaRahitaKind::Good,
                };
                PanchakaRahitaSlot {
                    span,
                    kind,
                    remainder,
                    tithi,
                    nakshatra,
                    lagna: rasi,
                }
            })
            .collect(),
    ))
}

pub struct MuhurtaEngine;

impl MuhurtaEngine {
    /// Muhurta windows of `day`, which must come from
    /// [`crate::day_panchanga::DayPanchangaEngine::calculate`] with the same
    /// `query`.
    ///
    /// # Errors
    /// [`VedicError::InvalidParameters`] for a natal nakshatra or rasi out of
    /// range, and [`VedicError::Astro`] for ephemeris failures.
    pub fn calculate(
        day: &DayPanchanga,
        query: &DayQuery,
        natal: Option<&NatalMoon>,
    ) -> Result<Muhurtas, VedicError> {
        let janma_nakshatra = natal.and_then(|n| n.nakshatra);
        let janma_rasi = natal.and_then(|n| n.rasi);
        if let Some(n) = janma_nakshatra.filter(|n| !(1..=27).contains(n)) {
            return Err(VedicError::InvalidParameters(format!(
                "natal nakshatra must be 1..27, got {n}"
            )));
        }
        if let Some(r) = janma_rasi.filter(|r| !(1..=12).contains(r)) {
            return Err(VedicError::InvalidParameters(format!(
                "natal rasi must be 1..12, got {r}"
            )));
        }

        let sky = Sky::new(query.ayanamsa);
        let vara = vara_index(query.civil_date);
        let (rise, set, next) = (day.sunrise, day.sunset, day.next_sunrise);
        let eighth = |parts: &[u8; 7]| part(rise, set, parts[vara] - 1, 8);
        let night_before = |i: u8| part(day.previous_sunset, rise, i, 15);

        let tarabala = janma_nakshatra
            .map(|janma| {
                day.nakshatras
                    .iter()
                    .map(|n| {
                        let tara = NakshatraEngine::calculate_tarabala(janma, n.index);
                        TarabalaSpan {
                            span: clip(n.span, rise, next),
                            transit_nakshatra: n.index,
                            favourable: tara.is_auspicious(),
                            tara,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let chandrabala = match janma_rasi {
            Some(janma) => sky
                .divisions(Angle::Moon, 30.0, rise, next)?
                .into_iter()
                .map(|(transit_rasi, span)| {
                    let house = (transit_rasi + 12 - janma) % 12 + 1;
                    ChandrabalaSpan {
                        span: clip(span, rise, next),
                        transit_rasi,
                        house,
                        favourable: matches!(house, 1 | 3 | 6 | 7 | 10 | 11),
                        ashtama: house == 8,
                    }
                })
                .collect(),
            None => Vec::new(),
        };

        Ok(Muhurtas {
            rahu_kalam: eighth(&RAHU_PART),
            yamaganda: eighth(&YAMA_PART),
            gulika: eighth(&GULIKA_PART),
            abhijit: Abhijit {
                span: part(rise, set, 7, 15),
                observed: vara != 3,
            },
            // The 14th of the 15 muhurtas of the preceding night.
            brahma: night_before(13),
            durmuhurta: DURMUHURTA[vara]
                .iter()
                .map(|&(night, i)| {
                    if night {
                        part(set, next, i, 15)
                    } else {
                        part(rise, set, i, 15)
                    }
                })
                .collect(),
            varjya: nakshatra_windows(day, &VARJYA_OFFSET, Some(VARJYA_SECOND)),
            amrit_kala: nakshatra_windows(day, &AMRIT_OFFSET, None),
            choghadiya: choghadiya(day, vara),
            hora: hora(day, vara),
            panchaka: panchaka(&sky, day, query)?,
            panchaka_rahita: panchaka_rahita(&sky, day, query)?,
            tarabala,
            chandrabala,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_choghadiya_of_each_weekday() {
        let night = |vara: usize| CHOGHADIYA[(DAY_LORD[vara] + 5) % 7];
        let day = |vara: usize| CHOGHADIYA[DAY_LORD[vara]];
        let first: Vec<_> = (0..7).map(|v| (day(v).name(), night(v).name())).collect();
        assert_eq!(
            first,
            [
                ("Udveg", "Shubh"),
                ("Amrit", "Char"),
                ("Rog", "Kaal"),
                ("Labh", "Udveg"),
                ("Shubh", "Amrit"),
                ("Char", "Rog"),
                ("Kaal", "Labh"),
            ]
        );
    }

    #[test]
    fn tables_are_within_their_ranges() {
        assert!(VARJYA_OFFSET.iter().chain(&AMRIT_OFFSET).all(|&o| o <= 56));
        for parts in [RAHU_PART, YAMA_PART, GULIKA_PART, VAAR_VELA_SLOT] {
            assert!(parts.iter().all(|p| (1..=8).contains(p)));
        }
        assert!(DURMUHURTA.iter().all(|d| d.iter().all(|m| m.1 < 15)));
    }
}
