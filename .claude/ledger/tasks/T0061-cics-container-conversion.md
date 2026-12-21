---
id: T0061
title: "CICS: container data conversion, the parts that need no tables"
owner: runtime-engineer
state: planned
priority: high
size: S
estimate_h: 1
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
updated: 2026-12-22 00:08
---

## Brief

Implementation part of T0044 (split). T0054 Notes item 5: CONVERTST(NOCONVERT) with CCSID; FROMCODEPAGE/INTOCODEPAGE as IANA names to CCSID (dfht8kn pages); 1200/1201/1202 transforms. Table conversions stay refused (dfhp3_dcprep). User decision 2026-12-22 00:08: the CCSID of the region is configured in the description (a setting such as `cics.local-ccsid`); when it is not set, any conversion that needs it is refused with a message naming the setting. Document it in cics.md en/zh/ja.

## Time

## Log

- 2026-12-21 23:08 pm: created from T0044 (split after T0054)

- 2026-12-22 00:08 pm: unblocked by the user's decision (region CCSID from the description); depends on T0059 (same files)

## Result

## Notes for others
