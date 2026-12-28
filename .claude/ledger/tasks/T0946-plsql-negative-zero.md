---
id: T0946
title: PL/SQL interpreter - Oracle has no negative zero in BINARY_DOUBLE arithmetic
short: PL/SQL 负零
actual_min: 8
commits: [c942570ee, 87dbb466e]
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 04:14
state: ready-to-merge
priority: medium
size: S
estimate_h: 0.5
owner: procobol-engineer
depends: [T0938]
claims: []
progress: 100
---

## Brief

In Oracle `1 / z` is Inf when z is -0; our plain arithmetic of binary numbers probably gives -Inf (by reading the code in T0938, not run). Measure on Oracle Database Free, correct, test, evidence in docs/evidence/plsql.md.

## Time

- 2026-12-29 03:52 → 2026-12-29 04:05 runtime-engineer (5 min of the 13, shared by T0938, T0932, T0946)

- 2026-12-29 04:08 → 2026-12-29 04:14 runtime-engineer (3 min of the 6, shared by T0938 and T0946)

## Log

- 2026-12-29 04:05 runtime-engineer: c942570ee committed, precheck ok

- 2026-12-29 04:14 runtime-engineer: 87dbb466e committed, precheck ok

## Result

Review 2, all points done in 87dbb466e (on top of 07b04f8d0):
1. Measured: a constant counts as computed by Oracle's compiler only if its own value is (PBN-012); the reviewer's example was wrong here and is right now.
2. Cases for NVL, COALESCE, CAST and NULLIF of a -0 (PBN-009).
3. PBN-011 is tested: TRUNC, NVL and TO_BINARY_DOUBLE of literals are computed; NANVL, GREATEST, LEAST, COALESCE, NULLIF, CAST and CASE, and the default of a parameter, are not. The same at PLSQL_OPTIMIZE_LEVEL 2 and 0.
4. Guides (en, zh, ja): not from the C library, measured on Linux x86-64.
Tests: plsql all, design_cases, cases_of_plsql_by_oracle on Oracle; precheck of 87dbb466e against 07b04f8d0 ok.

Done in c942570ee, in the branch of T0938. The brief's assumption holds only in part: Oracle has a -0, from +, -, *, CEIL, ROUND and TO_BINARY_FLOAT, and none from /, MOD, unary minus, texts and the elementary functions. Rules and the measured forms: docs/evidence/plsql.md, "The sign of a zero"; cases PBN-004 to 010, run by the interpreter and by Oracle.

## Notes for others
- 2026-12-29 03:52 pm: done with T0938 if its author reports it; else stays.
