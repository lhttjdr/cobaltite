---
id: T0296
title: "Java: SQLROWIDGET with the default runtime context"
owner: java-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0296-java-rowidget
branch: t0296-java-rowidget
depends: T0023
claims: crates/cobaltite-java/src/CobolSql.java (sqllib), crates/cobaltite-java/src (calls)
evidence: Pro*COBOL Programmer's Guide 10.2 4-27; 26ai 4.8.1 (see T0023 Result)
commits:
updated: 2026-12-23
kind: code
phases: [study, design, code, unit]
---

## Brief

Follow-up from T0023 (tasks/T0023-calls-null-argument.md, Open). In Java, SQLROWIDGET with the default context (a null address passed as NULL or OMITTED, or 0 BY VALUE) is refused at translation. `CobolSql.sqllib` needs to know how each argument is passed. Make it work like the interpreter, remove it from NOT_YET and REFUSED_IN_JAVA, and keep the cross-check byte equal. Update java.md in en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0023 Open.

## Result

## Notes for others
