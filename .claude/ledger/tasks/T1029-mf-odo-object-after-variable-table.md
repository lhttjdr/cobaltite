---
id: T1029
title: Micro Focus: a count item behind a variable table is accepted without a word
short: MF：计数项位于变长表之后
state: running
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1029-odo
branch: t1029-count-item
depends: [T0989]
claims: [crates/cobaltite-semantics]
progress: 0
batch: 295
---

## Brief

HRLHLHPDF40F general rule 3 forbids an object of DEPENDING ON behind a variable table; only JSON statements refuse it inside the group (JOD-066). Decision of the PM: programs which run today go on running; check and strict mode report it with the page. Rows first.

## Log

## Time

- 2026-12-29 10:49 → (open) runtime-engineer

## Result

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 3bf273d43). A row moves with its id into the table of its area, with its case program, when it is coded. TLK-015 to 026, not NUM: the table for OCCURS is TLK; evidence `#mf-count-item-place`. There is a second rule: the count item must not stand between its own table and the end of the record. run goes on with NOODOSLIDE, check warns.
