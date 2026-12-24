# Fixture changelog

Every change to `eon-fixtures.jsonl` cites one entry here (the file header's
`changelog_entry`). An entry says which outputs changed, why, and whether the
change can alter a downstream replay (for example an ANANKE ledger or digest).
Entries are never edited after they are released.

## 2.2.1-initial

First fixture set, generated on aarch64-apple-darwin from main after #74–#79
(workspace version 2.2.1, unreleased changes included). Compared with the
published 2.2.1 crates, only the Western South Node differs: since #74 it
carries the True Node's speed instead of its negation, and `is_retrograde`
follows that speed instead of always being true. Replays that read the South
Node's speed or retrograde flag change; nothing else does.

## vedic-dasha-unified

The duplicate Vedic Dasha implementations were unified on the exact 120-year
Vimshottari coverage semantics. For charts born in the middle of a Mahadasha,
the final (trailing) period now carries the prefixed sub-periods of the first
lord instead of a repeated full 9-subperiod cycle. This changes the
`vedic_dasha` discrete checksum for the affected inputs; all other workloads
are unchanged. Downstream replays that consume the `vedic_dasha` timeline or
its checksum will see the new trailing sub-period sequence. Blessing is done
with `EON_BLESS_FIXTURES=vedic-dasha-unified`.

## western-node-axis

The Western natal chart no longer lists an opposition between the True Node and
the South Node. The South Node is by definition the point opposite the True
Node, so that aspect was in every chart at zero orb. Only the aspect list of the
`western` workload changes (all 84 records, one entry fewer each); positions,
speeds, houses, cusps, angles and every other aspect are unchanged, as are all
other workloads. Downstream replays that store or hash the Western aspect list
(for example an ANANKE ledger or digest) will see the difference. Blessing is
done with `EON_BLESS_FIXTURES=western-node-axis`.

## pluto-long-range

Pluto is served outside the Meeus series' 1885-2099 window from a fit of JPL
DE441. Exactly 33 records change: the workloads `ephem_longitude`, `ephem_full`
and `western` for 11 inputs (all 8 `ancient` ones and `boundary` indices 11,
16 and 19), the records that showed Pluto as unavailable before. In them
Pluto's values replace the unavailable marker, and the Western records gain the
aspects and balances Pluto takes part in (and, with a Scorpio cusp, Pluto as
ruler). Results inside 1885-2099 are bit-identical, and every `vedic_*` and
`saju` record stays exact. All other records keep their committed values. It can change downstream replays of charts outside
1885-2099 (for example an ANANKE ledger or digest); replays of charts inside
that window are unaffected. Blessing is done with
`EON_BLESS_FIXTURES=pluto-long-range`.
