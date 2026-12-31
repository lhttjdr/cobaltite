---
id: T0573
title: "Java: communication module programs (CM101M, DB205A refused at translation); ENTRY points and OO methods started from Java read the description first"
owner: java-engineer
priority: medium
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0461
claims: crates/cobaltite-java (communication section, Cobol.describe callers), docs/translation/java.md, docs/todo.md (--input item id)
kind: code
phases: [study, design, code, unit]
---

## Brief

From the T0461 review (tasks/T0461-java-input-programs.md, reviewer line 21:05). (1) Java refuses programs with a communication module at translation (NIST CM101M, DB205A) while run executes them with --input: port it, kept equal by cross-check, or keep the refusal with the reason; the docs/todo.md --input item (line ~477) names T0461 and must name this task. (2) An ENTRY point or OO method started directly from Java code does not pass through run(), so it skips Cobol.describe(): call it there too, with a test that a refused key comes before any output. Docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from the T0461 re-review.

## Result

## Notes for others
