---
id: T0942
title: Java gives other values than run: national items, COMPUTE and DIVIDE, INIT-BY-TYPE, record too short, rest of the record area
short: Java 结果不同
state: running
priority: high
size: L
estimate_h: 8
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-java/src, crates/cobaltite-java/tests, apps/cobaltite-cli/tests/three_ways/differences.tsv]
worktree: ../koopa-rs-t0942-java-values
branch: t0942-java-values
progress: 0
---

## Brief

Defects 4, 5, 6, 8 to 12, 15 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 5 is decided by the page (digits on the way), 6 by cobc (a GC dialect). 11: what is not known has to be told, as run does. The compiled side of 15 is T0884.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time
- 2026-12-29 09:15 → (open) runtime-engineer

## Log

## Result

## Notes for others
