---
id: T0946
title: PL/SQL interpreter - Oracle has no negative zero in BINARY_DOUBLE arithmetic
short: PL/SQL 负零
actual_min: 5
commits: [c942570ee]
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 04:08
state: running
priority: medium
size: S
estimate_h: 0.5
owner: procobol-engineer
depends: [T0938]
claims: []
progress: 95
---

## Brief

In Oracle `1 / z` is Inf when z is -0; our plain arithmetic of binary numbers probably gives -Inf (by reading the code in T0938, not run). Measure on Oracle Database Free, correct, test, evidence in docs/evidence/plsql.md.

## Time

- 2026-12-29 03:52 → 2026-12-29 04:05 runtime-engineer (5 min of the 13, shared by T0938, T0932, T0946)

- 2026-12-29 04:08 → (open) runtime-engineer

## Log

- 2026-12-29 04:05 runtime-engineer: c942570ee committed, precheck ok

## Result

Done in c942570ee, in the branch of T0938. The brief's assumption holds only in part: Oracle has a -0, from +, -, *, CEIL, ROUND and TO_BINARY_FLOAT, and none from /, MOD, unary minus, texts and the elementary functions. Rules and the measured forms: docs/evidence/plsql.md, "The sign of a zero"; cases PBN-004 to 010, run by the interpreter and by Oracle.

## Notes for others
- 2026-12-29 03:52 pm: done with T0938 if its author reports it; else stays.
