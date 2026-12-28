---
id: T0953
title: Crashes found by comparing the three ways - Java translation, stack overflow, compiled CALL with ON EXCEPTION
short: 三种方式对比发现的崩溃
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0953-crashes
branch: t0953-crashes
depends: [T0887]
claims: [crates/cobaltite-java/src/areas.rs, crates/cobaltite-java/src/sharing.rs]
size: S
estimate_h: 2
progress: 100
actual_min: 135
started: 2026-12-29 04:44
updated: 2026-12-29 07:53
---

## Brief

Defects 28, 36, 37 and 38 of "## Defects" in tasks/T0887-three-ways-compared.md:

- 36: `cobaltite java` panics at crates/cobaltite-java/src/areas.rs:720 (20 Micro Focus programs, such as ACCEPT FROM ENVIRONMENT).
- 37: `cobaltite java` panics at sharing.rs:94 (GLOBAL item in the LINKAGE SECTION).
- 38: run, compile and java overflow the stack on `01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.`
- 28: a compiled CALL with ON EXCEPTION panics.

Correct the cause; where a form is not done yet, it is refused before anything runs. Look for the same mistake beside each (other places that index the same table, other ways to make a circle of ODO). A test for each in run, compiled and Java; the lines in differences.tsv go in the same commit.

## Cases
design/cases/tables-and-linkage.tsv of the branch (TLK-001 to 009), page design/tables-and-linkage.md.

## Log
- 2026-12-29 04:44 runtime-engineer: started; four causes found (28: described.rs reads the name of RETURNING without one; 36: no area for the items of ACCEPT FROM ENVIRONMENT and for the RETURNING item of the first program; 37: OuterBased left out in owner, nest.rs, statements.rs; 38: the place of the object of DEPENDING ON is asked for its length, which depends on itself).
- 2026-12-29 04:47 runtime-engineer: paused for the review of T0887, on again at 05:07.
- 2026-12-29 05:31 runtime-engineer: corrected with tests. cobc 3.2 on the program of 38: "'A' is not numeric"; HRLHLHPDF40F: data-name-1 "must describe an integer". Refused at the description, also when no statement uses the table.
- 2026-12-29 05:45 runtime-engineer: i-08c0835d41f384824 has a load of over 200 (several tasks): compile.rs 36/36 took 8 min, the suites of ir, interp and java about 25 min.
- 2026-12-29 06:42 runtime-engineer: review 1 taken up on the tip of batch 293. A circular LINKAGE table is left alone unless used; Java refuses a first program with RETURNING, with the guide in docs/using/calls.md. Lists of three_ways: full run 1 on 21741df75 (38156 programs, 97 findings, all read), full run 3 on d4a4615a6 (38321 programs, 6 findings, all read).
- 2026-12-29 07:53 runtime-engineer: 2649ae5f0 (merge of d4a4615a6 with the review points and the lists). Full three_ways green on that tree (38321 programs, 548 s). unit_test was red on d4a4615a6 already by ways.rs (javac without -XX:-UsePerfData, from T0887): corrected.

- 2026-12-29 08:01 runtime-engineer: review 2, guide and test corrected in branch t0953-guide on ec3a4f9c3; check_for 19 passed.

## Time
- 2026-12-29 04:44 → 2026-12-29 04:47 runtime-engineer
- 2026-12-29 05:07 → 2026-12-29 06:28 runtime-engineer (22 min of it for T0887)
- 2026-12-29 06:42 → 2026-12-29 07:53 runtime-engineer (with T0960 beside it while the runs went on)
- 2026-12-29 07:59 → 2026-12-29 08:01 runtime-engineer (review 2)

## Result
c95a9c49c and 59f57390f on f2fc62968 (T0887). The second refuses only circles, so that no program which ran before stops. Precheck against f2fc62968 ok; suites of ir, interp and java 0 failed; compile.rs 36/36.
- 28: right in compiled code. 38: refused at the description in run, compile and java. 36: ACCEPT FROM ENVIRONMENT refused by Java in words; Java refuses a first program with RETURNING, as run and compile do (2649ae5f0).
- 37: a contained program uses the item in Java; SET of its address there is refused by Java.
- 2649ae5f0: a circular LINKAGE table is refused only where a statement uses it; the lists of three_ways are those of a full green run.

**Affected** (in place of "none" in the first report): Java programs whose first program has RETURNING in its header were made before and are refused now, as in run: a called program translated alone, one given before its caller (`S.cbl MAIN.cbl`), or one which is first in a source with its caller. The Java of the last two ran when started with the class of the caller. Remedy: the caller first; docs/using/calls.md#a-program-with-returning-which-was-given-first, tested in check_for.rs::a_program_which_is_called_hrlhlhpdf307.
## Open

- `cobaltite check` passes a program with a circular table (a table whose length depends on itself): it does not lower, so only run, compile and Java refuse it.
- An object of DEPENDING ON which is another group or no integer is refused only where a statement uses the table; cobc refuses it always.

Found by the full run, for new tasks:

- Java, IBM: DISPLAY of a numeric EXTERNAL item without a value stops with "' ' is not a number"; run shows a space (dfl386). Beside the known ACCEPT into an EXTERNAL item.
- Compiled, MF: GOBACK GIVING of an item which is not COMP-5 to a CALL without GIVING gives a wrong RETURN-CODE without a word (row CALLS-376 and 25 lines of differences.tsv); of characters it stops only when it is reached.
- run, MF: a program which comes to the end of its text and whose RETURN-CODE does not fit the item after RETURNING: the message has the place `0:0`.

## Review 1 (RETURN)

T0887 review (one point open) and T0953 review.

**T0887, commit f2fc62968 in t0887-three-ways:** review points 1 to 8 are done.
- **Full run** on i-0cd464944c086fd77: 36086 programs in 10 min 16 s. It was red with 42 findings, now all in the tables. They were run again apart from the 3 unneeded lines of messages.tsv; the full run was not repeated.
- **Findings:** 25 loops without an end, 10 programs not the same twice, 2 panics of `run` (defect 38), 3 of new defect 44, 2 of them new differences once the folder name was left out.
- **Defect 44** (IBM, CALL RETURNING an edited item): run and compiled give `ab  c`, Java `ab cd`; the page has to decide. 45 is a file path in a message. Both are in the task file.

**T0953, commits c95a9c49c and 59f57390f in t0953-crashes, on f2fc62968:** none of the four panics or overflows any more.
- 28: compiled code does ON EXCEPTION.
- 36: Java refuses ACCEPT FROM ENVIRONMENT in words.
- 37: a contained program can use the GLOBAL item in Java; SET ADDRESS OF it there is refused.
- 38: run, compile and java refuse with "A is not an integer" (HRLHLHPDF40F; cobc refuses it too), also when no statement uses the table.

**Tests:**
- T0887: sample 11 passed, 1 ignored.
- T0953: ir and interp suites on the last commit, 0 failed. The whole java suite, 0 failed, ran before 59f57390f; after it only `pointers`, 20/20.

**Precheck:**
- f2fc62968 against 158cce47d: ok (rules 40 passed; three_ways 11 passed, 1 ignored).
- 59f57390f against f2fc62968: commit, text, check, clippy, rules, tests ok (rules 40; compile and three_ways 47 passed, 1 ignored; interp programs 90; ir 4; java 26).

**Docs:** design/three-ways.md, new design/tables-and-linkage.md, a case table for each. User docs: none.

**Affected:** none. The programs now refused crashed the translator before.

**Time:** T0887 42 min after the review, T0953 62 min; both 95 %.

**Open:**
- T0887: the counts for the wide patterns in not_yet.tsv (COMPUTE, DIVIDE, CALL of, SORT) need one more full run.
- Java still runs a first program with RETURNING, which run refuses (T0941, defect 2); 5 lines in differences.tsv.
- `cobaltite check` passes a program with a circular table.
- DEPENDING ON another group or a non-integer is refused only where a statement uses the table; cobc refused the group I tried at its description.

**Needs:** a machine for about 12 min for that full run, best on 59f57390f, as it confirms both sets of tables.

**Details:** /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0887-three-ways-compared.md and T0953-crashes-found-by-three-ways.md
- 2026-12-29 06:41 pm: batch 293 at 21741df75 is red in three_ways (two stale lines, see scratchpad batch293/three-ways-red.log). T0953 merges that tip, runs three_ways in full, renews the lists; no full test of batch 293 before that is in.
- 2026-12-29 07:00 pm: the tip to merge is now 7defa8cf0 (with T0927), not 21741df75.

## Review 2 (RETURN)

T0953, second review (`git diff d4a4615a6 2649ae5f0`): **RETURN, for one small point (guide in three languages and one test; no change to the code).** Everything else holds. If only that point is changed as below, I need no third look.

Basis: I read the whole diff. The probes ran on the older main binary, so they show the behaviour before this commit. What the branch does now is by reading.

**Must-fix**
1. docs/using/calls.md, "A program with RETURNING which was given first" (also zh, ja), and the refusal at crates/cobaltite-java/src/lib.rs:534: programs that were right in Java are refused now, and the guide does not name them.
   - Input: `cobaltite java --dialect MF -o o S.cbl MAIN.cbl`. S has RETURNING in its header, and MAIN has `CALL 'S' RETURNING R`. The same holds for one source with S in front of MAIN.
   - Before (run): both translate, `java M` shows `A`. Java gives `main` to each program that nobody calls, not only to the first one.
   - Now (read): refused, because only `translators[0]` is looked at. `S.cbl` before `MAIN.cbl`, or a called program in front in one source, is easily met.
   - "Who is affected" names only people who translate called programs one by one, and says such a program needs its caller anyway. That is not true of this case, where the caller is there.
   - `run` refuses this order too (run), so the refusal can stay. Add to the guide in en, zh and ja: whoever gave the called program before its caller, or has it first in one source; the Java was made and ran before; put the caller first.
   - Add the order `S.cbl MAIN.cbl` to `a_program_which_is_called_hrlhlhpdf307` for run and java, and name it in TLK-013. The test has only S alone and MAIN before S.
   - Not advised: adding `starts[0]` to the condition. It would keep these programs, but Java and `run` would differ again.

**The two points of the first review: done**
- Circular tables: `circular_tables` leaves out LINKAGE; a statement that uses such a table is refused in `count_of`, before the place is computed. Tests: unused in run, compiled and Java; used in run and Java, in all three dialects.
- No right program is lost by the table rule. A circular table in WORKING-STORAGE overflowed the stack before (run). A group as the number without a circle was already refused in the same words when used (run, MF, IBM, GC).
- Java refuses a first program with RETURNING in the words of `run`. `check --for java` does not, and that is tested.

**Lists: no line hides a new defect of this commit**
- I grouped the changed lines of differences.tsv by cause. The removed ones include the panics, the RETURNING lines and Java that did not compile.
- Added lines and their tasks: GOBACK GIVING compiled T0884; positions T0960; first program without parameters and number checks T0941; numeric EXTERNAL T1034. Times and endless loops are no defects.
- One added cause has no task that I found: `policy_of_file.rs::omitted_parameter_passed_on_uca001#ddfd8042` (a section of the DECLARATIVES, Java warns of "this", an error only with -Werror). Please give it a line in a task.

**Minor**
1. Task file: Result still says that Java runs a first program with RETURNING, and "Affected: none". Both are out of date.
2. TLK-012: a used circular LINKAGE table is only `read` for compiled. The loop in `circular_tables_are_refused_in_each_way_hrlhlhpdf40f` could take it as a second source.
3. A circular LINKAGE item named only in `PROCEDURE DIVISION USING A`, with no other statement, has no test or row. The old binary overflowed on it (run). I did not establish what the branch does.

**For the merge:** nest.rs, sharing.rs (`owner`) and statements.rs now handle `OuterBased`, the cause of my must-fix 1 on T1011. Expect overlap in sharing.rs with T0883/T1011; CALLS-475 to 484 should be looked at on the merged tree.

**Proposed line for cases.md**
- A refusal for "the first program": the same programs in the other order, and in one source with the called one in front. Did a way start another program than the first, and was it right before?
