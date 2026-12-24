# Analysis Specifications

Describes the Saju analysis layer built on the Four Pillars (`eon-saju`).

## 1. Five-Element and Ten-God Distribution

The engine counts the visible Heavenly Stems together with the hidden stems (支藏干) of
the Earthly Branches (six characters plus hidden stems when the birth hour is unknown):

- Every Heavenly Stem contributes one unit of its element/ten god.
- Every Earthly Branch contributes its hidden stems weighted by `RootConfig`:
  main qi `main_root` (1.0), middle qi `middle_root` (0.6), remnant qi `remain_root` (0.3).
- The commanding hidden stem of the month branch (司令, from `SaryeongAnalysis`) receives
  the `saryeong_bonus` multiplier (default 1.2) — matching `DeukJi` in `strength.rs`.
  If Saryeong cannot be resolved (for example outside the ephemeris range), month hidden
  stems fall back to their base weight.
- Percentages are each element's / ten god's share of the weighted total.
- No 110-point palace weighting, transformation bonuses or other opaque adjustments are applied.

The same distribution feeds strength (`DeukSe`), structure detection and the Yongshin
candidate analysis (Eokbu, Johu, Tonggwan and Byeongyak).

## 2. Strength Criteria (四柱 强弱)

Strength is evaluated from four classical criteria:

- **得令 (DeukRyeong)**: Day Master obtains the month command.
- **得地 (DeukJi)**: Day Master has a root in branches, weighted by position and hidden
  stems, with clash damage applied.
- **得時 (DeukSi)**: Day Master receives support from the birth hour (omitted when the
  hour is unknown).
- **得勢 (DeukSe)**: Support ratio from the hidden-stem ten-god distribution (Parallel +
  Resource share). 3+ criteria give Strong, 0–1 give Weak; exactly two criteria are
  resolved by the strength score and may yield Balanced. Polarized structures are
  recognised at the configured support thresholds (default 60% / 30%).

## 3. Climate Balance (調候, JoHu)

The Johu recommendation is the 窮通寶鑑 table (`analysis::tiaohou`): for each day stem and
solar-term month, the stems the text calls for (`primary`) and their helpers (`support`), each
with the pillars whose stem shows it (透干) or whose branch hides it (藏干, main qi first; the
day stem does not count as showing). 乙 day masters born in the 午 or 酉 month have a second
entry from 夏至 or 秋分. Splitting the prose into the two lists is an editorial reading; the
source quote of every cell is kept next to the table.

Thermal (`thermal_index`) and humidity (`humidity_index`) indices read the month branch,
stems and branches. They no longer choose the Johu element; they decide how strongly it
competes for the primary Yongshin (only from an index of 30 either way).

## 4. Minor Luck (小運), Fetal Breath (胎息) and Pillar Relationships

- **胎息** (`SupplementaryPillars::taixi`): the 五合 partner of the day stem on the 六合
  partner of the day branch.
- **小運** (`analysis::minor_luck`): one pillar per year of age in 虛歲, ages 1 to 100, age 1
  being the solar-term year of birth. `HourPillar` (default) steps from the hour pillar in the
  direction of 大運 (三命通會, 醉醒子法) and needs the birth time; `FixedStart` steps from 丙寅
  (men, forward) or 壬申 (women, backward).
- **拱 / 夾** (`RelationshipAnalysis::implied_branches`): two pillars of one stem imply the
  middle of a 三合 group whose two ends they hold (拱), or the branch between two branches two
  places apart (夾).
- **伏吟** (`repetitions`, `repeated_natal_pillars`): identical natal pillars, and luck pillars
  identical to a natal one.
