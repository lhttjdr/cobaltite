---
id: T1151
title: Micro Focus: EXTERNAL AS "rec" and AS "REC" share one record though the letters count
short: MF：EXTERNAL 名称大小写
state: running
priority: high
size: S
actual_min: 49
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t0374-suppress
branch: t0374-suppress
depends: []
claims: []
progress: 100
batch: 299
---

## Brief

studies/T0997.md, Open: HRLHLHCLANU005. Check it with the state of main first, in run, compiled, Java and the graph.

## Log

- 2026-12-30 09:28: green after four corrections; the parse of X"41" and "R" & "1" after AS in semantics was wrong and is part of it (P12).
- 2026-12-30 09:48: precheck of both commits ok, selfcheck/T1151-logs/precheck.log.

## Time

- 2026-12-30 09:52 → (open) runtime-engineer, corrections of the review

- 2026-12-30 09:00 → 2026-12-30 09:49 runtime-engineer, 49 min

## Result

commits: df5548ace (branch t0374-suppress)

The rule run.external-record-names (same-case for Micro Focus). externals::key answers for run, compiled programs and Java, calls::external_name for the refusal in one program and the graph. Rows DAT-750 to 768, DFL-900 to 902. The guide tells it (calls.md, other-results.md), no warning.

## Notes for others
- 2026-12-30 runtime-engineer: DAT-740 to 749 are given to T1170 too, so DAT-750 to 768 and DFL-900 to 902 are taken: row-ids.md.
