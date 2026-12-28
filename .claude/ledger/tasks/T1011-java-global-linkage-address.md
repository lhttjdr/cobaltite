---
id: T1011
title: Java - panic and wrong value with a GLOBAL item of LINKAGE and SET ADDRESS
short: Java：GLOBAL 连接项与 SET ADDRESS 出错
state: running
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree: ../koopa-rs-t1011-java-based-storage
branch: t1011-java-based-storage
depends: [T0883]
claims: [crates/cobaltite-java/src/sharing.rs]
progress: 0
batch: 294
updated: 2026-12-29 07:28
---

## Brief

Finding 5 of the second review of T0883: glob.cbl, ptr2.cbl, ptr2s.cbl make cobaltite java panic in record_of (sharing.rs, owner has no arm for Area::OuterBased); ptr.cbl (IBM, GC): the callee does SET ADDRESS OF B TO Q with Q the address of X, Java shows other values than run. Programs: ~/.cobaltite/patches/batch294/t1011/.

## Log

- 2026-12-29 07:28 Worktree on 1a1e5556a with the uncommitted tree of T0883 (second return) staged under it; own changes are the diff against that tree (id in scratch T1011/base-tree).

## Time

- 2026-12-29 07:28 → (open) java-engineer

## Result

## Notes for others
