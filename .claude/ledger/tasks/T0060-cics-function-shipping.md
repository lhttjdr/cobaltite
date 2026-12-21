---
id: T0060
title: "CICS: function shipping to described systems (SYSID listed)"
owner: runtime-engineer
state: planned
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0059]
claims:
  - crates/cobaltite-interp/src/cics.rs
  - crates/cobaltite-interp/src/cics/**
  - crates/cobaltite-interp/tests/cics.rs
  - crates/cobaltite-description/src/cics*
  - docs/{,zh/,ja/}cics.md
evidence:
  - docs/cics.md#five-options-of-enterprise-developer (T0054, eb4fd618b)
commits: []
updated: 2026-12-21 23:08
---

## Brief

Implementation part of T0044 (split). T0054 Notes item 1b: a listed system with its own files/TS/TD and an out-of-service flag, same conditions as local (ISC guide SC34-7415-00); START SYSID only written out. LINK SYSID as a DPL server is a further M: ask the PM before including it.

## Time

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054)

## Result

## Notes for others
