---
id: T1012
title: IBM: a table element with OCCURS DEPENDING ON whose object is in the same element crashes
short: IBM ODO crash in a table element
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1094-flaky
branch: t1094-flaky
depends: []
claims: [crates/cobaltite-semantics]
progress: 100
batch: 295
---

## Brief

cobaltite run --dialect IBM ends with a stack overflow for a table element that holds C OCCURS 1 TO 3 DEPENDING ON N with N in the same element. Program: /tmp/claude-1000/s/124976812947/scratchpad/t0884r/odo2.cbl (copy in ~/.cobaltite/patches/batch294/t1012). Seen on main before T0884 only. Find what the Language Reference says about the object inside the element, then run it or refuse it with the page; never crash. Try run, compile, java, check and graph.

## Cases

Settled by pages, so refused, no point: the object of DEPENDING ON "cannot be subscripted" and "cannot be variably located" (Enterprise COBOL 6.4 LR, PDF p. 233; 3.4 LR, PDF p. 215); "must have a fixed location" and must not lie in the range of the table (HRLHLHPDF40F, ED 7.0 en, VC 11.0 ja).
The circle in the code: the place of N needs the length of an element of T, that the number of C, which is N.

| Case | Expected |
| --- | --- |
| N and C DEPENDING ON N in an element of T, OCCURS 3 (IBM, GC, MF with ODOSLIDE); T used, G used, N(1) used | refused before the run, at the name after DEPENDING ON |
| the same, N in a group of the element; T itself with DEPENDING ON | the same |
| DEPENDING ON N(1) | the same |
| two tables, each with the number of the other | the same, never a crash |
| no statement uses it, also in the LINKAGE SECTION | runs (known limit of design/tables-and-linkage.md) |
| MF without ODOSLIDE | as now: N needs a subscript; not used: runs |
| N before the table T, in the same group; valid neighbour | runs |
| run, compile, java, check --for run | the same message; check alone and analyze do not crash |

## Log

- 2026-12-29 pm: moved up, now: a crash (class A).

## Time

- 2026-12-29 13:21 → 2026-12-29 13:32 manual-researcher
- 2026-12-29 13:35 → 2026-12-29 13:51 manual-researcher (after the review)

## Result

Commit b41158447 (branch t1094-flaky, on 986f272ba of T1094). Refused at the name after DEPENDING ON, in run, compile, java and `check --for`: "N cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON". IBM, GC, and MF with ODOSLIDE. check alone and analyze come to their end.

- Tests: programs.rs `numbers_in_a_table_of_varying_occurrences_hrlhlhpdf40f` (IBM, GC, forms), check_for.rs `a_number_in_the_element_of_its_table_hrlhlhpdf40f` (each command; MF with ODOSLIDE). Rows TLK-014 to 017.
- cobc 3.2: refuses the form by default, takes it with -std=ibm and mf, where the manuals forbid it.
- precheck against 42d812b12: ok (143 s). table_cases 2/2, compile `circular` 1/1, java pointers `circular` 1/1 were run before the last change, which was of tests and texts only.

## Notes for others

- check alone says nothing of it, as of the other tables of design/tables-and-linkage.md, "Known limits".

## Review 1 (PASS)

Review by reading, worktree /home/demo/Workspaces/koopa-rs-t1094-flaky. **986f272ba (T1094): PASS. b41158447 (T1012): PASS.** Nothing holds either commit.

T1094

**Covered**
- I searched the Rust, Java and C sources for file locks. Every place gives its lock back by a call: `RunLock`, `RunRecords`, the journal of mcs, the journal of analyze, and `Held` in `three_ways.rs`.
- Native and interp have no file locks of their own; they use those of the runtime.
- Java: `RunRecords` there releases each lock by a call; what is left goes with the channel. It needs no change (from my knowledge of the JDK, not tried).
- Error paths: an early return of `join` or of the registration at OPEN drops the `Rc`, so the new `Drop` runs.
- Not too early: `Turn` and `Member` hold the `Rc`, so the whole unlock comes only after the last of them. The file is removed and marked before it. No product code clones that file.

**Points**
1. `run_records.rs`, `Drop`: "On Windows … closing is enough" is not what Microsoft says. As I remember the LockFileEx page (not looked up again), locks left at close are released by the system, but when depends on its resources, and it advises unlocking explicitly.
   - Effect: after an error another run on Windows may see a lock for a moment. The other Rust locks unlock by a call there too.
   - Correction: on every system, give back the gate and each byte in `bytes`. A single unlock with length 0 does not work with `UnlockFileEx`, which needs the same ranges.
   - Marks: C 3, M 1, R 1, G 0, U 4.

T1012

**Does it refuse a program that ran?** I found none.
- Without a subscript, a number in a table never lowered on main: it crashed or said "needs 1 subscripts".
- With a subscript, it is refused only where the circle closes. I tried that with the old binary: IBM, GC and RM overflow the stack.
- MF without ODOSLIDE is left out by `AfterTable::Stays`. `N(1)` runs there on main, and by the code still does.
- Fujitsu, Hitachi and ISO 2023 do not run programs at all, so nothing changes there. I did not try ISO1985.

**Do the pages support it?** Yes.
- Enterprise COBOL 6.4 p. 233: "cannot be variably located", "cannot be subscripted or indexed".
- HRLHLHPDF40F: with ODOSLIDE "must have a fixed location".

**Is it refused at every way, before anything runs?** Yes. All users of the number go through `depending_on` and `count_of` in the shared lowering. The test checks run, compile and java for no output and no file made, and `check --for` for the refusal.

**Points**
2. A subscripted number without a circle is still accepted without a word. Example: `D … DEPENDING ON N(1)`, with N in a table whose elements vary by K.
   - The old IBM binary runs it, and by the code the new one does too. By the same code `N(2)`, which is variably located, is accepted as well.
   - The IBM page forbids both; with ODOSLIDE the MF page forbids at least `N(2)`. cobc 3.2 gives a syntax error for `N(1)` with default, ibm, mf and rm.
   - Unchanged from main, and in the author's notes. It needs a task: refuse with the page. No test or case row shows today's behaviour.
   - Marks: C 4, M 1, R 2, G 1, U 6.
3. RM crashed on main too and is now refused by the same code, but no test or row names it. Add `rm` to the dialects in `check_for.rs`.
   - Marks: C 2, M 0, R 1, G 0, U 2.
4. GC: cobc 3.2 with `-std=ibm`, `mf` and `rm` compiles and runs the form without a subscript.
   - `design/tables-and-linkage.md` says this for ibm and mf; `docs/dialects/compatibility/execution.md` does not. It cites only the IBM and MF pages, which are no evidence for GC.
   - Add half a sentence in en, zh and ja: cobc takes it with these, Cobaltite does not yet.
   - Marks: C 4, M 0, R 1, G 0, U 2.

Points 1, 3 and 4 are small enough to go into this batch.

**Not run:** no build and no tests; the counts are those of the task files. The whole of `three_ways` has not run on 986f272ba, by its own task file, so the batch run has to show it. My trials used main's older binary and cobc 3.2.

**Proposed line for cases.md:** "A lock or handle given back at the end: by a call on each system, Windows too, with the same ranges; closing alone gives no time."

### After the review (commit b9f33c9d0)

- DEPENDING ON an element of a table: refused for IBM and RM (LR 6.4, PDF pp. 101, 233; RM/COBOL 12 LRM, message 0438, PDF p. 527), for GC with a subscript (cobc 3.2: syntax error with default, ibm, mf, rm), for MF with ODOSLIDE where the place is not fixed. Rows TLK-018 to 021. It stops programs which ran: docs/using/occurs-count.md, "A number which is an element of a table" (en, zh, ja), with a tested example.
- No test program (3615 files of the repository) and no program of ../koopa, NIST included (516 files), has a subscript there, but the tests of this task.
- `RunRecords::drop` on Windows: written, NOT COMPILED, no machine of the pool has the target. What `fill` locks (tests only) is not given back by a call there.
- Named tests green: runtime `run_` 21, interp programs 95 and gnucobol 79, cli check_for 24 and table_cases 2, file_cases `numbers_in_a_table` 1, docs tests 4, 3, 3. precheck was not run again.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
