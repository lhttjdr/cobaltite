---
id: T0688
title: Rules as data - design and inventory
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 0
started: 2026-12-26 17:15
progress: 0
depends: []
---

## Brief

Inventory and design, no code. crates/cobaltite-rules/src/options.rs has about 8000 lines and about 70 constants of data (MF_DIALECTS, MF_DIALECT_CHANGES, MF_LEVELS, the *_CAME_WITH_* and *_GONE_WITH_* values, ACU_SETS, RM_SETS, MF_PAGE_DEFAULTS), while the other rules are TOML files; and about 40 places outside cobaltite-rules ask which dialect it is. Decide the data format, what stays code, the steps and their order.

Raised by the user on 2026-12-26: flaws of the design are fixed early, before more is built on them. No behaviour changes: every message, value and refusal stays the same, proved by the existing tests and by a comparison of the tables before and after.

The user, 2026-12-26: the rule files are designed as flexibly as possible for dialect, version, minor version, update, patch and so on.

## Time

- 2026-12-26 17:15 → (open) runtime-engineer

## Log

- 2026-12-26 17:15 pm: created on the user's request.
- 2026-12-26 17:15 runtime-engineer: started; reads branch batch281 (100506891).

## Result
