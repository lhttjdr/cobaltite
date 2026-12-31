---
id: T1226
title: "READ INTO: a group into a JUSTIFIED item is aligned left, MOVE of the same group right"
short: "READ INTO：组项目送入 JUSTIFIED 字段对齐方向错"
state: merged
priority: high
size: S
estimate_h: 1.25
depends: [T0948]
claims: []
worktree: /home/demo/Workspaces/koopa-rs-t1226-justified
branch: t1226-justified
batch: 305
progress: 95
updated: 2026-12-31 13:05
---

## Brief

FILES-326, 329, 332 pin it. A group move is an alphanumeric move (LR 6.5 p. 418; HRLHLHPDFA02), JUSTIFIED aligns right (p. 203). IBM, MF, HOSTFD, ISO; NOIOCONV not tried. Cause as_group(to) in got_record. docs/using/read-into.md:14 in en, zh, ja.

## Log

- 2026-12-30 18:49 task-investigator: study written: studies/T1226.md, points, matrix. Any record, not only a group; also NOIOCONV with READ INTO and WRITE FROM. One slice, 1.25 h. Handed in at the gate, 18:52.
- 2026-12-30 19:26 feasibility-checker: Study checked: compiled and Java tried here; Java of main puts a short record wrong (····12··), the code of T0948 right by reading. A fourth row pins the old side: FILES-262. Design: design/files.md, "JUSTIFIED counts for these group moves too"; rows 262, 326, 329, 332, 1270 to 1279. 9d0e0e75b in t1254-from; local-run docs 11 of 11; no program of the new code has run. For the engineer: First commit of the branch. as_group keeps RightText.
- 2026-12-30 19:48 runtime-engineer: stopped before any code, back to the design: FILES-1278 cannot hold for Micro Focus without HOSTFD.
  - Row: 2 of 4 characters, RECORD VARYING, X(8) JUSTIFIED: `······12`. With `as_group` keeping RightText the code gives `····12··`: `length_read` is made for Micro Focus only with HOSTFD (`describe_files`, ir/src/files.rs:150, RestOfArea::Spaces → rest_in_doubt), so `sent_by_into` sends the whole area with its spaces.
  - Tried, run, compiled and Java of main (12:41), rule file `into-with-varying = "move"`, whose path keeps RightText: `~/.cobaltite/scratch-moved/T1226/code/` s1 (X(4)), g1 (group), s5 (two descriptions): Micro Focus `····12··`; IBM, ISO:1985 and HOSTFD `······12` in each way.
  - The page is on the side of the row: "The size of the current record is determined by rules specified for the RECORD clause", then the group move (HRLHLHPDFB04, ED 2.1 en; the row names X3.23-1985 VII-45 for READ). So the design is short, not the expected value. design/files.md also says that INTO gives what READ and MOVE give where the rest of the area is spaces, which is `····12··`: the two sentences have to be parted.
  - Way to look at (not tried): `length_read` also for Micro Focus where INTO is a group move by RECORD VARYING and `smallest != size`; its readers: ir/src/shared.rs:409, java/src/files.rs:552, 772, 1133, 1255, java/src/unknown.rs:52, llvm/src/emit.rs:1172, native/src/lib.rs:2326, interp/src/files.rs:667.
  - Missing in the matrix: length of the record (short) x Micro Focus without HOSTFD, also NOIOCONV with a short record, with and without RECORD VARYING; and RETURN INTO of a short record (whole area today, T1263 names IBM and HOSTFD only).
  - Tried and right in the three ways (IBM): T(2:5) `?1234 ??`, an occurrence `    1234` (part.cbl, FILES-1275).
- 2026-12-30 20:11 feasibility-checker: design after the return of the code: length_read for Micro Focus where INTO is a group move by RECORD VARYING; FILES-262 needed it too; new rows 1330 to 1332; every row run against stand-ins (scratch-moved/T1226/rows/rows.log). RETURN INTO of a short record is left to T1263, same length needed. The coder takes design/ from this commit. c747b027d in t1254-from; local-run docs 11 of 11.
- 2026-12-30 20:28 runtime-engineer: committed 5a4c471be and submitted. as_group keeps RightText; describe_files makes length_read for RestOfArea::Spaces where is_group_move_by_clause and smallest != size. Check without warnings, docs 11 of 11, precheck commit and text ok. No program of the new code has run.
- For the pool, in this order (progress 75: all but the unit test):
  1. the short record in plain Micro Focus, three ways, shown whole (area, INTO, item without JUSTIFIED): `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'COBALTITE_CASES=FILES-1278 cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- --nocapture file_cases'`
  2. `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'COBALTITE_CASES=FILES-262,FILES-303,FILES-325,FILES-326,FILES-329,FILES-332,FILES-335,FILES-1270,FILES-1271,FILES-1272,FILES-1273,FILES-1274,FILES-1275,FILES-1276,FILES-1277,FILES-1278,FILES-1279,FILES-1330,FILES-1331,FILES-1332 cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- --nocapture file_cases every_row_has_its_program'`
  3. `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- --nocapture justified_items read_into every_row'`
  4. `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'cargo test --locked --no-fail-fast -p cobaltite-cli --test into_moves && cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus noioconv && cargo test --locked --no-fail-fast -p cobaltite-semantics --test types'`
  5. `tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1226-justified 'tools/dev/precheck.sh 5be86e562'`
- 2026-12-30 20:54 runtime-engineer: bound words P13 to P15 in 18a825ebf: old value of RETURN INTO of a short record, File::length_read, the design table; the remedies of the guide name their dialects too.
- 2026-12-30 21:21 runtime-engineer: paused; the unit runs go on in the pool, logs and next step: tasks/T1254-*.md, last log entry.
- 2026-12-30 22:54 runtime-engineer: read logs 1 to 6: 1 and 2 green; 3 red only by the order of the programs of FILES-1270 to 1332 against the table (file_cases.txt); 4 red `into_return_code_without_a_platform_hrcdrhcdir5s` and `into_is_the_written_move` (base reds of 302, in it/logs/B302-full1-reds.txt); 5 red `results::a_program_varies_only_by_hand`, `selection::programs_of_the_case_tables` and `no_other_program_of_the_tests_has_text_before_it` (base reds too, 302); 6 red results and tests: FILES-1160 and the 6 cases of file_cases, when::tests::the_first_receiver_with_a_turn_hrlhlhdpf60ru032_hrlhlhpdfc03, names::tests::the_runtime_uses_these_of_java_lang are base reds. Commit efc1e27e8 moves the programs of FILES-1270 to 1332 before FILES-1170; targeted tests and precheck in the pool now (waiting for a place).
- 2026-12-30 23:09 runtime-engineer: unit test of efc1e27e8 in the pool (selfcheck/T1226-logs/unit.log): FILES-1278 1/1 ok (17 s); rows 1/1 ok (17 s); every_row_has_its_program 1/1 ok (0.02 s, green after the order fix); guide tests 6/6 ok (51 s); three_ways of the 30 selected programs 1/1 ok, 30 programs 0 differ (10 s); semantics types 30/30 ok. Precheck of efc1e27e8 against 9d0e0e75b (selfcheck/T1226-logs/precheck-base-reds.log): commit, text, check, clippy, rules ok; results FAILED 331 programs untold (base trial tree's changed results, e.g. FILES-321, 322) and tests FAILED only by base reds of 302: file_cases 38 passed 1 failed (file_cases, 6 cases: FILES-1160 etc.), cobaltite-ir --lib 25/1 (when::tests::the_first_receiver_with_a_turn_hrlhlhdpf60ru032_hrlhlhpdfc03), cobaltite-java --lib 9/1 (names::tests::the_runtime_uses_these_of_java_lang), cobaltite-semantics --lib 47/0. every_row_has_its_program is green in the full run. Unit submitted at the gate.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:53 (41 min for all three) task-investigator, study of T1226, T1230 and T1254 together
- 2026-12-30 18:52 → 2026-12-30 19:26 (34 min for all three) feasibility-checker, check of the study and design of T1226, T1254 and T1230 together
- 2026-12-30 19:42 → 2026-12-30 19:48 runtime-engineer (6 min for both), code of T1226 and T1230 together
- 2026-12-30 19:42 → 2026-12-30 20:11 feasibility-checker, design of T1254 after return 1 and of T1226 after the return of its code, together
- 2026-12-30 20:14 → 2026-12-30 20:28 runtime-engineer (14 min), code of T1226
- 2026-12-30 22:47 → 2026-12-30 23:09 runtime-engineer (22 min), unit test of T1226 and T1230

## Binding for the code (design review, round 1, 2026-12-30: pass)

- RETURN INTO with IBM and with ISO:1985 is run once in the three ways (row 1272 is Micro Focus alone; the matrix gives the others by the same call).
- FILES-1279 and 1276 in Java with the joined code of T0948: the study found Java of main wrong there (j1), and the new code is only read.
- The guide shows the item before and after for both statements, INTO and WRITE FROM with NOIOCONV.

## Binding for the code (design review after the return of the code, 2026-12-30: pass)

- 1273 and 1274, the rule applied by hand: 1273: NOIOCONV makes a group move, no clause, so no `length_read`; the whole area, 4 of 4 characters, goes to `RightText`: `    1234`. Tried: left today with the directive, right without it. 1274: sender `Text`, record `RightText`: "  0123"; REWRITE is the MOVE: the same.
- **The length alone was never run** (kept.toml also keeps the rest of the area): after `length_read` is made, first a short record in plain Micro Focus in the three ways, shown whole: the area has its spaces, INTO `      12`, and an item without JUSTIFIED as today.
- "Affected" and the guide: NOIOCONV without the clause, a short record: `12      ` before, `    12  ` now (row 1330). The table names only the short record with the clause.

## Result

- Commit 5a4c471be (t1226-justified). Affected: IBM, ISO:1985 and Micro Focus, INTO a JUSTIFIED item of a file with RECORD VARYING, and READ INTO and WRITE FROM with NOIOCONV: docs/using/read-into.md, "An item or a record with JUSTIFIED" (old, new, what to do; test justified_items_as_the_guide_tells).
- Commit efc1e27e8: the programs of FILES-1270 to 1332 before FILES-1170 as the table has them; every_row_has_its_program green. Unit test: FILES-1278, rows, guide tests, three_ways selected, semantics types green; precheck red only by base reds of 302 (see log).
- Not yet: RETURN INTO of a short record (FILES-1332, T1263).
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
