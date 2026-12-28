---
id: T1028
title: Pro*COBOL: FETCH of two or more rows with a cursor used by CURRENT OF
short: Pro*COBOL：CURRENT OF 批量取数出错
state: running
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree:
branch:
depends: [T0909]
claims: [crates/cobaltite-description (to_database.rs), crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

PCR-094, by reading: only the first row of a FETCH into host tables loses its hidden ROWID, so a successful FETCH of two or more rows with CURRENT OF is broken in Rust and Java. Confirm at Oracle, correct, and test with UPDATE and DELETE ... WHERE CURRENT OF after it (which row is current: the page), partly filled last FETCH, FOR n.

## Log

## Time

## Result

## Notes for others
