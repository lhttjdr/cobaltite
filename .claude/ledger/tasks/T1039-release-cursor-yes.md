---
id: T1039
title: Pro*COBOL: RELEASE_CURSOR=YES needs a new PREPARE before each EXECUTE, and we ignore it
short: Pro*COBOL：RELEASE_CURSOR=YES
state: running
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree:
branch:
depends: [T1024]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Page 9-4: with RELEASE_CURSOR=YES the statement is released after its execution, so that a PREPARE is needed before the next EXECUTE. We ignore the option. Search all versions and samples for what an EXECUTE without a new PREPARE gives (error number), and HOLD_CURSOR beside it; then rows, code, tests and guide.

## Log

## Time

## Result

## Notes for others
