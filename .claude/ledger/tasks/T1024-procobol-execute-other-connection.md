---
id: T1024
title: Pro*COBOL: EXECUTE of a prepared INSERT, UPDATE or DELETE at another connection than its PREPARE
short: Pro*COBOL：换连接执行已准备语句
state: planned
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree:
branch:
depends: [T0933]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

It runs at the other connection today, without a word; no page supports it, and one web report has SQL-02122. Decision of the PM: a registered point, refused by default, at unguaranteed it runs there with a warning; the same for OPEN of a query prepared elsewhere, if T0933 does not have it. Rows with AT :host-variable changed between, DECLARE STATEMENT AT, contexts; run, compiled and Java; Affected with a tested example.

## Log

## Time

## Result

## Notes for others
