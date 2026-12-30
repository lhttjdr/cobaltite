---
id: T1145
title: Micro Focus: ANY LENGTH (valid, refused today)
short: MF：ANY LENGTH
state: running
priority: high
size: M
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1145-any-length
branch: t1145-any-length
depends: []
claims: []
progress: 30
batch: 302
---

## Brief

Cause D of studies/T1108.md (DAT-260, 353): forbidden in an outermost program up to 4.0, allowed from 5.0. The full search comes first; cut it before the design (XL otherwise).

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1145.md; points of slice 1, selfcheck/T1145-points.md. No code.

- 2026-12-30 13:57 internal-designer: design of slice 1, 5470e1d44 in t1145-any-length: design/mf-any-length.md, 101 rows ANL (design/cases/mf-any-length.tsv), programs in design/probes/mf-any-length. Tests of the docs 11/11. Self-check selfcheck/T1145-design.tsv, logs selfcheck/T1145-logs/design-*. No product code.
- 2026-12-30 13:57 found beside it: a part BY CONTENT whose length an item tells is copied in the size of the item (calls.rs:1261), so the argument carries its length apart (ANL-021); INITIALIZE P E (FUNCTION NUMVAL (P)) copies P in its greatest length, 1 GB, and is refused (ANL-107).

## Time
- 2026-12-30 13:15 → 2026-12-30 13:57 internal-designer (start not noted: taken from the newest file in the first folder listing)

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slice 1, outermost programs from 5.0 on; ENTRY and OCCURS DEPENDING ON arguments stay refused. Rest: T1202.
