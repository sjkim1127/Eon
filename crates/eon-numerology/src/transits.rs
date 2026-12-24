//! Letter transits and essence by age.
//!
//! Each of the physical (first name), mental (middle names) and spiritual (last name) transits
//! runs through the letters of its name part, a letter staying in force for as many years as its
//! value. The essence of an age is the sum of the letters in force. Ages run from birthday to
//! birthday, unlike the personal and universal cycles, which follow the calendar.
//!
//! This is a Pythagorean technique; no Chaldean version of it is documented. The requested
//! [`NumerologySystem`] is followed anyway, so that all name numbers of one result use one table.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::{find_karmic_debt, latin_base_letters, reduce_number, NumerologySystem, TargetDate};

/// The name split into the parts that carry the three transits (upper-case A-Z only).
///
/// The name is read as `First [Middle ...] Last`. Hyphenate a first or last name of several words
/// (`Mary-Jo`), and leave out suffixes such as `Jr`. A 29 February birthday advances on 1 March in
/// common years.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitNameParts {
    /// Physical transit.
    pub first: String,
    /// Mental transit: all middle names run together.
    pub middle: Option<String>,
    /// Spiritual transit.
    pub last: Option<String>,
}

impl TransitNameParts {
    /// Folds diacritics, splits on whitespace and assigns the words to the three parts.
    /// `None` when no word carries a letter.
    pub fn from_full_name(name: &str) -> Option<Self> {
        let mut words: Vec<String> = latin_base_letters(name)
            .split_whitespace()
            .map(|w| {
                w.chars()
                    .filter(char::is_ascii_alphabetic)
                    .map(|c| c.to_ascii_uppercase())
                    .collect::<String>()
            })
            .filter(|w| !w.is_empty())
            .collect();
        if words.is_empty() {
            return None;
        }
        let first = words.remove(0);
        let last = words.pop();
        let middle = (!words.is_empty()).then(|| words.concat());
        Some(Self {
            first,
            middle,
            last,
        })
    }
}

/// The letter of one name part that is in force at an age.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LetterTransit {
    pub letter: char,
    pub value: u8,
    /// Age at which the letter starts.
    pub start_age: u32,
    /// Age at which the next letter starts (exclusive).
    pub end_age: u32,
}

/// Transits and essence of one age.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EssenceYear {
    /// Completed years.
    pub age: u32,
    /// Calendar year in which the age begins (birth year + age).
    pub start_year: u32,
    pub physical: LetterTransit,
    pub mental: Option<LetterTransit>,
    pub spiritual: Option<LetterTransit>,
    /// Sum of the letter values in force.
    pub sum: u32,
    /// The reduced sum; master numbers 11 and 22 are kept.
    pub number: u8,
    /// The sum itself when it is 13, 14, 16 or 19.
    pub karmic_debt: Option<u8>,
}

impl EssenceYear {
    /// `19/1`, `20/2`, or only the number when the sum needs no reduction (`22`, `8`).
    pub fn display_number(&self) -> String {
        if self.sum == u32::from(self.number) {
            self.number.to_string()
        } else {
            format!("{}/{}", self.sum, self.number)
        }
    }
}

/// Transits and essence for a name, at the target date and optionally over an age range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EssenceCycles {
    pub name_parts: TransitNameParts,
    /// The age on the target date, or the ages during the target year.
    pub target: Vec<EssenceYear>,
    /// Requested age range; empty unless asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<EssenceYear>,
}

/// The letter of `letters` in force at `age`; `None` when no letter carries a value.
fn transit_at(letters: &str, system: NumerologySystem, age: u32) -> Option<LetterTransit> {
    let period: u32 = letters
        .chars()
        .map(|c| u32::from(system.letter_value(c)))
        .sum();
    let rest = age.checked_rem(period)?;
    let mut passed = 0;
    for letter in letters.chars() {
        let value = system.letter_value(letter);
        if rest < passed + u32::from(value) {
            let start_age = age - (rest - passed);
            return Some(LetterTransit {
                letter,
                value,
                start_age,
                end_age: start_age.saturating_add(u32::from(value)),
            });
        }
        passed += u32::from(value);
    }
    None
}

/// One row per age in `ages`. Empty when the first name part carries no letter.
pub fn essence_years(
    parts: &TransitNameParts,
    system: NumerologySystem,
    birth_year: u32,
    ages: RangeInclusive<u32>,
) -> Vec<EssenceYear> {
    ages.filter_map(|age| {
        let at = |letters: &String| transit_at(letters, system, age);
        let physical = at(&parts.first)?;
        let mental = parts.middle.as_ref().and_then(at);
        let spiritual = parts.last.as_ref().and_then(at);
        let sum = [Some(&physical), mental.as_ref(), spiritual.as_ref()]
            .into_iter()
            .flatten()
            .map(|t| u32::from(t.value))
            .sum();
        Some(EssenceYear {
            age,
            start_year: birth_year.saturating_add(age),
            physical,
            mental,
            spiritual,
            sum,
            number: reduce_number(sum, true),
            karmic_debt: find_karmic_debt(sum, true),
        })
    })
    .collect()
}

/// Ages in force on the target date (one, or none before the birth), or, without a full date,
/// during the target year (the age before and after the birthday).
fn target_ages(birth: (u32, u32, u32), target: TargetDate) -> Vec<u32> {
    let (year, month, day) = birth;
    let Some(reached) = target.year.checked_sub(year) else {
        return Vec::new();
    };
    match (target.month, target.day) {
        (Some(m), Some(d)) => reached
            .checked_sub(u32::from((m, d) < (month, day)))
            .into_iter()
            .collect(),
        _ => {
            let before = reached.checked_sub(1).filter(|_| (month, day) != (1, 1));
            before.into_iter().chain([reached]).collect()
        }
    }
}

/// Essence of the target date or year; `None` without a Latin name.
pub(crate) fn essence_cycles(
    name: &str,
    system: NumerologySystem,
    birth: (u32, u32, u32),
    target: TargetDate,
) -> Option<EssenceCycles> {
    let name_parts = TransitNameParts::from_full_name(name)?;
    let target = target_ages(birth, target)
        .into_iter()
        .flat_map(|age| essence_years(&name_parts, system, birth.0, age..=age))
        .collect();
    Some(EssenceCycles {
        name_parts,
        target,
        table: Vec::new(),
    })
}
