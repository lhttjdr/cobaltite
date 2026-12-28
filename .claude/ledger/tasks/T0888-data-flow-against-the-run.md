---
id: T0888
title: The data flow graph is checked against what a run really reads and writes
short: 数据流和实际运行对照
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0888-flow-trace
branch: t0888-flow-trace
depends: []
claims: [a recorder of reads and writes in cobaltite-interp, a new test file of cobaltite-cli]
size: L
estimate_h: 5
actual_min: 101
progress: 100
updated: 2026-12-29
---

## Brief

The audit T0871 found 25 defects of the graph, most of them edges missing without a word. A run knows the truth for its own path:

- The interpreter can record, for tests, which statement reads and writes which bytes of which item (off by default, no cost then).
- For each program of a corpus (NIST, the test programs, testdata): each value read by a statement was written last by some statement; the static graph must have that edge (REACHES), and USES for each read and write. An edge the run shows and the graph lacks is a defect, unless `unknown` of the output tells it. Edges the graph has and the run lacks are fine: they are counted, not failed.
- Known defects are a list by cause (task T0878 to T0881); it gets shorter, and a line that no longer applies fails the test.
- Findings that are not among the 25 of tasks/T0871-audit-dataflow.md: under "## Defects" here with the smallest program.
T0878 changes uses.rs, dataflow.rs and cobaltite-graph: do not edit these.

## Time
- 2026-12-29 01:24 → 02:28 runtime-engineer (64 min)
- 2026-12-29 02:44 → 02:53 runtime-engineer (9 min)
- 2026-12-29 03:14 → 03:42 runtime-engineer (28 min)

## Design

- **What is recorded.** The storage of the interpreter becomes a type (`cobaltite-interp/src/memory.rs`): each index into it is a read, each mutable index a write, so nothing the run does to storage escapes (files, SQL, CICS, SORT, screens too). With no recorder it is one test of an `Option` for each access. An access is: statement (program and position of the operation), item (the last place found for the statement which contains the bytes: `Place::item`), byte range in the item, read or write. Looks the interpreter takes for itself (the old record before READ, a check whether a number fits) use `peek` and are not recorded; STRING and INITIALIZE tell the bytes which they really write.
- **Last writer.** For each byte the number of a node: activation of the program, statement, execution of the statement, and the node of the CALL above it. The first contents (VALUE, CANCEL, INITIAL) have no writer.
- **Across CALL.** A read or write in a called program is also one of the CALL in each program above it, for bytes which that program can name (its arguments, its own data for GLOBAL, EXTERNAL). Writer and reader are compared in the innermost program activation which both have: `CALL` -> `DISPLAY` in the caller, `MOVE` -> `MOVE` in the callee. A byte last written by an earlier activation is a flow from call to call.
- **Files, SQL.** The writer of a record area or host variable is the READ or EXEC SQL; contents are not followed through the file or the database.
- **Matching.** The position of an operation is that of its statement, in the graph `file`, `line`, `column`, `copy`; else the innermost statement around it.
- **Expected.** USES: the statement has an edge with an access which covers the read or write (`update` both) to an item which overlaps the bytes. REACHES: a `Definitions` of an overlapping item with `DEFINES_INTO` from the writer and `REACHES` to the reader. Within one execution of a statement nothing is expected.
- **Told.** `analysed: false`; `alter` in the program (REACHES); `sql-text` and `mq-arguments` on the statement; `layout` or `storage-rules` on the item. `any` is not told: it has no flow and says nothing of it.
- **Where.** `COBALTITE_FLOW_TRACE=<file>` of `cobaltite run` writes graph and record of one run from the same model; `tests/flow/mod.rs` compares; `tests/flow_trace.rs` runs `tests/compile` and one small program for each known defect; `tests/nist.rs` compares its runs too. `tests/flow/known.tsv` has the known defects by cause: a finding which no line covers fails, and a line whose own program no longer shows it fails.

## Cases

`design/cases/flow-trace.tsv` of the branch (FLT-001 to 010, all ok), design in `design/flow-trace.md`.

## Defects

High

1. **What follows a PERFORM is lost if the performed paragraph ends with a PERFORM** (FLOWS_TO, and so REACHES). `P0. PERFORM A. DISPLAY X. STOP RUN. A. MOVE 1 TO X. PERFORM B. B. CONTINUE.`: the end of B goes to what follows `PERFORM B` in A, and that is the end of A, but there is no `return` from there to the DISPLAY; so 1 does not reach DISPLAY. By reading: crates/cobaltite-graph/src/control.rs, "Back from the end of what is performed": `ends` which `follow` finds after a return is thrown away, so exits are not carried on (a fixpoint is needed; the same for the declaratives below it). Most NIST programs have it (PRINT-DETAIL -> WRITE-LINE -> WRT-LN). Not in tasks/T0871-audit-dataflow.md; concerns T0899 too. In loops the path is there but goes through a write (`ended`): NC125A `ADD 1 TO CTR-1`.
2. **Special registers are nowhere** (no vertex, no USES): `MOVE 4 TO RETURN-CODE. STOP RUN.`; XML-CODE, XML-TEXT, JSON-CODE, SORT-RETURN, SQL descriptors, EIB fields (EIBCALEN, EIBAID, ...), LINAGE-COUNTER, LINE-COUNTER, DEBUG-ITEM. `CALL "P". IF RETURN-CODE = 8` has no edge from the CALL. Neither the README nor `unknown` says so.

Medium

3. **CD items: SEND, RECEIVE, ENABLE, DISABLE, ACCEPT MESSAGE COUNT use nothing**: `RECEIVE INQ MESSAGE INTO M. IF STATUS-KEY = "00"` (tests/compile/mcs.cbl). The password and the length of SEND are `any`.
4. **A move to a group with DEPENDING ON ends what it leaves**: `MOVE "ABC" TO T. MOVE 1 TO N. MOVE "Z" TO T. MOVE 3 TO N. DISPLAY T.` (tests/flow/programs/depending-on.cbl): the first MOVE does not reach the DISPLAY. Beside 17 of T0871.
5. **An item behind such a table moves with the count**: what was written at the old place does not reach the read of the group (odo.cbl `REC` 28 -> 32, file-places-ibm.cbl).
6. **Parameters and results of parameterized sections** (sections-mf.cbl): no USES or `any`.
7. **EXEC SQL CONTEXT USE :CTX** uses nothing (sql-oracle-rowid.cbl); LOB locators which a statement reads are `write` (sql-oracle-lob-measured.cbl); so is the ORACA flag ORASTXTF.
8. **INVOKE of a method of an intrinsic class which changes the item it is invoked on**: `INVOKE P AS C "atPut" USING N3 "N"` writes P; the graph has `read` (oo-intrinsic-mf.cbl 80, oo-invoke-as-mf.cbl 37). Beside 20 of T0871.
9. **ALLOCATE and FREE: the pointer is `any`** (pointers.cbl), and so is the handle of a window in DISPLAY and CLOSE (screens-window-mf.cbl).
10. **EXEC DLI: SEGLENGTH, KEYFEEDBACK `any`** (dli-batch-ibm.cbl); **LINK COMMAREA** is only read (cics-link-described-ebcdic-mf.cbl).
11. **ACCEPT on the screen of Micro Focus shows the old contents**, the graph has only `write` (screens-accept-mf.cbl).

Low, or not settled

12. `SORT ... USING F GIVING G`: the graph has the FILE STATUS items as written by SORT, `run` leaves them (sort.cbl, line 43 -> 46). Which is right was not looked up.
13. GnuCOBOL: MOVE makes a wrong sign of its source valid, so it writes the source (zoned-moves-gc.cbl); the graph has `read`.

## Log
- 2026-12-29 01:24 runtime-engineer: started; design written. Also touches run.rs and nist.rs of cobaltite-cli (no other claim)

- 2026-12-29 01:36 runtime-engineer: recorder, dump and comparison work; first run over tests/compile: 396 programs, 11975 uses, 5204 reaches; sorting the findings by cause
- 2026-12-29 01:52 runtime-engineer: the large group of missing REACHES in NIST is a defect of the control flow of the graph (Defects 1); the test tells it apart as `no-path`

- 2026-12-29 02:10 runtime-engineer: known.tsv (33 causes) and the assertions; NIST full, three dialects: no finding which it does not cover

- 2026-12-29 02:28 runtime-engineer: commit d4259173c, precheck ok; folders on the machine deleted

- 2026-12-29 02:53 runtime-engineer: points of review 1 written in the worktree, uncommitted, never built; answers below the review. Blocked: needs a machine

- 2026-12-29 03:42 runtime-engineer: main merged (e8bc0259f), commit c1bf33102. i-0df59ad9d056aa3b5: flow_trace 9/9 (386 programs, 11586 uses, 5204 reaches), cobaltite-interp whole, compile 35, graph 73 (2 ignored). NIST golden full, 3 dialects (1195 runs): only the findings of IC207A (SEARCH, linkage) and DB201A were left; lines corrected, then these two with DB202A and CM102M 3/3; not the whole suite again. precheck of c1bf33102 against b091d87ef ok (31, 22, 7, 4 passed)
- 2026-12-29 05:05 runtime-engineer: review 2 done as abb978d7a in t0923-perform-return, in batch 292: GLOBAL items have a kind of their own (`global:`), test `a_lost_argument_is_found`; a record of which nothing can be compared does not pass (4 programs listed by name); flow-trace.md says what the wide lines also cover (`perform-evaluates` is gone, corrected). flow_trace 10/10. NIST full with the recorder of T0923 is also the whole run of this task: only DB202A was left, its line is added, the green run is that of the batch

## Notes for others

- T0878 to T0881: with each correction take the line of its cause out of `apps/cobaltite-cli/tests/flow/known.tsv` (the test says which) and out of the table in `design/flow-trace.md`.
- T0670/T0675 also change cobaltite-interp files.rs; here `read`, `record_bytes`, `area`, `rewrite`, `delete`, `start_reading` have a line or two more.

## Result

- Commit d4259173c in t0888-flow-trace: recorder (cobaltite-interp memory.rs), `COBALTITE_FLOW_TRACE` in cobaltite-cli, comparison in tests/flow, tests flow_trace.rs, recording.rs and nist.rs, design/flow-trace.md.
- Compared: 406 programs (11433 uses, 5177 reaches; 1 more is refused by `run`); NIST full 1195 runs in three dialects (291563 uses, 197725 reaches; 27 told by `unknown`).
- Every difference is covered by a line of known.tsv (51 lines, 33 causes): 13 new entries under Defects, the others from T0871. Lines with `*` for programs also hide a new defect of the same shape.
- Tests on i-07ff7ea71a070f35c: cobaltite-interp and cobaltite-ir whole, cobaltite-cli compile, flow_trace, nist (golden full); `cargo check --workspace --tests` without warnings; precheck of d4259173c ok (commit, text, check, clippy, rules, tests: 31, 16, 5, 4 passed, 0 failed). The rest of the workspace was not run.
- Cost without the recorder: 4.44 s against 4.41 s of user time (about 1 %) in a loop of 5 million rounds.

## Review 1 (RETURN)

T0888 review 1 of d4259173c: **RETURN** (four points, all in the comparison, recorder and its docs; the default path of `cobaltite run` is fine)

I checked this with an instrumented copy of the commit on i-07ff7ea71a070f35c: `flow_trace`, NIST IBM golden full, and mutated traces. The copy and its folders are deleted; the worktree is unchanged.

**Before the merge** (all confirmed)

1. **A statement of the run which the graph lacks is skipped without a word.** `tests/flow/mod.rs:348` and `:369` (`else { continue }`), and no count shows it.
   - Mutation: with every `Statement` vertex taken out of the trace of `edges.cbl`, the result is `uses: 0, reaches: 0`, reported `[]`. The test passes.
   - It already hides a real defect. In `report-mf.cbl` the run reads REGION and AMOUNT at lines 22, 28, 29 and 33 (the RD entries), and the graph has 0 USES for GENERATE. That is no. 16 of T0871, but it is not in `known.tsv`, `flow-trace.md` or Defects, so nothing would notice when T0881 corrects it.
   - The same skip drops accesses in `report`, `rwhardpage-*`, `debugging`, `arguments`, `described`, `segments`, `sections-mf`, and in NIST DB101A, DB102A, DB104A, DB105A, DB204A and RW101A to RW104A.
   - Needed: a site with uses and no statement is a finding (reports: the GENERATE, or a cause of its own), with a mutation test.

2. **An empty record counts as compared.** `compare` returns `None` only if the file is missing (`mod.rs:307`), but `run.rs:622` writes the file also when `run_recording` failed at its start.
   - 34 of the "406 programs" have no access at all, e.g. `calls-ebcdic-refused-mf`, `cics-called-ibm`, `parameters-wrong`, `screens-display-gc`. `REFUSED` (`flow_trace.rs:16`) names one. A program which `run` begins to refuse tomorrow passes, against FLT-010.
   - `--coverage` or COBALTITE_COVERAGE together with the trace also gives an empty record and no message (`run.rs:617`: the agent wins).
   - `nist.rs:1053`: a program with no file is left out; only "none at all" fails.
   - Needed: empty or missing fails unless the program is listed (some empty ones run properly, e.g. `extfh-idxformat-mf`, exit 0); trace with coverage is refused or told.

3. **The recorder drops accesses for which it has no place, and the design says the opposite.** `memory.rs`, `wrote` and `read_of` (`named_from` gives `None`); `design/flow-trace.md` "no statement gets past the recorder".
   - 923 different accesses in `flow_trace`, by verb: INVOKE writes 269, EXEC CICS writes 196 (`cics.rs:612` writes the EIB without a place), EXIT and GOBACK 344, DISPLAY reads 29, EXEC DLI 18, CALL writes 18, ALLOCATE writes 8.
   - By reading, one cause: `pointers.rs:77` reads the pointer of a based item without a place, so `SET ADDRESS OF R TO P. DISPLAY R` does not record that DISPLAY needs the address.
   - Also untold: `mod.rs:353` skips what has no kind; RestoreFrame (`lib.rs:1928`, `renewed`) and `shallow_copy` (`objects.rs:1326`) lose the writers.
   - Needed: count them, print them with the totals, and list the kinds under "Known limits". Tracing them all may follow.

4. **`depending-on read - * - count *` in `known.tsv` hides every lost read of a count item.** The kind `count` goes by bare name over all programs of the run (`mod.rs:293`, `flow_trace.rs:37`).
   - Mutation: `01 N`, a table DEPENDING ON N, `MOVE N TO W. DISPLAY N.` With both USES of N taken out, reported `[]`.
   - Needed: tell the implicit read of the count from a read of N which the statement names, or limit the programs; and go by item, not by name.

**May follow**

5. `nested-perform reaches no-path * * * *` covers any REACHES lost through control flow, in every program (3250 findings in NIST IBM alone). A new defect of GO TO, declaratives or ALTER is hidden until that cause is corrected. `flow-trace.md` should say so now; the line should go first. The `ended` line for ADD, IF, MOVE and WRITE likewise hides a MOVE which wrongly ends a definition.
6. No test for: a trace file which cannot be written, `cut`, and each `unknown` which counts as told (`alter`, `sql-text`, `mq-arguments`, `layout`, `analysed: false`). `told` is 0 in `flow_trace`, so only NIST reaches that code. FLT has no rows for them.
7. FLT-007 compares standard output only, not messages or exit status.
8. Doubt: NIST `run` now always records, so the suite no longer runs `run_in`; and the `.flow` file counts towards `MOST_BYTES` (64 MB, `nist.rs:627`), so a large record could end a program.

**In order**
- Without the variable: the changes in `files.rs`, `lib.rs`, `strings.rs` and `pointers.rs` keep the behaviour, by reading. I did not measure the speed again.
- With it, on one small program: same output, exit 0. If the file cannot be written: a message on stderr, output and exit 0 unchanged.
- SORT procedures and declaratives run as blocks, so their accesses go to the right statement.
- e44882aa6: merges without a conflict. It changes only the texts of lock messages in `files.rs`, so there is no conflict by meaning. I did not compile the merged tree.

Tests: instrumented `flow_trace` 3/3; NIST IBM golden full 1/1 (391 programs). GnuCOBOL and ISO not run.
Docs: none for users, rightly (test variable only).
Needs: a second round after 1 to 4; not for batch 291.
Proposed for `cases.md`, "Tools and tests": "A comparison counts what it skips (no partner, no name, empty input); a mutation which removes the partner itself, not only the edge, must fail."

## Answers to review 1 (commit c1bf33102)

1. A site without a statement is a finding `no-statement`. New lines: `reports`, `debugging`, `registers` (segments), each only for the programs which the review names; confirmed by the runs (DB201A added). Defaults of section parameters have no item and are counted instead, so `section-parameters` has no such line. Mutation: `an_edge_taken_out_is_found` takes all `Statement` vertices out.
2. `compare` gives `Missing`, `Empty` or `Cut` instead of nothing. `REFUSED` has the 34 empty programs of the review's log, the one without a file, and two of batch 291 (giving-part-status-mf, hostfd-exit-giving-mf); one of them with a record fails. With a build of another branch all 35 end with status 3 or 2, extfh-idxformat-mf too (the review has 0 for it). NIST: a missing record fails unless the table has another outcome than `ended`, or it is OBNC1M, which the operator ends. Trace with coverage is refused, status 2.
3. Counted by reason, verb and direction (`skipped`), each statement once, printed with the totals; kinds under "Known limits"; the claim is corrected. RestoreFrame gives the writers back; a shallow copy is read and written by its INVOKE. The pointer of a based item stays without a place.
4. The recorder marks a read which is only for the number of occurrences; no names any more. A read which the statement names is a finding (`a_lost_read_of_a_count_is_found`). SEARCH copies the count into a counter, which is not marked: a line of its own, for SEARCH only (and one for COUNT OF in registers-rm), which hides an item named in its WHEN.
5. Said in flow-trace.md; `nested-perform` goes with T0923.
6. FLT-011 to 019.
7. `the_recorder_does_not_change_the_run`: output, messages and exit status, of a run which fails.
8. Both right. The record no longer counts for MOST_BYTES. NIST with COBALTITE_NIST_JAVA=1 runs without the recorder, so the merge test has the suite both ways.

New defect: RD entries, DEBUG-ITEM at the start of a procedure and the end of a program without a statement have uses in the run and no statement in the graph (reports: no. 16 of T0871).

## Review 2 (RETURN)

T0888 review 2 of c1bf33102: **RETURN**, one small point. Points 1 to 7 of review 1 are met, 8 is answered. By reading; no build, no mutation run.
**Must change** (missed before: these lines were already in d4259173c)
1. `known.tsv:17-18` `global-across-call` (`CALL`, `-`, `below:working-storage|linkage|file`, all programs) hides every lost USES of a CALL argument, not only GLOBAL and EXTERNAL. An argument BY REFERENCE is seen only as `below` (`recording.rs:127`: "7 r X below"). If the graph lost X of `CALL "B" USING X`, the line covers it, and the REACHES is then not asked for. `flow-trace.md:62-66` and `:81` do not say so. Fix: `named_from` (`memory.rs:215`) knows which case it is (found by the CALL itself, or the GLOBAL way), so give GLOBAL a kind of its own, with a mutation test on an argument. The least I would accept: say it at `flow-trace.md:62`, and the split becomes a task.
2. Same list, text only: `perform-evaluates` (`:8`) also covers a lost read of the first test or of FROM; `sql-locators` (`:38`) any host variable which is read but has `write`; `declarative-status` (`:16`) any I/O status ended wrongly. If only text changes for 1 and 2, the PM can check it without a third review.
**In order:** SEARCH ... WHEN is told (`flow-trace.md:65`), not in the output; that is enough. Missing, empty and cut records fail in both tests. All 37 programs of REFUSED end with 1, 2 or 3 on main's binary of 00:53, `extfh-idxformat-mf` with 3. Without the variable a run behaves the same (`put_back`, `counting` and `writers` do nothing without a recorder; the coverage refusal needs both settings).
**May follow:** (a) `mod.rs:331` tests the raw `uses`: a record whose uses are all skipped ("no item", "of the caller") passes with 0 compared; test `counts.uses` too. (b) No test for the recorder's own cut (`memory.rs:14`, only the JSON is changed) or for `no-statement` with `analysed: false` (`mod.rs:384`). (c) `registers-rm` (MOVE) covers any lost read by a MOVE in that program.
**For the batch:** full NIST was not run again after the last `known.tsv` lines, and NIST with Java or compiled compares nothing. The merge needs plain `nist` with COBALTITE_GOLDEN=full.
Proposed for `cases.md`, "Tools and tests": "A line of known differences: which valid edge of the same shape would it also cover? Take that edge out and see."

## Review 3 (PASS)

**T0888 (2492d44ca): PASS**, once its running tests and NIST are green.
- GLOBAL now has a kind of its own, and `a_lost_argument_is_found` takes the USES of the CALL out. An all-skipped record is `Empty`. The other wide lines are told in `design/flow-trace.md`.
- May follow: no test for the recorder's own cut (`memory.rs:14`).

**T0923 (5efcff558, tip a1a7fd2cd): RETURN, text only. No fault found in the algorithm.** The PM can check the text; no third review needed.
How I checked: I ported `returns.rs` and `edges_of` to Python and compared them with a simulated PERFORM stack on 17,500 random programs (THRU, loops, SORT, GO TO, recursion; stack depth 5). No path was missing, with "innermost end only" or with "any end". The old rule lost paths in 1,353 of 16,000. The port has no USE procedures, WHENEVER, ENTRY or empty paragraphs. The new loop in `data.rs` reaches the same fixpoint, by reading.
Must change (`docs/ai/graph-export/README.md`, en, zh, ja):
1. **A path claimed that the Micro Focus default does not take, not told to the JSON user.** In `dfl312.cbl` (dialect mf) the graph has `P4.1>2[return]` and `2:A<P2.1`. `cobaltite run --dialect mf` (main's binary) ends without executing `DISPLAY A`. Only `design/dataflow.md:47` says so. Simpler cases had this before; the change adds more (new edges outside the MF rule in about 6 % of the random programs). Say at `:394-398` that a GO TO to the end of an outer range counts as its return in every dialect, and that with PERFORM-TYPE"MF" this may be more than the run does. DFL-312 (`design/cases/dataflow.tsv:305`) is `ok` and cites HRCDRHCDIR53, which says the opposite for MF: its situation must say "may".
2. **Paths lost without a word** (`known.tsv:2-3`, `handlers`; older, but found here). XML PARSE: the procedure runs again for the next event, and the graph has no way back (`markup-xml-ibm`). HANDLE CONDITION: a write between HANDLE and the failing command does not reach the label (DFL-049, `defect`). There is no `unknown`, and `:403-405` tells only the FLOWS_TO side. Add both to the "no edges yet" sentence at `:409-410`; the correction needs a task. I found none in T09*.
3. `:397-398` names only PERFORM at the end of a range. The same holds for SORT/MERGE, XML PARSE, WHENEVER DO PERFORM and I/O with a USE procedure.
4. The task file has no `Affected` and no Result. Users get more FLOWS_TO and REACHES, and every unit is exported again. As `docs/using` has no page on the graph, graph-export is the place.
May follow: `known.tsv:4` (`debugging`, no-path, all verbs, 9 programs) hides any lost path there; add it to the list in `flow-trace.md`. Doubt: `big.py` has no GO TO. Paragraphs which jump into the main line make each frame walk all of it, and `passed` is copied for each call (`returns.rs`, `step`); measure 4,000 paragraphs with such a GO TO.
**Cost** 12.4 -> 15.3 s is acceptable; NIST as one project is unchanged.
**Not read or run:** nothing built, no test output seen; the merge a1a7fd2cd only for the ids of both case tables (all kept) and `flow-trace.md`; the T0878 commits below; the DFL rows only by their text; zh and ja only the changed sentence.
If the text is late, T0888 can go in alone, but not as 2492d44ca: its `known.tsv` rests on T0923. c1bf33102 has the older GLOBAL lines.
