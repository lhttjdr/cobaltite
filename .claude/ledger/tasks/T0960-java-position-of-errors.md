---
id: T0960
title: Java - the message of a run-time error names another statement than run
short: Java 错误位置与 run 不同
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0953-crashes
branch: t0953-crashes
depends: [T0887]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Two defects found by the comparison of the three ways (T0887, defects 41 and 42, with hashes of the programs):

- What GOBACK GIVING gives back does not fit the item after RETURNING: run names the GOBACK, Java the CALL, sometimes in another file (about 25 programs, MF).
- OPEN, SORT USING, MERGE and OPEN of several files: run names the file or operand, Java the statement (about 45 programs).

A misleading message, so high. Done when the lines of both are gone from `differences.tsv`.

## Log

- 2026-12-29 06:29 runtime-engineer: started without a machine, with defect 44 of T0887 (Java must MOVE what CALL RETURNING gives back, IBM).

- 2026-12-29 07:53 runtime-engineer: written in ../koopa-rs-t0960-position (branch t0960-position on 2649ae5f0, uncommitted; patch /tmp/claude-1000/s/124976812947/scratchpad/T0960/all.patch). Java suite green before the last move of a test; 94 lines of differences.tsv go. Left: read r6.log (three_ways of the programs concerned), precheck, commits (defect 44 apart, T0887 texts apart).

## Time

- 2026-12-29 06:29 - 

## Result

## Notes for others
