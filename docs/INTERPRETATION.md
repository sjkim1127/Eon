# Structure & Useful God Specifications (Interpretation Logic)

Describes the core algorithmic framework for determining chart Structure (格局) and recommending the optimal Useful God (用神).

## 1. Structure (格局) Determination Algorithm

Evaluates the emergence of Month Branch hidden stems into the Heavenly Stems:

1. **Jianlu / Yang-in Priority**: When the Day Master attains seasonal authority matching Jianlu or Diwang (Yang-in), assigned as priority structure.
2. **Hidden Stem Manifestation (透出)**: Checks whether hidden stems of the month branch emerge in Year, Month, or Hour stems.
   - Primary (Main) stem manifested: Highest priority standard structure.
   - Middle / Remnant stem manifested: Secondary candidate when the main stem does not emerge.
3. **Month Command Default**: If no hidden stems emerge in the stems, the primary (main) stem of the month branch serves as the default structure.

## 2. Useful God (用神) Selection Process

### Eokbu Yongshin (Balance of Strength)

- **Weak Day Master**: Selects Resource (印星) or Parallel (比劫) elements to nourish and support the Day Master.
- **Strong Day Master**: Selects Output (食傷), Wealth (財星), or Officer (官星) elements to circulate, drain, or discipline excessive vigor.

### JoHu Yongshin (Climate Adjustment)

- **Winter Charts (Hai, Zi, Chou)**: **Fire (火)** is prioritized to warm cold, frozen energy pathways.
- **Summer Charts (Si, Wu, Wei)**: **Water (水)** is prioritized to cool arid, scorching temperatures.

### Primary Useful God (Yongshin) Finalization

1. When seasonal climate disparity is severe (Winter/Summer), JoHu takes precedence as the primary recommendation.
2. In moderate or balanced climates, Eokbu serves as the primary recommendation.
3. Favorable God (Heeshin / Assistant) is designated as the element generating or safeguarding the primary Useful God.

## 3. Spiritual Stars & Auxiliary Influences

The engine computes 20+ classical stars (Tianyi Noble, Munchang Noble, Kuigang, Hwagae, Yima, etc.), dynamically managed via the `spirit_markers.rs` module.

## 4. School Conventions & Classical Sources

Where traditional Saju schools disagree, `eon-saju` documents the convention it follows and locks it down with `crates/eon-saju/tests/fixtures/classical_cases.json`:

- **Saryeong (人元司令分野)**: follows the 30-day table from 《子平眞詮評注》 (`支藏人元司令圖表`: 寅/巳/申/亥 7-7-16, 卯/酉/子 10-20, 午 10-9-11, 辰/未/戌/丑 9-3-18). Older 《淵海子平》/《三命通會》 editions differ on some day counts (e.g. 寅 5-5-20).
- **Structure (格局)**: Ziping month-command projection (《子平眞詮》: main qi → middle qi → remnant qi, JianLu / YangIn priority, primary stem fallback when unprojected).
- **Strength & Followers (強弱 / 從格)**: aligned with 《滴天髓闡微》 momentum/rooting principles (`polarized_high = 60%`, `polarized_low = 30%`). Note that `火土從兒` (`己未 丁丑 丙戌 戊戌`) resolves to `ShangGuan` (Ziping) rather than `GaJongAh` because its Fire support ratio is `35.2%`.
- **Climate Balance (調候)**: inspired by 《窮通寶鑑》 (Fire for extreme winter, Water for extreme summer).
- **Public-domain classical references**:
  - 《子平眞詮》 / 《子平眞詮評注》 — Chinese Text Project (`ctext.org`) / Wikisource (`zh.wikisource.org`)
  - 《滴天髓闡微》 / 《窮通寶鑑》 / 《三命通會》 / 《淵海子平》 — Wikisource / CText public-domain editions
