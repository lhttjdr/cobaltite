---
id: T0572
title: "Java and EXTFH: does JVM COBOL read extfh.cfg? Research, then do it or refuse at the place"
owner: manual-researcher
priority: medium
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0461
claims: research first; code later in crates/cobaltite-java/src/CobolFile.java (HRFLRHEXFH29 refusal)
kind: code
phases: [study, design, code, unit]
---

## Brief

Split from T0461 (tasks/T0461-java-input-programs.md, Result): the EXTFH item of docs/todo.md is open. Find in the Micro Focus manuals (Visual COBOL / Enterprise Developer JVM COBOL, Japanese editions too, amc.rocketsoftware.co.jp, browser search per .claude/rules/evidence.md) whether JVM COBOL reads extfh.cfg and which settings. Then a java-engineer either implements what the manual says (cross-check with run) or keeps a refusal at the place; the existing narrower refusal in CobolFile (HRFLRHEXFH29 test) changes either way. Record the search in docs/evidence/README.md.

## Time

## Log

- 2026-12-25 pm: created from the T0461 report.

## Result

## Notes for others
