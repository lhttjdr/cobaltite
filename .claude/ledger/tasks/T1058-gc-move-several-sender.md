---
id: T1058
title: GnuCOBOL - MOVE to several items reads a plain sender again for each
short: GC：多目标 MOVE 每次重读发送项
state: running
priority: medium
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t1058-gc-move-again
branch:
depends: [T1030]
claims: [crates/cobaltite-interp (MOVE), crates/cobaltite-native]
progress: 70
batch: 294
---

## Brief

Found by T1030 (tasks/T1030-*.md, Found 1), measured with cobc 3.2: MOVE x TO b y with b within x reads a plain sender again for each item; run and compiled do not, Java does. CALLS-603 to 605 are defect rows. Make run and compiled follow the measurement for the GC dialects only, and empty the line of differences.tsv.

## Log

- `Operand::is_read_again` in cobaltite-ir; run, compiled and Java ask it. CALLS-603 to 605 are `ok`, CALLS-615 is the remedy of the guide (measured with cobc 3.2 again), docs/using/move.md in three languages.
- On T1030 (joined/10).
- 2026-12-29 10:29 Waits: T1030 went first. Changes are uncommitted in the worktree, on an older T1030 state (a1cb1bd25). Run there: call_cases 2/2, arithmetic_cases 3/3, compile 43 of 44 (two programs of T1025, corrected in the calls tree since), cobaltite-interp and cobaltite-ir ok. cobaltite-java --test gnucobol did not compile (an import, corrected, not compiled since). Next: put it on the calls tree with T1030, run `/home/demo/.cobaltite/scratch-moved/T1058/t.sh`, write the patch, precheck.

## Time

- 2026-12-29 09:38 → 10:29 java-engineer (in the waiting times of T1030; stopped, not finished)
- 2026-12-29 10:50 → (open) java-engineer (code only, no machine)

## Result

## Notes for others
