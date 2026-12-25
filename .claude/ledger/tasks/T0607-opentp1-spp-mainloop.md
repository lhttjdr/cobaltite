---
id: T0607
title: "OpenTP1: SPP service programs and MAINLOOP"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0607-opentp1-spp
branch: t0607-opentp1-spp
depends: T0589
claims: crates/cobaltite-description/src/opentp1.rs, cobaltite-interp/src/opentp1.rs and its frame hook, cobaltite-rules/unspecified/opentp1.toml (UTP006 on), cli tests/opentp1.rs, docs using/input/README.md#opentp1
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time

## Log

- 2026-12-26 pm: created from T0589's split.

## Result

## Notes for others
- 2026-12-26 01:29 pm: user put OpenTP1 first; dispatch as soon as T0589 passes review (branch from the T0589 tip; same file opentp1.rs: at most two pieces in parallel).
- 2026-12-26 02:07 pm: from T0589's review: a CALL in a transaction that is already rollback-only gives 00000 in run; PCBL0114 says nothing about it. State it as our reading in docs/using/input/README.md (en/zh/ja) while working on this.
- 2026-12-26 02:08 pm: 3000-3-D52-E0 (Jan 2026) is newer than D52-D0 in reference/; if this task cites the system definition, fetch E0 first (T0618 Open: defaults left out in DEFI0133, name characters in DEFI0138).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0607-opentp1-spp); estimate now 1.5 h.
