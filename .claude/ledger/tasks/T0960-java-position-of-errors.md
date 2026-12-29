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

- 2026-12-29 09:22 runtime-engineer: on main (a964a2ebd), machine i-072d09db42d0c121b. Minor points 2 and 3 of the second review of T0953 taken in (TLK-012, TLK-014).

## Time

- 2026-12-29 06:29 → 2026-12-29 07:55 runtime-engineer (beside T0953)
- 2026-12-29 09:16 → (open) runtime-engineer

## Result

## Notes for others

For the merge with the calls tree (join-calls-294, its uncommitted state of 2026-12-29 09:22 tried with `git merge-tree`):

- The Java sources merge without a conflict in text, but both change `calls.rs` (`call_one`), `data.rs`, `procedures.rs`, `sharing.rs`, `statements.rs` and `Cobol.java`. To look at by hand: in `call_one` the calls tree works with `returning` (subscripts held, settled part); the block here for an edited item (IBM, "the rules for the MOVE statement") moves the item `a` once more and must come after its copy, with the held item, not `call.returning`. The new refusals there (`IllegalStateException` after the CALL) could name the GOBACK with `Cobol.at(<object>.leftAt, ...)` as the others do.
- Conflicts in text: files_and_calls.rs, differences.tsv, design/calls.md, design/cases/calls.tsv and files.tsv, compatibility/execution.md (en, zh, ja): both sides stay. No row id is used twice.
