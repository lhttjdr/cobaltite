---
id: T0989
title: Micro Focus - JSON with items after OCCURS DEPENDING ON
short: MF：JSON 中变长表之后的项目
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0989-json-after-odo
branch: t0989-json-after-odo
depends: [T0974]
claims: [crates/cobaltite-ir/src/markup.rs, runtime json]
progress: 20
batch: 294
---

## Brief

JSON GENERATE and PARSE of a group with items after an item with OCCURS DEPENDING ON. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Cases

`design/json-after-odo.md` and `design/cases/json-after-odo.tsv` (JOD-001 to 033) in the worktree, not committed, no code.

## Log

- 2026-12-29 07:10 Case table and design page written; waits for the review of the table.
- 2026-12-29 07:10 Tried by hand with target/debug/cobaltite of 00:53, before batch 292.
- 2026-12-29 07:10 Mirrored to reference/: five pages of the tutorials and the picture of the output (enterprise-developer-12.0-en); README, SHA256SUMS and editions.tsv changed in the worktree.
- 2026-12-29 07:10 JOD-003 needs T0964 (UXJ002, table without occurrences).
- 2026-12-29 07:11 PM: table in review; XML GENERATE (JOD-030) belongs to this task.

## Time

- 2026-12-29 06:56 → 2026-12-29 07:10 runtime-engineer
- 2026-12-29 07:17 → (open) runtime-engineer

## Result

Design only so far. Blocked on the review of the table.

## Notes for others

## Review 1 (RETURN)

Table reviewed before the code, together with T0988. The text is part B of "Review 1" in tasks/T0988-*.md: 12 findings and the missing rows.

### Decisions (PM, 2026-12-29)

- JOD-003: the empty array `[]` of JSON is settled here (c5hUvFM3~REdTprn24lLIg general rule 8, cpb1742952288102); XML with 0 occurrences stays with T0964.
- JOD-020: the text of Appendix B of the tutorial is the input. The euro in JSON PARSE belongs to this task: row and code; the picture with the euro stays in T0988.
- JOD-008: 0 with `1 TO 5` runs (example of the tutorial); a count below integer-1 otherwise is refused with general rule 4b.
