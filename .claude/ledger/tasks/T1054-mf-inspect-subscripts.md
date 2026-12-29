---
id: T1054
title: INSPECT - subscripts once and before, TRAILING, functions
short: INSPECT 下标求值与 TRAILING
state: running
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: ../koopa-rs-t1046-b295
branch:
depends: [T0892, T1046]
claims: [crates/cobaltite-interp (INSPECT), crates/cobaltite-ir, crates/cobaltite-java (INSPECT)]
progress: 70
batch: 295
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). INSPECT evaluates subscripts late, so TALLYING I ... REPLACING of T(I) and TALLYING I ... N(I) change or count in the wrong element (STF-242..244, silent wrong result). INSPECT TRAILING and INSPECT TALLYING of a function are refused though valid. Same rule and same place as T1046. Run, compiled and Java alike.

## Log

- 2026-12-29 10:33 runtime-engineer: code, tests, docs (en, zh, ja), design/inspect.md with INS-001 to 013 and evidence written. Compiles without warnings on the machine; no test run. Unstaged in ../koopa-rs-t1046-string-subscripts, patch ~/.cobaltite/patches/batch295/t1054-on-t1046.patch.
  - Format 3 (STF-242, STF-244) unchanged. Settled for ISO 1985 by X3.23-1985, VI-99, rule 15: once, before the format 1 statement.
- 2026-12-29 10:50 runtime-engineer: review 1 corrected, not compiled: the refusal of GC asks `shares`, with a LINKAGE row and one by ADDRESS OF (SSC-024, 026); INS-008, 009, 010, 013 are `refused`. Patch 2 made anew.

## Time

- 2026-12-29 09:10 → 2026-12-29 10:33 runtime-engineer (between T0963 and T0983)

## Result

## Notes for others

- 2026-12-29 09:06 runtime-engineer: from the coordinator: only STF-243 (format 1, TALLYING ... N(I)) is a sound defect of late subscripts. Format 3 (STF-242, STF-244) stays as it is until the search of the page (once at the start, against two successive INSPECT statements) settles it.
