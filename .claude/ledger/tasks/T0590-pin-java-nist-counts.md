---
id: T0590
title: "Pin the Java NIST counts quoted in the compatibility README by a test"
owner: java-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0578
claims: apps/cobaltite-cli/tests/nist.rs (Java counts), docs/dialects/compatibility/README.md (that line)
kind: code
phases: [study, design, code, unit]
---

## Brief

T0578 moved the Java NIST counts (383/380/382 of 403/392/403) from todo into docs/dialects/compatibility/README.md:845-847 (en/zh/ja), dated as a measurement. No test pins them (nist.rs only checks that the reports agree). Make the Java NIST run assert the per-dialect counts (or a floor), so the README line is pinned; update the line to the counts the merge test now reports (batch 273: NIST Java 384/387/386).

## Time

## Log

- 2026-12-25 pm: created from T0578's review (tasks/T0578-retire-todo-md.md, 23:39).

## Result

## Notes for others
