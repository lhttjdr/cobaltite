---
id: T0441
title: "Wire NE3.0 (MF:11) and NE4.0 (MF:12) into diagrams.rs VERSIONS and close the level 11/12 grammar gaps (split c of T0438)"
owner: grammar-engineer
priority: medium
size: XL
estimate_h: 8.0
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0438, T0440]
claims: [crates/cobaltite-parser/tests/diagrams/**, diagrams.rs, crates/cobaltite-grammars/kg/Cobol.kg]
---

## Brief

Split from T0438 (see tasks/T0438-mf-ne30-ne40-diagrams.md Result and Notes for others: counts, why VERSIONS cannot be changed part by part, picture mapping script in the PM scratchpad t0438/).

After T0438 and T0440 give the reading tables: add MF:11/MF:12 to VERSIONS in one commit, each family names them or before:, and close the Cobol.kg level 11/12 gaps that the before: checks then reveal. Needs golden full + NIST in its tests. XL: split again when the tables show the size.

## Time

## Log

- 2026-12-25 pm: created from the T0438 split.

## Result

## Notes for others
