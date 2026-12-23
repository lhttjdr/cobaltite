---
id: T0312
title: "Java: EXTERNAL record declared longer -> refusal not ExceptionInInitializerError; tests for the untested T0306 message sites"
owner: java-engineer
priority: high
size: S
estimate_h: 1.2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0312-java-external-longer
branch: t0312-java-external-longer
depends: T0306
claims: Java runtime EXTERNAL handling (Cobol.java), crates/cobaltite-java/src/stored.rs if needed, java tests
evidence: T0306 Result/Open
updated: 2026-12-23
---

## Brief

The interpreter refuses an EXTERNAL record that a later program declares longer, with a message. Java throws ExceptionInInitializerError from static init instead. Give the same refusal message at the same point (nothing executed), with a test compared against the interpreter, including a Japanese data-name.

## Time

- 2026-12-23 10:05 → (open) java-engineer

## Log

- 2026-12-23 pm: created from T0306 Open.
- 2026-12-23 10:05 java-engineer: started in worktree.

## Result

## Notes for others
- 2026-12-23 10:05 pm: scope added from T0306 review: program tests (Shift_JIS, compared with interpreter) for the untested sites: unknown/undefined checks (used/readTo/checking), strings before/split/count/tally/known, files.rs:569 shortRead (MF, Japanese file name), areas.rs:572 external, argumentAt, addressIn, free, pointerBytes/fitted, functions.rs:109 TRIM, calls.rs:526/879/1026, unit.rs. Raised to high (Japanese names).
- 2026-12-23 10:05 pm: dispatched from t0306-java-names-rest 8ff1a554f (review passed). Tests in a new file to avoid conflicts with T0311.
