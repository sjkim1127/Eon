# Eon Saju Analysis Engine Documentation

The Eon engine is a high-performance destiny intelligence engine combining classical metaphysical calculations with modern computational modeling. This document outlines the core architecture, layers, and specifications implemented across the engine.

## Module Architecture Overview

The engine is structured into 3 primary conceptual layers: **Calculation**, **Analysis**, and **Interpretation**.

### 1. Calculation Layer (`eon-core`, `eon-astro`, `eon-saju/pillars`)

- **Astronomical Precision**: VSOP87 / ELP2000 analytical theories (`xalen-ephem`) for exact solar ecliptic longitude and true solar time correction.
- **GanZi Computation**: Exact 24 solar terms determination (15° solar longitude intervals) for celestial pillar assignment.
- **Precision Major Luck**: Minute-resolution solar term ingress tracking to compute exact major luck transition milestones.
- **Zi-Hour Options**: Flexible early rat hour / night rat hour handling.

### 2. Analysis Layer (`eon-saju/strength`, `eon-saju/structure`, `eon-saju/yongshin`, `eon-saju/transformations`)

- **Five Elements & Ten Gods**: Unweighted distribution of the visible chart characters.
- **Strength (强弱)**: DeukRyeong, DeukJi, DeukSi and DeukSe criteria.
- **Transformations (合化)**: Tracking actual elemental shifts resulting from Heavenly Stem and Earthly Branch combinations.

### 3. Interpretation Layer (`eon-saju/structure`, `eon-saju/yongshin`, `eon-saju/spirit_markers`)

- **Structure (格局)**: Month branch hidden stems manifestation for standard and exotic special structures.
- **Useful God (用神)**: Synthesis of Eokbu (balance), JoHu (climate), TongGwan (mediation), and ByeongYak (pathology/remedy).
- **Spirit Markers & Interactions**: Comprehensive analysis of 20+ spiritual stars, clashes, combinations, punishments, and harms.

## Documentation Index

1. [Calculation Logic Specifications (CALCULATION.md)](./CALCULATION.md) - Astronomical time correction and GanZi determination.
2. [Analysis Specifications (ANALYSIS.md)](./ANALYSIS.md) - five-element/ten-god distribution, strength criteria and climate balance.
3. [Structure & Useful God Specifications (INTERPRETATION.md)](./INTERPRETATION.md) - Metaphysical synthesis and recommendation algorithms.
4. [CLI Reference (CLI.md)](./CLI.md) - Commands and options of the `eon` binary.
5. [MCP Server (MCP.md)](./MCP.md) - Setup, tools and protocol revisions.
6. [Library Guide (LIBRARY.md)](./LIBRARY.md) - Architecture, crates and use from Rust.
