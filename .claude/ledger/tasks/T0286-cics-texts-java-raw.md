---
id: T0286
title: "Encoding direction: CICS texts put into program items (ASSIGN PROGRAM, description cics.input, commarea) in the source encoding; Java RAW/ROWID strict"
owner: runtime-engineer
priority: high (Japanese)
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0286-cics-texts
branch: t0286-cics-texts
depends: [T0262]
claims: [description cics texts into items, interp/native cics put paths, cobaltite-java CobolSql RAW/ROWID]
evidence: [tasks/T0262-description-names-and-raw.md Result (Open)]
started: 2026-12-23 06:48
updated: 2026-12-23 06:48
---

## Brief

From T0262 Open: (1) texts CICS puts into program items (ASSIGN PROGRAM etc.) and texts from the description (cics.input, commarea) are written as UTF-8 bytes whatever the program's encoding: write them in the source encoding, refuse characters it lacks; interp and native equal. (2) Java reads RAW and ROWID lossily (CobolSql.java:6313): make it equal to the Rust side from T0262, then move the new SQL test into the shared sql/cases.rs so Java runs it too. Shift_JIS tests naming pages; docs en/zh/ja.

## Time
- 2026-12-23 06:48 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0262 Open.
- 2026-12-23 06:48 runtime-engineer: started; reading T0262 code (cics exec, description, CobolSql).
- 2026-12-23 06:52 runtime-engineer: findings: description cics texts are UTF-8 bytes at parse (characters()), file keys/record lengths checked in those bytes; plan: re-parse `cics` in the program's encoding at prepare_cics (Description keeps its text), give_in(encoding) for item values, exec texts (ASSIGN, RETRIEVE, EIB) encoded strictly, EIB names keep their bytes. General description texts (accept, parm, parameters, calls) stay UTF-8: out of scope, Open. Size: M not S, remaining ~3 h.

## Result

## Notes for others
- 2026-12-23 06:48 pm: dispatched from t0262-description-names bf1938246.
