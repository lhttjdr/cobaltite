---
id: T0229
title: OpenESQL narrower refusals and GEN-SQLCA; CICS NOLENGTH/CICSECM per command
owner: procobol-engineer
priority: 2
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
started: 2026-12-22 23:07
state: running
worktree: ../koopa-rs-t0229-openesql-cics-options
branch: t0229-openesql-cics-options
depends: [T0206]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL, CICS entries), docs/evidence.md records from T0200 Notes]
evidence: [tasks/done/T0200-*.md Result and Notes for others]
commits: []
updated: 2026-12-22 23:07
---

## Brief

Split from T0206. OpenESQL (MF) options refused more narrowly than now, GEN-SQLCA; CICS NOLENGTH and CICSECM per command; the evidence.md records listed in T0200's Notes. Each with tests naming pages, docs en/zh/ja, compatibility tables.

## Time
- 2026-12-22 23:07 → (open) procobol-engineer

## Log

- 2026-12-22 pm: split from T0206.
- 2026-12-22 23:07 procobol-engineer: started; read T0200 Result (#29, #34, #35, #40, #47/#49/#59, #51) and Notes. Scope = 7 items; plan: first group = CICS (NOLENGTH, CICSECM FUNCTION/OPTION) + GEN-SQLCA + evidence.md; OpenESQL BEHAVIOR/AUTOCOMMIT family as far as time allows.

## Result

## Notes for others
- 2026-12-22 23:07 pm: dispatched (box down). Shares options.rs with the other task only by separate entries.
