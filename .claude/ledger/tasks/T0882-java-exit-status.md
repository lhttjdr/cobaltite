---
id: T0882
title: Java - the exit status of a called program and of STOP RUN is lost
short: Java 退出码
state: ready-to-merge
priority: high
owner: java-engineer
worktree: ../koopa-rs-t0882-java-exit-status
branch: t0882-java-exit-status
depends: []
claims: [cobaltite-java: main, StopRun, test harness; statements after CALL of a NULL pointer]
size: M
estimate_h: 2
actual_min: 160
progress: 100
updated: 2026-12-29 04:30
started: 2026-12-29 01:20
finished: 2026-12-29 04:30
commits: [65fcd34aa, 71cc72b95, 92a1541e1, aa4e40a60, 9fbf66312]
---

## Brief

Defects 1 and 17 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- The harness of the cobaltite-java tests never compares the exit status with that of run: make it compare first, everywhere, and correct what that shows (list it in the log; a large other cause becomes a task of its own).
- T0866 (running) changes GOBACK/EXIT PROGRAM/STOP RUN GIVING in statements.rs of cobaltite-java: stay out of those lines.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time

- 2026-12-29 01:20 → 02:32 java-engineer (72 min)
- 2026-12-29 02:43 → 02:54 java-engineer (review 1, code written, not built)
- 2026-12-29 03:10 → 03:54 java-engineer (44 min; batch 291 and T0889 merged, built, tested, committed)
- 2026-12-29 03:57 → 04:30 java-engineer (33 min; review 2)

## Log

- 2026-12-29 01:20 java-engineer: started; read the defects, the main of the translator and the harness.
- 2026-12-29 01:30 java-engineer: case table: calls-301 to 335 (exit status; over 255 and open files as the PM asked) and calls-341 to 345 (defect 17), one block at the end of calls.tsv and call_cases.txt; ids from 301 so that T0885 can add 233 and up.
- 2026-12-29 01:30 java-engineer: harness: the code of the run comes after what is displayed (`with_code`), so all comparisons of tests/common compare it; sql.rs and markup.rs did so already. First run with it: no other program of the tests differs; `cobdata_subpaths` used the exit of the JVM, corrected in `java_run_with`.
- 2026-12-29 01:30 java-engineer: code and docs written, second run under way (progress by steps: cases, code, docs done; tests, precheck, commits left).
- 2026-12-29 02:15 java-engineer: committed 65fcd34aa (defect 1), 71cc72b95 (defect 17), merge of main 92a1541e1. Before the commits: cobaltite-java all green but for two errors of my new tests, corrected and run again; call_cases green with all new rows in run, compiled and Java; unit_test 15/15. The first precheck stopped in its tests as the disk of the machine was full (os error 28), started again.
- 2026-12-29 02:32 java-engineer: precheck of 92a1541e1 against 99f474689 ok (837 s): rules 31, call_cases and compile 35, interp sql 331, java lib/files_and_calls/micro_focus/objects 248, 0 failed. Not run: NIST Java, golden (batch); the other test files of cobaltite-java after the merge of main (green before it).
- 2026-12-29 02:54 java-engineer (review 1): written, staged, uncommitted (merge of 869912824 of T0866 in progress), neither compiled nor tested as no machine is named. Point 1: `main` keeps `stop.code` whenever a program of the run can give a code. Point 2: `moves_of_given` in calls.rs moves what was given as run does, by its kind. Point 3: one `int code`. Point 4: rows calls-346 to 369. Expected values come from `run` of the main checkout's binary of 00:53 and, for GC, cobc 3.2; those of calls-351 and 352 (STOP RUN GIVING, which that binary lacks) from HRLHLHPDFC06 alone.
- 2026-12-29 03:54 java-engineer: aa4e40a60 (merge of 247fa695b with the corrections of review 1). On the tree with batch 291, before T0889: all of cobaltite-java, compile, unit_test, manual_pages, interp sql green; call_cases 260 of 261 (calls-361: the harness left out CobolSort.java, corrected). With T0889: call_cases 263 of 263, design_cases, every_form green. Precheck against 247fa695b ok (728 s).
- 2026-12-29 03:54 java-engineer: calls.tsv was not in T0889 (only in branches cut from the audit): converted with scratchpad/convert_calls.py, which the other branches with that table can run on theirs (a converted row stays as it is); page design/calls.md written, as each table needs one. Ids in call_cases.txt stay in small letters. CALLS-009 and 010 have programs now. Eleven rows `refused` of the audit without a test are `no-test`.
- 2026-12-29 04:21 java-engineer (review 2): point 1: `has_large` is gone, `Cobol.fromBytes` reads 8 bytes without a sign exactly, so scaled items are right too and nothing stays "not yet" but object references (point 3, row and refusal before the run); point 2: P64 in the docs; point 4: internal errors with a comment. micro_focus 138, objects 87, call_cases, design_cases, manual_pages green; precheck of 9fbf66312 against 247fa695b ok (473 s).

## Result

Done: `Cobol.StopRun` has the RETURN-CODE of the program which ends the run, `main` gives it to `Cobol.ends`; GIVING of GOBACK or EXIT PROGRAM reaches the caller's RETURN-CODE also where no program names it; the harness compares the status everywhere. A CALL by an item or NULL pointer which cannot come back has nothing after it.

A CALL without GIVING gets characters, parts, pointers, edited, floating and scaled numbers and 8 bytes without a sign as run does (GIV-036 to 038 `yes` for Java, CALLS-370 to 376). GIVING of an object reference is refused before the run: Java has no bytes for it, and its Java did not compile before (CALLS-377). Test `given_back_without_giving_of_the_call_hrlhlhpdf804`.

CALLS-355 to 357, 371 and 374 to 376 are `defect`: run and Java are right, compiled is `wrong` (T0884).

Eleven rows of the audit said `refused` and name no test; they are `no-test` now: CALLS-084, 103, 104, 105, 109, 112, 145, 146, 147, 175, 216.

Left for the batch: NIST Java and golden full (the merge brings Cobol.kg).

The tree of commit 65fcd34aa alone (without the second) was not run by itself; the two together were.

## Notes for others

- T0883: after `run()` of the called object `call_one` (calls.rs) writes first the system area or `returnCode = s.returnCode` (1328), then `take_back` for each argument (1332). So GIVING X with X among the arguments (defect 5) and RETURN-CODE as an argument (defect 7) are overwritten by the copy: with shared storage no copy is made (`shared_storage`), else the order has to change. `take_back` (1669) computes the subscripts again (defect 4). The harness now shows a wrong status of these programs too.
- Open, not of this task: a method with RETURNING whose item it never uses gives Java which does not compile (`return this.;`).
- Test helper: `model_with` of interp/tests/sql/cases.rs drops the tree, so a WHENEVER in the second of two programs side by side in one source has no effect in the tests. The cobaltite command is right (checked with run and java). Two sources are used in the new test.

## Review 1 (RETURN)

T0882 review 1: RETURN (92a1541e1 against main, and by reading against 34afca91e)
I ran about 40 programs of my own with the branch binary on i-07ff7ea71a070f35c. The worktree is unchanged. Programs: /tmp/claude-1000/s/124976812947/scratchpad/T0882-review/{p,p2/p}.

**Before the merge**

1. **Confirmed, wrong result: the code of STOP RUN is still lost when the first program does not use RETURN-CODE itself.**
   - Place: crates/cobaltite-java/src/procedures.rs:1009-1030. `code` is None if `self.uses_return_code` is false, so `is_kept` is false and `stop.code` is dropped. That flag belongs to the first program, not to the run. `main` has to keep `stop.code` whenever it catches StopRun and any program of the run can give a code.
   - In each program below M names no RETURN-CODE, and S has `move 4 to return-code stop run`. run gives 4, Java gives 0:
     - a1 (MF): `call "S" giving x goback.`, where S also has a `goback giving 5` on another path. The same with an open file (g5).
     - a5 (MF): `call "S" returning x`, S with `procedure division returning r`.
     - a4 (IBM): the same as a5.
     - a3 (GC): `call "S" returning x`, no RETURNING in the header.
   - f1 (MF): `INVOKE G "fail"`, whose method does `MOVE 5 TO RETURN-CODE STOP RUN`, with no class library that calls back. run 5, Java 0. If M names RETURN-CODE, Java gives 5.
   - No row covers this: calls-319 has GIVING only with GOBACK, and the fixture of calls-331 names RETURN-CODE in M. Until it is fixed, "the exit status is that of `cobaltite run`" in translation/java.md and compatibility/README.md (en, zh, ja) is not true.

2. **Confirmed: programs that ran right in Java are now refused.**
   - Place: calls.rs:205-210, with the refusal in `call_one` at about 1270. A CALL by item without GIVING takes every visible program as a target, also one that is only called elsewhere with GIVING.
   - c1 (MF): `move "A" to n call n call "B" giving r display r goback.`, B: `goback giving t` with t PIC X(4). run shows `in A`, `wxyz`, status 0. Java of the main checkout's binary (00:53, before these commits) does the same. The branch refuses with "RETURN-CODE from what B gives back, t, which is not an integer".
   - c4 is the same with B never called.
   - The Result names only a direct CALL of such a program, and the only test is for that. The remedy "GIVING on the CALL" does not fit here, as A gives no X(4).
   - Either do what run does with these bytes, or name this case in the Result and docs, with a remedy that was tried and a test for the CALL by item.

3. **Conflict by meaning with 34afca91e.** Git reports conflicts in Cobol.java, CobolUnit.java, procedures.rs and the three java.md. calls.rs, statements.rs and tests/common/mod.rs merge without a word.
   - Keep one field, `int code`. `STOP RUN GIVING` then throws `StopRun(value)`; `given` and the `is_given` block in `main` go. If both constructors stay, `new StopRun(7)` takes the int one and `given` is null.
   - Point 1 then also hits `STOP RUN GIVING 5` in S under a plain `call "S"` when nobody names RETURN-CODE: `code` is None and Java would end with 0. The called-program case of `stop_run_giving_hrlhlhpdfc06` does not show it, as its M has `MOVE 3 TO RETURN-CODE`. Add this program as a row.
   - `System.exit(given)` of that commit must become `Cobol.ends`, else it ends the JVM of the RUNNER. CobolUnit prints `stop.code`.
   - docs java.md of that commit names `given` and `System.exit`: rewrite in all three languages.
   - By reading only: that commit adds parts and pointers after GIVING. With a plain CALL they now come under the refusal of point 2 (`E(1:4)`, `P`). Neither branch has a row for it.

**May follow**

4. Rows are missing for ways to end that I ran and found equal in run and Java: STOP RUN in a declarative (MF, IBM, GC), in a SORT INPUT PROCEDURE, after ENTRY, in a recursive program, in a contained program (plain CALL and GIVING), GIVING through a procedure pointer and through an ENTRY name in an item, RTNCODE-SIZE"8" with 4294967301 (status 5).
5. Not from this diff, a task of its own: `perform until 1 = 2 … end-perform display "no"` gives Java that javac refuses ("unreachable statement"), also without a CALL (g2, e8).
6. design/ has only the table and no `design/calls.md`. This belongs to T0869.

**In order**
- Defect 17: NOT ON EXCEPTION, nested ON EXCEPTION, EVALUATE, IF with both branches ending, GO TO, PERFORM UNTIL and a NULL pointer with ON EXCEPTION all compile and stop as run does.
- Status over 255, 256, negative, and GOBACK GIVING of the first program are covered by rows.
- The harness compares the status, and docs changed in all three languages.
- Not checked: CICS, NIST Java, golden. The merge with 34afca91e was not built.

**Lines for cases.md (Common)**
- "What is carried from a called program to `main`: does the first program take part in it at all? The first program names nothing, calls with GIVING or RETURNING, or only INVOKEs."
- "A refusal for a program that is called: a CALL by item or pointer has every visible program as a target; is a program refused for one that it never calls that way?"

Needs: the author corrects 1 and 2. For 3, the PM decides whether the author takes 34afca91e into the branch (I suggest this) or it is resolved in batch 292.

## Review 2 (RETURN)

T0882 second review (aa4e40a60 against 247fa695b): **RETURN**, for one regression. Read only; branch code not executed. The programs ran with main's binary of 00:53, whose code at this place matches 247fa695b.
1. **Confirmed by reading: the "not yet" stops programs that run right in Java today.** crates/cobaltite-java/src/calls.rs, `moves_of_given`: `has_large` gives `None`, so the run throws "not supported in Java". With `$set p64` on UNIX, `call "S" display return-code` and S `goback giving t`, run and Java of main's binary agree: t `pic 9(18) comp-5` 7 → 7; `pic 9(18) comp` 7 → 7; `pic x(8) comp-5` 18446744073709551614 → -2; `exit program giving t` → 7. The base takes the area (COMP-5) or decodes it (COMP). The branch ends all four at run time, and neither Result nor docs say they ran before. The reason in design/giving.md:52 ("a `long` of Java has a sign") does not hold without decimals: the low 8 bytes are what run gives. Correct it with rows in calls.tsv (COMP-5, COMP, a value over 2^63); at most a scaled item stays "not yet". Main's Java is wrong there (`9(16)v99` 7.50 → 750, run 7), so stopping is better.
2. **The docs name the wrong setting for it.** The area has 8 bytes through P64, not `RTNCODE-SIZE"8"`, which alone leaves it at 4 (micro_focus.rs:630). Places: docs/translation/java.md:830, its zh and ja line 338, giving.md:52. en, zh and ja agree with each other; README and execution.md (three languages each) also change with point 1.
3. **The "not yet" itself:** it has a message and a test (micro_focus.rs, `given_back_without_giving_of_the_call_hrlhlhpdf804`) but no row in calls.tsv or giving.tsv. It could be told before the run as a translation note (the IR has kind and size); moot once point 1 is corrected.
4. **Small, same patch:** the refusal "as there are several items … with other descriptions" (calls.rs, `moves_of_given`) has no test, and I found no program that reaches it (names are "t of g1", "t of g2"). Make it an internal error with a comment, or test it. It would also refuse a program for one it never calls.
**Review 1:** point 1 met (CALLS-346 to 350, 369); point 2 met for its programs (353, 354), but see 1; point 3 met (351, 352; one `int code`, only `Cobol.ends` exits with it); point 4 met (358 to 368). By reading, nothing else that passed before is lost.
**calls.tsv against 92a1541e1:** no row lost, 24 added. Expectations changed only by quotes around a trailing space; states only for CALLS-009 and 010 (now `ok`, with programs) and the 11 `refused` → `no-test`. Those 11 are told in the task log, not in the Result or the commit message.
**May follow:** at the merge with 949efc0a3 take its newer rows: most of the 11 are `defect` there, others (CALLS-012, 054, 069, 081, 090, 193) have other text or state, and it has CALLS-233 to 260. An object reference given to a CALL without GIVING also ends with "not supported in Java" (run: error 163), so "only" in the docs is slightly off. CALLS-161 stays with T0884.
**Line for cases.md:** "A new 'not yet' or refusal in a rewritten branch: run its programs with the binary from before; did they run right?"
Programs: /tmp/claude-1000/s/124976812947/scratchpad/T0882-rev2/ (L1, L2, L6, L8, L9; unix.toml).

## Review 3 (PASS)

T0882 follow-up (aa4e40a60..9fbf66312): **RETURN, docs only.** The code is right. Once the sentence below is corrected in three languages I need no further look. By reading; programs run only with main's binary of 00:53.

**To correct (missed before by me, in the docs since the base)**
- docs/dialects/compatibility/execution.md:88, docs/zh and docs/ja execution.md:51 still say that characters, a part, a pointer or `ADDRESS OF` given back to a `CALL` without `GIVING` are "not yet" and "Java refuses the program". This task makes Java move them to RETURN-CODE (GIV-036 to 038 `yes`), and design/giving.md:52 says so. Only the compiled program ends there now. This is the place in the docs that describes the changed result.

**Points of the last review**
1. Met. Without `has_large`, `fromBytes` reads the 8 bytes exactly and `longValue()` keeps the low 64 bits. Rows 370 to 376 cover COMP-5, COMP, COMP-X, EXIT PROGRAM, over 2^63 and decimals; scaled items are right too.
2. Met: the docs name P64, and the false reason in giving.md is gone.
3. Met: nothing of these numbers stays "not yet". An object reference is refused before the run, with row 377 and a test of both messages.
4. Met: both places are internal errors with a comment. Names are "t of g1" and "t of g2", so I see no way to reach the second.

**Broken by the correction:** nothing found. The object refusal stops no program that ran right in the cases I tried: a GOBACK that gives an object reference gave Java that javac refuses, `CALL … GIVING object` was already refused, and `EXIT PROGRAM GIVING` in the first program still goes on, as the check comes after `goes_on`.

**Other changed results in the docs:** exit status, scaled and 8-byte items and the object refusal are in java.md or the compatibility README, equal in en, zh and ja.

**May follow**
- execution.md:111 (zh, ja: 73) "gives back and gets all of this" could name the object reference as the exception; java.md does.
- CALLS-377 is `ok` with compiled `not looked at`: T0884 can fill it in.
- CALLS-371 and 374 to 376 are wrong compiled without a message; until T0884 lands no user page says so. If it misses this batch, execution.md:88 should.
- `Kind::Dbcs` now goes to `Cobol.number` without a test. Java refuses the DBCS item itself before that ("T, which has DBCS characters"), so it is not reached; it fits better with the internal errors.
