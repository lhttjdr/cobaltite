---
id: T1024
title: Pro*COBOL: EXECUTE of a prepared INSERT, UPDATE or DELETE at another connection than its PREPARE
short: Pro*COBOL：换连接执行已准备语句
state: running
priority: high
size: S
estimate_h: 3
owner: docs-writer
worktree: ../koopa-rs-t1024-execute-other-connection
branch: t1024-execute-other-connection
depends: [T0933]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

It runs at the other connection today, without a word; no page supports it, and one web report has SQL-02122. Decision of the PM: a registered point, refused by default, at unguaranteed it runs there with a warning; the same for OPEN of a query prepared elsewhere, if T0933 does not have it. Rows with AT :host-variable changed between, DECLARE STATEMENT AT, contexts; run, compiled and Java; Affected with a tested example.

## Log

## Time
- 2026-12-29 08:08 → (open) docs-writer

## Result

## Notes for others

### Added (PM, 2026-12-29)

MODE=ANSI: page 9-10 implies that every prepared statement needs a new PREPARE after COMMIT. A prepared INSERT, UPDATE, DELETE or query still runs then, without a word. Search the guides of all versions (RELEASE_CURSOR, HOLD_CURSOR, CLOSE_ON_COMMIT, the sample programs) first; what stays open gets a point of its own, not USQ122, since such programs run in loops with COMMIT.
