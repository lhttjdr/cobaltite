---
id: T1085
title: INSPECT: GnuCOBOL LEADING ... AFTER with another phrase counts one less; RM/COBOL 12 TRAILING missing
short: INSPECT：GC 计数差一、RM TRAILING
state: planned
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1054]
claims: [crates/cobaltite-interp]
progress: 0
batch: 298
---

## Brief

Two points of T1054's report: measure the first with cobc 3.2; the second from the RM/COBOL 12 manual.

## Log
- 2026-12-30 PM: also GC, INSPECT TALLYING with LEADING beside CHARACTERS BEFORE, no shared storage: cobc counts EE 5, run 4 (~/.cobaltite/scratch-moved/t1127/t1127r2/lead2.cbl); the limit in design/inspect.md names only LEADING with AFTER.

## Time

## Result

## Notes for others
