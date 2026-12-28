---
id: T0977
title: Graph and check: the pointer before :: (P1::F1) counts as read
short: 数据流：P1::F1 的指针没算作读取
state: review
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0959-handler-paths
branch: t0959-handler-paths
depends: [T0959]
claims: [crates/cobaltite-semantics/src/uses.rs]
progress: 95
commits: [1449e1964]
updated: 2026-12-29
batch: 294
---

## Brief

visit in crates/cobaltite-semantics/src/uses.rs skips qualifiers, so the pointer before :: is never counted as read, in any statement; check uses it too (never used, never given a value). Then take the line of giving-dereferenced-mf out of apps/cobaltite-cli/tests/flow/known.tsv.

## Log

- 2026-12-29 06:44 runtime-engineer: 1449e1964; tested at the tip of the branch, precheck ok

## Time

- in the line of T0959 from 06:14

## Result

The pointer is read in each form (`::`, AT, DATA, AS), also where its storage is written; N in DATA(1:N) is read, the TYPEDEF of AS is no longer written. DFL-427 to 430; line `dereferences` out of known.tsv. check does not judge pointers, so its findings do not change by it.

## Notes for others
