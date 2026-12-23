---
id: T0322
title: "Research: GEN-SQLCA with the program's own SQLCODE/SQLSTATE (STDSQL(YES) semantics)"
owner: manual-researcher
priority: medium
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0322-stdsql-research
branch: t0322-stdsql-research
depends: []
claims: [docs/evidence.md, docs/zh/evidence.md, docs/ja/evidence.md, docs/input.md, docs/zh/input.md, docs/ja/input.md, reference/ (new IBM Db2 pages, README row, SHA256SUMS)]
evidence: [GUID-F3AFCCF2, BKDBDBESQLS015, COBES0003, HRDBRHESQL15]
updated: 2026-12-23
---

## Brief

T0237 implemented OpenESQL GEN-SQLCA but refuses it when the program declares its own SQLCODE or SQLSTATE. Review found the search before that refusal incomplete (evidence.md section openesql-gen-sqlca).

- GUID-F3AFCCF2 says the behaviour is "equivalent to STDSQL(YES) on mainframe DB2 z/OS". Find IBM Db2 for z/OS precompiler option STDSQL(YES) (Db2 12/13 docs on ibm.com), download the pages to `reference/` with README row and SHA256SUMS line.
- BKDBDBESQLS015 (MF) already describes copying values into the program's own items of the same name.
- Answer: with GEN-SQLCA and a program-declared 01 SQLCODE / 01 SQLSTATE, what happens (the generated SQLCA is updated, and the program's own items receive copies? when? picture/usage required?). Also: does MF say anything about other SQLCA field names declared by the program?
- Record in docs/evidence.md (en/zh/ja). Do NOT change code. Update the refusal text in input.md only if the conclusion changes it; otherwise put the conclusion in evidence.md and say in Result whether implementation is warranted.
- Worktree from branch t0237-gen-sqlca. Commit with the trailer. No downstream wording.

## Time

- 2026-12-23 11:53 → (open) manual-researcher

## Log

- 2026-12-23 pm: created from the T0237 review (point 1).

## Result

## Notes for others
- 2026-12-23 12:01 pm: note: T0237 tip is now a10170413 (adds an INCLUDE SQLCA line to evidence.md/input.md); merge it into your branch before committing to avoid a conflict.
