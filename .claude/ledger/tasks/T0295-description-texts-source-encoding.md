---
id: T0295
title: "Rest of the description texts in the source encoding (accept, parm, calls, environment, WEB EXTRACT)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0295-description-texts
branch: t0295-description-texts
depends: T0286
claims: crates/cobaltite-description (given.rs, documents.rs, tasks.rs, calls), crates/cobaltite-interp (described.rs), crates/cobaltite-native (described.rs)
evidence: see T0286 Result
commits:
updated: 2026-12-23
---

## Brief

Follow-up from T0286 Open (tasks/T0286-cics-texts-java-raw.md, Result). For a source that is not UTF-8, these description texts still go into items as UTF-8: accept lines, parm, parameters, calls sets/returns, environment, the interpreter's CICS LINK `sets` (same path as CALL), and WEB EXTRACT texts. Write them in the source encoding, the way T0286 did for the `cics` texts (`Description::with_cics_in`). Refuse characters that have no code or two codes, and name them. Native and Java must stay equal to the interpreter. Add Shift_JIS and EUC-JP tests naming the pages. Docs in en/zh/ja, plus the compatibility row.

## Time

## Log

- 2026-12-23 pm: created from T0286 Open.

## Result

## Notes for others
- 2026-12-23 07:44 pm: from the T0286 re-review: also check the manual on whether BMS NAMEL counts bytes or characters for DBCS fields (now bytes).
- 2026-12-23 08:22 pm: dispatched from main 2871605c0 (T0286 merged).
