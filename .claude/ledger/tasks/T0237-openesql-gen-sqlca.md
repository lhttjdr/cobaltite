---
id: T0237
title: "OpenESQL GEN-SQLCA: a generated SQLCA in the data division"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0237-gen-sqlca
branch: t0237-gen-sqlca
depends: [T0234]
claims: [crates/cobaltite-semantics/src/resolve.rs (SQLCA names), cobaltite-ir SQL area, cobaltite-java SQL]
evidence: [tasks/T0234-openesql-remaining-options.md Notes; page GUID-F3AFCCF2 vs error COBES0003 to be read closely first]
commits: []
updated: 2026-12-23 11:31
---

## Brief

Split from T0234. Implement GEN-SQLCA (OpenESQL generates the SQLCA when the program declares none) or refuse it with the page. Read GUID-F3AFCCF2 and COBES0003 first: they appear to conflict; record the reading in evidence.md. Semantics name resolution (resolve.rs), IR and Java (cross-check). Tests naming the pages; docs en/zh/ja; compatibility. Start after T0159 and T0234 are merged.

## Time
- 2026-12-23 11:29 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0234 Needs (author estimate 2-3 h; raw 2.5 x 0.8).

- 2026-12-23 11:31 procobol-engineer: started in worktree koopa-rs-t0237-gen-sqlca; reading GUID-F3AFCCF2, HRDBRHSQLE01, HRDBRHESQL15.

## Result

## Notes for others
- 2026-12-23 pm: unblocked (T0234 merged) but held: OpenESQL is not the user's priority (Pro*COBOL is); re-rank later.
- 2026-12-23 11:28 pm: dispatched from main 281986121 (CobolSql.java shared with T0314 fetch and T0315 ORACA: stay in own region).
