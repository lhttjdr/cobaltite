---
id: T1191
title: "Index: find and export follow the scope of contained programs"
short: "索引：把够不到的内含程序记成已知调用"
state: merged
priority: high
size: S
estimate_h: 2.5
depends: []
claims: []
batch: 305
branch: t1191-index
progress: 90
actual_min: 24
updated: 2026-12-31 13:05
---

## Brief

studies/found-2026-12-30.md section 2, No. 5, with G7 (section 4).

## Time

- 2026-12-30 18:12 → 2026-12-30 18:25 task-investigator (T1187 and T1191 in one session, 13 min in all)
- 2026-12-30 18:26 → 2026-12-30 18:48 feasibility-checker and design (T1187 and T1191 in one session)
- 2026-12-30 18:54 → 2026-12-30 19:08 design, return 1 (T1187 and T1191 in one session)
- 2026-12-30 19:10 → 2026-12-30 20:15 engineer, code
- 2026-12-30 20:15 → 2026-12-30 21:15 engineer, code, return 1 (with waits for the local queue)
- 2026-12-30 22:48 → 2026-12-30 23:12 runtime-engineer (24 min, unit test)

## Log

- 2026-12-30 18:25: study in studies/T1191.md; `known` is right as documented, `found`, external.csv and find path are wrong; semantics already has the answer (calls::within); 2 slices, 2.5 h against 2; draft of the points.
- 2026-12-30 18:48: study checked (section 9) and passed; design in 9ba84f44b (t1187-graph): index.md, cases/index.tsv, 30 rows; found: a new column makes export refuse the folder of an earlier version (Made::Shape).
- 2026-12-30 18:56: return answered in 216a11914: P16 (two whole first rows), P17 (IDX-035 to 037), P18 (IDX-033, 034 and a limit), P19 (values; GnuCOBOL does not find a contained program in other letters: IDX-032). Submitted again.
- 2026-12-30 19:45: code, tests, docs written, staged in koopa-rs-t1191-index (branch t1191-index from batch303-try 5c24400ea, design cherry-picked), nothing committed. calls.rs: only Call::step (public), Local::found, within. No FORMAT or FORM raised. Rows added beyond the design: IDX-038 (find copybooks A/B), 039 (class around a method), 040 to 042 (limits), 043 (separate program in the file of the CALL), 044 (find path with OUTER/INNER twice). New guide page docs/using/contained-calls.md.
- One pool command: `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1191-index "$(cat ~/.cobaltite/scratch-moved/T1191/pool.sh)"` (tests of the rows, tsc of the desktop, time of export for IDX-030).
- 2026-12-30 20:15: cargo check on this machine: semantics, api, backend, project and lsp showed no error or warning before the time limit; cobaltite-cli (lib and tests) not finished, second run did not get a place in 30 minutes and was stopped. Docs tests green before the last two rows of the guide table and IDX-043, 044. Handed over for the code review, state staged and not run.
- 2026-12-30 20:37: design corrected for P20 to P22 (index.md, IDX-045 to 057; 050 to 052 without a test, 057 a defect "not yet"). The premise of P21 was wrong: the entry in headers has the space too, so entry_name drops it and check and the graph change. Docs tests green. Trials and model: selfcheck/T1191-logs/design-trials-3.log, rule-against-rows.log.
- 2026-12-30 21:15: return 1 answered (P20 to P22, B1 to B3, C1 to C4); graph FORMAT 28; `find callers A/B` finds a program named so (IDX-042). Compiles in the pool without a warning, docs 11/11, submitted. The tests wait for the review.
- 2026-12-30 21:21: PAUSED (user's wish). Code review round 2 passed; cargo check of 7 crates clean, docs 11/11.
  - Uncommitted: the whole diff is staged in /home/demo/Workspaces/koopa-rs-t1191-index on f17d741d8 (tree f1845ec1946f). No commit of mine. No stash left.
  - Running in the pool: the unit test, command in ~/.cobaltite/scratch-moved/T1191/pool.sh, log ~/.cobaltite/scratch-moved/T1191/unit-1.log (its last line is `exit <code>` when it ended). Not read to the end; if that line is missing and no run goes on, run it again.
  - Next: read the log (FAILED, panicked, error:, Skipped; gui_texts must not skip); the two times of time.sh at its end (before, after) are the figure of IDX-030: put it into the row and set its state; correct what is red.
  - Then: copy the green log to selfcheck/T1191-logs/unit.log, commit (trailer Claude Opus 5.6), precheck.sh with base f17d741d8, gate.py submit T1191 unit.
  - At the merge: FORMAT 28 is one number for the batch; old_base_format_is_refused keeps one sentence with the reasons of all tasks.
- 2026-12-30 22:55: unit-1.log read: all tests of the change green, two reds are of the base and not T1191: `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph` (base too: T1187 pool-base.log; the code is T1192's, claimed by T1192) and `rows_and_lines_agree` (DFL-970/971 rows of 80e02642d without a program; DFL-1023 row of the design join 0cd7cf99f, T1268's design). gui_texts skipped because `npm` was not on PATH in the pool shell; node of the machine is at `$HOME/standard-85/w/gui/node/bin` (env.sh). IDX-030: 0.965233294 s (before) and 0.946658704 s (after), 6000 CALLs in 60 contained programs, best of 5; put in the row, state no-test stays (there is no test).
- 2026-12-30 23:00: commit ccbac4c9599acad6074c562422916639fd8b0eaa in t1191-index (branch base f17d741d8, 51 files): code, tests, docs, design row IDX-030 with the two times.
- 2026-12-30 23:03: unit run with node on PATH: `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1191-index "$(cat ~/.cobaltite/scratch-moved/T1191/unit2.sh)"` → exit 0; 569 passed, 0 failed, 3 ignored (43 binaries); gui_texts 5/5, none skipped; three_ways (contained_calls.rs) 13 programs: 4 compiled, 4 in Java, 0 differ; diagrams 13 passed. The two base-red tests were filtered out (graph.rs password test with `--skip`, graph_cases `rows_and_lines_agree` with `--skip`); every_jvm was not run (base red gc_tabs.rs without -XX:-UsePerfData, T1070's 1ec8cc133 not in this base). Log: selfcheck/T1191-logs/unit.log.
- 2026-12-30 23:11: precheck `tools/dev/precheck.sh f17d741d8` on the pool (381 s): commit ok, text ok, check ok, clippy ok, rules ok (46 passed); results FAILED: 331 programs of the tests give another result than the list of batch 301, all of the batch 302 trial base (HITACHI/IBM/RM refusals, generated MF unstring, file cases; none of contained_calls; this commit changes no run output or message of those programs); tests FAILED: only `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph` (T1192's claimed base red) of 169 passed, 1 failed, 2 ignored. Log: selfcheck/T1191-logs/precheck.log. Submitted for the unit review.

## Result

- Commit: ccbac4c9599acad6074c562422916639fd8b0eaa in t1191-index (on f17d741d8, branch cut from batch303-try 5c24400ea; design cherry-picked). 51 files.
- Unit tests: 569 passed, 0 failed, 3 ignored (43 binaries) on the pool, commit ccbac4c95; log selfcheck/T1191-logs/unit.log. gui_texts 5/5 with node; three_ways of contained_calls.rs: 13 programs, 4 compiled, 4 Java, 0 differ.
- Precheck: commit, text, check, clippy, rules ok; results and tests red only on base faults not claimed here (see Notes for others); log selfcheck/T1191-logs/precheck.log.
- Docs: design/index.md, design/cases/index.tsv (IDX-001 to 057, IDX-030 measured), docs/using/contained-calls.md and written-files.md, compatibility README, graph-export pages, README and zh/ja copies; design/ and docs/ tests green.
- Open: precheck reds of the base; `rows_and_lines_agree` and every_jvm of the base.

## Notes for others

- Base reds seen in the unit test and precheck, not of T1191: `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph` (crates/cobaltite-core/src/password*, claimed by T1192); `rows_and_lines_agree` DFL-970/971 (rows of 80e02642d without a program) and DFL-1023 (design join 0cd7cf99f, T1268); `every_jvm` (apps/cobaltite-cli/tests/gc_tabs.rs without -XX:-UsePerfData, fixed in 1ec8cc133 of T1070, not in this base); precheck results: 331 changed run results since the batch 301 list, from batch 302 trial base commits.
- At the merge: FORMAT 28 is one number for the batch (T1187, T1271); old_base_format_is_refused keeps one sentence with the reasons of all tasks.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
