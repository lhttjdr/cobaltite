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
progress: 0
depends: [T0608]
claims: [cobaltite-description opentp1/mcf.rs]
---

## Brief

A run cannot define an MHP for an MCF event (ERREVT3), so a continuation query response always ends at a rollback as if none were defined (3000-3-D51-A0 3.6.6, 3.7.1; 3000-3-D70-60 2.3.5 (6)). Research first which events change the result of a program, then model them or refuse a description which names one.

## Time

## Log

- 2026-12-28 23:04 pm: created from the report on batch 290 (T0608).

## Result
