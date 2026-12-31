---
id: T0537
title: "Db2: SQLERRD(4)-(6) count as reads of (1)/(2); the Db2 SQLERRD(1) refusal does not go through the policy"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0473
claims: crates/cobaltite-ir/src/sql.rs sqlca_area (Db2 branch), description sql Db2 counts, Java equivalent
kind: code
phases: [study, design, code, unit]
---

## Brief

From T0473 (tasks/T0473-sqlerrd1.md, Result D and E): (D) on Db2, reading SQLERRD(4), (5) or (6) is treated as reading (1)/(2), so programs are refused for the wrong field; (E) the Db2 SQLERRD(1) refusal is a plain refusal, not a registered point through decide(). Fix D at the source; register E per the UB policy (ask the PM for a code) with tests at default and non-default level; Java equal. Tests name the Db2 SQLCA page IDs; docs en/zh/ja. Start after T0473 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0473 Result.

## Result

## Notes for others
