---
id: T0591
title: "Test that reaches the Java refusal of plsql = \"interpreter\" (CobolDatabase.java:452)"
owner: java-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0578 T0579
claims: crates/cobaltite-java tests (sql), CobolDatabase.java refusal text if needed
kind: code
phases: [study, design, code, unit]
---

## Brief

User decision 2026-12-25 (T0007): Java keeps refusing `plsql = "interpreter"` for now (docs/translation/java.md, after T0578). The refusal in crates/cobaltite-java/src/CobolDatabase.java:452 has no test that reaches it (T0578 review). Add a cross-check test: a program with a PL/SQL block under `plsql = "interpreter"` translated and run with Java is refused before running, message checked; run gives the interpreter's result. Optional wording fix in java.md: in mock mode the answers stand in for the blocks rather than run them (en/zh/ja).

## Time

## Log

- 2026-12-25 pm: created from T0578's re-review.

## Result

## Notes for others
