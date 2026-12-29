---
id: T1094
title: The test folders_of_ended_runs_are_removed fails now and then
short: 偶发失败的测试（文件锁）
state: merged
priority: high
size: S
estimate_h: 0.5
owner: runtime-engineer
worktree: ../koopa-rs-t1094-flaky
branch: t1094-flaky
depends: []
claims: [apps/cobaltite-cli/tests/three_ways.rs]
progress: 100
batch: 295
---

## Brief

Seen once on 2026-12-29 (T1027), then 6 of 6 green. Probably a process started by another test still holds the file lock (inherited descriptor). Prove it, correct the test or the lock (close on exec).

## Log

- 2026-12-29 pm: moved up, now: every agent and every full test pays for a test that fails at times.

## Time

- 2026-12-29 13:00 → 2026-12-29 13:21 manual-researcher (with T1008)

## Result

Commit 986f272ba (branch t1094-flaky). Cause, by reading and by a test: `flock` belongs to the open file; Rust sets close on exec, but between fork and exec the process which a parallel test starts (`a_worker_has_one_processor`) still has the descriptor, so closing the file did not free the lock. Both locks are now given back by a call when they are dropped.

- `three_ways.rs::folders_of_ended_runs_are_removed`: holds a second descriptor of the ended run, so the case is tested each time.
- The same gap in `RunRecords` (cobaltite-runtime) where something is not given back one by one, as `fill` in `two_runs.rs::programs_which_differ_and_cannot_be_told` or after an error: corrected, `run_records.rs::free_while_a_process_which_starts_has_the_file`, design row in mf-run-locks.tsv.
- `RunLock`, the journal of cobaltite-mcs and the folder of analyze had the call already (82d520c9d, c0efadff9).
- Waits by time in the lock tests of two_runs.rs, mcs.rs and service.rs ("it did not wait"): a slow machine can only make them pass, not fail. Not changed.

Tests in the pool: both new tests fail without the calls; with them cobaltite-runtime --lib 227/227, two tests of three_ways.rs and two of two_runs.rs, each 20 times, 0 failures; cobaltite-java, run_records and mf_record_locks: 1/1 and 48/48. The whole of three_ways and precheck: not run.

## Notes for others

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
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
