---
id: T1304
title: Join check: a script for each merge, and typed calls of native functions
short: 尽早发现合并冲突：合并检查脚本与接口公告
state: todo
priority: high
size: S
estimate_h: 4
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
---

## Brief

User 2026-12-31: problems of a delivery are found too late, in the full test. (1) tools/dev/join-check.sh <worktree>: the join check of the ledger README in one command on one machine, its list kept in one place, about 15 minutes. (2) An early warning: for each branch in work a trial merge with main in the background (git merge-tree, then cargo check of the result for branches which touch the same crates), a line per conflict or compile error to the PM. (3) Native functions called from generated LLVM: one table of name and argument types which emit.rs and cobaltite-native both use, so that a changed argument does not compile; T1134's CHAIN read a garbage index because cbl_move_to had got one more argument. (4) design/README.md and the skill task-work: a design names 'Interfaces changed'. Cases: the reds of B306.

## Log

## Time

## Result

## Notes for others
