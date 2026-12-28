---
id: T0953
title: Crashes found by comparing the three ways - Java translation, stack overflow, compiled CALL with ON EXCEPTION
short: 三种方式对比发现的崩溃
state: review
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

## Time
- 2026-12-29 04:44 → 2026-12-29 04:47 runtime-engineer
- 2026-12-29 05:07 → 2026-12-29 06:28 runtime-engineer (22 min of it for T0887)
- 2026-12-29 06:42 → 2026-12-29 07:53 runtime-engineer (with T0960 beside it while the runs went on)

## Result
c95a9c49c and 59f57390f on f2fc62968 (T0887). The second refuses only circles, so that no program which ran before stops. Precheck against f2fc62968 ok; suites of ir, interp and java 0 failed; compile.rs 36/36.
- 28: right in compiled code. 38: refused at the description in run, compile and java. 36: ACCEPT FROM ENVIRONMENT refused by Java in words; the first program with RETURNING no longer panics, but Java still runs it where run refuses (T0941, defect 2; 5 lines in differences.tsv).
- 37: a contained program uses the item in Java; SET of its address there is refused by Java.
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
