---
id: T1171
title: check of a folder is red for a copybook that is only a part of an entry
short: check：只有半条描述的 COPY 文件报错
state: running
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: ../koopa-rs-t1171-copybook-alone
branch: t1171-copybook-alone
depends: []
claims: []
progress: 0
batch: 301
---

## Brief

One rule: a copybook which cannot be read alone is no fault of the project. `check` of a folder with NAMEPIC.cpy (only `PIC X(20).`) ends with 1, "Could not parse NAMEPIC.cpy", also with -I and as a project; the program with it is right (case 57 of it/B298.md). source-units.md says that nothing is told of a .cpy.

## Log
- 2026-12-30 12:26 grammar-engineer: started; the worktree of the brief was not there, made from main 2d1f92f42

## Time
- 2026-12-30 12:26 → (open) grammar-engineer

## Result

## Notes for others
