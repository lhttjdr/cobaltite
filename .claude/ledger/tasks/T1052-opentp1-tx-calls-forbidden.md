---
id: T1052
title: OpenTP1: TX calls that table 4-2 forbids return TX-OK in an MHP, a service and a main program
short: OpenTP1：不允许的 TX 调用返回成功
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1052-opentp1-tx-forbidden
branch: t1052-opentp1-tx-forbidden
depends: []
claims: [crates/cobaltite-description/src/opentp1, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Defects 2 and 3 of the audit T0901: TXROLLBACK and TXCOMMIT in an MHP end its transaction, TXINFORM in a service, TXOPEN and TXCOMMIT in a main program run; table 4-2 (PCBL0163) forbids them: give the status of the page. A new branch whose client can only roll back gets TX-ACTIVE: a registered point, after a search. OpenTP1 support is not narrowed beyond the page.

## Log

## Time

- 2026-12-29 09:42 → (open) runtime-engineer

## Result

## Notes for others
