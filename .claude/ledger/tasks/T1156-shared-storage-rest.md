---
id: T1156
title: One answer for shared storage: slices 3 to 8 of design/shared-storage.md
short: 根源：重叠判断统一（其余步骤）
state: planned
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree:
branch:
depends: [T1127, T1126]
claims: []
progress: 0
batch: 301
---

## Brief

Design passes with T1127. Slice 3 Java READ INTO of a GLOBAL record (SHS-021, 022); slice 4 check and graph with SAME AREA (SHS-026, 033; DFL-279 is changed there: it contradicts the run and HRLHLHPDF20A); slice 6 after T1126 (held.rs). SHS-036 stays unsettled (IBM p. 184).

## Log

## Time

## Result

## Notes for others

- 2026-12-30 10:48 pm: takes over the rules 2a (INSPECT of MF and IBM), 2b (SET), 2c (INSPECT of GnuCOBOL with LEADING) of design/shared-storage.md from T1127.
- 2026-12-30 pm: takes the GnuCOBOL rule of LEADING from studies/T1085.md (never missed in 5470 cases of fixed shape); SHS-096, 097 may lose their refusal.
