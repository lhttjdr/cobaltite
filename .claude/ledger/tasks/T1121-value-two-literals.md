---
id: T1121
title: VALUE with two literals is read as the BS2000 form in other dialects and the item gets no value
short: VALUE 1 1 被静默丢掉初值
state: blocked
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1046-joined
branch: t1046-joined
depends: [T1090]
claims: []
progress: 90
batch: 296
---

## Brief

01 N PIC S9 VALUE 1 1. is read as the BS2000 VALUE in MF, GC, IBM and ISO 1985; N gets no value without a word (only --strict names it). Other dialects refuse it with a message naming the page; BS2000 keeps it. Found by T1090 (its Notes).

## Log

- 2026-12-29 12:55 Refused in every dialect with the page of its format (CTL-212 to 217); guide docs/using/value.md. BS2000: the directive is refused already, so nothing is lost there either. Note: `VALUE 1 VALUE 2`, two clauses, still runs with the first; cobc refuses it.

## Time
- 2026-12-29 12:35 → 14:23 runtime-engineer (joined tree, with T1046, T1054, T1084, T1086, T1090, T1121)

## Result

2026-12-29 14:23 VALUE with several literals for a data item is refused in every dialect. CTL-212 to 217. Not done: `VALUE 1 VALUE 2` (two clauses) runs with the first.

Tree koopa-rs-t1046-joined, all staged, NOT committed: after the last run three points were corrected by reading only (ISO1985.toml has no TRAILING, CTL-211 a program of its own, hashes.tsv to be regenerated for ISO). Copy: ~/.cobaltite/patches/batch296/strings-tree.patch on f8c6d4dc7.
Still to run: ~/.cobaltite/scratch-moved/t1086/run4.sh (check, options dump written anew, rules, ir, runtime, interp, native, llvm, java, 8 test files of cli), then commit, then precheck.sh. Golden full was green in run 2; the grammar did not change after it.

## Notes for others
