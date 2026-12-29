---
id: T1120
title: Endless recursion of a program or function with LOCAL-STORAGE aborts with a core dump instead of a message
short: 无限递归时崩溃而不是报错
state: planned
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1120-recursion-limit
branch: t1120-recursion-limit
depends: []
claims: []
progress: 0
batch: 295
---

## Brief

Seen in the built binary of t0870-audit-hostvars (2026-12-29), to be checked on main. run, compiled and Java: a limit with a message which names the program. The page on the stack limit first (runtime switch, 114/153?). Also MUF-157: a LOCAL-STORAGE item without VALUE shows blanks without a word.

## Log

- 2026-12-29 12:22 stopped by the coordinator before anything was read.

## Time

- 2026-12-29 12:19 → 2026-12-29 12:22 runtime-engineer (reading only)

## Result

## Notes for others
