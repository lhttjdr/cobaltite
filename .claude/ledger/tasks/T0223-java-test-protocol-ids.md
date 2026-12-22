---
id: T0223
title: Java test helpers (cobaltite-java tests/common/mod.rs, tests/sql.rs) - same id-less JVM line protocol as the NIST driver had
owner: java-engineer
priority: 3
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0133]
claims: [crates/cobaltite-java/tests/common/mod.rs, crates/cobaltite-java/tests/sql.rs (protocol only)]
evidence: [tasks/T0133-nist-java-gc-javac-flake.md Result and Notes for others]
commits: []
updated: 2026-12-22
---

## Brief

T0133 found that the NIST Java driver's long-lived JVMs used a line protocol without request ids on a stdout that HotSpot also writes to; one stray line desynchronised every later answer. The cobaltite-java test helpers use the same protocol. Apply T0133's fix (numbered requests, VM output to stderr, ERR answers, replace a broken JVM, no retries) once T0133 is merged.

## Time

## Log

- 2026-12-22 pm: created from T0133 Notes for others.

## Result

## Notes for others
