# B306: results of the integration cases

Final tree 5d88baf43 (batch306), worktree `/home/demo/Workspaces/koopa-rs-b306it`, detached and clean, 2026-12-31. All programs of the cases were run again on it, not only the corrected ones. The results on 7dddcfa81 are in `logs/B306-it/results-7dddcfa81.md`.

## Runs beside the full test

| Run | Command | Result |
| --- | --- | --- |
| ODBC suite | `bash tools/odbc-test.sh --no-fail-fast` (messages of `sql.rs` and `to_odbc.rs` changed) | exit 0; 37 (description) + 99 (interp) passed, 0 failed, nothing skipped |
| Cost test | on 7dddcfa81 only: `cargo test --locked --release -p cobaltite-cli --test graph_cases -- --ignored --nocapture cost_of_items_which_a_count_moves` | 1 passed; 300 items at most 1.61 times (bound 2.5), 382 MB; 3000 items at most 1.23 times (bound 1.5) |
| Precheck | `tools/dev/precheck.sh main` | **not green** on i-055ba96c4ac00b4df (a first run was lost with its Spot machine). commit, check, clippy, rules, results ok. **text red, for a reason in the docs:** `option-effects.md` changed in zh and ja only; the English page (lines 421 to 424) had the point already, but it says that items with these usages are refused, zh and ja still that they are uncertain (不确定, 不確か). tests and notes red because the disk of the machine was full (`No space left on device`): 39 binaries of cli, core, description, interp and ir ended with 0 failed (cli 714, core 86, description 112, interp 976, ir 25 passed), `cobaltite-java --test sql` failed for lack of space, and lint, llvm, native, parser, rules, runtime and semantics were not built. All these are green in the full test of the same tree; `precheck.py notes main` ends with 0 on the development machine |
| Programs of the cases | `logs/B306-it/programs/ways.py`, `cov.py` | 936 rows, 713 with an expected result: 695 equal, 4 different (`check --for` of 264 and 266, T1305), 14 where the case is wrong (301, 302). Beside them 6 of 6 ODBC runs and 12 of 12 coverage runs as expected |

## Cases

| Case | Result |
| --- | --- |
| 261, 262, 265, 267, 268, 270 to 285, 287 to 290, 293 to 298 | equal |
| 263 | equal by reading: the sentence on the missing pages is gone, `execution.md` lists what is refused (`OPEN`, `SET`, `WAIT`, `START`, the five groups of routines), `oo-micro-focus.md` links to it, `README.md` and `methods.md` tell the refusal in a method; en, zh and ja alike. The docs tests are green |
| 264, 266 | equal in run, compiled and Java; `check --for` does not tell the refusal of `CHAIN USING` (T1305) |
| 301, 302 | equal with valid programs (301x, 302x); the text of the cases has to be corrected |
| 269, 281 (three_ways), 286, 291, 292, 299, 300 | driven by suites: green in the full test, see below |

## Cases which a suite drives

Read in `~/.cobaltite/logs/pm-20261231-170448`, the full test of the same tree (250ffe0ac), `pm_green=yes`, no failed test.

| Case | Test | State |
| --- | --- | --- |
| 263, 299 | `docs_contents` 3, `manual_pages` 3, `design_cases` 5, `unspecified` (Java 2, rules 26, cli 23), `guide_chains` 1, `file_cases` 39, `hitachi_cases` 8, `arithmetic_cases` 21 | green |
| 269, 287 | `sql` of interp 515 and of Java 559 | green |
| 281 | `three_ways` 32 | green, and it ended: 57600 programs, 26431 compiled, 22299 in Java, 2383 differ, each with its line; 32 programs without an end and 11 not the same twice have nothing to compare with |
| 286 | `coverage_of_java_is_that_of_run` | green; the log has no counts, so the numbers which the case asks for are not confirmed |
| 288, 289, 290 | `jacoco` 17 | green |
| 291 | `library_routines` 20, `library_routines_java` 5 | green |
| 292 | `data_cases` 58 | green |
| 295, 296 | `opentp1` 122 | green |
| 300 | the full test | green; the Windows run comes after the push |

## Coverage and ODBC runs

`run --coverage` against `coverage jacoco --record`: 287 (two levels), 288 AVERAGE and ROOT at unguaranteed, 289 (guide example and three refusals), 290: 9 of 9 without a wrong line, the same output and exit; 288 ROOT at the default, SINE and 290 with a name in an item have no class and are refused with the words of the guide. Through ODBC (PostgreSQL) 268, 268-ung, 270-select, 270-execsp, 270-table and 271: 6 of 6 equal.

## Programs

Each program lies in `logs/B306-it/programs/cases_b306.py`, `cases2.py`, `cases3.py` or `cases4.py` under its id. Command of a row: `cobaltite run|compile|java|check --json --for run,compile,java|lint|format <options of the program> --format FREE M.cbl`; the graph with `cobaltite analyze --compress none --project . -o out`. "shown": the case gives no expected text. The rows with `g`, `f` or `k` in front of the number are graph, `format` and check of that program.


### 261

MF equal; Java refuses `[opentp1]`. HITACHI and HITACHI64 are refused for `run.program-names` (and `run.binary-byte-order`, where no rule file gives it), as `hitachi.md` tells now in en, zh and ja: OpenTP1 calls are refused, run with the rules of another dialect. That sentence links to `input/README.md#opentp1`, which itself names no dialect.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 261a | run | 0 | 00000 / 00000 / |  | yes |
| 261a | compiled | 0 | 00000 / 00000 / |  | yes |
| 261a | Java | 3 |  | M.cbl:14:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 261a | check --for | 0 |  | nothing told | shown |
| 261a2 | run | 0 | 00000 / 00000 / |  | yes |
| 261a2 | compiled | 0 | 00000 / 00000 / |  | yes |
| 261a2 | Java | 3 |  | M.cbl:14:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 261b-HITACHI | run | 1 |  | M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte first, | yes |
| 261b-HITACHI | compiled | 1 |  | [compile] M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest b | yes |
| 261b-HITACHI | Java | 1 |  | [java] M.cbl:9:2: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte | yes |
| 261b-HITACHI | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.binary-byte-order (on Linux and Wi; run.program.not-executable: it is not  | shown |
| 261c-HITACHI | run | 1 |  | M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known how big | yes |
| 261c-HITACHI | compiled | 1 |  | [compile] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not kno | yes |
| 261c-HITACHI | Java | 1 |  | [java] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known  | yes |
| 261b-HITACHI64 | run | 1 |  | M.cbl:9:2: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte firs | yes |
| 261b-HITACHI64 | compiled | 1 |  | [compile] M.cbl:9:2: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest | yes |
| 261b-HITACHI64 | Java | 1 |  | [java] M.cbl:9:2: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and Windows BINARY, COMP and COMP-4 have the lowest by | yes |
| 261b-HITACHI64 | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.binary-byte-order (on Linux and ; run.program.not-executable: it is not  | shown |
| 261c-HITACHI64 | run | 1 |  | M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known how big | yes |
| 261c-HITACHI64 | compiled | 1 |  | [compile] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not kno | yes |
| 261c-HITACHI64 | Java | 1 |  | [java] M.cbl:14:1: it is not known how big executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:17:1: it is not known  | yes |

### 262

Equal: `CHAIN` is refused before anything is shown, after `OPEN`, in a transaction and where only the target uses OpenTP1; `calls.md` and `input/README.md` quote the message in three languages.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 262a | run | 3 |  | M.cbl:16:1: not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 proces | yes |
| 262a | compiled | 3 |  | M.cbl:16:1: not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 proces | yes |
| 262a | Java | 1 |  | [java] M.cbl:16:1: not supported in Java: CHAIN is not executed yet | yes |
| 262a | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 262b | run | 3 |  | M.cbl:23:1: not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 proces | yes |
| 262b | compiled | 3 |  | M.cbl:23:1: not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 proces | yes |
| 262b | Java | 1 |  | [java] M.cbl:23:1: not supported in Java: CHAIN is not executed yet | yes |
| 262c | run | 3 |  | M.cbl:6:1: not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process | yes |
| 262c | compiled | 3 |  | M.cbl:6:1: not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process | yes |
| 262c | Java | 1 |  | [java] M.cbl:6:1: not supported in Java: CHAIN is not executed yet | yes |

### 264

run, compiled and Java equal. `check --for` tells only the refusal of Java (T1305).

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 264a | run | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264a | compiled | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264a | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 264a | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile (T1305) |
| 264b | run | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264b | compiled | 3 |  | M.cbl:8:1: not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F) | yes |
| 264b | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 264b | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile (T1305) |

### 265

Equal, also (a), where pattern and counter are of the same phrase; the overlap which only the call makes is seen. Lint tells nothing of the pair, and the graph has all items.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 265a | run | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265a | compiled | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265a | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265a | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 265a | lint | 0 |  |  | shown |
| 265a | graph | 0 |  | graph of 67 lines | shown |
| 265a-ung | run | 0 | 00 / after 00 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265a-ung | compiled | 0 | 00 / after 00 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265a-ung | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265b | run | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265b | compiled | 3 |  | M.cbl:24:1: not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, undefined: a  | yes |
| 265b | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265b | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 265b | lint | 0 |  |  | shown |
| 265b | graph | 0 |  | graph of 71 lines | shown |
| 265b-ung | run | 0 | 40 / after 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265b-ung | compiled | 0 | 40 / after 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 265b-ung | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265c | run | 0 | 42 / after 42 / |  | yes |
| 265c | compiled | 0 | 42 / after 42 / |  | yes |
| 265c | Java | 1 |  | [java] M.cbl:19:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:20:1: not supported in Java: Q, whose length | yes |
| 265c | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 265c | lint | 0 |  |  | shown |
| 265c | graph | 0 |  | graph of 71 lines | shown |
| g265a | graph | 0 |  | graph of 67 lines | shown |
| g265b | graph | 0 |  | graph of 71 lines | shown |
| g265c | graph | 0 |  | graph of 71 lines | shown |

### 266

run and compiled equal, the names of the items are there. (b) and (d) stop at the `CHAIN`, before a program is cancelled or started. `check --for` tells only the refusal of Java (T1305).

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 266a | run | 0 | M / [0125] / |  | yes |
| 266a | compiled | 0 | M / [0125] / |  | yes |
| 266a | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266a | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 266b | run | 3 | M / | M.cbl:8:1: not yet: this MOVE to P, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02) | yes |
| 266b | compiled | 3 | M / | M.cbl:8:1: not yet: this MOVE to P, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02) | yes |
| 266b | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266b | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile (T1305) |
| 266c | run | 0 | M / [+1.25E+02] / |  | yes |
| 266c | compiled | 0 | M / [+1.25E+02] / |  | yes |
| 266c | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266c | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 266c-cut | run | 3 | M / | M.cbl:8:1: not yet: MOVE of a value to P, which has 2 digit positions: the last digit would be cut or rounded, and no page tells which | yes |
| 266c-cut | compiled | 3 | M / | M.cbl:8:1: not yet: MOVE of a value to P, which has 2 digit positions: the last digit would be cut or rounded, and no page tells which | yes |
| 266c-cut | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266c-sign | run | 0 | M / [ 125E 02] / |  | yes |
| 266c-sign | compiled | 0 | M / [ 125E 02] / |  | yes |
| 266c-sign | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266d | run | 3 | M / | M.cbl:8:1: not yet: this MOVE from A, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02) | yes |
| 266d | compiled | 3 | M / | M.cbl:8:1: not yet: this MOVE from A, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02) | yes |
| 266d | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 266d | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | no: check --for tells only the refusal of Java, not that of run and compile (T1305) |

### 267

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 267-LOG10 | run | 1 |  | M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unknown: h | yes |
| 267-LOG10 | compiled | 1 |  | [compile] M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf,  | yes |
| 267-LOG10 | Java | 1 |  | [java] M.cbl:8:13: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic.approximate-functions-mf, unk | yes |
| 267-LOG10 | check --for | 1 |  | UAR012: not supported: LOG10, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 unspecified.arithmetic. | shown |
| 267-LOG10 | graph | 0 |  | graph of 16 lines | shown |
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
| 267-EXP10 | graph | 0 |  | graph of 16 lines | shown |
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
| 267-LOG | graph | 0 |  | graph of 16 lines | shown |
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
| 267-EXP | graph | 0 |  | graph of 16 lines | shown |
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
| 270-select | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-select | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-select | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-select | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-select-ung | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-select-ung | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-select-ung | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp | run | 1 |  | M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp | compiled | 1 |  | [compile] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp | Java | 1 |  | [java] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp-ung | run | 1 |  | M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp-ung | compiled | 1 |  | [compile] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-execsp-ung | Java | 1 |  | [java] M.cbl:36:20: not yet: EXEC SQL with the external floating-point host variable A | yes |
| 270-group | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-group | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-group | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-group | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-group-ung | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-group-ung | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-group-ung | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FA | yes |
| 270-table | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE | yes |
| 270-table | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE | yes |
| 270-table | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE | yes |
| 270-table | check --for | 1 |  | run.program.not-executable: not yet: EXEC SQL with the external floating-point host variable FE | yes |
| 270-table-ung | run | 1 |  | M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE | yes |
| 270-table-ung | compiled | 1 |  | [compile] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE | yes |
| 270-table-ung | Java | 1 |  | [java] M.cbl:36:24: not yet: EXEC SQL with the external floating-point host variable FE | yes |

### 271

Equal, also through ODBC.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 271-select | run | 1 |  | M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | compiled | 1 |  | [compile] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | Java | 1 |  | [java] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select | graph | 0 |  | graph of 78 lines | shown |
| 271-select-contained | run | 1 |  | M.cbl:41:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | compiled | 1 |  | [compile] M.cbl:41:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | Java | 1 |  | [java] M.cbl:41:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-contained | graph | 0 |  | graph of 79 lines | shown |
| 271-select-ung | run | 1 |  | M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-ung | compiled | 1 |  | [compile] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-select-ung | Java | 1 |  | [java] M.cbl:42:25: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | run | 1 |  | M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | compiled | 1 |  | [compile] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | Java | 1 |  | [java] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp | graph | 0 |  | graph of 74 lines | shown |
| 271-execsp-contained | run | 1 |  | M.cbl:41:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | compiled | 1 |  | [compile] M.cbl:41:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | Java | 1 |  | [java] M.cbl:41:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-contained | graph | 0 |  | graph of 75 lines | shown |
| 271-execsp-ung | run | 1 |  | M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-ung | compiled | 1 |  | [compile] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-execsp-ung | Java | 1 |  | [java] M.cbl:42:21: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | run | 1 |  | M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | compiled | 1 |  | [compile] M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | Java | 1 |  | [java] M.cbl:42:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call | graph | 0 |  | graph of 74 lines | shown |
| 271-call-contained | run | 1 |  | M.cbl:41:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | compiled | 1 |  | [compile] M.cbl:41:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | Java | 1 |  | [java] M.cbl:41:19: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | check --for | 1 |  | run.program.not-executable: not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet | yes |
| 271-call-contained | graph | 0 |  | graph of 75 lines | shown |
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
| 272ab | graph | 0 |  | graph of 52 lines | shown |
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
| 273c-LENGTH | run | 1 |  | M.cbl:9:13: not yet: FUNCTION LENGTH with the external floating-point item A | yes |
| 273c-LENGTH | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION LENGTH with the external floating-point item A | yes |
| 273c-LENGTH | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION LENGTH with the external floating-point item A | yes |
| 273c-LENGTH | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION LENGTH with the external floating-point item A | shown |
| 273c-SUM | run | 1 |  | M.cbl:9:13: not yet: FUNCTION SUM with the external floating-point item A | yes |
| 273c-SUM | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION SUM with the external floating-point item A | yes |
| 273c-SUM | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION SUM with the external floating-point item A | yes |
| 273c-SUM | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION SUM with the external floating-point item A | shown |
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
| 274a | run | 1 |  | M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A | yes |
| 274a | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A | yes |
| 274a | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A | yes |
| 274a | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION SQRT with the external floating-point item A | shown |
| 274b | run | 1 |  | M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A | yes |
| 274b | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A | yes |
| 274b | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A | yes |
| 274b | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION MEAN with the external floating-point item A | shown |
| 274d | run | 1 |  | M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic w | yes |
| 274d | compiled | 1 |  | [compile] M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of ar | yes |
| 274d | Java | 1 |  | [java] M.cbl:9:1: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arith | yes |
| 274d | check --for | 1 |  | run.program.not-executable: not yet: ADD with the external floating-point item A: the page allows floating-point items as numeric | shown |
| 274a-ung | run | 1 |  | M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A | yes |
| 274a-ung | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A | yes |
| 274a-ung | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION SQRT with the external floating-point item A | yes |
| 274a-ung | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION SQRT with the external floating-point item A | shown |
| 274b-ung | run | 1 |  | M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A | yes |
| 274b-ung | compiled | 1 |  | [compile] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A | yes |
| 274b-ung | Java | 1 |  | [java] M.cbl:9:13: not yet: FUNCTION MEAN with the external floating-point item A | yes |
| 274b-ung | check --for | 1 |  | run.program.not-executable: not yet: FUNCTION MEAN with the external floating-point item A | shown |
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

Equal.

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
| 275-comp1-HITACHI | run | 0 | a / |  | yes |
| 275-comp1-HITACHI | compiled | 0 | a / |  | yes |
| 275-comp1-HITACHI | Java | 0 | a / |  | yes |
| 275-comp1-HITACHI64 | run | 0 | a / |  | yes |
| 275-comp1-HITACHI64 | compiled | 0 | a / |  | yes |
| 275-comp1-HITACHI64 | Java | 0 | a / |  | yes |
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

Equal; (b) has the words for `INSPECT`. The words "; slice 1b" of the case are no part of the message any more.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 276a-MF | run | 1 |  | M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276a-MF | compiled | 1 |  | [compile] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276a-MF | Java | 1 |  | [java] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276a-MF | check --for | 1 |  | check.storage.shared: INSPECT with CX and C, which share storage: the manual calls the result undefined, and the run stops here by; run.program.not-executable: not yet: I | shown |
| 276b-MF | run | 1 |  | M.cbl:12:31: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276b-MF | compiled | 1 |  | [compile] M.cbl:12:31: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276b-MF | Java | 1 |  | [java] M.cbl:12:31: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276b-MF | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | shown |
| 276a-IBM | run | 1 |  | M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM | compiled | 1 |  | [compile] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM | Java | 1 |  | [java] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276c-MF | run | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-MF | compiled | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-MF | Java | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-MF | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-MF | lint | 0 |  |  | shown |
| 276c-MF | graph | 0 |  | graph of 31 lines | shown |
| 276c-IBM | run | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-IBM | compiled | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-IBM | Java | 3 |  | M.cbl:10:1: not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined (URR061 unspecified.run.overlapping-operands, u | yes |
| 276c-IBM | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-IBM | lint | 0 |  |  | shown |
| 276c-IBM | graph | 0 |  | graph of 31 lines | shown |
| 276a-MF-ung | run | 1 |  | M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276a-MF-ung | compiled | 1 |  | [compile] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276a-MF-ung | Java | 1 |  | [java] M.cbl:12:9: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276a-MF-ung | check --for | 1 |  | check.storage.shared: INSPECT with CX and C, which share storage: the manual calls the result undefined, and the run stops here by; run.program.not-executable: not yet: I | shown |
| 276b-MF-ung | run | 1 |  | M.cbl:12:31: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276b-MF-ung | compiled | 1 |  | [compile] M.cbl:12:31: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276b-MF-ung | Java | 1 |  | [java] M.cbl:12:31: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 276b-MF-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | shown |
| 276a-IBM-ung | run | 1 |  | M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM-ung | compiled | 1 |  | [compile] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276a-IBM-ung | Java | 1 |  | [java] M.cbl:5:1: not supported: A has the picture +9.9(3)E+99 | yes |
| 276c-MF-ung | run | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-MF-ung | compiled | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-MF-ung | Java | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-MF-ung | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-MF-ung | lint | 0 |  |  | shown |
| 276c-MF-ung | graph | 0 |  | graph of 31 lines | shown |
| 276c-IBM-ung | run | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-IBM-ung | compiled | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-IBM-ung | Java | 0 | 40 / | warning: URR061 unspecified.run.overlapping-operands, undefined: a statement which reads one operand and changes another one that shares storage with it; on IBM only, als | yes |
| 276c-IBM-ung | check --for | 0 |  | check.storage.shared: INSPECT with COUNT-X and COUNT-1, which share storage: the manual calls the result undefined, and the run st | shown |
| 276c-IBM-ung | lint | 0 |  |  | shown |
| 276c-IBM-ung | graph | 0 |  | graph of 31 lines | shown |
| g276c-MF | graph | 0 |  | graph of 31 lines | shown |
| g276c-IBM | graph | 0 |  | graph of 31 lines | shown |
| k276a-MF | check --for | 1 |  | check.storage.shared: INSPECT with CX and C, which share storage: the manual calls the result undefined, and the run stops here by; run.program.not-executable: not yet: I | yes |
| k276b-MF | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| k276b-MF-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |

### 277

Equal, with `LINE SEQUENTIAL` refused for Hitachi before a file is touched.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 277b | run | 0 | dd: 00 / ONE / list: 00 / TWO / made / none: 35 / ext: 00 / DOL / |  | yes |
| 277b | compiled | 0 | dd: 00 / ONE / list: 00 / TWO / made / none: 35 / ext: 00 / DOL / |  | yes |
| 277b | Java | 0 | dd: 00 / ONE / list: 00 / TWO / made / none: 35 / ext: 00 / DOL / |  | yes |
| 277a-dollar-seq | run | 0 | 00 / |  | yes |
| 277a-dollar-seq | compiled | 0 | 00 / |  | yes |
| 277a-dollar-seq | Java | 0 | 00 / |  | yes |
| 277a-dollar-line | run | 1 |  | M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | yes |
| 277a-dollar-line | compiled | 1 |  | [compile] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | yes |
| 277a-dollar-line | Java | 1 |  | [java] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | yes |
| 277a-space-seq | run | 0 | 00 / |  | yes |
| 277a-space-seq | compiled | 0 | 00 / |  | yes |
| 277a-space-seq | Java | 0 | 00 / |  | yes |
| 277a-space-line | run | 1 |  | M.cbl:6:33: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | yes |
| 277a-space-line | compiled | 1 |  | [compile] M.cbl:6:33: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | yes |
| 277a-space-line | Java | 1 |  | [java] M.cbl:6:33: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | yes |
| 277a-item-seq | run | 0 | 00 / |  | yes |
| 277a-item-seq | compiled | 0 | 00 / |  | yes |
| 277a-item-seq | Java | 0 | 00 / |  | yes |
| 277a-item-line | run | 1 |  | M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | yes |
| 277a-item-line | compiled | 1 |  | [compile] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | yes |
| 277a-item-line | Java | 1 |  | [java] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | yes |
| 277a-nul-seq | run | 0 | 00 / |  | yes |
| 277a-nul-seq | compiled | 0 | 00 / |  | yes |
| 277a-nul-seq | Java | 0 | 00 / |  | yes |
| 277a-nul-line | run | 1 |  | M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | yes |
| 277a-nul-line | compiled | 1 |  | [compile] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | yes |
| 277a-nul-line | Java | 1 |  | [java] M.cbl:6:23: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | yes |
| 277a-STDOUT-seq | run | 0 | 00 / |  | yes |
| 277a-STDOUT-seq | compiled | 0 | 00 / |  | yes |
| 277a-STDOUT-seq | Java | 0 | 00 / |  | yes |
| 277a-STDOUT-line | run | 1 |  | M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | yes |
| 277a-STDOUT-line | compiled | 1 |  | [compile] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | yes |
| 277a-STDOUT-line | Java | 1 |  | [java] M.cbl:6:29: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | yes |
| 277a-stdout-seq | run | 0 | 00 / |  | yes |
| 277a-stdout-seq | compiled | 0 | 00 / |  | yes |
| 277a-stdout-seq | Java | 0 | 00 / |  | yes |
| 277a-stdout-line | run | 1 |  | M.cbl:6:31: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not don | yes |
| 277a-stdout-line | compiled | 1 |  | [compile] M.cbl:6:31: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which a | yes |
| 277a-stdout-line | Java | 1 |  | [java] M.cbl:6:31: it is not known how hitachi-rules executes this: there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are  | yes |
| 277a-ext | run | 0 | 00 / |  | shown |
| 277a-ext | compiled | 0 | 00 / |  | shown |
| 277a-ext | Java | 0 | 00 / |  | shown |
| 277a-norules | run | 1 |  | M.cbl:6:8: it is not known how HITACHI64 executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.file | yes |
| 277a-norules | compiled | 1 |  | [compile] M.cbl:6:8: it is not known how HITACHI64 executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area | yes |
| 277a-norules | Java | 1 |  | [java] M.cbl:6:8: it is not known how HITACHI64 executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, r | yes |

### 278

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 278a-MF-USING | run | 0 | [abc] / |  | yes |
| 278a-MF-USING | compiled | 0 | [abc] / |  | yes |
| 278a-MF-USING | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278a-MF-USING | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 278a-MF-USING | graph | 0 |  | graph of 23 lines | shown |
| 278a-HITACHI-USING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supported: P, wh | yes |
| 278a-HITACHI-USING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not suppor | yes |
| 278a-HITACHI-USING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supported | yes |
| 278a-HITACHI-USING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi pr; run.program.not-executable: not suppor | shown |
| 278a-HITACHI-USING | graph | 0 |  | graph of 23 lines | shown |
| 278a-HITACHI64-USING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supported: P,  | yes |
| 278a-HITACHI64-USING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not supp | yes |
| 278a-HITACHI64-USING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:14:1: not support | yes |
| 278a-HITACHI64-USING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi ; run.program.not-executable: not suppor | shown |
| 278a-HITACHI64-USING | graph | 0 |  | graph of 23 lines | shown |
| 278a-HITACHI-USING-alone | run | 1 |  | M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-HITACHI-USING-alone | compiled | 1 |  | [compile] M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-HITACHI-USING-alone | Java | 1 |  | [java] M.cbl:5:1: not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet | yes |
| 278a-MF-CHAINING | run | 0 | [abc] / |  | yes |
| 278a-MF-CHAINING | compiled | 0 | [abc] / |  | yes |
| 278a-MF-CHAINING | Java | 1 |  | [java] M.cbl:14:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 278a-MF-CHAINING | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 278a-MF-CHAINING | graph | 0 |  | graph of 23 lines | shown |
| 278a-HITACHI-CHAINING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supported: PROCE | yes |
| 278a-HITACHI-CHAINING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not suppor | yes |
| 278a-HITACHI-CHAINING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supported | yes |
| 278a-HITACHI-CHAINING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI executes this: there is no rule for run.program-names (calls of Hitachi pr; run.program.not-executable: not suppor | shown |
| 278a-HITACHI-CHAINING | graph | 0 |  | graph of 23 lines | shown |
| 278a-HITACHI64-CHAINING | run | 1 |  | M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supported: PRO | yes |
| 278a-HITACHI64-CHAINING | compiled | 1 |  | [compile] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not supp | yes |
| 278a-HITACHI64-CHAINING | Java | 1 |  | [java] M.cbl:7:1: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi programs are not done yet) M.cbl:15:1: not support | yes |
| 278a-HITACHI64-CHAINING | check --for | 1 |  | run.program.not-executable: it is not known how HITACHI64 executes this: there is no rule for run.program-names (calls of Hitachi ; run.program.not-executable: not suppor | shown |
| 278a-HITACHI64-CHAINING | graph | 0 |  | graph of 23 lines | shown |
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
| g278b-MF | graph | 0 |  | graph of 40 lines | shown |
| g278b-HITACHI | graph | 0 |  | graph of 47 lines | shown |

### 279

Equal; `format` keeps all words.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 279-HITACHI | run | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI | compiled | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI | Java | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI | check --for | 0 |  | nothing told | shown |
| 279-HITACHI | check | 0 |  |  | yes |
| 279-HITACHI | lint | 0 |  |  | shown |
| 279-HITACHI | graph | 0 |  | graph of 50 lines | shown |
| 279-HITACHI | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |
| 279-HITACHI64 | run | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI64 | compiled | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI64 | Java | 0 | not >= is the operator / not <> is logical / xPROGFUNCPROC / |  | yes |
| 279-HITACHI64 | check --for | 0 |  | nothing told | shown |
| 279-HITACHI64 | check | 0 |  |  | yes |
| 279-HITACHI64 | lint | 0 |  |  | shown |
| 279-HITACHI64 | graph | 0 |  | graph of 50 lines | shown |
| 279-HITACHI64 | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |
| 279-entry | run | 0 | 1 / E2 / F1 / G2 / |  | yes |
| 279-entry | compiled | 0 | 1 / E2 / F1 / G2 / |  | yes |
| 279-entry | Java | 1 |  | [java] M.cbl:20:11: not supported in Java yet: ENTRY E with USING (HRLHLHPDF902) | yes |
| 279-entry | check --for | 1 |  | run.program.not-executable: not supported in Java yet: ENTRY E with USING (HRLHLHPDF902) | shown |
| 279-entry | check | 0 |  |  | yes |
| 279-entry | lint | 0 |  |  | shown |
| 279-entry | graph | 0 |  | graph of 79 lines | shown |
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

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 283-present | run | 0 | M ABC after / |  | yes |
| 283-present | compiled | 0 | M ABC after / |  | yes |
| 283-present | Java | 1 |  | [java] M.cbl:9:1: not supported in Java: CHAIN is not executed yet | yes |
| 283-present | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 283-present | check | 0 |  |  | yes |
| 283-present | lint | 0 |  |  | yes |
| 283-present | graph | 0 |  | graph of 30 lines | shown |
| 283-present | format | 0 | TOKENS SAME (0 changed) | 1 files, 0 changed, 0 not formatted | yes |
| 283-missing | run | 1 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with --preproce | yes |
| 283-missing | compiled | 1 |  | [compile] M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with  | yes |
| 283-missing | Java | 1 |  | [java] M.cbl: preprocessing: Missing copybook "pre.cpy" M.cbl:1:1: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks are read with --p | yes |
| 283-missing | check --for | 1 |  | check.preprocessing.problem: Missing copybook "pre.cpy"; run.program.not-executable: something is missing here: COPY "pre.cpy". (its text is not in the program: copybooks | shown |
| 283-missing | check | 0 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" | shown |
| 283-missing | lint | 0 |  | M.cbl: preprocessing: Missing copybook "pre.cpy" | shown |
| 283-missing | graph | 0 |  | graph of 30 lines | shown |
| 283-nopid | run | 0 | M ABC after / |  | yes |
| 283-nopid | compiled | 0 | M ABC after / |  | yes |
| 283-nopid | Java | 1 |  | [java] M.cbl:8:1: not supported in Java: CHAIN is not executed yet | yes |
| 283-nopid | check --for | 1 |  | run.program.not-executable: not supported in Java: CHAIN is not executed yet | shown |
| 283-nopid | check | 0 |  |  | yes |
| 283-contained | run | 1 |  | M.cbl:6:1: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | yes |
| 283-contained | compiled | 1 |  | [compile] M.cbl:6:1: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | yes |
| 283-contained | Java | 1 |  | [java] M.cbl:6:1: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | yes |
| 283-contained | check --for | 1 |  | run.program.not-executable: CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806) | shown |
| g283-present | graph | 0 |  | graph of 30 lines | shown |
| g283-missing | graph | 0 |  | graph of 30 lines | shown |
| f283-present | format | 0 | TOKENS SAME (0 changed) | 1 files, 0 changed, 0 not formatted | yes |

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
| 284-names | graph | 0 |  | graph of 105 lines | shown |
| 284-names | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |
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
| 284-entry | graph | 0 |  | graph of 81 lines | shown |
| 284-entry | format | 0 | TOKENS SAME | 1 files, 1 changed, 0 not formatted | yes |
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
| 290 | graph | 0 |  | graph of 88 lines | shown |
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
| 293-HITACHI | graph | 0 |  | graph of 49 lines | shown |
| 293-HITACHI-as-written | run | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written | compiled | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written | Java | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64 | run | 0 | 4 0 / |  | yes |
| 293-HITACHI64 | compiled | 0 | 4 0 / |  | yes |
| 293-HITACHI64 | Java | 0 | 4 0 / |  | yes |
| 293-HITACHI64 | check --for | 0 |  | nothing told | shown |
| 293-HITACHI64 | lint | 0 |  |  | shown |
| 293-HITACHI64 | graph | 0 |  | graph of 49 lines | shown |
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
| 293-HITACHI-ung | graph | 0 |  | graph of 49 lines | shown |
| 293-HITACHI-as-written-ung | run | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written-ung | compiled | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI-as-written-ung | Java | 0 | 40 / | M.cbl: warning: URR070 unspecified.run.display-numbers-hi, unknown: what DISPLAY shows of a number (run.display-numbers) for Hitachi COBOL2002, also of one without a sign | yes |
| 293-HITACHI64-ung | run | 0 | 4 0 / |  | yes |
| 293-HITACHI64-ung | compiled | 0 | 4 0 / |  | yes |
| 293-HITACHI64-ung | Java | 0 | 4 0 / |  | yes |
| 293-HITACHI64-ung | check --for | 0 |  | nothing told | shown |
| 293-HITACHI64-ung | lint | 0 |  |  | shown |
| 293-HITACHI64-ung | graph | 0 |  | graph of 49 lines | shown |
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

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 294 | run | 0 | 00000 / 00000 HELLO      / 00125000 / 00125000 / 00002500 / 00000 / |  | yes |
| 294 | compiled | 0 | 00000 / 00000 HELLO      / 00125000 / 00125000 / 00002500 / 00000 / |  | yes |
| 294 | Java | 3 |  | M.cbl:22:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it M.cbl:46:1: n | yes |
| 294 | check --for | 0 |  | nothing told | shown |
| 294-group | run | 0 | 00000 / 00000 HELLO      / 00125000 / 00000 / |  | yes |
| 294-group | compiled | 0 | 00000 / 00000 HELLO      / 00125000 / 00000 / |  | yes |
| 294-group | Java | 3 |  | M.cbl:23:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |
| 294-item | run | 3 |  | M.cbl:16:1: FL has 10 bytes, but the request code and the status code of CALL 'CBLDCRPC' (PCBL0027) needs 13 (UTP005 unspecified.opentp1.parameter-too-short, undefined: a | yes |
| 294-item | compiled | 3 |  | M.cbl:16:1: FL has 10 bytes, but the request code and the status code of CALL 'CBLDCRPC' (PCBL0027) needs 13 (UTP005 unspecified.opentp1.parameter-too-short, undefined: a | yes |
| 294-item | Java | 3 |  | M.cbl:16:1: note: CALL of CBLDCRPC, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it in.toml, line | yes |

### 295

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 295 | run | 3 | 00000 / | OpenTP1: the process of the service group SVGRP starts without its main program: what that does before CBLDCRSV('MAINLOOP') (PCBL0029) is not executed M.cbl:23:1: not sup | yes |
| 295 | compiled | 3 |  | not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do n | yes |
| 295 | Java | 1 |  | [java] SV.cbl:9:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | yes |
| 295 | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it | shown |
| 295 | lint | 0 |  |  | shown |
| 295 | graph | 0 |  | graph of 83 lines | shown |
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

Equal.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 298 | run | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298 | compiled | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298 | Java | 1 |  | [java] M.cbl:30:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:51:1: not supported in Java: P, whose length | yes |
| 298 | check --for | 1 |  | run.program.not-executable: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it; run.program.not-executable: not supporte | shown |
| 298-list | run | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298-list | compiled | 0 | 00 / 00 / 00[abc] / abcbehind. / |  | yes |
| 298-list | Java | 1 |  | [java] M.cbl:30:1: not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it M.cbl:51:1: not supported in Java: P, whose length | yes |
| 298-none | run | 0 | 35 / |  | yes |
| 298-none | compiled | 0 | 35 / |  | yes |
| 298-none | Java | 0 | 35 / |  | yes |

### 301

**The case is wrong in one word:** `TYPE T2` and `TYPE T1` are refused for Micro Focus (`TYPE` is for types of .NET and JVM), so the ten rows of 301 and 301-program1 cannot give the expected text. With `USAGE T2` (301x) all is equal: `7`, `eq`, the messages without `AS` in check and lint, `PROGRAM1` as an item. The CICS programs do the same with and without `AS`: the graphs differ only in the text and the last column of the statement, and with a description all show the transaction `ABCD`.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 301 | run | 1 |  | M.cbl:9:12: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL M.cbl:14:11: not supported: TYP | the case is wrong: exit 1, expected 0; output '', expected '7\neq\n' |
| 301 | compiled | 1 |  | [compile] M.cbl:9:12: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL M.cbl:14:11: not supp | the case is wrong: exit 1, expected 0; output '', expected '7\neq\n' |
| 301 | Java | 1 |  | [java] M.cbl:9:12: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL M.cbl:14:11: not support | the case is wrong: exit 1, expected 0; output '', expected '7\neq\n' |
| 301 | check --for | 1 |  | check.types.type-clause: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or; check.types.type-clause: not supported | the case is wrong: exit 1, expected 0 |
| 301 | check | 1 |  |  | the case is wrong: exit 1, expected 0 |
| 301 | lint | 1 |  |  | the case is wrong: exit 1, expected 0 |
| 301 | graph | 0 |  | graph of 66 lines | shown |
| 301-no-as | run | 1 |  | M.cbl:9:12: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL M.cbl:14:11: not supported: TYP | shown |
| 301-no-as | compiled | 1 |  | [compile] M.cbl:9:12: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL M.cbl:14:11: not supp | shown |
| 301-no-as | Java | 1 |  | [java] M.cbl:9:12: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL M.cbl:14:11: not support | shown |
| 301-no-as | check --for | 1 |  | check.types.type-clause: not supported: TYPE T2, as Micro Focus has USAGE T2 for a type of TYPEDEF, and TYPE for a type of .NET or; check.types.type-clause: not supported | yes |
| 301-no-as | check | 1 |  |  | yes |
| 301-no-as | lint | 1 |  |  | yes |
| 301-program1 | run | 1 |  | M.cbl:9:18: not supported: TYPE T1, as Micro Focus has USAGE T1 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL | the case is wrong: exit 1, expected 0; output '', expected 'item\n' |
| 301-program1 | compiled | 1 |  | [compile] M.cbl:9:18: not supported: TYPE T1, as Micro Focus has USAGE T1 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL | the case is wrong: exit 1, expected 0; output '', expected 'item\n' |
| 301-program1 | Java | 1 |  | [java] M.cbl:9:18: not supported: TYPE T1, as Micro Focus has USAGE T1 for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL | the case is wrong: exit 1, expected 0; output '', expected 'item\n' |
| 301-program1 | check --for | 1 |  | check.types.type-clause: not supported: TYPE T1, as Micro Focus has USAGE T1 for a type of TYPEDEF, and TYPE for a type of .NET or; check.layout.length: the length of PRO | shown |
| 301-program1 | check | 1 |  |  | the case is wrong: exit 1, expected 0 |
| 301-program1 | lint | 1 |  |  | shown |
| 301-program1 | graph | 0 |  | graph of 37 lines | shown |
| 301-cics-ptr | run | 3 |  | M.cbl:14:1: EXEC CICS is only executed with a description of the input, which has what it gives | shown |
| 301-cics-ptr | compiled | 3 |  | M.cbl:14:1: EXEC CICS is only executed with a description of the input, which has what it gives | shown |
| 301-cics-ptr | Java | 1 |  | [java] M.cbl:1:1: not supported in Java: EXEC CICS | shown |
| 301-cics-ptr | check --for | 1 |  | run.program.not-executable: not supported in Java: EXEC CICS | shown |
| 301-cics-ptr | check | 0 |  |  | yes |
| 301-cics-ptr | lint | 0 |  |  | shown |
| 301-cics-ptr | graph | 0 |  | graph of 32 lines | shown |
| 301-cics-ptr-no-as | run | 3 |  | M.cbl:14:1: EXEC CICS is only executed with a description of the input, which has what it gives | shown |
| 301-cics-ptr-no-as | compiled | 3 |  | M.cbl:14:1: EXEC CICS is only executed with a description of the input, which has what it gives | shown |
| 301-cics-ptr-no-as | Java | 1 |  | [java] M.cbl:1:1: not supported in Java: EXEC CICS | shown |
| 301-cics-ptr-no-as | check --for | 1 |  | run.program.not-executable: not supported in Java: EXEC CICS | shown |
| 301-cics-ptr-no-as | check | 0 |  |  | shown |
| 301-cics-ptr-no-as | lint | 0 |  |  | shown |
| 301-cics-ptr-no-as | graph | 0 |  | graph of 32 lines | shown |
| 301-cics-addr | run | 3 |  | M.cbl:14:1: EXEC CICS is only executed with a description of the input, which has what it gives | shown |
| 301-cics-addr | compiled | 3 |  | M.cbl:14:1: EXEC CICS is only executed with a description of the input, which has what it gives | shown |
| 301-cics-addr | Java | 1 |  | [java] M.cbl:1:1: not supported in Java: EXEC CICS | shown |
| 301-cics-addr | check --for | 1 |  | run.program.not-executable: not supported in Java: EXEC CICS | shown |
| 301-cics-addr | check | 0 |  |  | yes |
| 301-cics-addr | lint | 0 |  |  | shown |
| 301-cics-addr | graph | 0 |  | graph of 25 lines | shown |
| 301-cics-addr-as | run | 1 |  | M.cbl:15:5: not supported: EIBP, which has the address of the EIB from ADDRESS EIB, or is part of what has it or redefines it, used other than in SET ADDRESS OF a record  | shown |
| 301-cics-addr-as | compiled | 1 |  | [compile] M.cbl:15:5: not supported: EIBP, which has the address of the EIB from ADDRESS EIB, or is part of what has it or redefines it, used other than in SET ADDRESS OF | shown |
| 301-cics-addr-as | Java | 1 |  | [java] M.cbl:15:5: not supported: EIBP, which has the address of the EIB from ADDRESS EIB, or is part of what has it or redefines it, used other than in SET ADDRESS OF a  | shown |
| 301-cics-addr-as | check --for | 1 |  | run.program.not-executable: not supported: EIBP, which has the address of the EIB from ADDRESS EIB, or is part of what has it or r | shown |
| 301-cics-addr-as | check | 0 |  |  | yes |
| 301-cics-addr-as | lint | 0 |  |  | shown |
| 301-cics-addr-as | graph | 0 |  | graph of 29 lines | shown |
| 301x | run | 0 | 7 / eq / |  | yes |
| 301x | compiled | 0 | 7 / eq / |  | yes |
| 301x | Java | 0 | 7 / eq / |  | yes |
| 301x | check --for | 0 |  | check.layout.length: the length of G is not known, as addresses and RETURN-CODE have 8 bytes with P64, the default on 64-bit UNIX, | yes |
| 301x | check | 0 |  |  | yes |
| 301x | lint | 0 |  |  | yes |
| 301x | graph | 0 |  | graph of 75 lines | shown |
| 301x-no-as | run | 1 |  | M.cbl:18:1: SET P1 TO P2 OF G: P1 is a pointer to T1, and P2 OF G is of T2: the types must match, which AS can make them (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10 | shown |
| 301x-no-as | compiled | 1 |  | [compile] M.cbl:18:1: SET P1 TO P2 OF G: P1 is a pointer to T1, and P2 OF G is of T2: the types must match, which AS can make them (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visua | shown |
| 301x-no-as | Java | 1 |  | [java] M.cbl:18:1: SET P1 TO P2 OF G: P1 is a pointer to T1, and P2 OF G is of T2: the types must match, which AS can make them (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual C | shown |
| 301x-no-as | check --for | 1 |  | check.layout.length: the length of G is not known, as addresses and RETURN-CODE have 8 bytes with P64, the default on 64-bit UNIX,; check.dereference.types: SET P1 TO P2  | yes |
| 301x-no-as | check | 1 |  |  | yes |
| 301x-no-as | lint | 1 |  |  | yes |
| 301x-program1 | run | 0 | item / |  | yes |
| 301x-program1 | compiled | 0 | item / |  | yes |
| 301x-program1 | Java | 0 | item / |  | yes |
| 301x-program1 | check --for | 0 |  | nothing told | shown |
| 301x-program1 | check | 0 |  |  | yes |
| 301x-program1 | lint | 0 |  |  | shown |
| 301x-program1 | graph | 0 |  | graph of 39 lines | shown |
| 301x-cics-as | run | 0 | ABCD / |  | yes |
| 301x-cics-as | compiled | 0 | ABCD / |  | yes |
| 301x-cics-as | Java | 1 |  | [java] M.cbl:1:1: not supported in Java: EXEC CICS | yes |
| 301x-cics-no-as | run | 0 | ABCD / |  | yes |
| 301x-cics-no-as | compiled | 0 | ABCD / |  | yes |
| 301x-cics-no-as | Java | 1 |  | [java] M.cbl:1:1: not supported in Java: EXEC CICS | yes |
| 301x-cics-addr | run | 0 | ABCD / |  | yes |
| 301x-cics-addr | compiled | 0 | ABCD / |  | yes |
| 301x-cics-addr | Java | 1 |  | [java] M.cbl:1:1: not supported in Java: EXEC CICS | yes |

### 302

Equal. **The case is wrong in two programs:** in `REPLACING ALL A BY "x"` and `ALL "x" BY A` the texts have 10 and 1 characters, which is refused by itself; `check --for` tells only that. With texts of 10 characters (302x) all four ways tell the words for `INSPECT`.

| Program | Way | Exit | Output | Told | Equal |
| --- | --- | --- | --- | --- | --- |
| 302-all | run | 1 |  | M.cbl:10:30: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all | compiled | 1 |  | [compile] M.cbl:10:30: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all | Java | 1 |  | [java] M.cbl:10:30: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all-ung | run | 1 |  | M.cbl:10:30: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all-ung | compiled | 1 |  | [compile] M.cbl:10:30: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all-ung | Java | 1 |  | [java] M.cbl:10:30: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-all-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading | run | 1 |  | M.cbl:10:34: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading | compiled | 1 |  | [compile] M.cbl:10:34: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading | Java | 1 |  | [java] M.cbl:10:34: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading-ung | run | 1 |  | M.cbl:10:34: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading-ung | compiled | 1 |  | [compile] M.cbl:10:34: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading-ung | Java | 1 |  | [java] M.cbl:10:34: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-leading-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before | run | 1 |  | M.cbl:10:44: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before | compiled | 1 |  | [compile] M.cbl:10:44: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before | Java | 1 |  | [java] M.cbl:10:44: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before-ung | run | 1 |  | M.cbl:10:44: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before-ung | compiled | 1 |  | [compile] M.cbl:10:44: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before-ung | Java | 1 |  | [java] M.cbl:10:44: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-before-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-repl-by-x | run | 1 |  | M.cbl:10:30: A and "x" have to be of the same length, not 10 and 1 M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C | yes |
| 302-repl-by-x | compiled | 1 |  | [compile] M.cbl:10:30: A and "x" have to be of the same length, not 10 and 1 M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HR | yes |
| 302-repl-by-x | Java | 1 |  | [java] M.cbl:10:30: A and "x" have to be of the same length, not 10 and 1 M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHL | yes |
| 302-repl-by-x | check --for | 1 |  | check.inspect.lengths: A and "x" have to be of the same length, not 10 and 1 | the case is wrong: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) |
| 302-repl-by-x-ung | run | 1 |  | M.cbl:10:30: A and "x" have to be of the same length, not 10 and 1 M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C | yes |
| 302-repl-by-x-ung | compiled | 1 |  | [compile] M.cbl:10:30: A and "x" have to be of the same length, not 10 and 1 M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HR | yes |
| 302-repl-by-x-ung | Java | 1 |  | [java] M.cbl:10:30: A and "x" have to be of the same length, not 10 and 1 M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHL | yes |
| 302-repl-by-x-ung | check --for | 1 |  | check.inspect.lengths: A and "x" have to be of the same length, not 10 and 1 | the case is wrong: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) |
| 302-repl-by-a | run | 1 |  | M.cbl:10:32: "x" and A have to be of the same length, not 1 and 10 M.cbl:10:32: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C | yes |
| 302-repl-by-a | compiled | 1 |  | [compile] M.cbl:10:32: "x" and A have to be of the same length, not 1 and 10 M.cbl:10:32: not yet: INSPECT with the external floating-point item A: the page allows it (HR | yes |
| 302-repl-by-a | Java | 1 |  | [java] M.cbl:10:32: "x" and A have to be of the same length, not 1 and 10 M.cbl:10:32: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHL | yes |
| 302-repl-by-a | check --for | 1 |  | check.inspect.lengths: "x" and A have to be of the same length, not 1 and 10 | the case is wrong: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) |
| 302-repl-by-a-ung | run | 1 |  | M.cbl:10:32: "x" and A have to be of the same length, not 1 and 10 M.cbl:10:32: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C | yes |
| 302-repl-by-a-ung | compiled | 1 |  | [compile] M.cbl:10:32: "x" and A have to be of the same length, not 1 and 10 M.cbl:10:32: not yet: INSPECT with the external floating-point item A: the page allows it (HR | yes |
| 302-repl-by-a-ung | Java | 1 |  | [java] M.cbl:10:32: "x" and A have to be of the same length, not 1 and 10 M.cbl:10:32: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHL | yes |
| 302-repl-by-a-ung | check --for | 1 |  | check.inspect.lengths: "x" and A have to be of the same length, not 1 and 10 | the case is wrong: not told: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) |
| 302-conv | run | 1 |  | M.cbl:10:22: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv | compiled | 1 |  | [compile] M.cbl:10:22: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv | Java | 1 |  | [java] M.cbl:10:22: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv-ung | run | 1 |  | M.cbl:10:22: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv-ung | compiled | 1 |  | [compile] M.cbl:10:22: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv-ung | Java | 1 |  | [java] M.cbl:10:22: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302-conv-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x | run | 1 |  | M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x | compiled | 1 |  | [compile] M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x | Java | 1 |  | [java] M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x-ung | run | 1 |  | M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x-ung | compiled | 1 |  | [compile] M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x-ung | Java | 1 |  | [java] M.cbl:10:25: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-x-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a | run | 1 |  | M.cbl:10:41: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a | compiled | 1 |  | [compile] M.cbl:10:41: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a | Java | 1 |  | [java] M.cbl:10:41: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a-ung | run | 1 |  | M.cbl:10:41: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a-ung | compiled | 1 |  | [compile] M.cbl:10:41: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a-ung | Java | 1 |  | [java] M.cbl:10:41: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
| 302x-repl-by-a-ung | check --for | 1 |  | run.program.not-executable: not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C) | yes |
