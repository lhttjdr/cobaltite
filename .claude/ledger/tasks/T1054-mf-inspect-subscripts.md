---
id: T1054
title: INSPECT - subscripts once and before, TRAILING, functions
short: INSPECT 下标求值与 TRAILING
state: running
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: ../koopa-rs-t1046-string-subscripts
branch:
depends: [T0892, T1046]
claims: [crates/cobaltite-interp (INSPECT), crates/cobaltite-ir, crates/cobaltite-java (INSPECT)]
progress: 0
batch: 294
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). INSPECT evaluates subscripts late, so TALLYING I ... REPLACING of T(I) and TALLYING I ... N(I) change or count in the wrong element (STF-242..244, silent wrong result). INSPECT TRAILING and INSPECT TALLYING of a function are refused though valid. Same rule and same place as T1046. Run, compiled and Java alike.

## Log

## Time

## Result

## Notes for others

- 2026-12-29 09:06 runtime-engineer: from the coordinator: only STF-243 (format 1, TALLYING ... N(I)) is a sound defect of late subscripts. Format 3 (STF-242, STF-244) stays as it is until the search of the page (once at the start, against two successive INSPECT statements) settles it.
