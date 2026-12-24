//! Lunar month (amanta and purnimanta), samvatsara, ritu and ayana names.

use crate::calc::day_panchanga::{add_days, julian_day, Angle, Sky, Span};
use crate::core::error::VedicError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const MONTH_NAMES: [&str; 12] = [
    "Chaitra",
    "Vaishakha",
    "Jyeshtha",
    "Ashadha",
    "Shravana",
    "Bhadrapada",
    "Ashvina",
    "Kartika",
    "Margashirsha",
    "Pausha",
    "Magha",
    "Phalguna",
];

pub const RITU_NAMES: [&str; 6] = [
    "Vasanta", "Grishma", "Varsha", "Sharad", "Hemanta", "Shishira",
];

pub const AYANA_NAMES: [&str; 2] = ["Uttarayana", "Dakshinayana"];

/// The Prabhava..Akshaya cycle.
// Source: panchang-ts 5.5.0 SAMVATSARA_NAMES (MIT).
pub const SAMVATSARA_NAMES: [&str; 60] = [
    "Prabhava",
    "Vibhava",
    "Shukla",
    "Pramoda",
    "Prajapati",
    "Angirasa",
    "Shrimukha",
    "Bhava",
    "Yuva",
    "Dhata",
    "Ishvara",
    "Bahudhanya",
    "Pramathi",
    "Vikrama",
    "Vrisha",
    "Chitrabhanu",
    "Svabhanu",
    "Tarana",
    "Parthiva",
    "Vyaya",
    "Sarvajit",
    "Sarvadhari",
    "Virodhi",
    "Vikriti",
    "Khara",
    "Nandana",
    "Vijaya",
    "Jaya",
    "Manmatha",
    "Durmukhi",
    "Hevilambi",
    "Vilambi",
    "Vikari",
    "Sharvari",
    "Plava",
    "Shubhakrit",
    "Shobhakrit",
    "Krodhi",
    "Vishvavasu",
    "Parabhava",
    "Plavanga",
    "Kilaka",
    "Saumya",
    "Sadharana",
    "Virodhakrit",
    "Paridhavi",
    "Pramadi",
    "Ananda",
    "Rakshasa",
    "Nala",
    "Pingala",
    "Kalayukta",
    "Siddharthi",
    "Raudra",
    "Durmati",
    "Dundubhi",
    "Rudhirodgari",
    "Raktakshi",
    "Krodhana",
    "Akshaya",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Paksha {
    /// Waxing half.
    Shukla,
    /// Waning half.
    Krishna,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthName {
    /// 1 = Chaitra .. 12 = Phalguna.
    pub index: u8,
    pub name: String,
    /// Intercalary month.
    pub adhika: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LunarMonth {
    pub paksha: Paksha,
    /// Month ending at the new moon.
    pub amanta: MonthName,
    /// Month ending at the full moon.
    pub purnimanta: MonthName,
    /// The name skipped by a kshaya month, which holds two sankrantis.
    pub lost_month: Option<u8>,
    /// The new moons bounding the amanta month.
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CycleName {
    /// 1 = Prabhava .. 60 = Akshaya.
    pub index: u8,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Samvatsara {
    /// Expired Shaka year of the lunar year.
    pub shaka_year: i32,
    /// Chaitradi (north Indian) Vikram year. Gujarat and the south start the
    /// Vikram year in Karttika or Ashadha.
    pub vikram_year: i32,
    /// Lunisolar cycle without expunction.
    pub southern: CycleName,
    /// Northern arithmetic ("Vikram") cycle.
    pub northern: CycleName,
    /// Jupiter cycle of the Surya Siddhanta.
    pub barhaspatya: CycleName,
    /// When the current Jupiter year ends, if it is the one that was current
    /// at the Mesha sankranti. The instant depends on the sankranti and can
    /// differ from published almanacs by about a quarter of an hour.
    pub barhaspatya_ends: Option<DateTime<Utc>>,
}

fn month(index: u8, adhika: bool) -> MonthName {
    MonthName {
        index,
        name: MONTH_NAMES[usize::from(index - 1)].to_string(),
        adhika,
    }
}

/// The lunar month at `time`, whose tithi is `tithi`.
pub(crate) fn lunar_month(
    sky: &Sky,
    time: DateTime<Utc>,
    tithi: u8,
) -> Result<LunarMonth, VedicError> {
    let start = sky.astro.find_new_moon_before(time)?;
    let end = sky.astro.find_new_moon_before(add_days(start, 31.0)?)?;
    let sign = |t| -> Result<u8, VedicError> { Ok((sky.angle(Angle::Sun, t)? / 30.0) as u8 % 12) };
    let (r0, r1) = (sign(start)?, sign(end)?);

    let index = (r0 + 1) % 12 + 1;
    let adhika = r1 == r0;
    let lost_month = ((r1 + 12 - r0) % 12 == 2).then_some(index % 12 + 1);
    let paksha = if tithi <= 15 {
        Paksha::Shukla
    } else {
        Paksha::Krishna
    };
    let purnimanta = match paksha {
        Paksha::Shukla => month(index, adhika),
        Paksha::Krishna if adhika => month(index, true),
        // Even when the next month is adhika.
        Paksha::Krishna => month(index % 12 + 1, false),
    };
    Ok(LunarMonth {
        paksha,
        amanta: month(index, adhika),
        purnimanta,
        lost_month,
        span: Span { start, end },
    })
}

/// Julian day of the new moon of 2024-04-08 18:20:51 UT, which opened Chaitra
/// of Shaka 1946.
const CHAITRA_1946: f64 = 2_460_409.26;
/// Julian day of the Mesha sankranti of 2024-04-13 15:34:23 UT.
const MESHA_1946: f64 = 2_460_414.149;
const SIDEREAL_YEAR: f64 = 365.25636;
const SYNODIC_MONTH: f64 = 29.530589;

/// The Jupiter year current at the Mesha sankranti of expired Shaka
/// `solar_year`, and how many days after the sankranti it ends.
///
/// Surya Siddhanta rules as given in Sewell and Dikshit, *The Indian
/// Calendar* (1896), art. 59, with the bija correction from AD 1501.
fn barhaspatya_rule(solar_year: i32) -> (u8, f64) {
    let k = i64::from(solar_year) + 3179;
    let (mult, add, div) = if solar_year >= 1423 {
        (117, -60, 10_000)
    } else {
        (211, -108, 18_000)
    };
    let n = k * mult + add;
    let (q, r) = (n.div_euclid(div), n.rem_euclid(div));
    let index = match (q + k + 27).rem_euclid(60) {
        0 => 60,
        i => i as u8,
    };
    let ends = (div - r) as f64 * 361.0 / div as f64 + 15.0 / 3600.0;
    (index, ends)
}

/// Whether a Jupiter year is skipped during solar year `solar_year`.
fn is_expunction_year(solar_year: i32) -> bool {
    let (this, _) = barhaspatya_rule(solar_year);
    let (next, _) = barhaspatya_rule(solar_year + 1);
    (i32::from(next) - i32::from(this)).rem_euclid(60) == 2
}

fn cycle_name(index: u8) -> CycleName {
    CycleName {
        index,
        name: SAMVATSARA_NAMES[usize::from(index - 1)].to_string(),
    }
}

/// Samvatsara at `time`, which lies in `month`.
pub(crate) fn samvatsara(
    sky: &Sky,
    time: DateTime<Utc>,
    month: &LunarMonth,
) -> Result<Samvatsara, VedicError> {
    let chaitra = julian_day(month.span.start) - f64::from(month.amanta.index - 1) * SYNODIC_MONTH;
    let shaka_year = 1946 + ((chaitra - CHAITRA_1946) / SIDEREAL_YEAR).round() as i32;
    let in_cycle = |n: i32| cycle_name(n.rem_euclid(60) as u8 + 1);

    let since_mesha = sky.angle(Angle::Sun, time)? / 0.9856;
    let mesha = sky.crossing(Angle::Sun, 0.0, add_days(time, -since_mesha)?)?;
    let solar_year = 1946 + ((julian_day(mesha) - MESHA_1946) / SIDEREAL_YEAR).round() as i32;
    let (index, days) = barhaspatya_rule(solar_year);
    let ends = add_days(mesha, days)?;
    let (current, barhaspatya_ends) = if time < ends {
        (index, Some(ends))
    } else if is_expunction_year(solar_year) && time >= add_days(ends, 361.026721)? {
        ((index + 1) % 60 + 1, None)
    } else {
        (index % 60 + 1, None)
    };

    Ok(Samvatsara {
        shaka_year,
        vikram_year: shaka_year + 135,
        southern: in_cycle(shaka_year + 11),
        northern: in_cycle(shaka_year + 135 + 9),
        barhaspatya: cycle_name(current),
        barhaspatya_ends,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two worked examples of Sewell and Dikshit, art. 59, one for each
    /// set of constants.
    #[test]
    fn classical_barhaspatya_examples() {
        for (year, index, name, days) in [
            (233, 58, "Raktakshi", 3.53394),
            (1436, 15, "Vrisha", 3.794667),
        ] {
            let (got, ends) = barhaspatya_rule(year);
            assert_eq!(got, index, "{year}");
            assert_eq!(cycle_name(got).name, name);
            assert!((ends - days).abs() < 1e-5, "{year}: {ends}");
        }
    }

    #[test]
    fn solar_year_1949_expunges_a_jupiter_year() {
        assert!(is_expunction_year(1949));
        for year in 1945..1949 {
            assert!(!is_expunction_year(year), "{year}");
        }
    }
}
