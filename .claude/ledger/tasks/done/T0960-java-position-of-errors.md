---
id: T0960
title: Java - the message of a run-time error names another statement than run
short: Java 错误位置与 run 不同
state: merged
updated: 2026-12-29 09:56
actual_min: 125
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0928-on-java
branch: t0928-on-java
depends: [T0887]
claims: [crates/cobaltite-java]
progress: 100
batch: 295
---

## Brief

Two defects found by the comparison of the three ways (T0887, defects 41 and 42, with hashes of the programs):

- What GOBACK GIVING gives back does not fit the item after RETURNING: run names the GOBACK, Java the CALL, sometimes in another file (about 25 programs, MF).
- OPEN, SORT USING, MERGE and OPEN of several files: run names the file or operand, Java the statement (about 45 programs).

A misleading message, so high. Done when the lines of both are gone from `differences.tsv`.

## Log
- 13:11: committed as dfcfa0ae2 in ../koopa-rs-t0928-on-java (branch t0928-on-java; parents 6a0678cee and main ee25a9b97), with T0960, T0941, T0942, T1076 and T0928. Named tests green on i-001a82d76178da5dc; logs ~/.cobaltite/scratch-moved/java294/joined1.log to joined4.log. Not run: golden full (Cobol.kg changed), three_ways (its three lists merged with main by lines).

- 2026-12-29 06:29 runtime-engineer: started without a machine, with defect 44 of T0887 (Java must MOVE what CALL RETURNING gives back, IBM).

- 2026-12-29 07:53 runtime-engineer: written in ../koopa-rs-t0960-position (branch t0960-position on 2649ae5f0, uncommitted; patch /tmp/claude-1000/s/124976812947/scratchpad/T0960/all.patch). Java suite green before the last move of a test; 94 lines of differences.tsv go. Left: read r6.log (three_ways of the programs concerned), precheck, commits (defect 44 apart, T0887 texts apart).

- 2026-12-29 09:22 runtime-engineer: on main (a964a2ebd), machine i-072d09db42d0c121b. Minor points 2 and 3 of the second review of T0953 taken in (TLK-012, TLK-014).

- 2026-12-29 09:56 runtime-engineer: committed, tip 2871c11e6 on a964a2ebd. Full three_ways green on 187fc7184 (38366 programs, 588 s), java suite 0 failed there; precheck of the tip ok.

## Time

- 2026-12-29 06:29 → 2026-12-29 07:55 runtime-engineer (beside T0953)
- 2026-12-29 09:16 → 2026-12-29 09:56 runtime-engineer

## Result

Commits in t0960-position on a964a2ebd: aba5c5566 (T0887 texts), 617760a25 (points 2 and 3 of the second review of T0953), 07aca54e7 (defect 44), 187fc7184 (places of messages), 2871c11e6 (guide).

- Java tells the place of the WHEN of SEARCH and EVALUATE, of the file of SORT and MERGE, and of the GOBACK or EXIT PROGRAM of what a CALL cannot take. All lines of both causes, and the 3 of defect 44, are gone from differences.tsv; 4 new lines are new tests of the known compiled defect "GOBACK GIVING of characters".
- Only the tip and 187fc7184 were tested, not each commit by itself.

**Affected:** Java for IBM with an edited item after RETURNING of a CALL: PIC XXBX gave `ab c`, gives `ab` and two spaces, as run and compiled do. docs/using/calls.md#an-edited-item-after-returning-for-ibm, tested in files_and_calls.rs. Else only the place and words of Java's error messages.

Found, not done: a statement which uses only one element of a circular table (`DISPLAY B(1)`) is not refused in run or Java, as its place does not depend on the length. TLK-012 says so now ("uses the group").

## Notes for others

For the merge with the calls tree (join-calls-294, its uncommitted state of 2026-12-29 09:22 tried with `git merge-tree`):

- The Java sources merge without a conflict in text, but both change `calls.rs` (`call_one`), `data.rs`, `procedures.rs`, `sharing.rs`, `statements.rs` and `Cobol.java`. To look at by hand: in `call_one` the calls tree works with `returning` (subscripts held, settled part); the block here for an edited item (IBM, "the rules for the MOVE statement") moves the item `a` once more and must come after its copy, with the held item, not `call.returning`. The new refusals there (`IllegalStateException` after the CALL) could name the GOBACK with `Cobol.at(<object>.leftAt, ...)` as the others do.
- Conflicts in text: files_and_calls.rs, differences.tsv, design/calls.md, design/cases/calls.tsv and files.tsv, compatibility/execution.md (en, zh, ja): both sides stay. No row id is used twice.

## Review 1 (RETURN)

T0960: **RETURN** (a964a2ebd..2871c11e6). Points 1-4 are wrong results, refusals or places that neither tests nor docs tell.
How checked: no cargo. I ran the `run` and `java` of main's existing `target/debug/cobaltite` on small programs. What the branch does in Java is read from its code.
Programs: /tmp/claude-1000/s/124976812947/scratchpad/T0960-review/{sub,num,natl2,fall}.cbl

Confirmed:
1. **Wrong result without a word: the subscript is evaluated twice.** crates/cobaltite-java/src/calls.rs:1456-1462 stores into `a`, then moves `a` to `a` and evaluates its subscripts again. Program sub.cbl (IBM): `CALL 'SUBS' RETURNING T(I)`, T `PIC XXBX OCCURS 2`, I redefines the first byte of T(1), '2bc' comes back. `run` shows `2b  xy z`. On the branch the first store makes I 2, so T(2) is edited and T(1) is not: `2b cxy  `. If I becomes 0 or no digit, Java stops. Hold the place once (`held_place`), as for MF. Page: Enterprise COBOL 6.5 Language Reference, p. 332.
2. **Numeric-edited item, IBM: wrong place, words and name; an effect not told.** Program num.cbl: `PIC ZZ9` on both sides, the called program leaves `abc` through a REDEFINES. `run`: `num.cbl:19:12: L does not have a valid number in it, but X"616263"` (the GOBACK). Main's Java shows `abc|` and ends with 0. The branch goes through `de_edited` and stops at the CALL (7:12) with `'abc' is not what its picture shows`. `find_told` (calls.rs:246) covers only SystemArea.
   - docs/translation/java.md:720 (en, zh, ja) promises the GOBACK for every program.
   - The guide tells only of another DISPLAY, not that a program which ran now stops.
   - The only test uses `PIC XXBX`; numeric-edited, valid and invalid, has none.
3. **New refusal without a test, not told.** calls.rs:1458 includes `NationalEdited`, but `moved` refuses that (crates/cobaltite-java/src/texts.rs:470). Program natl2.cbl (IBM, `PIC NNBN USAGE NATIONAL`): main translates it, the branch refuses it with "MOVE to the national-edited item R". Main's result was not edited again, so refusing can be right. It needs a test at its place, a row, the guide (en, zh, ja) and `Affected`.
4. **End of the text: `run` and Java still differ.** Program fall.cbl (MF): `CALL 'POSS' GIVING R`, POSS ends without GOBACK. `run` tells `fall.cbl:0:0:`, Java `fall.cbl:7:12`. java.md:721 describes Java's place but not that `run` differs; there is no test and no row, and design/calls.md:48 says "as `run` finds it there". `0:0` is a defect of `run` (`End::Leave` without a position, crates/cobaltite-ir/src/statements.rs:333). Correct it here, or make it a task and name the difference.
5. **SEARCH ALL has no test.** searching.rs:61 was changed (place of the WHEN), but error_positions.rs has only SEARCH and EVALUATE, and CTL-187 does not name it. Example: `WHEN E(I) = X(J)` with J = 0.
6. **Compiled is claimed, not shown.** The guide says "what `run` and compiled programs give", but CALLS-381 has "not looked at" for compiled. Add a case in apps/cobaltite-cli/tests/compile, or name the three_ways run in the row.

Doubts:
7. `leftAt` belongs to the object and is cleared only at the start (procedures.rs:554, 692). MF, recursive with LOCAL-STORAGE: the inner call leaves by GOBACK, the outer one reaches the end of the text; Java then names the inner GOBACK. Read only, not run.
8. zh and ja intro of docs/using/calls.md word it as history ("结果不同了", "変わりました"); en says "gives another result".
9. By the task file only 187fc7184 and the tip were tested, so aba5c5566, 617760a25 and 07aca54e7 are not known to be green.

Nothing wrong found in: places and order of errors of SORT and MERGE against the interpreter, EVALUATE, MF GOBACK/EXIT PROGRAM with GIVING, the TLK-012/014 tests. No task ids in the docs; en, zh and ja otherwise say the same.
Proposed for cases.md: "An item which gets a value in two steps (store, then edit or convert): its subscripts are evaluated once, also when the first step changes them"; "A rule for edited items: alphanumeric-, numeric- and national-edited each, valid and invalid contents".

## Corrections after review 1 (2026-12-29, uncommitted in the worktree until tested; for batch 295)

1. RETURNING T(I) into an edited item: the place is held once (`held_place`), also for a binary item which goes in two steps. Test `edited_items_of_returning_for_ibm`, compile case returning-edited-ibm, CALLS-383.
2. Numeric-edited: the error has the GOBACK, the name and the bytes, as run (`find_told` for other compilers than Micro Focus, `Cobol.notGiven`). CALLS-384, CALLS-385.
3. National-edited: refusal tested, CALLS-386, guide (en, zh, ja).
4. `End::Leave` at the end of the statements has a position in the IR (`end_of_statements`: the last character of the PROCEDURE DIVISION), so run, compiled and Java name it. CALLS-387, compile case returning-end-mf, HRLHLHCPRO01U958.
5. SEARCH ALL: in the test, CTL-187.
6. Two cases in tests/compile.
7. Was right: `leftAt` is given back after a CALL of a program which is running already. CALLS-388.
8. zh and ja wording corrected.
Also: FILES-336 and FILES-337 broke `every_row_has_its_program` of file_cases.rs (each row of files.tsv needs a program there); they are CTL-188 and CTL-189 now. The tip 2871c11e6 is red for that test.

Tested before the stop at 01:23 UTC: error_positions 5, files_and_calls 26, and the suites of ir, interp, llvm, native and of the cli up to three_ways, green but for file_cases (see above, corrected after that run and not run again). Not run: unit_test and what comes after it in the cli, java other than those two files, three_ways full, precheck.

## Review 2 (PASS)

T1074: PASS by reading, on condition that it compiles and its tests pass. T0960: PASS by reading, commit 06c4c4e13. Nothing was built or run by me except small trials for T1074 with main's older binary. I changed nothing.

**T1074** (worktree koopa-rs-t1074-call-prefix on 0657ed1d4, uncommitted, never compiled)
No blocking finding.
- Names: the trimming of spaces and NULs and the numbers such as X"91" agree with `called_name` of cobaltite-rules. FORMAT staying 23 fits its own rule. The docs say the same in en, zh and ja.
- Trials with the older binary: for MF, "EN", "E2", x"4532" and z"E2" all reach `ENTRY X"4532"`, so the ENTRY rule is right. IBM and GC take X"535542" and refuse z"SUB".
- An item whose only value is NULs is not lost without a word: a CALL without any name still gets `call-target` (crates/cobaltite-graph/src/calls.rs:33). I found no test for it in the patch.

Notes, none holds it up:
1. An MF hexadecimal literal with an odd number of digits is valid (HRLHLHCLANU014F001), but `hexadecimal` passes `OddDigits::Refused`, so the name is unknown. That is told, not wrong. The list of reasons in docs/ai/graph-export/README.md (en, zh, ja) does not name it.
2. prototypes.rs and called_as.rs still use `unquoted`, so by reading a CALL of z"SUB" is not compared with its prototype. The author names this under Notes for others; it needs a task.
3. Still to run: the author's list in the task file (Result).

**T0960** (06c4c4e13, the tip after 2871c11e6; worktree clean)
The commit's changed lines are the same as the diff I read. All nine points of review 1:
1. Subscript evaluated once: corrected (`held_place`, also for a binary item stored in two steps). CALLS-383, Java and compiled tests.
2. Numeric-edited item: the message has the GOBACK, the name and the bytes, as in run. CALLS-384/385. The guide says that such a program now stops.
3. National-edited item: the refusal is tested at its place. CALLS-386, guide in three languages.
4. End of the statements: the position is now in the IR, so run, compiled and Java name the same place. CALLS-387, HRLHLHCPRO01U958. docs/translation/java.md is corrected in three languages.
5. SEARCH ALL: in the test and in CTL-187.
6. Compiled: cases returning-edited-ibm and returning-end-mf.
7. `leftAt` with a program that calls itself: saved before the inner CALL and given back after it. CALLS-388, with a test.
8. zh and ja introduction: no longer worded as history.
9. Commits not each tested: still open. The author says 2871c11e6 is red in file_cases (`every_row_has_its_program`), so take the branch only up to 06c4c4e13, never to 2871c11e6. aba5c5566, 617760a25 and 07aca54e7 are not known to be green either.

No new finding. The new CALLS and CTL numbers clash with neither main, batch294 nor batch294-docs.

Test state, from the task file and not checked by me:
- Green before the stop: error_positions 5, files_and_calls 26, ir, interp, llvm, native, and cli up to three_ways except file_cases. The task file names no run of the commit itself.
- Must run before the merge: file_cases (corrected, not run again), unit_test and the later cli tests, the other java suites, three_ways in full, precheck.
- The IR change gives every program's end a position. In three_ways and in expected outputs, look for a `0:0` that is now a real place.

The task file still calls the corrections "uncommitted"; its Result needs the commit id and the test counts.

- 11:01 Corrections committed: 06c4c4e13. Green: cobaltite-java whole, three_ways full (411 s), cli compile, file_cases, call_cases, control_cases, calls, unit_test, unspecified, user_rules, with_data, written_files; ir, interp, llvm, native and the rest of the cli in the run before (01:23 UTC, same product code). Precheck against a964a2ebd: ok (108 s).
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
