---
id: T1118
title: Java goes on with empty parameters where run ends: the first program has USING and is run without them
short: Java：首个程序缺少参数时应停止
state: review
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree: ../koopa-rs-t1133-java-usings
branch: t1133-java-usings
depends: []
claims: []
progress: 95
batch: 297
---

## Brief

Wrong result: Java exit 0, run ends with 'P is used, but the program was called without it' (exit 3). 137 lines of three_ways/differences.tsv have this cause. First version f206bc639 (taken back from batch 294), returned by the review: see the note to a41397, points in the review of 2026-12-29 12:12 (ADDRESS OF, UNSTRING, STRING overflow, SIZE ERROR are not reached; FILE STATUS, RELATIVE KEY, ASSIGN are missed; READ INTO AT END in the guide).

## Log

- 2026-12-29 pm: takes over T0778 (brief: tasks/done/T0778-java-reach-and-or.md); its points are part of this task.

- 2026-12-29 12:22 Read only (grammar-engineer), no code begun. Not from 7f2f38920: a smaller way. The parameters of the first program are always a `Cobol.Area`, so the check can stand where the bytes are read or written: `Area.storage()` looks at `calledWithout`, after "has no address"; `CobolSql.parameters` calls `calledWithout` for all without a description; `reach` keeps only the check of the length. That has UNSTRING, READ INTO, FILE STATUS, keys, ASSIGN, conditions and the programs in it. ADDRESS OF reads no bytes and gives the null address.
  - Places where Java reads too early: `Cobol.known(...)` before a statement (only if the parameter is there); STRING puts all texts together first (`string_by_items`, each only without an overflow; `take_clearing` too); `pieces.next(t())` of UNSTRING (the way with `hasNext`); UNSTRING DELIMITED BY T with a wrong POINTER.
  - Places where Java does not read and run stops: Q in `Q / K ON SIZE ERROR` with K = 0; a target in which the result does not fit, as run finds the target first; T passed by CALL (`shareWith`); INTO T of a STRING with a wrong POINTER.
  - 31 programs, most of them tried with run: ~/.cobaltite/patches/batch295/t1118/ (u*, a*, b*, c*.cbl).
- 2026-12-29 Compared by reading with batch295/java-295 (tree koopa-rs-java-values-294, 6a0678cee; not run). It covers the silent wrong result; close it with java-295:
  - Stops where run stops, same text: MOVE, DISPLAY, ADD, COMPUTE without a division, INITIALIZE, INSPECT, ACCEPT, SET, GO TO, conditions one by one (AND, OR, EVALUATE).
  - Refused before the first statement (`cannot_start_without`), so never silent: STRING, UNSTRING, a division, a computation with ON SIZE ERROR, READ INTO, FILE STATUS, RELATIVE KEY, ASSIGN, LINAGE, SQL, a part passed by CALL, contained programs. With `[[parameters]]` they run.
  - Lost by that against main: u1, u2, u3, u5, u5b came to their end in Java as in run and are now refused. The guide says so. The check where the bytes are read (tree koopa-rs-t1118, not compiled) would run them; it belongs to step B of root 1.
  - Left, not covered: `SET P TO ADDRESS OF T` for a missing T (u6). ir/unknown.rs `places` gives `Address::Of`, so Java writes `Cobol.known(t())` before the SET and ends with "a record is used, but it has no address"; run gives NULL. Seen with the built program of main; the lines are the same in java-295. `IF ADDRESS OF T = NULL` has no such line (u9). Rows needed: SET and IF with ADDRESS OF a missing parameter; the patch is Java leaving out `Address::Of` in `unknown_before`.
  - Left, text only: a use of T in a program with ADDRESS OF T says "a record is used" in Java, "T is used" in run.

- 2026-12-29 14:02 The ADDRESS OF part, on batch295 82e4e6451: branch t1118-address-295, worktree /home/demo/Workspaces/koopa-rs-t1118-295. SET and IF with ADDRESS OF a missing parameter give null in Java (CALLS-746, 747). Found with it: a parameter which the description gives ended Java before the first statement if the program takes its address; corrected (CALLS-748). SET P TO ADDRESS OF an item whose bytes are not known ended run, but the address needs none of them; corrected in `unknown::checked` (CALLS-749). u1 to u5b stay refused until step B of T1125.
- The batch had three stale expectations, red without this work: two tests of refused_when_run.rs (words of T0994) and the line address-passed.cbl of differences.tsv. Corrected in the same commit, with the message in docs/using/calls.md.
- 2026-12-29 14:10 Committed as 82f3a2169; precheck against 82e4e6451: see its result in the report. Whole three_ways and NIST not run.

- 2026-12-29 19:44 java-engineer: case table written, no code (progress 15: step 1 of code, tests, docs). CALLS-844 to 874 in the worktree, not committed. Found: the silent wrong result of the brief is gone in this tree (batch 295, `cannot_start_without`); 14 lines of differences.tsv are left with this cause and 1 with the class library, all "refused before the first statement". What is left of the task is lifting that refusal. Run tried by hand with the binary of Dec 29 00:53 on the 31 programs and about 65 more (~/.cobaltite/patches/batch297/t1133/missing/gen.py, gen2.py); Java only read.
- 2026-12-29 19:45 java-engineer: PM decided: written here, T1125 slice 4 no longer has it; the tree koopa-rs-t1118 may be used. Code begun, no pool yet.

- 2026-12-29 20:11 java-engineer: code, tests, tables, design and docs (en, zh, ja) written with points 10 to 15; nothing compiled (Rust) or run in the pool, not committed. The runtime .java files compile with javac. About 120 test programs were run with the old binary of `run` first: as the rows say; one kind follows this tree, not that binary (STRING with a function, `string-subscripts` = once). Patch: ~/.cobaltite/patches/batch297/t1133/t1118.patch.
- 2026-12-29 21:10 java-engineer: committed alone, 32a0876a4 on cf24bf574 (branch t1133-java-usings). The last pool run (r3) ended green, 8 of 8 binaries; no pool run after it. Not run: the commands of ~/.cobaltite/patches/batch297/t1118/tomorrow.sh <machine>, and the full precheck.sh (only its text part, no finding).

## Time

- 2026-12-29 13:41 → 2026-12-29 14:10 grammar-engineer (ADDRESS OF part, beside T1107, with the waits)
- 2026-12-29 19:33 → 2026-12-29 19:44 java-engineer (11 min for both tasks) (case tables, both tasks of this worktree together)
- 2026-12-29 19:45 → 20:11 java-engineer
- 2026-12-29 20:12 → 20:59 java-engineer (with the pool runs)

## Cases

CALLS-844 to 883 (40 rows), CALLS-723, CHK-006 to 009.

Rows: `design/cases/calls.tsv` CALLS-844 to 874 of the worktree. They replace CALLS-723 (to `yes`) and CHK-007 to 009 when the code is there.

Way proposed: a parameter of the first program which is missing is an area without storage which knows its name, so the look at the address which `Cobol.Area` makes already ends the run where its bytes are read or written; no new test at each access. The lines `Cobol.given` stay. By hand are left: STRING (each item only without an overflow), UNSTRING (receivers without a piece, DELIMITED BY with a wrong POINTER), a division or size error (Q read or found though Java does not come to it), CALL with a part. ~/Workspaces/koopa-rs-t1118 has an uncompiled patch for most of it.

What changes in the generated Java of programs which were right before: `main` of a first program loses the block with `Cobol.fail`; STRING, UNSTRING and divisions get other lines only where one of their items is a parameter of the first program. All others stay the same.

Valid programs which must not be refused or change:

- a first program with USING which never comes to its parameters, or only in a branch, AND, OR, WHEN, UNTIL or a phrase which is not evaluated
- the usual test `IF ADDRESS OF T = NULL`, and SET ADDRESS OF T to storage of its own and then every use of T
- LENGTH OF T and FUNCTION LENGTH(T)
- the same program with `[[parameters]]` or `parm`, whole or in part
- the same program called by another one with all arguments, and with fewer
- MF: T passed on to a program which does not use it; GC the same with UCA001
- a file whose FILE STATUS, RELATIVE KEY, ASSIGN or LINAGE is a parameter, never opened
- EXIT PROGRAM GIVING of a parameter (CALLS-730)

Not part of it, stays as it is: a CALL with fewer arguments whose use Java does not find (refused at the translation), the class library which calls programs (CALLS-732), a first program which is called too (CALLS-733). EXEC SQL does not apply: without a description it is refused before.

## Result

Done and committed: 32a0876a4. Java goes as far as run where the first program has USING and is run without its parameters.

- Green on the pool with this code: `cargo check` of cobaltite-java and cobaltite-cli (no warnings); 15 test binaries of cobaltite-java; three_ways for the programs in ~/.cobaltite/patches/batch297/t1118/three_ways-programs.txt; arithmetic_cases, call_cases, control_cases, file_cases, library_routines_java, strings_cases, table_cases, two_runs of cobaltite-cli.
- Not run: mf_organization, mf_record_locks, micro_focus_prototypes (guide examples) of cobaltite-interp; unspecified (guide on calls) of cobaltite-cli; docs_contents, manual_pages, design_cases of cobaltite-rules; the Oracle suite. Commands: ~/.cobaltite/patches/batch297/t1118/tomorrow.sh.
- Two defects of compiled programs found and registered as rows CALLS-889 and CALLS-890 (found.md).

## Notes for others

## Review 1 (PASS)

T1118 (ADDRESS OF part), 82f3a2169 on 82e4e6451: PASS, nothing holds it up. By reading; I built nothing. Six small programs tried only with main's old binary (run, compile).
- Stops that must stay do stay. Only the addressed place itself is left out (/home/demo/Workspaces/koopa-rs-t1118-295/crates/cobaltite-ir/src/unknown.rs:420); its subscripts are still checked. In Java, `E(I)` with I = 0 stops in `checked_occurrence` and `T(I:1)` with I = 0 in the `Area` constructor (Cobol.java:5146, `checkPart`), so no silent address comes out.
- Same in the three ways: the old binary gives the same for run and compiled in all my trials (NULL at offset 0; E(2) and T(2:1) "there is no address of ..."). The new Java gives the same by reading.
- The changed expectations are right: two follow T0994's words ("a subscript of E is 0"), and the removed line of differences.tsv (address-passed.cbl) has lost its cause, as Java now stops like run.
- Guide: calls.md:239-240, input/sql.md:123 and translation/java.md:154 are there in en, zh and ja.
Notes:
1. The cited pages do not say NULL: HRLHLHPDF620S001 says a surplus parameter must not be referenced, HRLHLHPDF60L is the OMITTED condition. Better: HRLHLHPDF804 (OMITTED is "equivalent to passing a null address"); for IBM, Programming Guide 6.4 p. 567 (address compared with NULL). Both speak of a CALL; for the first program of a run NULL stays our reading, so say so in the row. C2 M0 R6 G0 U6 = 24.
2. ADDRESS OF a later item or part of a missing parameter (E(2), T(2:1)) stops with "there is no address of ...", but the guide says simply NULL. The message has a test only for a LINKAGE record without an address (messages_in_source_encoding.rs:88), not for a missing parameter. One sentence and one case. C4 M0 R6 G0 U6 = 30.
3. CALLS-748 and 749 do not run compiled ("not looked at", "read"); run them with the area's tables in the batch.
- 2026-12-29 16:00 pm: no agent works on it; back to planned for batch 296, what is written stays as recorded above.

- 2026-12-29 19:46 pm: written by the author of T1133 here, not as slice 4 of T1125; the patch in koopa-rs-t1118 may be used.
