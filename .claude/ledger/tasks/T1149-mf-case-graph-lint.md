---
id: T1149
title: Micro Focus CASE: check, graph and lint use the names as run does
short: MF CASE：检查与数据流用同一规则
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1149-case-linker
branch: t1149-case-linker
depends: [T0997]
claims: []
progress: 100
batch: 302
---

## Brief

Slice 2 of studies/T0997.md: with CASE they link CALL "s" to S today. Ids of the graph stay in capitals; sub and SUB in one project are told as ambiguous.

## Log

- 2026-12-30 12:48 started slice 1 (code); slice 2 after it

- 2026-12-30 13:05 slice 1 written: Letters in calls.rs, tests, rows CALLS-1410 to 1430, docs in three languages. All tests of cobaltite-semantics green in the pool.
- 2026-12-30 13:05 tools/dev/local-run.sh gives results of another worktree: `docs` here ran the tests built for t1160 (it told of row PGA-162, which only that worktree has). One CARGO_TARGET_DIR is shared by all worktrees. Its green and red are not used here; docs tests run in the pool.

- 2026-12-30 13:12 slice 1 committed, 98e117821; name_letters 16, guide_program_names 8, graph_cases 44, call_cases 7 and cobaltite-semantics green before the commit; precheck of the commit waits for a place in the pool. Slice 2 written in a second worktree, koopa-rs-t1149-slice2 (so that the files under the precheck stay), its tests wait too.

- 2026-12-30 13:19 HAND-OVER slice 1 alone: commit 98e117821 in t1149-case-linker (base f7b22ebce). precheck ok: 48389 programs, 0 results of run changed; 45 + 24 + 113 tests; cobaltite-semantics whole, name_letters 16, guide_program_names 8, graph_cases 44, no red. Proof: selfcheck/T1149-code.tsv, logs selfcheck/T1149-logs. Going on with slice 2 without waiting.

- 2026-12-30 13:32 HAND-OVER slice 2: commits 54f78c964 (graph) and 69d7bab47 (a line in three_ways/differences.tsv), on slice 1 98e117821. precheck of 54f78c964 against slice 1: ok, 48400 programs, 0 changed; suites of the tip in selfcheck/T1149-logs/tests.log, no red. three_ways of the four test files: green but for no_other_program_of_the_tests_has_text_before_it, red on main, corrected in T1177.
- 2026-12-30 13:32 the brief says that sub and SUB in one project are ambiguous; the study (section 4) has CALL "sub" joined with "sub" alone, as run calls. Done as in the study. Ambiguous stays: an open name beside another, a name in an item.

- 2026-12-30 14:08 HAND-OVER after review 1: commit d8286d885 on 69d7bab47. C1 to C5 corrected in it; U1: graph_warnings 12 and library_routines 20 green on 69d7bab47 (unit.log) and on d8286d885 (tests.log). precheck against 69d7bab47 ok, 48419 programs, 0 changed. three_ways of the four files: only no_other_program_of_the_tests_has_text_before_it, red on main (T1177).

## Time

- 2026-12-30 12:48 → 2026-12-30 13:32 runtime-engineer (44 min, with the waits for the pool)
- 2026-12-30 13:42 → 2026-12-30 14:08 runtime-engineer (26 min, with the waits for the pool)

## Result

commits: 98e117821 54f78c964 69d7bab47 d8286d885 in t1149-case-linker. Slices 1 and 2 of the study. check, lint, the data flow and the graph join a CALL with the separate program or ENTRY which run calls, by `Letters` (both readings of UCA082). Not here: slices 3 (names in items) and 4 (index, find, export, language server, SCP003, SCP004).

U2: Java stops at a CALL by a name in an item with an argument shorter than the parameter; run stops where the program uses the bytes. A line in three_ways/differences.tsv has it, as not yet; T0048 (what a called program reaches) has the question.

## Notes for others

## Decision of the PM, 2026-12-30 12:45
D1: GnuCOBOL and LONGMIXED get rows, no code, in slice 1. Order: slices 1 and 2 before T1150.
- 2026-12-30 13:50 pm: a CALL "sub" goes to `sub` alone, as run does: confirmed (the brief was wrong).
- 2026-12-30 pm: ready (slices 1, 2: d8286d885). Slices 3 and 4: T1236. A line in the table at the top of docs/using/program-names.md for NOCASE users (check can fail newly where a program and an ENTRY share a name): goes with T1236.
