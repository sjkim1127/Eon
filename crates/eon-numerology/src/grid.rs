//! Birth-date grid: how often each digit 1-9 occurs in the birth date, and its eight lines
//! ("arrows").

use serde::{Deserialize, Serialize};

/// Direction of a line in the grid (rows from top: 3-6-9, 2-5-8, 1-4-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GridLineKind {
    Row,
    Column,
    Diagonal,
}

/// Whether all, some or none of the three digits of a line occur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GridLineStatus {
    Present,
    Partial,
    Absent,
}

/// One of the eight lines of the grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridLine {
    pub digits: [u8; 3],
    pub kind: GridLineKind,
    pub status: GridLineStatus,
    /// Name of the arrow; `None` for a partial line and for the empty 1-2-3 column.
    pub arrow_en: Option<String>,
    pub arrow_ko: Option<String>,
}

/// Digit counts and lines of a birth date.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BirthGrid {
    /// Index 0 = digit 1.
    pub counts: [u32; 9],
    /// The three rows, three columns and two diagonals, in that order.
    pub lines: Vec<GridLine>,
}

/// (English, Korean) name of an arrow.
type Label = (&'static str, &'static str);

/// Digits, direction, name when all digits occur, name when none occurs.
const LINES: [([u8; 3], GridLineKind, Label, Option<Label>); 8] = {
    use GridLineKind::{Column, Diagonal, Row};
    [
        (
            [3, 6, 9],
            Row,
            ("Intellect", "지성"),
            Some(("Poor Memory", "기억력 부족")),
        ),
        (
            [2, 5, 8],
            Row,
            ("Emotional Balance", "감정 균형"),
            Some(("Hypersensitivity", "과민성")),
        ),
        (
            [1, 4, 7],
            Row,
            ("Practicality", "실용성"),
            Some(("Disorder", "무질서")),
        ),
        ([1, 2, 3], Column, ("Planner", "계획"), None),
        (
            [4, 5, 6],
            Column,
            ("Will Power", "의지력"),
            Some(("Frustration", "좌절")),
        ),
        (
            [7, 8, 9],
            Column,
            ("Activity", "활동"),
            Some(("Passivity", "수동성")),
        ),
        (
            [1, 5, 9],
            Diagonal,
            ("Determination", "결단"),
            Some(("Procrastination", "미루기")),
        ),
        (
            [3, 5, 7],
            Diagonal,
            ("Spirituality", "영성"),
            Some(("Scepticism", "회의주의")),
        ),
    ]
};

/// Counts the digits of the birth year, month and day (zeros ignored, nothing reduced).
pub fn birth_grid(year: u32, month: u32, day: u32) -> BirthGrid {
    let mut counts = [0u32; 9];
    for mut number in [year, month, day] {
        while number > 0 {
            if let Some(slot) = (number % 10).checked_sub(1) {
                counts[slot as usize] += 1;
            }
            number /= 10;
        }
    }
    let lines = LINES
        .iter()
        .map(|&(digits, kind, present, absent)| {
            let found = digits
                .iter()
                .filter(|d| counts[usize::from(**d) - 1] > 0)
                .count();
            let (status, label) = match found {
                3 => (GridLineStatus::Present, Some(present)),
                0 => (GridLineStatus::Absent, absent),
                _ => (GridLineStatus::Partial, None),
            };
            GridLine {
                digits,
                kind,
                status,
                arrow_en: label.map(|l| l.0.to_string()),
                arrow_ko: label.map(|l| l.1.to_string()),
            }
        })
        .collect();
    BirthGrid { counts, lines }
}
