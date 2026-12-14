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
