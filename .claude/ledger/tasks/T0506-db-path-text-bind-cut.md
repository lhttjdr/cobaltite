---
id: T0506
title: "plsql=database: text bind over 8191 chars silently cut when NLS_LANG differs from the database set"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0506-text-bind-cut
branch: t0506-text-bind-cut
depends: T0455
claims: crates/cobaltite-description sql/to_database.rs text binds, Java JDBC equivalent, tests, docs
---

## Brief

Wrong data, found by the T0455 re-review (tasks/T0455-plsql-char-bytes-charsets.md, Log): with plsql = "database", a text bind whose value exceeds the client bind (8191 characters of the client set; measured table in T0455 Options.text_bind) comes back cut without an error when NLS_LANG differs from the database set. Only CHARF binds get USQ051 (to_database.rs:1315). Apply the same registered point T0455 uses for the interpreter (USQ051 extended or USQ056), refused BEFORE the block on the database path (the cut leaves no trace there); measured = Oracle's cut with a warning. Java (JDBC) the same, or refused before running. Tests at the default and measured level against Oracle Free (oracle-test.sh, task slot, JA16SJIS container); docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0455 re-review.

## Result

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
