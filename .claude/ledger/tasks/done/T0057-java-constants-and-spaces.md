---
id: T0057
title: "Java: keep constant names; readable initial values of spaces"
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

(1) `IF LK-REASON NOT = ERR-NONE` became `!lkReason.equals("0000")`: constants from copybooks (level 78, or VALUE items never changed) lose their names. Keep them as `static final` fields named after the COBOL item. (2) Binary items whose starting bytes are spaces get numbers such as `lkSqlcode = 538976288` and `lkTotalQty = 8224` (0x20202020, 0x2020): write them so a reader sees why, e.g. a named constant or a comment "spaces, as the item has no VALUE". Done: tests pin both forms.

Sample: tools/ai-loop/sample, on EC2 `cobaltite java --dialect MF --preprocess -I copy --sql oracle src/batch/*.cbl src/common/*.cbl src/sql/*.cbl -o /tmp/j` (2026-12-21: Ord001.java 645 lines for 101 lines of COBOL). Low priority (user, 2026-12-21: not urgent). NIST in Java must stay equal (GC 383, IBM 380, ISO1985 382 translated, same reports).

## Time

## Log

- 2026-12-21 23:00 main session: entered from the review of the Java sample (JOBOL); related T0030 (numbers in Cobol.Area)

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0055 (backlog check): tried: level 78 ERR-NONE becomes equals("0000")
