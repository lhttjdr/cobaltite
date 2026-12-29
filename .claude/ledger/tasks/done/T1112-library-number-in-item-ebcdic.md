---
id: T1112
title: MF: CALL of a routine number held in an item under CHARSET"EBCDIC" is read as a letter
short: EBCDIC 下按编号调用库例程取错
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1112-number-in-item
branch: t1112-number-in-item
depends: [T1042]
claims: []
progress: 100
commits: [0a9e6f601]
batch: 295
---

## Brief

X"91" in an item under CHARSET"EBCDIC" is read as the letter j (row LIB-149 of T1042). The literal is correct since T1042. Run, compiled, Java, check and graph.

## Log

## Time

- 2026-12-29 12:28 → 13:18 runtime-engineer: joined tree on the pool, returns, one commit (time shared, counted in T1022)
- 2026-12-29 11:59 → 12:06 runtime-engineer (with T1042)

## Result

- 2026-12-29 13:18: in 0a9e6f601 with T1042 (LIB-149 to 162).
- Tree ../koopa-rs-join-library-295, branch join-library-295, base f8c6d4dc7. Precheck ok; tests of the changed crates and tables 100 % passed; three_ways and the whole workspace not run.
- 2026-12-29: done in the patch of T1042 (LIB-149 to 162); nothing of its own to merge.

## Notes for others
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
