# B306: results of the integration cases

Tree 7dddcfa81, worktree `/home/demo/Workspaces/koopa-rs-b306it` (detached; only the folder `it306/` with the programs of the cases is added), 2026-12-31. Corrections of the tree after 7dddcfa81 are not in these results.

## Runs beside the full test

| Run | Command | Result |
| --- | --- | --- |
| ODBC suite | `bash tools/odbc-test.sh --no-fail-fast` on i-001216566d0cecb48 | exit 0; 37 (description) + 99 (interp) passed, 0 failed, nothing skipped |
| Cost test | `cargo test --locked --release -p cobaltite-cli --test graph_cases -- --ignored --nocapture cost_of_items_which_a_count_moves` | exit 0, 1 passed in 377 s on i-001216566d0cecb48 (16 cores). 300 items: at most 1.61 times (bound 2.5), 382 MB; 3000 items: at most 1.23 times (bound 1.5) |
| Precheck | `tools/dev/precheck.sh main` on i-055ba96c4ac00b4df, worktree `koopa-rs-b306it-pre` | stopped at 16:32 on the word of the PM, as the tree has changed; no result of the step `tests`. Before: commit, text, check, clippy, results ok; **rules red**: `unspecified.rs::old_names_of_retired_points_are_told` (9 names, the test says 8) |
| Programs of the cases | `python3 it306/ways.py`, `cov.py`, `odbc.py` | 781 runs, 620 with an expected result: 564 equal, 12 different (264, 266, 276), 14 after the correction (261, 262), 30 where the case is wrong (275, 277, 279). Beside them 6 of 6 ODBC runs and 12 of 12 coverage runs equal |

## Cases

| Case | Result |
| --- | --- |
| 261, 262, 263 | after the correction |
| 264 | run, compiled, Java equal; `check --for` different (T1305) |
| 266 | different: name missing in a message of run (being corrected); `check --for` (T1305) |
| 276 | (b) different: another message (being corrected) |
| 265, 267, 268, 270 to 275, 277 to 285, 287 to 290, 293 to 298 | equal; the cases 275, 277, 278, 279, 283, 294, 298 have a point which is wrong or not settled in the case itself (see there) |
| 269, 281 (three_ways), 286, 291, 292, 299, 300 | driven by suites, see below |

## Cases which a suite drives

Read in `~/.cobaltite/logs/pm-20261231-154522` after its end (`pm_green=no`).

| Case | Test | State |
| --- | --- | --- |
| 263 | `docs_contents`, `manual_pages`, `design_cases` | green (3, 3, 5), but they do not see the stale text: `execution.md` line 574 still says that the pages of `CBL_EVENT_OPEN` are not among those we have; after the correction |
| 269 | `cobaltite-interp --test sql` | green: 515 passed, and `cobaltite-java --test sql` 559 passed |
| 281 | `three_ways` | **no result**: the test did not end and was killed after 1800 s (exit 124), so no difference and no unused line of `not_yet.tsv` was judged; `selection::programs_of_the_case_tables` in the same binary is red. The programs of 281 below are equal |
| 286 | `coverage_of_java_is_that_of_run` | green; its log has no counts, so the numbers which the case asks for (26168 of 73447) are not confirmed |
| 287 | `select_into_host_tables_*`, `examples_of_host_tables_of_the_guide_ahi1742952516498` | green in interp and Java; ODBC green above |
| 288 | `the_guide_on_approximate_functions_uar012_pzm1742953020927_hrlhlhclanu038`, `jacoco` (17) | green |
| 291 | `library_routines` (20) | green, and `library_routines_java` (5) |
| 292 | `data_cases` | **red**: `thread_cases` THR-033b (graph gives 8, the case says untold), `rows_and_programs` STR-189; the other 7 tables green |
| 299 | docs tests, `the_guide_on_hitachi`, `the_guide_on_external_floating`, `the_guide_on_floating_moves_hrlhlhpdfa02`, `copy_before_program` (4) | green; **red** `guide_chains` (no `libcobaltite_native.a` on the machine); `file_cases` (39) and `opentp1` (120) green |
| 300 | the full test | red. Beside those above: `old_names_of_retired_points_are_told` (9 names, the test says 8), `arithmetic_cases` NUM-139, `dialects_of_run`, `ids_in_the_docs`, `the_graph_has_what_the_runs_show` (SQLWARN of the host tables), `pointer_dereferencing`, `programs_with_a_copy_left` CPL-016. `results_of_run` ended green with 1851 changed results of 54480 programs; whether each is told in a commit is the step `results` of the precheck, which was ok |

## Coverage and ODBC runs

`run --coverage` against `coverage jacoco --record`, and what both show:

| Program | Told of all | Wrong | Output and exit as run |
| --- | --- | --- | --- |
| 287, USQ086=unguaranteed and default | 9 of 10, 8 of 10 | 0 | yes |
| 288 AVERAGE, ROOT at unguaranteed | 2 of 3 each | 0 | yes |
| 288 ROOT at the default, SINE | no class: refused with the words of the guide | | |
| 289 guide example | 30 of 35 | 0 | yes |
| 289 `$F` with only F set, `$` alone, bare path with COBDATA | 2 of 5 each | 0 | yes, stopped at OPEN |
| 290; with a name in an item | 16 of 18; no class: `not supported in Java: ADDRESS OF PROGRAM with a name in an item, in a condition` | 0 | yes |

Through ODBC (`cobaltite` built with `--features odbc`, PostgreSQL), `cobaltite run`: 268, 268-ung, 270-select, 270-execsp, 270-table, 271: all 6 equal.

## Programs

Each program lies in `it306/cases_b306.py`, `cases2.py`, `cases3.py` under its id. Command of a row: `cobaltite run|compile|java|check --json --for run,compile,java|lint|format <options of the program> --format FREE M.cbl`; the graph with `cobaltite analyze --compress none --project . -o out`. "shown": the case gives no expected text. The rows of a program with `g` or `f` in front of its number are its graph and `format`.


### 261

**After the correction.** MF equals the expected text; Java refuses `[opentp1]`. HITACHI and HITACHI64 are refused for `run.binary-byte-order` and `run.program-names`; with the byte order given in a rule file (261c) only `run.program-names` is left. The programs are to be run again when the guides or the code are corrected.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 261a | run | 0 | 00000 / 00000 / |  | yes |
| 261a | compiled | 0 | 00000 / 00000 / |  | yes |
| 261a | Java | 3 |  | M.cbl:14:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 261a | check --for | 0 |  | nothing told | shown |
| 261a2 | run | 0 | 00000 / 00000 / |  | yes |
| 261a2 | compiled | 0 | 00000 / 00000 / |  | yes |
| 261a2 | Java | 3 |  | M.cbl:14:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 261b-HITACHI | run | 1 |  | M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte first, | after the correction |
| 261b-HITACHI | compiled | 1 |  | [compile] M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest b | after the correction |
| 261b-HITACHI | Java | 1 |  | [java] M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte | yes |
| 261b-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Wi; run.program.not-executable: it is not  | shown |
| 261c-HITACHI | run | 1 |  | M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known how big | after the correction |
| 261c-HITACHI | compiled | 1 |  | [compile] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not kno | after the correction |
| 261c-HITACHI | Java | 1 |  | [java] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known  | yes |
| 261b-HITACHI64 | run | 1 |  | M.cbl:9:2: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte firs | after the correction |
| 261b-HITACHI64 | compiled | 1 |  | [compile] M.cbl:9:2: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest | after the correction |
| 261b-HITACHI64 | Java | 1 |  | [java] M.cbl:9:2: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest by | yes |
| 261b-HITACHI64 | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and ; run.program.not-executable: it is not  | shown |
| 261c-HITACHI64 | run | 1 |  | M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known how big | after the correction |
| 261c-HITACHI64 | compiled | 1 |  | [compile] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not kno | after the correction |
| 261c-HITACHI64 | Java | 1 |  | [java] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known  | yes |

### 262

**After the correction.** In this tree `CHAIN` runs after `OPEN`, in a transaction and to a program which uses OpenTP1 (exit 0); expected is a refusal. Java refuses `CHAIN`.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 262a | run | 0 | 00000 / S / |  | after the correction |
| 262a | compiled | 0 | 00000 / S / |  | after the correction |
| 262a | Java | 1 |  | [java] M.cbl:16:1: not supported in Java: CHAIN is not executed yet | yes |
| 262a | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 262b | run | 0 | 00000 / 00000 / S / |  | after the correction |
| 262b | compiled | 0 | 00000 / 00000 / S / |  | after the correction |
| 262b | Java | 1 |  | [java] M.cbl:23:1: not supported in Java: CHAIN is not executed yet | yes |
| 262c | run | 0 | S / 00000 / 00000 / |  | after the correction |
| 262c | compiled | 0 | S / 00000 / 00000 / |  | after the correction |
| 262c | Java | 1 |  | [java] M.cbl:6:1: not supported in Java: CHAIN is not executed yet | yes |

### 264

run, compiled and Java equal. **Different:** `check --for run,compile,java` tells only the refusal of Java; the case expects that `check --for compile` shows that of `CHAIN USING` too.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 264a | run | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264a | compiled | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264a | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 264a | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile |
| 264b | run | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264b | compiled | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264b | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 264b | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile |

### 265

Equal, also (a), where pattern and counter are of the same phrase; the overlap which only the call makes is seen. Lint tells nothing of the pair, and the graph has all items.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 265a | run | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265a | compiled | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265a | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265a | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 265a | lint | 0 |  |  | shown |
| 265a-ung | run | 0 | 00 / after 00 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265a-ung | compiled | 0 | 00 / after 00 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265a-ung | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265b | run | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265b | compiled | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265b | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265b | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 265b | lint | 0 |  |  | shown |
| 265b-ung | run | 0 | 40 / after 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265b-ung | compiled | 0 | 40 / after 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265b-ung | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265c | run | 0 | 42 / after 42 / |  | yes |
| 265c | compiled | 0 | 42 / after 42 / |  | yes |
| 265c | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265c | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 265c | lint | 0 |  |  | shown |
| g265a | graph | 0 |  | graph of 67 lines | shown |
| g265b | graph | 0 |  | graph of 71 lines | shown |
| g265c | graph | 0 |  | graph of 71 lines | shown |

### 266

(a), (c) equal. (b), (d) stop at the `CHAIN`, before a program is cancelled or started. **Different:** 1. `cobaltite run` leaves the name of the item out: `not yet: this MOVE to , as moving alphanumeric …` and `this MOVE from , as …`; the compiled program says `to P` and `from A`. 2. `check --for` does not tell (b) and (d) for run and compile.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 266a | run | 0 | M / [0125] / |  | yes |
| 266a | compiled | 0 | M / [0125] / |  | yes |
| 266a | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266a | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 266b | run | 3 | M / | M.cbl:8:1: not yet: this MOVE to , as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02) | no: the message has no name of the item: "this MOVE to ,", "this MOVE from ,"; compiled names P and A |
| 266b | compiled | 3 | M / | M.cbl:8:1: not yet: this MOVE to P, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02) | yes |
| 266b | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266b | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile |
| 266c | run | 0 | M / [+1.25E+02] / |  | yes |
| 266c | compiled | 0 | M / [+1.25E+02] / |  | yes |
| 266c | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266c | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 266c-cut | run | 3 | M / | M.cbl:8:1: not yet: MOVE of a value to , which has 2 digit positions: the last digit would be cut or rounded, and no page tells which | yes |
| 266c-cut | compiled | 3 | M / | M.cbl:8:1: not yet: MOVE of a value to P, which has 2 digit positions: the last digit would be cut or rounded, and no page tells which | yes |
| 266c-cut | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266c-sign | run | 0 | M / [ 125E 02] / |  | yes |
| 266c-sign | compiled | 0 | M / [ 125E 02] / |  | yes |
| 266c-sign | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266d | run | 3 | M / | M.cbl:8:1: not yet: this MOVE from , as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02) | no: the message has no name of the item: "this MOVE to ,", "this MOVE from ,"; compiled names P and A |
| 266d | compiled | 3 | M / | M.cbl:8:1: not yet: this MOVE from A, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02) | yes |
| 266d | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266d | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile |
| 266x-lit | run | 0 | M / [1234] / |  | yes |
| 266x-lit | compiled | 0 | M / [1234] / |  | yes |

### 267

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 267-LOG10 | run | 1 |  | M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: h | yes |
| 267-LOG10 | compiled | 1 |  | [compile] M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf,  | yes |
| 267-LOG10 | Java | 1 |  | [java] M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unk | yes |
| 267-LOG10 | check --for | 1 |  | UAR012: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic. | shown |
| 267-LOG10-measured | run | 1 |  | M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: h | yes |
| 267-LOG10-measured | compiled | 1 |  | [compile] M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf,  | yes |
| 267-LOG10-measured | Java | 1 |  | [java] M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unk | yes |
| 267-LOG10-ung | run | 0 | 2.0000 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-LOG10-ung | compiled | 0 | 2.0000 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-LOG10-ung | Java | 0 | 2.0000 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-LOG10-ung | check --for | 0 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct | shown |
| 267-EXP10 | run | 1 |  | M.cbl:8:13: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: h | yes |
| 267-EXP10 | compiled | 1 |  | [compile] M.cbl:8:13: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf,  | yes |
| 267-EXP10 | Java | 1 |  | [java] M.cbl:8:13: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unk | yes |
| 267-EXP10 | check --for | 1 |  | UAR012: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic. | shown |
| 267-EXP10-measured | run | 1 |  | M.cbl:8:13: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: h | yes |
| 267-EXP10-measured | compiled | 1 |  | [compile] M.cbl:8:13: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf,  | yes |
| 267-EXP10-measured | Java | 1 |  | [java] M.cbl:8:13: not supported: EXP10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unk | yes |
| 267-EXP10-ung | run | 0 | 100.0000 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-EXP10-ung | compiled | 0 | 100.0000 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-EXP10-ung | Java | 0 | 100.0000 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-EXP10-ung | check --for | 0 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct | shown |
| 267-LOG | run | 1 |  | M.cbl:8:13: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how | yes |
| 267-LOG | compiled | 1 |  | [compile] M.cbl:8:13: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, un | yes |
| 267-LOG | Java | 1 |  | [java] M.cbl:8:13: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unkno | yes |
| 267-LOG | check --for | 1 |  | UAR012: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.ap | shown |
| 267-LOG-measured | run | 1 |  | M.cbl:8:13: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how | yes |
| 267-LOG-measured | compiled | 1 |  | [compile] M.cbl:8:13: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, un | yes |
| 267-LOG-measured | Java | 1 |  | [java] M.cbl:8:13: not supported: LOG, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unkno | yes |
| 267-LOG-ung | run | 0 | 0.6931 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-LOG-ung | compiled | 0 | 0.6931 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-LOG-ung | Java | 0 | 0.6931 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-LOG-ung | check --for | 0 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct | shown |
| 267-EXP | run | 1 |  | M.cbl:8:13: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how | yes |
| 267-EXP | compiled | 1 |  | [compile] M.cbl:8:13: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, un | yes |
| 267-EXP | Java | 1 |  | [java] M.cbl:8:13: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unkno | yes |
| 267-EXP | check --for | 1 |  | UAR012: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.ap | shown |
| 267-EXP-measured | run | 1 |  | M.cbl:8:13: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how | yes |
| 267-EXP-measured | compiled | 1 |  | [compile] M.cbl:8:13: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, un | yes |
| 267-EXP-measured | Java | 1 |  | [java] M.cbl:8:13: not supported: EXP, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unkno | yes |
| 267-EXP-ung | run | 0 | 2.7182 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-EXP-ung | compiled | 0 | 2.7182 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-EXP-ung | Java | 0 | 2.7182 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 267-EXP-ung | check --for | 0 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct | shown |
| 267-LOG10X | run | 0 | 78 / |  | yes |
| 267-LOG10X | compiled | 0 | 78 / |  | yes |
| 267-LOG10X | Java | 0 | 78 / |  | yes |
| g267-LOG10 | graph | 0 |  | graph of 16 lines | shown |
| g267-EXP | graph | 0 |  | graph of 16 lines | shown |

### 268

Equal, with the answers of a description and through ODBC (PostgreSQL, programs 268 and 268-ung of the ODBC table).

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 268 | run | 3 | +0007 / +0000000001 21000 [W] +0000000003 +0001+0002+0003 / +0008 / | M.cbl:41:1: not supported: a SELECT INTO which finds 2 rows for the 3 elements of its host tables which it is for, as no page gives its SQLCODE then (SELECT INTO, HRDBRHE | yes |
| 268 | compiled | 3 | +0007 / +0000000001 21000 [W] +0000000003 +0001+0002+0003 / +0008 / | M.cbl:41:1: not supported: a SELECT INTO which finds 2 rows for the 3 elements of its host tables which it is for, as no page gives its SQLCODE then (SELECT INTO, HRDBRHE | yes |
| 268 | Java | 3 | +0007 / +0000000001 21000 [W] +0000000003 +0001+0002+0003 / +0008 / | not supported: a SELECT INTO which finds 2 rows for the 3 elements of its host tables which it is for, as no page gives its SQLCODE then (SELECT INTO, HRDBRHESQL0T of Vis | yes |
| 268 | check --for | 0 |  | nothing told | shown |
| 268-ung | run | 0 | +0007 / +0000000001 21000 [W] +0000000003 +0001+0002+0003 / +0008 / +0000000000 00000 [ ]  | warning: USQ086 unspecified.sql.openesql-select-into-tables-fewer-rows, unknown: the SQLCODE and SQLSTATE of SELECT INTO host tables of OpenESQL which finds some rows, bu | yes |
| 268-ung | compiled | 0 | +0007 / +0000000001 21000 [W] +0000000003 +0001+0002+0003 / +0008 / +0000000000 00000 [ ]  | warning: USQ086 unspecified.sql.openesql-select-into-tables-fewer-rows, unknown: the SQLCODE and SQLSTATE of SELECT INTO host tables of OpenESQL which finds some rows, bu | yes |
| 268-ung | Java | 0 | +0007 / +0000000001 21000 [W] +0000000003 +0001+0002+0003 / +0008 / +0000000000 00000 [ ]  | warning: USQ086 unspecified.sql.openesql-select-into-tables-fewer-rows, unknown: the SQLCODE and SQLSTATE of SELECT INTO host tables of OpenESQL which finds some rows, bu | yes |

### 270

Equal, also through ODBC: refused before the driver is asked.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 270-select | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-select | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-select | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-select | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-select-ung | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-select-ung | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-select-ung | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp | run | 1 |  | M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp | compiled | 1 |  | [compile] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp | Java | 1 |  | [java] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp-ung | run | 1 |  | M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp-ung | compiled | 1 |  | [compile] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-execsp-ung | Java | 1 |  | [java] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A (slice 2) | yes |
| 270-group | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-group | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-group | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-group | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-group-ung | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-group-ung | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-group-ung | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA (slice 2) | yes |
| 270-table | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |
| 270-table | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |
| 270-table | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |
| 270-table | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |
| 270-table-ung | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |
| 270-table-ung | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |
| 270-table-ung | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE (slice 2) | yes |

### 271

Equal, also through ODBC.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 271-select | run | 1 |  | M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | compiled | 1 |  | [compile] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | Java | 1 |  | [java] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | run | 1 |  | M.cbl:41:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | compiled | 1 |  | [compile] M.cbl:41:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | Java | 1 |  | [java] M.cbl:41:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-ung | run | 1 |  | M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-ung | compiled | 1 |  | [compile] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-ung | Java | 1 |  | [java] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | run | 1 |  | M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | compiled | 1 |  | [compile] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | Java | 1 |  | [java] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | run | 1 |  | M.cbl:41:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | compiled | 1 |  | [compile] M.cbl:41:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | Java | 1 |  | [java] M.cbl:41:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-ung | run | 1 |  | M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-ung | compiled | 1 |  | [compile] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-ung | Java | 1 |  | [java] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | run | 1 |  | M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | compiled | 1 |  | [compile] M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | Java | 1 |  | [java] M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | run | 1 |  | M.cbl:41:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | compiled | 1 |  | [compile] M.cbl:41:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | Java | 1 |  | [java] M.cbl:41:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-ung | run | 1 |  | M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-ung | compiled | 1 |  | [compile] M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-ung | Java | 1 |  | [java] M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-section-ref | run | 1 |  | M.cbl:18:24: not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that | yes |
| 271-section-ref | compiled | 1 |  | [compile] M.cbl:18:24: not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that | yes |
| 271-section-ref | Java | 1 |  | [java] M.cbl:18:24: not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an item with a length and pass that | yes |
| 271-section-ref | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet: MOVE it to an it | shown |
| 271-section-val | run | 0 | <abc> / |  | yes |
| 271-section-val | compiled | 0 | <abc> / |  | yes |
| 271-section-val | Java | 1 |  | [java] M.cbl:16:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 271-passed | run | 1 |  | M.cbl:16:16: P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that | yes |
| 271-passed | compiled | 1 |  | [compile] M.cbl:16:16: P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that | yes |
| 271-passed | Java | 1 |  | [java] M.cbl:16:16: P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that | yes |
| 271-passed | check --for | 1 |  | run.program.not-executable: P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass tha | shown |
| g271-select | graph | 0 |  | graph of 78 lines | shown |

### 272

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 272ab | run | 0 | T / S / |  | yes |
| 272ab | compiled | 0 | T / S / |  | yes |
| 272ab | Java | 0 | T / S / | M.cbl:16:1: note: this can call S. Programs which were not given are not found | yes |
| 272ab | check --for | 0 |  | nothing told | shown |
| 272ab-any | run | 0 | T / S / [abc] / |  | yes |
| 272ab-any | compiled | 0 | T / S / [abc] / |  | yes |
| 272ab-any | Java | 1 |  | [java] M.cbl:31:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 272c | run | 1 |  | M.cbl:14:1: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet | yes |
| 272c | compiled | 1 |  | [compile] M.cbl:14:1: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet | yes |
| 272c | Java | 1 |  | [java] M.cbl:14:1: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet | yes |
| 272c | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not ta | shown |
| 272c-if | run | 1 |  | M.cbl:14:1: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet | yes |
| 272c-if | compiled | 1 |  | [compile] M.cbl:14:1: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet | yes |
| 272c-if | Java | 1 |  | [java] M.cbl:14:1: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet | yes |
| 272c-if | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not ta | shown |
| 272d | run | 0 | T / |  | yes |
| 272d | compiled | 0 | T / |  | yes |
| 272d | Java | 1 |  | [java] M.cbl:12:29: not supported in Java: ADDRESS OF PROGRAM with a name in an item, in a condition | yes |
| 272d | check --for | 1 |  | run.program.not-executable: not supported in Java: ADDRESS OF PROGRAM with a name in an item, in a condition | shown |
| 272d2 | run | 0 | O / | warning: ADDRESS OF PROGRAM NM: no separate program "NOPE" was given, so its value is NULL (HRLHLHCLANU045F012) (reached 1 times) | yes |
| 272d2 | compiled | 0 | O / | warning: ADDRESS OF PROGRAM NM: no separate program "NOPE" was given, so its value is NULL (HRLHLHCLANU045F012) (reached 1 times) | yes |
| 272d2 | Java | 1 |  | [java] M.cbl:12:29: not supported in Java: ADDRESS OF PROGRAM with a name in an item, in a condition | yes |
| 272e | run | 1 |  | M.cbl:12:6: the address of a program cannot be compared with that of data | yes |
| 272e | compiled | 1 |  | [compile] M.cbl:12:6: the address of a program cannot be compared with that of data | yes |
| 272e | Java | 1 |  | [java] M.cbl:12:6: the address of a program cannot be compared with that of data | yes |
| 272e | check --for | 1 |  | run.program.not-executable: the address of a program cannot be compared with that of data | shown |
| g272ab | graph | 0 |  | graph of 52 lines | shown |

### 273

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 273a | run | 0 | length 0007: [1234567] / 0007 / length 0003: [abc] / 0003 / |  | yes |
| 273a | compiled | 0 | length 0007: [1234567] / 0007 / length 0003: [abc] / 0003 / |  | yes |
| 273a | Java | 1 |  | [java] M.cbl:17:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 273a | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 273b | run | 0 | [ab] / |  | yes |
| 273b | compiled | 0 | [ab] / |  | yes |
| 273b | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 273c-LENGTH | run | 1 |  | M.cbl:9:13: not yet: FUNCTION LENGTH with the external floating-point item A (slice 2) | yes |
| 273c-LENGTH | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION LENGTH with the external floating-point item A (slice 2) | yes |
| 273c-LENGTH | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION LENGTH with the external floating-point item A (slice 2) | yes |
| 273c-LENGTH | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION LENGTH with the external floating-point item A (slice 2) | shown |
| 273c-SUM | run | 1 |  | M.cbl:9:13: not yet: FUNCTION SUM with the external floating-point item A (slice 2) | yes |
| 273c-SUM | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION SUM with the external floating-point item A (slice 2) | yes |
| 273c-SUM | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION SUM with the external floating-point item A (slice 2) | yes |
| 273c-SUM | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION SUM with the external floating-point item A (slice 2) | shown |
| 273c-TRIM | run | 1 |  | M.cbl:8:23: A is a number, but the argument of TRIM has to be of letters or other characters (GUID-9DE0BF67) M.cbl:8:9: not yet: FUNCTION TRIM with the external floating- | yes |
| 273c-TRIM | compiled | 1 |  | [compile] M.cbl:8:23: A is a number, but the argument of TRIM has to be of letters or other characters (GUID-9DE0BF67) M.cbl:8:9: not yet: FUNCTION TRIM with the external | yes |
| 273c-TRIM | Java | 1 |  | [java] M.cbl:8:23: A is a number, but the argument of TRIM has to be of letters or other characters (GUID-9DE0BF67) M.cbl:8:9: not yet: FUNCTION TRIM with the external fl | yes |
| 273c-TRIM | check --for | 1 |  | check.string.argument: A is a number, but the argument of TRIM has to be of letters or other characters (GUID-9DE0BF67) | shown |
| 273d | run | 0 | length 0010: [+1.250E+02] / 0010 / |  | yes |
| 273d | compiled | 0 | length 0010: [+1.250E+02] / 0010 / |  | yes |
| 273d | Java | 1 |  | [java] M.cbl:16:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 273d | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |

### 274

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 274a | run | 1 |  | M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | yes |
| 274a | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | yes |
| 274a | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | yes |
| 274a | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | shown |
| 274b | run | 1 |  | M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | yes |
| 274b | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | yes |
| 274b | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | yes |
| 274b | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | shown |
| 274d | run | 1 |  | M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic w | yes |
| 274d | compiled | 1 |  | [compile] M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of ar | yes |
| 274d | Java | 1 |  | [java] M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arith | yes |
| 274d | check --for | 1 |  | run.program.not-executable: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric | shown |
| 274a-ung | run | 1 |  | M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | yes |
| 274a-ung | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | yes |
| 274a-ung | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | yes |
| 274a-ung | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION SQRT with the external floating-point item A (slice 2) | shown |
| 274b-ung | run | 1 |  | M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | yes |
| 274b-ung | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | yes |
| 274b-ung | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | yes |
| 274b-ung | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION MEAN with the external floating-point item A (slice 2) | shown |
| 274d-ung | run | 1 |  | M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic w | yes |
| 274d-ung | compiled | 1 |  | [compile] M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of ar | yes |
| 274d-ung | Java | 1 |  | [java] M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arith | yes |
| 274d-ung | check --for | 1 |  | run.program.not-executable: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric | shown |
| 274c | run | 1 |  | M.cbl:8:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: ho | yes |
| 274c | compiled | 1 |  | [compile] M.cbl:8:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, u | yes |
| 274c | Java | 1 |  | [java] M.cbl:8:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unkn | yes |
| 274c | check --for | 1 |  | UAR012: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.a | shown |
| 274c-ung | run | 0 | 1.4142 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 274c-ung | compiled | 0 | 1.4142 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 274c-ung | Java | 0 | 1.4142 / | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 274c-ung | check --for | 0 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct | shown |
| 274c-sin | run | 1 |  | M.cbl:8:13: not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet | yes |
| 274c-sin | compiled | 1 |  | [compile] M.cbl:8:13: not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet | yes |
| 274c-sin | Java | 1 |  | [java] M.cbl:8:13: not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet | yes |
| 274c-sin | check --for | 1 |  | run.program.not-executable: not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which i | shown |
| 274c-mean | run | 0 | 2.3333 / |  | yes |
| 274c-mean | compiled | 0 | 2.3333 / |  | yes |
| 274c-mean | Java | 0 | 2.3333 / |  | yes |

### 275

Equal for the picture. The case is wrong in one point: a `COMP-1` item which is only described is not refused; one which is used is (275x), as `run.floating-point`.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 275-MF | run | 0 | +1.250E+01 / 00012500 / |  | yes |
| 275-MF | compiled | 0 | +1.250E+01 / 00012500 / |  | yes |
| 275-MF | Java | 0 | +1.250E+01 / 00012500 / | M.cbl:10:1: note: SHOWN has no sign, so a negative number loses it here M.cbl:10:1: note: SHOWN can lose the first digits of a large number here | yes |
| 275-MF | check --for | 0 |  | nothing told | shown |
| 275-HITACHI | run | 1 |  | M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 M.cbl:11:9: it is not known how HITACHI executes this: there is no rule for run.display-numbers, and SHOWN is a | yes |
| 275-HITACHI | compiled | 1 |  | [compile] M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 M.cbl:11:9: it is not known how HITACHI executes this: there is no rule for run.display-numbers, and  | yes |
| 275-HITACHI | Java | 1 |  | [java] M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 M.cbl:11:9: it is not known how HITACHI executes this: there is no rule for run.display-numbers, and SHO | yes |
| 275-HITACHI | check --for | 1 |  | run.program.not-executable: not supported: RATE has the picture +9.9(3)E+99; URR070: it is not known how HITACHI executes this: there is no rule for run.display-numbers,  | shown |
| 275-HITACHI64 | run | 1 |  | M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 M.cbl:11:9: it is not known how HITACHI64 executes this: there is no rule for run.display-numbers, and SHOWN is | yes |
| 275-HITACHI64 | compiled | 1 |  | [compile] M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 M.cbl:11:9: it is not known how HITACHI64 executes this: there is no rule for run.display-numbers, an | yes |
| 275-HITACHI64 | Java | 1 |  | [java] M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 M.cbl:11:9: it is not known how HITACHI64 executes this: there is no rule for run.display-numbers, and S | yes |
| 275-HITACHI64 | check --for | 1 |  | run.program.not-executable: not supported: RATE has the picture +9.9(3)E+99; URR070: it is not known how HITACHI64 executes this: there is no rule for run.display-numbers | shown |
| 275-IBM | run | 1 |  | M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 | yes |
| 275-IBM | compiled | 1 |  | [compile] M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 | yes |
| 275-IBM | Java | 1 |  | [java] M.cbl:5:1: not supported: RATE has the picture +9.9(3)E+99 | yes |
| 275-IBM | check --for | 1 |  | run.program.not-executable: not supported: RATE has the picture +9.9(3)E+99 | shown |
| 275-comp1-HITACHI | run | 0 | a / |  | the case is wrong: exit 0, expected not 0; output 'a\n', expected ''; not told: run.floating-point |
| 275-comp1-HITACHI | compiled | 0 | a / |  | the case is wrong: exit 0, expected not 0; output 'a\n', expected ''; not told: run.floating-point |
| 275-comp1-HITACHI | Java | 0 | a / |  | the case is wrong: exit 0, expected not 0; output 'a\n', expected ''; not told: run.floating-point |
| 275-comp1-HITACHI64 | run | 0 | a / |  | the case is wrong: exit 0, expected not 0; output 'a\n', expected ''; not told: run.floating-point |
| 275-comp1-HITACHI64 | compiled | 0 | a / |  | the case is wrong: exit 0, expected not 0; output 'a\n', expected ''; not told: run.floating-point |
| 275-comp1-HITACHI64 | Java | 0 | a / |  | the case is wrong: exit 0, expected not 0; output 'a\n', expected ''; not told: run.floating-point |
| 275-file | run | 1 |  | M.cbl:10:1: not supported: R has the picture +9.9(3)E+99 | yes |
| 275-file | compiled | 1 |  | [compile] M.cbl:10:1: not supported: R has the picture +9.9(3)E+99 | yes |
| 275-file | Java | 1 |  | [java] M.cbl:10:1: not supported: R has the picture +9.9(3)E+99 | yes |
| 275-file | check --for | 1 |  | run.program.not-executable: not supported: R has the picture +9.9(3)E+99 | shown |
| 275x-comp1-HITACHI | run | 1 |  | M.cbl:5:1: it is not known how HITACHI executes this: there is no rule for run.floating-point (3021-3-605-60, chapter 6, which is not done yet) | yes |
| 275x-comp1-HITACHI | compiled | 1 |  | [compile] M.cbl:5:1: it is not known how HITACHI executes this: there is no rule for run.floating-point (3021-3-605-60, chapter 6, which is not done yet) | yes |
| 275x-comp1-HITACHI | Java | 1 |  | [java] M.cbl:5:1: it is not known how HITACHI executes this: there is no rule for run.floating-point (3021-3-605-60, chapter 6, which is not done yet) | yes |
| 275x-comp1-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.floating-point (3021-3-605-60, cha | shown |
| 275x-comp1-HITACHI64 | run | 1 |  | M.cbl:5:1: it is not known how HITACHI64 executes this: there is no rule for run.floating-point (3021-3-605-60, chapter 6, which is not done yet) | yes |
| 275x-comp1-HITACHI64 | compiled | 1 |  | [compile] M.cbl:5:1: it is not known how HITACHI64 executes this: there is no rule for run.floating-point (3021-3-605-60, chapter 6, which is not done yet) | yes |
| 275x-comp1-HITACHI64 | Java | 1 |  | [java] M.cbl:5:1: it is not known how HITACHI64 executes this: there is no rule for run.floating-point (3021-3-605-60, chapter 6, which is not done yet) | yes |
| 275x-comp1-HITACHI64 | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.floating-point (3021-3-605-60, c | shown |

### 276

(a), (c) equal. **Different:** (b), the float as pattern, is refused before the run in all ways, not as URR061, but with `not yet: the external floating-point item A used as characters: no Micro Focus page tells it` and not with the text for `INSPECT` of design/mf-external-floating.md, line 252 (MFL-053), which cites the page that allows it (HRLHLHPDF90C). The words come from `crates/cobaltite-ir/src/strings.rs:88`.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 276a-MF | run | 1 |  | M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b | yes |
| 276a-MF | compiled | 1 |  | [compile] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b | yes |
| 276a-MF | Java | 1 |  | [java] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b | yes |
| 276a-MF | check --for | 1 |  | check.storage.shared: INSPECT with CX and C, which share storage: the manual calls the result undefined, and the run stops here by; run.program.not-executable: not yet: I | shown |
| 276b-MF | run | 1 |  | M.cbl:12:31: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | no: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b |
| 276b-MF | compiled | 1 |  | [compile] M.cbl:12:31: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | no: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b |
| 276b-MF | Java | 1 |  | [java] M.cbl:12:31: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | no: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b |
| 276b-MF | check --for | 1 |  | run.program.not-executable: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | shown |
| 276a-IBM | run | 1 |  | M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM | compiled | 1 |  | [compile] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM | Java | 1 |  | [java] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276c-MF | run | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-MF | compiled | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-MF | Java | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-MF | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-MF | lint | 0 |  |  | shown |
| 276c-IBM | run | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-IBM | compiled | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-IBM | Java | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-IBM | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-IBM | lint | 0 |  |  | shown |
| 276a-MF-ung | run | 1 |  | M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b | yes |
| 276a-MF-ung | compiled | 1 |  | [compile] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b | yes |
| 276a-MF-ung | Java | 1 |  | [java] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b | yes |
| 276a-MF-ung | check --for | 1 |  | check.storage.shared: INSPECT with CX and C, which share storage: the manual calls the result undefined, and the run stops here by; run.program.not-executable: not yet: I | shown |
| 276b-MF-ung | run | 1 |  | M.cbl:12:31: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | no: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b |
| 276b-MF-ung | compiled | 1 |  | [compile] M.cbl:12:31: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | no: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b |
| 276b-MF-ung | Java | 1 |  | [java] M.cbl:12:31: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | no: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b |
| 276b-MF-ung | check --for | 1 |  | run.program.not-executable: not yet: the external floating-point item A used as characters: no Micro Focus page tells it | shown |
| 276a-IBM-ung | run | 1 |  | M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM-ung | compiled | 1 |  | [compile] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM-ung | Java | 1 |  | [java] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276c-MF-ung | run | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-MF-ung | compiled | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-MF-ung | Java | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-MF-ung | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-MF-ung | lint | 0 |  |  | shown |
| 276c-IBM-ung | run | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-IBM-ung | compiled | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-IBM-ung | Java | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-IBM-ung | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-IBM-ung | lint | 0 |  |  | shown |
| g276c-MF | graph | 0 |  | graph of 31 lines | shown |
| g276c-IBM | graph | 0 |  | graph of 31 lines | shown |

### 277

Equal with sequential files in Hitachi and with the guide example in MF. The case is wrong in one point: `ORGANIZATION LINE SEQUENTIAL` is not done for Hitachi (`run.files.line-sequential`, design/hitachi-execution.md, lines 131 and 323), so those programs are refused; no file and no variable is touched.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 277b | run | 0 | dd: 00 / ONE / list: 00 / TWO / made / none: 35 / ext: 00 / DOL / |  | yes |
| 277b | compiled | 0 | dd: 00 / ONE / list: 00 / TWO / made / none: 35 / ext: 00 / DOL / |  | yes |
| 277b | Java | 0 | dd: 00 / ONE / list: 00 / TWO / made / none: 35 / ext: 00 / DOL / |  | yes |
| 277a-dollar-seq | run | 0 | 00 / |  | yes |
| 277a-dollar-seq | compiled | 0 | 00 / |  | yes |
| 277a-dollar-seq | Java | 0 | 00 / |  | yes |
| 277a-dollar-line | run | 1 |  | M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file $FILE1: None, expected 'NEW\n' |
| 277a-dollar-line | compiled | 1 |  | [compile] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file $FILE1: None, expected 'NEW\n' |
| 277a-dollar-line | Java | 1 |  | [java] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file $FILE1: None, expected 'NEW\n' |
| 277a-space-seq | run | 0 | 00 / |  | yes |
| 277a-space-seq | compiled | 0 | 00 / |  | yes |
| 277a-space-seq | Java | 0 | 00 / |  | yes |
| 277a-space-line | run | 1 |  | M.cbl:6:33: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-space-line | compiled | 1 |  | [compile] M.cbl:6:33: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-space-line | Java | 1 |  | [java] M.cbl:6:33: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-item-seq | run | 0 | 00 / |  | yes |
| 277a-item-seq | compiled | 0 | 00 / |  | yes |
| 277a-item-seq | Java | 0 | 00 / |  | yes |
| 277a-item-line | run | 1 |  | M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-item-line | compiled | 1 |  | [compile] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-item-line | Java | 1 |  | [java] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-nul-seq | run | 0 | 00 / |  | yes |
| 277a-nul-seq | compiled | 0 | 00 / |  | yes |
| 277a-nul-seq | Java | 0 | 00 / |  | yes |
| 277a-nul-line | run | 1 |  | M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-nul-line | compiled | 1 |  | [compile] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-nul-line | Java | 1 |  | [java] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file f.dat: None, expected 'NEW\n' |
| 277a-STDOUT-seq | run | 0 | 00 / |  | yes |
| 277a-STDOUT-seq | compiled | 0 | 00 / |  | yes |
| 277a-STDOUT-seq | Java | 0 | 00 / |  | yes |
| 277a-STDOUT-line | run | 1 |  | M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file STDOUT: None, expected 'NEW\n' |
| 277a-STDOUT-line | compiled | 1 |  | [compile] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file STDOUT: None, expected 'NEW\n' |
| 277a-STDOUT-line | Java | 1 |  | [java] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file STDOUT: None, expected 'NEW\n' |
| 277a-stdout-seq | run | 0 | 00 / |  | yes |
| 277a-stdout-seq | compiled | 0 | 00 / |  | yes |
| 277a-stdout-seq | Java | 0 | 00 / |  | yes |
| 277a-stdout-line | run | 1 |  | M.cbl:6:31: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file stdout: None, expected 'NEW\n' |
| 277a-stdout-line | compiled | 1 |  | [compile] M.cbl:6:31: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file stdout: None, expected 'NEW\n' |
| 277a-stdout-line | Java | 1 |  | [java] M.cbl:6:31: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | the case is wrong: exit 1, expected 0; output '', expected '00\n'; file stdout: None, expected 'NEW\n' |
| 277a-ext | run | 1 |  | M.cbl:6:34: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | shown |
| 277a-ext | compiled | 1 |  | [compile] M.cbl:6:34: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | shown |
| 277a-ext | Java | 1 |  | [java] M.cbl:6:34: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | shown |
| 277a-norules | run | 1 |  | M.cbl:6:8: it is not known how HITACHI64 executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.file | yes |
| 277a-norules | compiled | 1 |  | [compile] M.cbl:6:8: it is not known how HITACHI64 executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area | yes |
| 277a-norules | Java | 1 |  | [java] M.cbl:6:8: it is not known how HITACHI64 executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, r | yes |

### 278

Equal. `MF:VC-4.0` and `VC-5.0` need `--rules MF`, which the case does not name; without it both are refused for their storage rules (exit 2).

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 278a-MF-USING | run | 0 | [abc] / |  | yes |
| 278a-MF-USING | compiled | 0 | [abc] / |  | yes |
| 278a-MF-USING | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278a-MF-USING | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 278a-HITACHI-USING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supported: P, wh | yes |
| 278a-HITACHI-USING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not suppor | yes |
| 278a-HITACHI-USING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supported | yes |
| 278a-HITACHI-USING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi pr; run.program.not-executable: not suppor | shown |
| 278a-HITACHI64-USING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supported: P,  | yes |
| 278a-HITACHI64-USING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supp | yes |
| 278a-HITACHI64-USING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not support | yes |
| 278a-HITACHI64-USING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi ; run.program.not-executable: not suppor | shown |
| 278a-HITACHI-USING-alone | run | 1 |  | M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-HITACHI-USING-alone | compiled | 1 |  | [compile] M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-HITACHI-USING-alone | Java | 1 |  | [java] M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-MF-CHAINING | run | 0 | [abc] / |  | yes |
| 278a-MF-CHAINING | compiled | 0 | [abc] / |  | yes |
| 278a-MF-CHAINING | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278a-MF-CHAINING | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 278a-HITACHI-CHAINING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supported: PROCE | yes |
| 278a-HITACHI-CHAINING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not suppor | yes |
| 278a-HITACHI-CHAINING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supported | yes |
| 278a-HITACHI-CHAINING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi pr; run.program.not-executable: not suppor | shown |
| 278a-HITACHI64-CHAINING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supported: PRO | yes |
| 278a-HITACHI64-CHAINING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supp | yes |
| 278a-HITACHI64-CHAINING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not support | yes |
| 278a-HITACHI64-CHAINING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi ; run.program.not-executable: not suppor | shown |
| 278a-HITACHI-CHAINING-alone | run | 1 |  | M.cbl:6:1: not supported: PROCEDURE DIVISION CHAINING P. M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-HITACHI-CHAINING-alone | compiled | 1 |  | [compile] M.cbl:6:1: not supported: PROCEDURE DIVISION CHAINING P. M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does no | yes |
| 278a-HITACHI-CHAINING-alone | Java | 1 |  | [java] M.cbl:6:1: not supported: PROCEDURE DIVISION CHAINING P. M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not t | yes |
| 278b-MF | run | 0 | operator / |  | yes |
| 278b-MF | compiled | 0 | operator / |  | yes |
| 278b-MF | Java | 1 |  | [java] M.cbl:16:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278b-MF | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 278b-HITACHI | run | 0 | not >= is the operator / not <> is logical / |  | yes |
| 278b-HITACHI | compiled | 0 | not >= is the operator / not <> is logical / |  | yes |
| 278b-HITACHI | Java | 0 | not >= is the operator / not <> is logical / |  | yes |
| 278b-HITACHI | check --for | 0 |  | nothing told | shown |
| g278a-MF-USING | graph | 0 |  | graph of 23 lines | shown |
| g278a-HITACHI-USING | graph | 0 |  | graph of 23 lines | shown |
| 278x-VC-4.0 | run | 1 |  | M.cbl:14:1: P cannot have ANY LENGTH: S is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); describe P w | yes |
| 278x-VC-4.0 | compiled | 1 |  | [compile] M.cbl:14:1: P cannot have ANY LENGTH: S is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); de | yes |
| 278x-VC-4.0 | Java | 1 |  | [java] M.cbl:14:1: P cannot have ANY LENGTH: S is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); descr | yes |
| 278x-VC-4.0 | check --for | 1 |  | run.program.not-executable: P cannot have ANY LENGTH: S is not in another program, where Micro Focus has it from Visual COBOL and | shown |
| 278x-VC-5.0 | run | 0 | [abc] / |  | yes |
| 278x-VC-5.0 | compiled | 0 | [abc] / |  | yes |
| 278x-VC-5.0 | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278x-VC-5.0 | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 278x-VC-4.0-contained | run | 0 | [abc] / |  | yes |
| 278x-VC-4.0-contained | compiled | 0 | [abc] / |  | yes |
| 278x-VC-4.0-contained | Java | 1 |  | [java] M.cbl:13:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278x-VC-4.0-contained | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |

### 279

Equal with the condition of the guide (`NOT >= 7 AND 3`). The condition of the case, `IF C0 NOT >= 7` with C0 = 5, is true with both readings, so it shows `wrong` rightly: the case is wrong. `format` keeps all words.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 279-HITACHI-as-written | run | 0 | wrong / not <> is logical / xPROGFUNCPROC / |  | the case is wrong: output 'wrong\nnot <> is logical\nxPROGFUNCPROC\n', expected 'not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n' |
| 279-HITACHI-as-written | compiled | 0 | wrong / not <> is logical / xPROGFUNCPROC / |  | the case is wrong: output 'wrong\nnot <> is logical\nxPROGFUNCPROC\n', expected 'not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n' |
| 279-HITACHI-as-written | Java | 0 | wrong / not <> is logical / xPROGFUNCPROC / |  | the case is wrong: output 'wrong\nnot <> is logical\nxPROGFUNCPROC\n', expected 'not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n' |
| 279-HITACHI | run | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI | compiled | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI | Java | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI | check --for | 0 |  | nothing told | shown |
| 279-HITACHI | check | 0 |  |  | yes |
| 279-HITACHI | lint | 0 |  |  | shown |
| 279-HITACHI64-as-written | run | 0 | wrong / not <> is logical / xPROGFUNCPROC / |  | the case is wrong: output 'wrong\nnot <> is logical\nxPROGFUNCPROC\n', expected 'not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n' |
| 279-HITACHI64-as-written | compiled | 0 | wrong / not <> is logical / xPROGFUNCPROC / |  | the case is wrong: output 'wrong\nnot <> is logical\nxPROGFUNCPROC\n', expected 'not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n' |
| 279-HITACHI64-as-written | Java | 0 | wrong / not <> is logical / xPROGFUNCPROC / |  | the case is wrong: output 'wrong\nnot <> is logical\nxPROGFUNCPROC\n', expected 'not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n' |
| 279-HITACHI64 | run | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI64 | compiled | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI64 | Java | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI64 | check --for | 0 |  | nothing told | shown |
| 279-HITACHI64 | check | 0 |  |  | yes |
| 279-HITACHI64 | lint | 0 |  |  | shown |
| 279-entry | run | 0 | 1 / E2 / F1 / G2 / |  | yes |
| 279-entry | compiled | 0 | 1 / E2 / F1 / G2 / |  | yes |
| 279-entry | Java | 1 |  | [java] M.cbl:20:11: not supported in Java yet: ENTRY E with USING (HRLHLHPDF902) | yes |
| 279-entry | check --for | 1 |  | run.program.not-executable: not supported in Java yet: ENTRY E with USING (HRLHLHPDF902) | shown |
| 279-entry | check | 0 |  |  | yes |
| 279-entry | lint | 0 |  |  | shown |
| g279-HITACHI | graph | 0 |  | graph of 50 lines | shown |
| g279-entry | graph | 0 |  | graph of 79 lines | shown |
| f279-HITACHI | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |
| f279-HITACHI64 | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |

### 280

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 280-MEAN-HITACHI | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-MEAN-HITACHI | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits  | yes |
| 280-MEAN-HITACHI | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of  | yes |
| 280-MEAN-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function | shown |
| 280-MEAN-HITACHI-ung | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-MEAN-HITACHI64 | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of inter | yes |
| 280-SQRT-HITACHI | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-SQRT-HITACHI | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits  | yes |
| 280-SQRT-HITACHI | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of  | yes |
| 280-SQRT-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function | shown |
| 280-SQRT-HITACHI-ung | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-SQRT-HITACHI64 | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of inter | yes |
| 280-SIN-HITACHI | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-SIN-HITACHI | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits  | yes |
| 280-SIN-HITACHI | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of  | yes |
| 280-SIN-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function | shown |
| 280-SIN-HITACHI-ung | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-SIN-HITACHI64 | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of inter | yes |
| 280-MAX-HITACHI | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-MAX-HITACHI | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits  | yes |
| 280-MAX-HITACHI | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of  | yes |
| 280-MAX-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function | shown |
| 280-MAX-HITACHI-ung | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of interme | yes |
| 280-MAX-HITACHI64 | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.arithmetic, and it has a function (3021-3-602-50, pp. 87 to 89, tells the digits of inter | yes |
| 280-MF-max | run | 0 | 2.0000 / |  | yes |
| 280-MF-max | compiled | 0 | 2.0000 / |  | yes |
| 280-MF-max | Java | 0 | 2.0000 / |  | yes |

### 281

Equal. The part of `three_ways` is read in the full test (below).

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 281-HITACHI | run | 1 |  | M.cbl:6:1: not supported: CHAIN "S" | yes |
| 281-HITACHI | compiled | 1 |  | [compile] M.cbl:6:1: not supported: CHAIN "S" | yes |
| 281-HITACHI | Java | 1 |  | [java] M.cbl:6:1: not supported: CHAIN "S" | yes |
| 281-HITACHI | check --for | 1 |  | run.program.not-executable: not supported: CHAIN "S" | shown |
| 281-HITACHI64 | run | 1 |  | M.cbl:6:1: not supported: CHAIN "S" | yes |
| 281-HITACHI64 | compiled | 1 |  | [compile] M.cbl:6:1: not supported: CHAIN "S" | yes |
| 281-HITACHI64 | Java | 1 |  | [java] M.cbl:6:1: not supported: CHAIN "S" | yes |
| 281-HITACHI64 | check --for | 1 |  | run.program.not-executable: not supported: CHAIN "S" | shown |
| 281-signed | run | 0 | -012 +012 012- / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 281-signed | compiled | 0 | -012 +012 012- / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 281-signed | Java | 1 |  | [java] M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without | yes |

### 282

Equal: the notice of UAR012 stands beside the refusal of `CHAIN` in run and check, and Java tells both errors of (b).

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 282a-fn-first | run | 1 |  | M.cbl:9:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: ho | yes |
| 282a-fn-first | compiled | 1 |  | [compile] M.cbl:9:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, u | yes |
| 282a-fn-first | Java | 1 |  | [java] M.cbl:9:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unkn | yes |
| 282a-fn-first | check --for | 1 |  | UAR012: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.a | shown |
| 282a-fn-first | check | 0 |  |  | yes |
| 282a-fn-first-ung | run | 1 |  | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 282a-fn-first-ung | compiled | 1 |  | [compile] M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF | yes |
| 282a-fn-first-ung | Java | 1 |  | [java] M.cbl:11:1: CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806) | yes |
| 282a-fn-first-ung | check --for | 1 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct; run.program.not-executable: CHAIN of M | yes |
| 282a-fn-first-ung | check | 0 |  |  | yes |
| 282a-chain-first | run | 1 |  | M.cbl:11:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: h | yes |
| 282a-chain-first | compiled | 1 |  | [compile] M.cbl:11:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf,  | yes |
| 282a-chain-first | Java | 1 |  | [java] M.cbl:11:13: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unk | yes |
| 282a-chain-first | check --for | 1 |  | UAR012: not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.a | shown |
| 282a-chain-first | check | 0 |  |  | yes |
| 282a-chain-first-ung | run | 1 |  | M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF" are righ | yes |
| 282a-chain-first-ung | compiled | 1 |  | [compile] M.cbl: warning: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric function with ARITHMETIC"MF | yes |
| 282a-chain-first-ung | Java | 1 |  | [java] M.cbl:9:10: CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806) | yes |
| 282a-chain-first-ung | check --for | 1 |  | UAR012: UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: how many of the 39 digits of an approximate numeric funct; run.program.not-executable: CHAIN of M | yes |
| 282a-chain-first-ung | check | 0 |  |  | yes |
| 282b | run | 1 |  | S.cbl:8:2: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and give it to V0 S.cbl:10:12: V0 cannot be given a value,  | yes |
| 282b | compiled | 1 |  | [compile] S.cbl:8:2: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and give it to V0 S.cbl:10:12: V0 cannot be given | yes |
| 282b | Java | 1 |  | [java] M.cbl:5:1: not supported in Java: CHAIN is not executed yet S.cbl:8:2: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of it | yes |
| 282b | check --for | 1 |  | check.data.value-place: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and gi; check.data.constant-item: V0 cannot be | yes |

### 283

Equal with a copybook which holds a comment. A copybook with `01 X.` (the case writes "copybook present with `01 X`") puts a data item before `IDENTIFICATION DIVISION`: Incomplete parse in all ways; the case does not say what is expected of it. `format` needs no change. The graph is of a project without expansion of COPY, so it warns of the copybook.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 283-present | run | 0 | M ABC after / |  | yes |
| 283-present | compiled | 0 | M ABC after / |  | yes |
| 283-present | Java | 1 |  | [java] M.cbl:9:1: not supported in Java: CHAIN is not executed yet | yes |
| 283-present | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 283-present | check | 0 |  |  | yes |
| 283-present | lint | 0 |  |  | yes |
| 283-missing | run | 1 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with --preproce | yes |
| 283-missing | compiled | 1 |  | [compile] M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with  | yes |
| 283-missing | Java | 1 |  | [java] M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with --p | yes |
| 283-missing | check --for | 1 |  | check.preprocessing.problem: Missing copybook "pre.cpy"; run.program.not-executable: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks | shown |
| 283-missing | check | 0 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" | shown |
| 283-missing | lint | 0 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" | shown |
| 283-nopid | run | 0 | M ABC after / |  | yes |
| 283-nopid | compiled | 0 | M ABC after / |  | yes |
| 283-nopid | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 283-nopid | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 283-nopid | check | 0 |  |  | yes |
| 283-data | run | 1 |  | M.cbl: error: 1:1: Incomplete parse. The text which could not be parsed starts at 1:1. Could not parse M.cbl | shown |
| 283-data | compiled | 1 |  | [compile] M.cbl: error: 1:1: Incomplete parse. The text which could not be parsed starts at 1:1. Could not parse M.cbl | shown |
| 283-data | Java | 1 |  | [java] M.cbl: error: 1:1: Incomplete parse. The text which could not be parsed starts at 1:1. Could not parse M.cbl | shown |
| 283-data | check --for | 1 |  | check.syntax.error: Incomplete parse. The text which could not be parsed starts at 1:1.; check.syntax.unparsable: Could not parse M.cbl | shown |
| 283-data | check | 1 |  | M.cbl: error: 1:1: Incomplete parse. The text which could not be parsed starts at 1:1. Could not parse M.cbl | shown |
| 283-contained | run | 1 |  | M.cbl:6:1: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | yes |
| 283-contained | compiled | 1 |  | [compile] M.cbl:6:1: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | yes |
| 283-contained | Java | 1 |  | [java] M.cbl:6:1: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | yes |
| 283-contained | check --for | 1 |  | run.program.not-executable: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | shown |
| g283-present | graph | 0 |  | graph of 30 lines | shown |
| g283-missing | graph | 0 |  | graph of 30 lines | shown |
| f283-present | format | 0 | TOKENS SAME (0 changed) | 1 files, 0 changed, 0 not formatted | yes |
| 283x-comment | run | 0 | M ABC after / |  | yes |
| 283x-comment | compiled | 0 | M ABC after / |  | yes |
| 283x-comment | Java | 1 |  | [java] M.cbl:9:1: not supported in Java: CHAIN is not executed yet | yes |
| 283x-data-alone | run | 1 |  | M.cbl: error: 1:1: Incomplete parse. The text which could not be parsed starts at 1:1. Could not parse M.cbl | shown |
| 283x-data-alone | check | 1 |  | M.cbl: error: 1:1: Incomplete parse. The text which could not be parsed starts at 1:1. Could not parse M.cbl | shown |

### 284

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 284-names | run | 0 | PROG / PROC / FUNC / UNDE / same / |  | yes |
| 284-names | compiled | 0 | PROG / PROC / FUNC / UNDE / same / |  | yes |
| 284-names | Java | 0 | PROG / PROC / FUNC / UNDE / same / |  | yes |
| 284-names | check --for | 0 |  | nothing told | shown |
| 284-names | check | 0 |  |  | yes |
| 284-names | lint | 0 |  |  | shown |
| 284-names-missing | run | 1 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with --preproce | yes |
| 284-names-missing | compiled | 1 |  | [compile] M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with  | yes |
| 284-names-missing | Java | 1 |  | [java] M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with --p | yes |
| 284-names-missing | check --for | 1 |  | check.preprocessing.problem: Missing copybook "pre.cpy"; run.program.not-executable: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks | shown |
| 284-names-missing | check | 0 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" | shown |
| 284-names-missing | lint | 0 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" | shown |
| 284-names-copy-inside | run | 0 | PROG / PROC / FUNC / UNDE / same / |  | yes |
| 284-names-copy-inside | compiled | 0 | PROG / PROC / FUNC / UNDE / same / |  | yes |
| 284-names-copy-inside | Java | 0 | PROG / PROC / FUNC / UNDE / same / |  | yes |
| 284-entry | run | 0 | 1 / E2 / F1 / G2 / |  | yes |
| 284-entry | compiled | 0 | 1 / E2 / F1 / G2 / |  | yes |
| 284-entry | Java | 1 |  | [java] M.cbl:21:11: not supported in Java yet: ENTRY E with USING (HRLHLHPDF902) | yes |
| 284-entry | check --for | 1 |  | run.program.not-executable: not supported in Java yet: ENTRY E with USING (HRLHLHPDF902) | shown |
| 284-entry | check | 0 |  |  | yes |
| 284-entry | lint | 0 |  |  | shown |
| 284-entry-none | run | 0 | S / E / F / G / |  | yes |
| 284-entry-none | compiled | 0 | S / E / F / G / |  | yes |
| 284-entry-none | Java | 0 | S / E / F / G / |  | yes |
| g284-names | graph | 0 |  | graph of 105 lines | shown |
| g284-entry | graph | 0 |  | graph of 81 lines | shown |
| f284-names | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |
| f284-entry | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |

### 285

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 285-float | run | 1 |  | M.cbl:12:12: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out) | yes |
| 285-float | compiled | 1 |  | [compile] M.cbl:12:12: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out) | yes |
| 285-float | Java | 1 |  | [java] M.cbl:12:12: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out) | yes |
| 285-float | check --for | 1 |  | run.program.not-executable: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point i | yes |
| 285-none | run | 0 | Q  / |  | yes |
| 285-none | compiled | 0 | Q  / |  | yes |
| 285-none | Java | 0 | Q  / |  | yes |
| 285-none | check --for | 0 |  | nothing told | shown |
| 285-float-repl | run | 1 |  | M.cbl:12:12: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out) | yes |
| 285-float-repl | compiled | 1 |  | [compile] M.cbl:12:12: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out) | yes |
| 285-float-repl | Java | 1 |  | [java] M.cbl:12:12: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out) | yes |
| 285-float-repl | check --for | 1 |  | run.program.not-executable: not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point i | yes |
| 285-none-repl | run | 0 | QW / |  | yes |
| 285-none-repl | compiled | 0 | QW / |  | yes |
| 285-none-repl | Java | 0 | QW / |  | yes |
| 285-none-repl | check --for | 0 |  | nothing told | shown |
| 285-g2 | run | 1 |  | M.cbl:8:2: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and give it to V0 M.cbl:11:12: V0 cannot be given a value,  | yes |
| 285-g2 | compiled | 1 |  | [compile] M.cbl:8:2: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and give it to V0 M.cbl:11:12: V0 cannot be given | yes |
| 285-g2 | Java | 1 |  | [java] M.cbl:8:2: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and give it to V0 M.cbl:11:12: V0 cannot be given a  | yes |
| 285-g2 | check --for | 1 |  | check.data.value-place: V1 cannot have VALUE, as it redefines V0 (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out of its type, and gi; check.data.constant-item: V0 cannot be | yes |

### 289

Equal; coverage below.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 289-F-only | run | 3 | before / | M.cbl:15:1: not supported: the file $F, with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then "$F" and does not search f | yes |
| 289-F-only | compiled | 3 | before / | M.cbl:15:1: not supported: the file $F, with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then "$F" and does not search f | yes |
| 289-F-only | Java | 3 | before / | M.cbl:15:1: not supported: the file $F, with $, as F is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_F then "$F" and does not search f | yes |
| 289-alone | run | 3 | before / | M.cbl:15:1: not supported: the file $, with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 ta | yes |
| 289-alone | compiled | 3 | before / | M.cbl:15:1: not supported: the file $, with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 ta | yes |
| 289-alone | Java | 3 | before / | M.cbl:15:1: not supported: the file $, with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 ta | yes |
| 289-list | run | 3 | before / | M.cbl:15:1: not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not su | yes |
| 289-list | compiled | 3 | before / | M.cbl:15:1: not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not su | yes |
| 289-list | Java | 3 | before / | M.cbl:15:1: not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not su | yes |
| 289-cobdata | run | 3 | before / | M.cbl:15:1: not supported: the file F, whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set: the pages do not tell whether | yes |
| 289-cobdata | compiled | 3 | before / | M.cbl:15:1: not supported: the file F, whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set: the pages do not tell whether | yes |
| 289-cobdata | Java | 3 | before / | M.cbl:15:1: not supported: the file F, whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set: the pages do not tell whether | yes |
| 289-empty | run | 3 | before / | M.cbl:15:1: not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does | yes |
| 289-empty | compiled | 3 | before / | M.cbl:15:1: not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does | yes |
| 289-empty | Java | 3 | before / | M.cbl:15:1: not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does | yes |

### 290

Equal; the graph has no write of V1; coverage below.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 290 | run | 0 | Q  / T / eq / S / |  | yes |
| 290 | compiled | 0 | Q  / T / eq / S / |  | yes |
| 290 | Java | 0 | Q  / T / eq / S / | M.cbl:23:1: note: this can call S. Programs which were not given are not found | yes |
| 290 | check --for | 0 |  | nothing told | shown |
| g290 | graph | 0 |  | graph of 88 lines | shown |

### 293

Equal. `DISPLAY` of a number is refused for Hitachi by URR070, so the program moves the counters to edited items, or runs with `URR070=unguaranteed`.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 293-HITACHI | run | 0 | 4 0 / |  | yes |
| 293-HITACHI | compiled | 0 | 4 0 / |  | yes |
| 293-HITACHI | Java | 0 | 4 0 / |  | yes |
| 293-HITACHI | check --for | 0 |  | nothing told | shown |
| 293-HITACHI | lint | 0 |  |  | shown |
| 293-HITACHI-as-written | run | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written | compiled | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written | Java | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64 | run | 0 | 4 0 / |  | yes |
| 293-HITACHI64 | compiled | 0 | 4 0 / |  | yes |
| 293-HITACHI64 | Java | 0 | 4 0 / |  | yes |
| 293-HITACHI64 | check --for | 0 |  | nothing told | shown |
| 293-HITACHI64 | lint | 0 |  |  | shown |
| 293-HITACHI64-as-written | run | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64-as-written | compiled | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64-as-written | Java | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-IBM-item | run | 3 |  | M.cbl:10:1: not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined:  | yes |
| 293-IBM-item | compiled | 3 |  | M.cbl:10:1: not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined:  | yes |
| 293-IBM-item | Java | 3 |  | M.cbl:10:1: not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined:  | yes |
| 293-IBM-item | check --for | 0 |  | check.storage.shared: INSPECT with PP and SS, which share storage: the manual calls the result undefined, and the run stops here b | shown |
| 293-MF-item | run | 0 | 40 / |  | yes |
| 293-MF-item | compiled | 0 | 40 / |  | yes |
| 293-MF-item | Java | 0 | 40 / |  | yes |
| 293-MF-item | check --for | 0 |  | nothing told | shown |
| 293-HITACHI-ung | run | 0 | 4 0 / |  | yes |
| 293-HITACHI-ung | compiled | 0 | 4 0 / |  | yes |
| 293-HITACHI-ung | Java | 0 | 4 0 / |  | yes |
| 293-HITACHI-ung | check --for | 0 |  | nothing told | shown |
| 293-HITACHI-ung | lint | 0 |  |  | shown |
| 293-HITACHI-as-written-ung | run | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written-ung | compiled | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written-ung | Java | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64-ung | run | 0 | 4 0 / |  | yes |
| 293-HITACHI64-ung | compiled | 0 | 4 0 / |  | yes |
| 293-HITACHI64-ung | Java | 0 | 4 0 / |  | yes |
| 293-HITACHI64-ung | check --for | 0 |  | nothing told | shown |
| 293-HITACHI64-ung | lint | 0 |  |  | shown |
| 293-HITACHI64-as-written-ung | run | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64-as-written-ung | compiled | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64-as-written-ung | Java | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-IBM-item-ung | run | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 293-IBM-item-ung | compiled | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 293-IBM-item-ung | Java | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 293-IBM-item-ung | check --for | 0 |  | check.storage.shared: INSPECT with PP and SS, which share storage: the manual calls the result undefined, and the run stops here b | shown |
| 293-MF-item-ung | run | 0 | 40 / |  | yes |
| 293-MF-item-ung | compiled | 0 | 40 / |  | yes |
| 293-MF-item-ung | Java | 0 | 40 / |  | yes |
| 293-MF-item-ung | check --for | 0 |  | nothing told | shown |
| g293-HITACHI | graph | 0 |  | graph of 49 lines | shown |

### 294

Equal with the areas of the pages. `CALL "CBLDCRPC" USING` the float itself (294-item, the literal text of the case) is refused as too short (UTP005): 10 bytes instead of 13.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 294 | run | 0 | 00000 / 00000 HELLO      / 00125000 / 00125000 / 00002500 / 00000 / |  | yes |
| 294 | compiled | 0 | 00000 / 00000 HELLO      / 00125000 / 00125000 / 00002500 / 00000 / |  | yes |
| 294 | Java | 3 |  | M.cbl:22:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it M.cbl:46:1: n | yes |
| 294 | check --for | 0 |  | nothing told | shown |
| 294-group | run | 0 | 00000 / 00000 HELLO      / 00125000 / 00000 / |  | yes |
| 294-group | compiled | 0 | 00000 / 00000 HELLO      / 00125000 / 00000 / |  | yes |
| 294-group | Java | 3 |  | M.cbl:23:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 294-item | run | 3 |  | M.cbl:16:1: FL has 10 bytes, but the request code and the status code of CALL 'CBLDCRPC' (PCBL0027) needs 13 (UTP005 unspecified.opentp1.parameter-too-short, undefined: a | shown |
| 294-item | compiled | 3 |  | M.cbl:16:1: FL has 10 bytes, but the request code and the status code of CALL 'CBLDCRPC' (PCBL0027) needs 13 (UTP005 unspecified.opentp1.parameter-too-short, undefined: a | shown |
| 294-item | Java | 3 |  | M.cbl:16:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | shown |

### 295

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 295 | run | 3 | 00000 / | OpenTP1: the process of the service group SVGRP starts without its main program: what that does before CBLDCRSV('MAINLOOP') (PCBL0029) is not executed M.cbl:23:1: not sup | yes |
| 295 | compiled | 3 |  | not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do n | yes |
| 295 | Java | 1 |  | [java] SV.cbl:9:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 295 | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 295 | lint | 0 |  |  | shown |
| 295-cobol | run | 0 | IN / |  | yes |
| 295-cobol | compiled | 0 | IN / |  | yes |
| 295-cobol | Java | 1 |  | [java] SV.cbl:9:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 295-HITACHI | run | 1 |  | M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte first, | yes |
| 295-HITACHI | compiled | 1 |  | [compile] M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest b | yes |
| 295-HITACHI | Java | 1 |  | [java] M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte | yes |
| 295-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Wi; run.program.not-executable: it is not  | shown |
| g295 | graph | 0 |  | graph of 83 lines | shown |

### 296

Equal. `ADDRESS OF PROGRAM "CBLDCRPC"` (no expected text in the case) stops the run: a routine of the run-time system has no address here.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 296-pointer | run | 3 | set / | M.cbl:15:1: warning: SET ... TO ENTRY "CBLDCRPC", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run M.cbl:17:1 | yes |
| 296-pointer | compiled | 3 | set / | M.cbl:15:1: warning: SET ... TO ENTRY "CBLDCRPC", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run M.cbl:17:1 | yes |
| 296-pointer | Java | 3 |  | M.cbl:15:1: warning: SET ... TO ENTRY "CBLDCRPC", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run M.cbl:17:1 | yes |
| 296-pointer | check --for | 0 |  | run.program.routine-address: SET ... TO ENTRY "CBLDCRPC", a routine of the run-time system, which no pointer can call in Cobaltite | shown |
| 296-name | run | 0 | 00000 / T / S / |  | yes |
| 296-name | compiled | 0 | 00000 / T / S / |  | yes |
| 296-name | Java | 3 |  | M.cbl:19:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 296-name | check --for | 0 |  | nothing told | shown |
| 296-address | run | 3 |  | M.cbl:18:1: not supported: ADDRESS OF PROGRAM "CBLDCRPC", a routine of the run-time system, which no pointer can call in Cobaltite. So there is no address to give | shown |
| 296-address | compiled | 3 |  | M.cbl:18:1: not supported: ADDRESS OF PROGRAM "CBLDCRPC", a routine of the run-time system, which no pointer can call in Cobaltite. So there is no address to give | shown |
| 296-address | Java | 3 |  | M.cbl:20:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | shown |

### 297

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 297 | run | 0 | M 00 hi  / T 00 hi  / |  | yes |
| 297 | compiled | 0 | M 00 hi  / T 00 hi  / |  | yes |
| 297 | Java | 1 |  | [java] M.cbl:18:1: not supported in Java: CHAIN is not executed yet | yes |
| 297 | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 297-open | run | 0 | M 00 hi  / 00 / T 00 hi  / |  | yes |
| 297-open | compiled | 0 | M 00 hi  / 00 / T 00 hi  / |  | yes |
| 297-open | Java | 1 |  | [java] M.cbl:17:1: not supported in Java: CHAIN is not executed yet | yes |
| 297-list | run | 0 | 00 / T 00 NEW / |  | yes |
| 297-list | compiled | 0 | 00 / T 00 NEW / |  | yes |
| 297-list | Java | 1 |  | [java] M.cbl:18:1: not supported in Java: CHAIN is not executed yet | yes |
| 297-none | run | 0 | 35 / |  | yes |
| 297-none | compiled | 0 | 35 / |  | yes |
| 297-none | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: CHAIN is not executed yet | yes |

### 298

Equal with `--dialect MF`. With `MF:OC-4.1`, as the case writes, ANY LENGTH is refused, as Object COBOL 4.1 does not have it.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 298 | run | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298 | compiled | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298 | Java | 1 |  | [java] M.cbl:30:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:51:1: not supported in Java: P, whose length | yes |
| 298 | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 298-oc | run | 1 |  | M.cbl:30:1: P cannot have ANY LENGTH: W is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); describe P w | shown |
| 298-oc | compiled | 1 |  | [compile] M.cbl:30:1: P cannot have ANY LENGTH: W is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); de | shown |
| 298-oc | Java | 1 |  | [java] M.cbl:30:1: P cannot have ANY LENGTH: W is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); descr | shown |
| 298-list | run | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298-list | compiled | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298-list | Java | 1 |  | [java] M.cbl:30:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:51:1: not supported in Java: P, whose length | yes |
| 298-none | run | 0 | 35 / |  | yes |
| 298-none | compiled | 0 | 35 / |  | yes |
| 298-none | Java | 0 | 35 / |  | yes |
