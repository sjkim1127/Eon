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

Thermal (`thermal_index`) and humidity (`humidity_index`) indices read the month branch,
stems and branches to derive warming/cooling and drying/moistening needs (for example,
winter charts prioritize Fire; summer charts prioritize Water).
