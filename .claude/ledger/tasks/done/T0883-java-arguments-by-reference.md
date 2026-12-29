---
id: T0883
title: Java - arguments are copied in and out instead of sharing storage
short: Java 参数共用内存
state: merged
worktree: ../koopa-rs-t0883-java-call-back
branch: t0883-java-call-back
priority: high
owner: java-engineer
depends: [T0882]
claims: [cobaltite-java: calls.rs and the storage of arguments, methods with RETURNING; interp tests/sql/cases.rs model_with]
size: L
estimate_h: 4
actual_min: 246
progress: 100
updated: 2026-12-29 12:48
started: 2026-12-29 02:33
---

## Brief

Defects 3, 4, 5 and 7 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- The cause is one: an argument BY REFERENCE is a copy which is stored back. Correct that and not each symptom; look at INVOKE and parameterized sections, which may use the same copy.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.
- 2026-12-29 09:03 Joined on koopa-rs-join-calls-294 (patches 01 to 05) as `~/.cobaltite/patches/batch294/join-calls/06-t0883.patch`; worktree koopa-rs-t0883-on-calls-294 has the three. Not compiled; tests in tests.txt there.

## Time

- 2026-12-29 02:33 → 02:43 java-engineer (10 min; interrupted by the return of T0882)
- 2026-12-29 02:53 → 03:07 java-engineer (14 min; code written, not built)
- 2026-12-29 03:54 → 05:30 java-engineer (96 min, waiting for the pool included)
- 2026-12-29 05:37 → 05:41 java-engineer (4 min, return of the review; code written, not built)
- 2026-12-29 05:42 → 07:08 java-engineer (86 min, tests of the return, waiting for the machine included)
- 2026-12-29 07:14 → 07:28 java-engineer (second return, written without a machine)
- 2026-12-29 07:33 → 07:39 java-engineer (third return, written without a machine)
- 2026-12-29 07:50 → 08:05 java-engineer (fourth return and the merge with batch293, half of it T1011; written without a machine)

## Log

- 2026-12-29 02:33 java-engineer: started; build folder of T0882 on the pool machine reused under the new name.
- 2026-12-29 02:37 java-engineer: PM: no build until a machine is named (that of T0882 ends at 02:48); rows and code are written without building, nothing committed before it is tested.
- 2026-12-29 02:41 java-engineer: tried with the binary of the main checkout (no build), run against Java. Also wrong in Java, same cause: WORKING-STORAGE of a recursive program passed on (also mutual recursion, USING W W there), INVOKE USING X X, INVOKE with an EXTERNAL item or data of the object, GIVING of a group's item, T(I) with I EXTERNAL or GLOBAL, an index-name, T(I + 1), T(U(I)), GIVING T(I) with I GLOBAL, SAME RECORD AREA, RETURN-CODE passed to a contained program which uses it.
- 2026-12-29 02:41 java-engineer: found beside it, high: a parameter which the called program sets only by EXEC SQL (SELECT INTO :A) is not brought back in Java, as `changed_by` of calls.rs leaves out Operation::Sql. Corrected here.
- 2026-12-29 02:43 java-engineer: stopped for the return of T0882; no code written yet, worktree clean. Design:
  - sharing.rs: storage known by record or EXTERNAL name across all programs (now only within one source unit); each parameter has the set of storage it can be, over all CALL and INVOKE to a fixpoint; what a program reaches includes INVOKE; a match shares as today; records of SAME RECORD AREA have one root; the order of the calls is repeated until nothing is added (mutual recursion).
  - calls.rs `call_one`: `take_back` of the arguments before GIVING and `returnCode` (defects 5, 7); subscripts of an argument or GIVING which the call can change are kept before it with `held_place` (defect 4); refusal where a contained program uses RETURN-CODE and gets it as argument; EXEC SQL in `changed_places` (only there, not in areas.rs).
  - Probes: scratchpad T0883/{gen.py,both.sh,p,q,s}.
- 2026-12-29 03:07 java-engineer: all code, tests, rows and docs written in the worktree, uncommitted; neither compiled nor tested, no machine named. Progress by steps: written; left: check, tests, five commits, precheck.
  - EXEC SQL: `Sql::each_changed` (cobaltite-runtime sql.rs), used by `changed_places` (calls.rs) and `is_set_in_loop` (statements.rs). Seen with the old binary: SELECT INTO, FETCH INTO and a parameter given twice did not come back.
  - sharing.rs: storage by record or EXTERNAL name (`Storage`), `held` of each parameter, reach through INVOKE, SAME RECORD AREA one root, repeated until nothing is added.
  - calls.rs `call_one`: arguments come back before GIVING and RETURN-CODE; `can_move` and `held_place` for subscripts; refusals `cannot_share` and `tells_return_code`.
  - Endless loops: `go_on` and `constant` in statements.rs. Unused RETURNING item: objects.rs. `model_with` keeps the trees.
  - Rows calls-401 to 437; 401 to 429 with the output of `run` of the main checkout's binary of 00:53. That compiled programs give the same is assumed, not seen.
  - To look at once it builds: EXTERNAL E(1:4) moved to a parameter which is E at another place (scratchpad T0883/p/extmove.cbl): run stops there with "not supported"; Java must not go on in silence.
- 2026-12-29 03:54 java-engineer: worktree is on the merge of aa4e40a60 (T0882), open and uncommitted; the tables merged by row without a clash. Not built. Next: check, tests, commits. The state before the merge: scratchpad T0883/before-merge/t0883.patch.

- 2026-12-29 05:24 java-engineer: on 9fbf66312 (T0882). Found: a called program which reads an EXTERNAL file without naming its record left the caller's record as it was, a silent wrong result in Java; corrected in data.rs (calls-438, 439; calls-211). Guide page docs/using/java-calls.md (en, zh, ja) with tested examples. extmove.cbl is refused before the run (BYTE-MODE-MOVE), not silent.
- 2026-12-29 05:24 java-engineer: whole diff tested on i-0a94cfdbb3aaaaa7b: call_cases and compile 36, cobaltite-java and cobaltite-rules all, interp sql 337. `external_files_shared_in_two_ways` failed once before that; it is the lock of T0875. Split into seven commits (e39e24387 the last); each is tested by itself, precheck to follow.

- 2026-12-29 05:30 java-engineer: i-0a94cfdbb3aaaaa7b closed the connection in step 4 and is gone. Steps 1 to 3 passed each by itself (call_cases, java objects/micro_focus/files_and_calls, design_cases); 4 to 6 were not tested alone, only as part of the whole. design/calls.md and the move of `sets_returning` to the sixth commit came after the tests. Blocked: no machine named. Left: precheck, commits 4 to 6 alone.

- 2026-12-29 05:37 java-engineer: review returned six points (tells_return_code, RETURN-CODE twice, INVOKE in find_shared, guide, CALLS-437 compiled, constant); no machine yet, code first.

- 2026-12-29 05:41 java-engineer: the six points and the extra SQL cases are written in the worktree on e39e24387, uncommitted, neither compiled nor tested. rcnest, rcnest2, rc2, obj, vary2 give with the interpreter what the reviewer says; `tally` is no case (TALLY is refused by run too).
  - 1, 2: `tells_register` (calls.rs) instead of `tells_return_code`: also a CALL without RETURNING/GIVING, STOP RUN, and the end of a further contained program; every register without an item; twice refused. INVOKE ends the run there (`no_call`).
  - 3: `Sharing::reached` follows INVOKE by name, without what the class library calls back.
  - 6: `constant_number`; what it does not compute goes through `Cobol.holds`.
  - Rows CALLS-440 to 447; CALLS-437 has a compiled test (compile.rs) and more SQL statements.
  - Timing: scratchpad T0883/time (gen.py, time.sh): 300 programs, 6,000 calls of one utility; the binary of main of 00:53 takes 9.3 s on the devbox.
  - Next on a machine: check, call_cases, compile, cobaltite-java, interp sql, cobaltite-rules; commit; time 9fbf66312 against the tip; precheck on 9fbf66312; e9e832c92, 932edf44d, f02da110d alone.

- 2026-12-29 06:25 java-engineer: return committed: 4ecc862e0 (RETURN-CODE, INVOKE, loops, SQL tests), 7bcd37062 (variants, words of a refusal), 4cbda9c1c (what a program uses is kept once). precheck of 4cbda9c1c against 9fbf66312 ok (351 s); call_cases ok. Translation of 300 programs with 6,000 CALLs of one utility, user time, median of 5 on a loaded machine: 9fbf66312 9.57 s and 0.72 GB, 7bcd37062 10.39 s and 1.25 GB, 4cbda9c1c 11.73 s and 0.31 GB.
- 2026-12-29 06:25 java-engineer: note from T0933 (REF DATA): right for a FETCH in the program which sets the reference; added with a test. Defect of `run`, not of this task: the reference is kept relative to the call. Probes in scratchpad T0883/ref (i.toml, options in the log of the task): f2 (FETCH in a second call with another argument) writes into that one, f3 (FETCH by the caller after the CALL) stops with " is used, but the program was called without it". In Java f3 would lose the value without a message (read, not run). To correct in both together: keep the address of the time of SET DESCRIPTOR.
  Command: cobaltite run --dialect IBM --sql oracle --precompiler-option DYNAMIC=ANSI --input i.toml f3.cbl

- 2026-12-29 07:08 java-engineer: 1a1e5556a (REF DATA). precheck of it against 9fbf66312 ok (499 s). e9e832c92, 932edf44d and f02da110d alone: call_cases, java files_and_calls, micro_focus, objects and design_cases passed, the first also interp sql 337. All of cobaltite-java with call_cases passed on 4cbda9c1c: 950, 0 failed.
- 2026-12-29 07:28 Review 2, points 1, 2, 3, 4, 6, 7 written, not compiled, not committed (worktree dirty on 1a1e5556a). Pieces of execution in the new `executed.rs`; used by executed, reached, can_move, tells_register. Found besides: LINAGE-COUNTER as argument (run 4, Java 1) and as subscript (run Z2345, Java 123Z5), corrected in the same place. Point 7 not narrowed: needs the order of the statements; told in the guide. Rows CALLS-448 to 463, 437 split. `run` of the new cases checked with the old binary: all as expected; old Java wrong in 448 to 453, 457 to 461, right in 454 and 456.
- 2026-12-29 07:44 Review 3 written, not compiled, not committed: `executed::Running` (called, cancelled, counted) from the pieces; Java counts such programs (`Cobol.enters`, `leaves`, `checkNotRunning`) and ends the run with the interpreter's words; RECURSIVE gets its frame. The same defect through INVOKE (a method calls the program which invoked it) is corrected with it. LINAGE-COUNTER by address; changed by the parameter: refused. Rows CALLS-464 to 474; `run` of all checked with the old binary. Patch: ~/.cobaltite/patches/batch294/t0883-return3.patch (whole uncommitted diff on 1a1e5556a, with executed.rs).

- 2026-12-29 08:05 Return of review 4, not compiled: the class library checks and counts what it enters, `find_running` has the call-backs. The doubt on `cobaltite test` was right (old Java: test passed, run: errored); also found: `main` did not count the first program, and a RECURSIVE program entered by an entryCallback had no frame of its own (old Java `2 9`, run `2 7`). Rows CALLS-499 to 504. The worktree holds an open merge with ec3a4f9c3 (batch293), all staged. Patch: ~/.cobaltite/patches/batch294/t0883-on-batch293.patch on ec3a4f9c3. New refusals in three_ways/not_yet.tsv: to be confirmed by a full three_ways run.
- 2026-12-29 12:48 PM: closed, in main with 691af3162. Left: Java refuses, and says so, some calls which run takes (CALLS-433 to 474: one object reference twice, RETURN-CODE and other registers as arguments of contained programs) (now in found.md).

## Result

Return of the review: 4ecc862e0, 7bcd37062, 4cbda9c1c, 1a1e5556a on e39e24387; the tip is 1a1e5556a.

Commits 56a2ab650 (shared storage), 440a93f04 (subscripts), dd52be82e (order, RETURN-CODE), e9e832c92 (EXEC SQL), 932edf44d (EXTERNAL file), f02da110d (constant loops, RETURNING never set), e39e24387 (guide) on 9fbf66312. Affected programs: docs/using/java-calls.md.

Refused now, translated before (Java): a CALL which gives one object reference twice, or beside a name the program has for it, if one of them is changed; for INVOKE the run stops there. RETURN-CODE given to a contained program, if that names it and one of the two is changed. Such programs could show a wrong value before.

GIVING T(I) where the callee changes I (calls-161): `1 7 3` for Micro Focus and IBM, `1 2 7` for GnuCOBOL. The code is that of T0884 (`found` in `call_one`, before the arguments are given); this branch alone still gives `1 2 7`, so **T0884 is merged before or together with it**. Tried as a file merge, not built: one conflict in calls.rs, the line `if let (Some(Returning::Item(a)), Some(p)) = (returning, &to.returning)`, where `returning` of T0884 is to be kept and the `take_back` loop above it, which moved up, is to go; the arguments coming back earlier do not touch the held place. Then calls-161 becomes `ok`, and java.md says it.

## Added by the PM

From T0882 ("Notes for others" in its file: places in calls.rs for defects 4, 5, 7). Two small ones with it: a method that never uses its RETURNING item gives Java that does not compile (`return this.;`); the test helper `model_with` (crates/cobaltite-interp/tests/sql/cases.rs) drops the tree, so WHENEVER has no effect in the second of two programs in one source.

- From the review of T0882, point 5: `perform until 1 = 2 ... end-perform display "no"` gives Java that javac refuses (unreachable statement), also without a CALL.

## From the audit T0897

PST150, PST160 and PST161 (branch t0897-audit-procobol) are the same defect: a parameter which only SQL changes does not come back to the caller in Java. Not tried there: FETCH, blocks, CALL ... INTO, GET DESCRIPTOR, CICS INTO.

## Review 1 (RETURN)

T0883 blocked: code finished and committed, but my pool machine is gone before precheck. Please do not batch the branch until precheck has run.
Done: Java now brings back from a CALL or INVOKE what `cobaltite run` does. That covers storage seen under a second name (EXTERNAL, SAME RECORD AREA, object data, recursive WORKING-STORAGE), subscripts the callee changes, GIVING and RETURN-CODE after the arguments, and parameters set only by EXEC SQL. Found on the way and corrected: a callee that READs an EXTERNAL file without naming its record left the caller's record old, without a message. Loops such as `UNTIL 1 = 2` and methods that never use their RETURNING item now give Java that compiles.
Commits: 56a2ab650, 440a93f04, dd52be82e, e9e832c92, 932edf44d, f02da110d, e39e24387 (guide) in t0883-java-call-back, on 9fbf66312 (T0882).
Tests, whole diff: call_cases + compile, all of cobaltite-java and cobaltite-rules, interp sql → 1644/1645. The one failure was the example of the new guide page; corrected, then files_and_calls and cobaltite-rules → 348/348.
Tests, single commits: 1 to 3 pass alone (call_cases, java objects, micro_focus and files_and_calls, design_cases). 4 to 6 were not tested alone: i-0a94cfdbb3aaaaa7b closed the connection during the fourth.
Not run: precheck, NIST Java, golden full. Changed after the tests: text in design/calls.md, and one unused function moved from commit 1 to commit 6 (same final code).
Docs: docs/using/java-calls.md (new), docs/translation/java.md and docs/README.md, each in en, zh and ja; design/calls.md; design/cases/calls.tsv, new rows CALLS-401 to 439.
Affected: programs translated to Java again can give another result, now that of `run`. Refused now: one object reference given twice, or also known to the callee by a name, if one of the two is changed (an INVOKE stops at run time), and RETURN-CODE BY REFERENCE to a contained program that uses it. docs/using/java-calls.md says who, old and new, and what to do, with tested examples.
Time: 120 min so far, pool waits included; progress 90%.
Open: CALLS-161 stays `defect` until T0884 is merged. That merge has one conflict in calls.rs; how to resolve it is in the Result of the task file. `external_files_shared_in_two_ways` failed once in an earlier run and passed in the last one; its symptom fits the lock race of T0875, which this branch does not contain.
Needs: a machine for T0883, for precheck with base 9fbf66312 and commits 4 to 6 alone. I did not take i-08c0835d41f384824, the only one up at 05:30, as it is not assigned to me. Then the last commit of T0884.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0883-java-arguments-by-reference.md

## Review 2 (RETURN)

**T0883 second review: RETURN** (tip 1a1e5556a, read against e39e24387)

I did not build the branch. "Run" below means `run` and Java of the older main binary (built 12-29 00:53). The branch was then checked by reading. Programs are in /tmp/claude-1000/s/124976812947/scratchpad/r883/.

**First review:** all six points are in the code, each with a test: `tells_register`, RETURN-CODE twice, INVOKE in `reached`, guide, CALLS-437 compiled, constants. Three gaps in how they were done are findings 2, 3 and 6.

**Must fix**

1. **`USE GLOBAL` declaratives are not followed: silent wrong value.** `crates/cobaltite-java/src/sharing.rs:316-335` (`executed`).
   - Input (`decl.cbl`): MAIN has `USE GLOBAL AFTER ERROR ON F` and does `CALL "INNER" USING X`. INNER moves 5 to its parameter, then its OPEN of F fails. The declarative of MAIN displays X and adds 10.
   - `run` shows `in D 0005 / inner 0015 / after 0015`. Java shows `0001 / 0005 / 0005`, for MF, IBM and GC.
   - On the branch, `executed` and `reached` hold only CALL and INVOKE targets. The declarative's blocks, and whatever it calls, are missing. The same gap applies to `can_move` and `tells_register`.
   - Status: Java result by a run on main; still so on the branch by reading.

2. **RETURN-CODE given to a contained recursive program: silent wrong value.** `calls.rs:336`, `i != id`.
   - Input (`recrc.cbl`): SUBR is COMMON RECURSIVE. It does `MOVE 5 TO A`, then `CALL "SUBR" USING A GIVING N`.
   - `run` shows `n +0000000005`, Java `n +0000000003`.
   - The end of the inner call reads RETURN-CODE, but `i != id` leaves `id` out even when it reaches itself. Count it when `reached(id)` contains `id`.
   - Status: Java result by a run on main; not refused on the branch, by reading.

3. **CALL of a name in an item is refused for a program it never calls.** `calls.rs:876`, then `call_one` lines 1130-1142 and `no_call` (1574).
   - Input (`byitem.cbl`): `CALL P USING RETURN-CODE`, P = "OUTER". MAIN also contains INNER, which has a parameter that fits and uses RETURN-CODE.
   - Main translates it and Java equals `run`. The branch refuses the whole translation and names INNER.
   - Object references take the same path (line 1130).
   - It contradicts `design/calls.md`, Decisions: "A CALL by a name in an item is not refused in Java for a program it may never reach". The guide does not name such programs either.
   - Remedy: throw inside that `case`, as is done for INVOKE. Add a row and a test.
   - Status: translation and result by a run on main; refusal on the branch by reading.

4. **New refusals without a test, a row or a line in the guide.** `calls.rs:322-342`, `1134-1142`.
   - An index name as argument is now refused too. Input (`idx.cbl`): `CALL "INNER" USING IX`, with IX of a GLOBAL table that INNER sets. The refusal is right, since main shows 2 where `run` shows 3. The guide and design name only RETURN-CODE.
   - XML registers go through the same check (by reading).
   - The `End::Leave` branch has no test: a contained program changes its parameter and calls a further contained program with GIVING. `design/calls.md` and `docs/translation/java.md` list only the name, a CALL and STOP RUN as triggers.

**Older defects in the same function; your choice: here or a task of their own**

5. **`sharing.rs:142-148` (`owner`) does not handle `Area::OuterBased`: panic.**
   - Input (`glob.cbl`, `ptr2.cbl`; also `ptr2s.cbl` with MF `STICKY-LINKAGE"2"`): `01 B ... GLOBAL` in LINKAGE of MAIN, `SET ADDRESS OF B TO ADDRESS OF X`, and a contained program uses B.
   - `cobaltite java` ends with "index out of bounds" in `record_of`. `ptr2.cbl` and `ptr2s.cbl` run right with `run`; `glob.cbl` was only translated.
   - Status: panic by a run on main; `owner` and `root` still have the gap on the branch, by reading.
   - **Same area, IBM and GC: silent wrong value** (`ptr.cbl`). `CALL "SUBP" USING X P`, where P holds the address of X and the callee does `SET ADDRESS OF B TO Q`. `run` shows `b 0005 / a 0006 / after 0006`, Java `b 0001 / a 0005 / after 0005`. MF with STICKY-LINKAGE is right.

**Minor**

6. **CALLS-437 claims more for compiled than is tested.** The row says `yes` for compiled for CALL, prepared blocks, GET DESCRIPTOR, LOB READ and REF DATA. The compiled test (`compile.rs`) runs only SELECT INTO, FETCH and a block. Split the row or extend the test.

7. **The refusal is wider than needed, and the guide does not say so.** Input (`rcread.cbl`): a contained program only displays its parameter, then does `CALL "LOGGER"`. Main's Java is right; the branch refuses it. Being cautious is acceptable, but `docs/using/java-calls.md`, "Refused now", says such programs "could show a wrong value". Say in en, zh and ja that some were right.

**The rest**
- Rows 440 to 447 match their programs and tests, apart from the gaps in findings 2 to 4.
- en, zh and ja of the guide say the same. A test ties their blocks and messages.
- `Affected` lacks findings 3, 4 and 7.
- Looked at without a finding: an entry point that changes an EXTERNAL argument (`ent.cbl`: main's Java is wrong, the branch follows it by reading) and SORT of a table parameter (refused in Java). I did not run new probes for OMITTED, CANCEL, REDEFINES or ON EXCEPTION.

**Lines for cases.md (Common)**
- what is executed during a CALL is more than CALL and INVOKE: a USE GLOBAL declarative of a program around it, and what that calls
- a rule that leaves out the called program itself (`i != id`) is tried with a recursive one
- a refusal inside `call_one` is tried with CALL of a name in an item, where another visible program fits and is never called
- a check on RETURN-CODE that is widened to "places without an item": also index names and XML registers, each with a row and in the guide
- a match on `Area` with `_`: try OuterBased (a GLOBAL item of LINKAGE with SET ADDRESS)

## Review 3 (RETURN)

**T0883, third look: RETURN** (uncommitted diff on 1a1e5556a, by reading; nothing compiled)

"Run" means `run` and Java of the older main binary. I read the patch for the same place. Programs: /tmp/claude-1000/s/124976812947/scratchpad/r883/.

**Your points**
- 1 (declaratives): met for sharing, subscripts and registers. Not met for recursion and CANCEL, see must-fix 1.
- 2, 3, 6, 7: met, with rows and tests.
- 4: met for index-names, JSON-CODE and the end of a further program. LINAGE-COUNTER is refused too widely, see must-fix 2.
- en, zh and ja say the same.

**What `executed.rs` finds**
- Found: GLOBAL USE by file and by mode, PERFORM, GO TO, ALTER, SORT procedures, INVOKE, CALL by literal, item and entry, and recursion for `tells_register`.
- Not needed: other USE forms (EC, exception object) are refused by the IR. USE BEFORE REPORTING belongs to a report of the same program. SORT USING and GIVING get no `End::Declare` in the IR, so `run` performs no USE there either.

**Must fix**
1. **`World::reached` does not know the declaratives: silent wrong results** (missed before). It is still built from `direct` in `World::of` (calls.rs), before `find_pieces`. It decides "can be called again before it came back", `is_again` (saveFrame) and `can_be_active` (CANCEL).
   - `again.cbl`: the declarative of MAIN calls INNER, whose OPEN failed. `run` stops: "INNER is called again before it came back, but it is not RECURSIVE". Java goes on and shows `again 2`. MF, IBM, GC.
   - `canc.cbl`: the declarative does `CANCEL "INNER"`. `run` stops: "INNER is cancelled before it came back". Java goes on and ends with `after 0000`. MF, IBM, GC.
   - `decrec.cbl`: INNER is RECURSIVE, and the declarative calls it with Y. `run` shows `inner 0005`, `after 0005 0008`; Java `inner 0008`, `after 0008 0008`. MF, IBM. No frame is saved, so the parameter of the outer call is lost; sharing does not cure that.
   - Java results are runs on main; that the patch keeps them is by reading.
   - Remedy: these three questions must use the pieces too. One row and test each. Until then the header of `executed.rs` ("All which asks what happens during a CALL asks here"), `design/calls.md` and `java.md` ("found in one place") are not true.
2. **LINAGE-COUNTER of one file is refused because of a WRITE to another.** `tells_register`, `is_it`, compares only name and owner, and every counter has the same name.
   - `lin3.cbl`: `CALL "INNER" USING LINAGE-COUNTER OF F`; INNER writes only G. `run` and main's Java both show `one`; the patch refuses it (by reading).
   - The guide explains only the order of statements as a reason for refusing a right program, so this one is not told.
   - Remedy: compare the address too for places other than RETURN-CODE and the markup registers. Add a row with two files that stays `yes` for Java.

**Minor**
3. **A callee that changes its LINAGE-COUNTER parameter gives Java that javac refuses** (older defect). `lin4.cbl`: `(int) f.setLinageCounter(...)`, "not a statement"; `run` shows `one / 09`. The patch does not refuse it, as nothing else there uses the counter. Refuse it or correct `take_back`.
4. JSON-STATUS and XML-CODE are named in the guide as refused, but only JSON-CODE has a row (CALLS-458). Add both to a test.

**The kept element for LINAGE-COUNTER** (`can_move`, CALLS-460) is right: the subscript is always held, which costs one local variable and refuses nothing.

**By a name in an item:** right. The flag is reset after an error too, the run ends only in that `case`, and the note and the guide tell it. I saw no other program newly refused without the guide saying so.

**Before the next review:** compile, call_cases, all of cobaltite-java, interp sql, `design_cases`, `manual_pages` (new IDs HRLHLHPDFC0C and HRLHLHPDF40E), precheck. A commit with counts is needed for a PASS.

**Lines for cases.md**
- a new analysis of "what can run during a CALL": list every older set that answers the same question (called again, active for CANCEL, frame of a recursive program) and try each
- a register that exists once per file (LINAGE-COUNTER): two files, one passed and the other written

## Review 4 (RETURN)

First part of the last review in tasks/T1011-*.md: one point left, calls out of the class library (entryCallback) into a running program.

## Review 5 (PASS)

T0883 and T1011, second review by reading: **both PASS on the code as read. No must-fix; three minor points, all on T1011.** Final only with a commit and test counts: nothing here is compiled, and no Java of these patches has run.

**T0883: PASS**
- entryCallback: `find_running` now sees what the class library can call. `enter`, `main` and the test runner count too. A RECURSIVE program gets its own frame, and what it gives back is taken before the frame is restored. This was the one point left.
- The minor points of that review are done: the LINAGE-COUNTER message is in the guide (en, zh, ja), and the runner counts the suite (CALLS-504).
- CALLS-499 to 503: I ran the programs with `run` of the older main binary; output and messages are as in the rows. CALLS-504 is by reading only.

**T1011: PASS**
- Item numbers in `nest.rs`: corrected by T0953, held by CALLS-505 and 506. Refusals by name, INITIALIZE, the pointer forms and the guide: done.
- CALLS-475 to 498 and 505 to 515: all give the expected output with `run` (same binary). CALLS-516 (SQLADR) I could not run.
- CALLS-483, 484 and 507 are refused in Java. `pointers.rs` and the guide test check the words at the place.

**Merge with T0953: nothing lost.** I repeated the three-way merge of the T0883 patch. Every file is equal to the patch but five with conflicts (Cobol.java, tests/micro_focus.rs, three README files), and these keep both sides. Both worktrees equal the patches.

**not_yet.tsv:** the three new lines are real refusals, each with a test.

**Guide:** it tells who is affected and what to do; en, zh and ja agree in the parts changed since my last look.

**Minor (T1011)**
1. not_yet.tsv:97, "to a parameter whose address is used", also matches the other refusal in `piece_code` (pointers.rs), "as it is not known which storage it is in". That one would pass unseen under the GLOBAL reason. Use "to a parameter whose address is used, as it is a record of the LINKAGE SECTION".
2. not_yet.tsv:98, "the address of" (older line, reason "ENTRY of a program which is not given"), also takes the new refusal of CALLS-484, with a wrong reason. Give that its own line and make line 98 narrower.
3. CALLS-483, 484 and 507 have the state `defect`; TLK-007 of T0953 has `ok` for the same refusal as 483. Use one state.

**When a machine is up:** call_cases, all of cobaltite-java, unit_test, interp sql (CALLS-516), and three_ways in full, as the new tests bring new programs into it.
