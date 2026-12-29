---
id: T1008
title: Java - the test lock_mode_and_sharing_…_ufi025 failed once under load
short: Java 锁测试偶发失败
state: dropped
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-java tests of locks]
progress: 0
batch: 298
---

## Brief

Failed once on a machine at load over 200, then passed 4 times (T0884). Find whether the test waits by time or the runtime has a race; a real race is corrected, a wait by time replaced.

## Log

- 2026-12-29 pm: closed: 40 of 40 ok at load 87, one failure ever, cause not found. Opened again when it fails with its message.

- 2026-12-29 pm: moved up, now: every agent and every full test pays for a test that fails at times.

## Time

## Result

Cause not found; the test and the Java lock code were not changed. No message of the failure was found in ~/.cobaltite; the next failure needs its text kept. Ruled out:

- Reproducing it: 40 runs of 11 tests, this one among them, 10 processes at once on 8 processors, load 79 to 87: 40 times ok. The recorded load was over 200.
- Waits by time: none in the test; the limit of a Java run is 600 seconds.
- Java, by reading: its locks are `fcntl` locks of the process, which a started process does not inherit; one JVM for each check, one folder for each process.
- The interpreter side: `RunLock` is given back by a call since 82d520c9d, which is in the tree 6b97c66f2 of T0884. Whether the failure came before that tree is not known.
- `RunRecords` had a gap of this kind, corrected with T1094 (986f272ba); by reading, no program of this test reaches it, so it is not claimed as the cause.

## Notes for others
