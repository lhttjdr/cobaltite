---
id: T1113
title: MF: EXIT PROGRAM RETURNING E(1 2) does not parse
short: EXIT PROGRAM RETURNING 表元素无法解析
state: merged
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree: ../koopa-rs-t1033-setter
branch:
depends: [T1033]
claims: []
progress: 100
batch: 296
---

## Brief

Found by T1033, with and without ::. Read the page of EXIT PROGRAM RETURNING / GIVING first (which operand it allows, by version).

## Log
- 11:59 HRLHLHPDF907 (ED 11.0 ja), format 4: EXIT PROGRAM [{GIVING | RETURNING} {identifier-1 | ADDRESS OF identifier-2 | integer-1}], so an identifier with subscripts is valid at every version drawn (2.1 to 12.0). Already corrected in batch 294 by 15f75671a (T0858): returningPhrase tries identifier before integer. T1033 had measured it with the binary of main, which does not have that commit.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:58 → 11:59 runtime-engineer (code only)

## Result
No code to change. Added on the T1033 tree: TABLE-572 (two subscripts, and `::`, with RETURNING and GIVING; run, compiled, Java). It runs with `table_cases` in the run list of T1033. Not compiled.
Affected: none by this task.

## Notes for others
