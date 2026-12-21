---
id: T0060
title: "CICS: function shipping to described systems (SYSID listed)"
owner: runtime-engineer
state: running
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
started: 2026-12-22 01:27
finished:
worktree: ../koopa-rs-t0060-cics-function-shipping
branch: t0060-cics-function-shipping
depends: [T0059]
claims: [CICS runtime in crates/cobaltite-interp + cobaltite-description (SYSID, remote systems), docs/{,zh/,ja/}cics.md, compatibility.md CICS rows]
  - crates/cobaltite-interp/src/cics.rs
  - crates/cobaltite-interp/src/cics/**
  - crates/cobaltite-interp/tests/cics.rs
  - crates/cobaltite-description/src/cics*
  - docs/{,zh/,ja/}cics.md
evidence:
  - docs/cics.md#five-options-of-enterprise-developer (T0054, eb4fd618b)
commits: []
updated: 2026-12-22 01:27
---

## Brief

Implementation part of T0044 (split). T0054 Notes item 1b: a listed system with its own files/TS/TD and an out-of-service flag, same conditions as local (ISC guide SC34-7415-00); START SYSID only written out. LINK SYSID as a DPL server is a further M: ask the PM before including it.

## Time
- 2026-12-22 01:27 → (open) runtime-engineer

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054)

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main
- 2026-12-22 01:27 runtime-engineer: started; reading T0054 notes and docs/cics.md

## Result

## Notes for others
