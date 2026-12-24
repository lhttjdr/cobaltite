---
id: T0372
title: "Java: translate files with different dialects, rules or encodings together (per-class runtime settings)"
owner: java-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0372-java-mixed-files
branch: t0372-java-mixed-files
depends: T0029
claims: apps/cobaltite-cli/src/java.rs, crates/cobaltite-java runtime settings (readsLowBits, stopsWith163, ...)
---

## Brief

Split from T0029 (see tasks/T0029-java-statements.md Result and Log 07:16 for what was found). Runtime settings such as readsLowBits/stopsWith163 become per class, so files with different dialects, rules or encodings translate together; cross-check equal to the interpreter.

## Time

## Log

- 2026-12-24 pm: split from T0029.

## Result

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
