---
id: T0862
title: OpenTP1 - event MHPs of MCF (ERREVT3 and others) are not modelled
state: running
worktree: ../koopa-rs-t0862-mcf-event-mhp
branch: t0862-mcf-event-mhp
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 0
progress: 70
depends: [T0608]
claims: [cobaltite-description opentp1/mcf.rs]
---

## Brief

A run cannot define an MHP for an MCF event (ERREVT3), so a continuation query response always ends at a rollback as if none were defined (3000-3-D51-A0 3.6.6, 3.7.1; 3000-3-D70-60 2.3.5 (6)). Research first which events change the result of a program, then model them or refuse a description which names one.

## Time
- 2026-12-29 00:01 → (open) runtime-engineer

## Log

- 2026-12-28 23:04 pm: created from the report on batch 290 (T0608).

- 2026-12-29 00:03 runtime-engineer: read 3.6.6, 3.7.1, 3.10 of 3000-3-D51-A0, 2.3.5 and 5.2 of 3000-3-D70-60, mcfaalcap in 3000-3-D52-E0. A run can cause ERREVT2/ERREVT3; ERREVT1 (unknown application) is refused already. An MHP for an event gets the connection name, service group and branch ID, which the description lacks: refuse the 15 event names in mcf-applications. Code, test, docs en/zh/ja written; tests running.

## Result
