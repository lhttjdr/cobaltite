---
id: T0055
title: "Java: CALL passes objects, not copied text"
owner: java-engineer
state: todo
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
updated: 2026-12-21 23:00
kind: code
phases: [study, design, code, unit]
---

## Brief

Each CALL now copies every parameter as text into the called program and back (4–8 lines per CALL, e.g. `ord008.ordHeaderArea.set(Cobol.strip(ordHeader.text())); … ord008.run(); ordHeader.set(ord008.ordHeaderArea.text());`). Where the caller's item and the callee's LINKAGE item have the same layout, pass the object itself (`ord008.run(ordHeader, ordLines, lkResult)`), sharing storage as BY REFERENCE does; keep copying only where layouts differ or BY CONTENT asks for a copy. Done: one line per such CALL; programs.rs/files_and_calls.rs pin it.

Sample: tools/ai-loop/sample, on EC2 `cobaltite java --dialect MF --preprocess -I copy --sql oracle src/batch/*.cbl src/common/*.cbl src/sql/*.cbl -o /tmp/j` (2026-12-21: Ord001.java 645 lines for 101 lines of COBOL). Low priority (user, 2026-12-21: not urgent). NIST in Java must stay equal (GC 383, IBM 380, ISO1985 382 translated, same reports).

## Time

## Log

- 2026-12-21 23:00 main session: entered from the review of the Java sample (JOBOL); related T0030 (numbers in Cobol.Area)

## Result

## Notes for others
- 2026-12-30 04:24 pm: takes over T0056 (tasks/done/T0056-java-used-accessors.md): Same files and same sample as T0055.
- 2026-12-30 04:24 pm: takes over T0057 (tasks/done/T0057-java-constants-and-spaces.md): Same files and same sample as T0055.
