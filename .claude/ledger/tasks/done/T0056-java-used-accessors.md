---
id: T0056
title: "Java: generate only the accessors that are used"
owner: java-engineer
state: dropped
priority: low
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-java/**
evidence: []
commits: []
updated: 2026-12-30 04:24
---

## Brief

Every numeric field gets four methods (value, set, text, set text) and each has the same Javadoc, whether used or not; Ord001.java has about 350 lines of nested classes. Generate an accessor only where a statement of the translated programs uses it (the classes are written after the methods, so the uses are known: see stored.rs). Done: a test that an unused setter/text accessor is absent; NIST in Java unchanged.

Sample: tools/ai-loop/sample, on EC2 `cobaltite java --dialect MF --preprocess -I copy --sql oracle src/batch/*.cbl src/common/*.cbl src/sql/*.cbl -o /tmp/j` (2026-12-21: Ord001.java 645 lines for 101 lines of COBOL). Low priority (user, 2026-12-21: not urgent). NIST in Java must stay equal (GC 383, IBM 380, ISO1985 382 translated, same reports).

## Time

## Log

- 2026-12-21 23:00 main session: entered from the review of the Java sample (JOBOL); related T0030 (numbers in Cobol.Area)

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0055 (backlog check): tried: 105 lines of Java for a program of 14 lines, setters which nothing uses (setT, setTText)
