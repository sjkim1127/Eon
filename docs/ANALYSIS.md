# Analysis Specifications

Describes the Saju analysis layer built on the Four Pillars (`eon-saju`).

## 1. Five-Element and Ten-God Distribution

The engine uses an unweighted count of the **visible** chart characters (the four stems
and four branches; six characters when the birth hour is unknown):

- Every Heavenly Stem contributes one unit of its element.
- Every Earthly Branch contributes one unit of its own element for the five-element
  breakdown, and one unit of its primary hidden stem's ten god for the ten-god breakdown.
- Percentages are each element's / ten god's share of the visible character total.
- No positional palace weights, seasonal correction bonuses or transformation bonuses
  are applied to this distribution.

The same simple distribution feeds strength (`DeukSe`), structure detection and the
Yongshin candidate analysis (Eokbu, Johu, Tonggwan and Byeongyak).

## 2. Strength Criteria (四柱 强弱)

Strength is evaluated from four classical criteria:

- **得令 (DeukRyeong)**: Day Master obtains the month command.
- **得地 (DeukJi)**: Day Master has a root in branches, weighted by position and hidden
  stems, with clash damage applied.
- **得時 (DeukSi)**: Day Master receives support from the birth hour (omitted when the
  hour is unknown).
- **得勢 (DeukSe)**: Support ratio from the visible ten-god distribution (Parallel +
  Resource share), with polarized structures recognised at the configured thresholds.

## 3. Climate Balance (調候, JoHu)

Thermal (`thermal_index`) and humidity (`humidity_index`) indices read the month branch,
stems and branches to derive warming/cooling and drying/moistening needs (for example,
winter charts prioritize Fire; summer charts prioritize Water).
