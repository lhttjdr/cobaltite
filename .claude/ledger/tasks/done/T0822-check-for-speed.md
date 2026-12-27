---
id: T0822
title: AI loop - "check --for" on a project of 64 programs takes 50 s (run) and 146 s (run, compile, java) against 2 s of plain check
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.0
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0817-check-refusals
branch: t0817-check-refusals
depends: [T0817]
claims: [apps/cobaltite-cli/src/{refusals,run,java,json,main}.rs, apps/cobaltite-cli/tests/check_for.rs, crates/cobaltite-java/src/lib.rs, crates/cobaltite-semantics/src/inherited.rs, docs/using/json.md, docs/ai/ai-loop.md]
commits: [3777580ae, f69f57e76]
started: 2026-12-27 11:10
actual_min: 55
updated: 2026-12-27 14:08
---

## Brief

`--for` reads files one after the other and reads each again for java. Parallel as plain check, each source read once for all commands, copybooks shared; output byte for byte as the serial run (test). Aim: at most about 3 times plain check for `run`. New timings in ai-loop.md, en/zh/ja.

## Time

- 2026-12-27 11:10 → 2026-12-27 11:47 runtime-engineer (37 min)
- 2026-12-27 13:19 → 2026-12-27 13:37 runtime-engineer (18 min, on EC2)

## Log

- 2026-12-27 11:10 pm: created from the report of T0817 and dispatched.

- 2026-12-27 11:20 runtime-engineer: measured first (64 x 3,000 lines, load about 850): read 60 s, analyse 13, lower 11, merge and back-end check 6; java did the first three again (84 s).
- 2026-12-27 11:47 runtime-engineer: committed 3777580ae.
- 2026-12-27 11:56 runtime-engineer: finding of the review corrected, untested (needs EC2; T0822-review.patch): `tell_reached` before both `continue`s of `each_lowered`; plain check lost them in the same way (`semantic_of`), corrected too. Test `accepted_in_a_file_which_cannot_be_parsed_usq052_guid_776f3add` (check, --for, run; --jobs 1 against 3). Time is in T0827.
- 2026-12-27 13:37 runtime-engineer: f69f57e76 is the merge of d093b7ca9 with the finding of the review in it (one commit, as both touch run.rs and check_for.rs). The source of the new test was still parsed (`IF ( ( .` is skipped as water); it has a second program now which is not. Green: workspace check 0 warnings; cli check_for 18, json, unspecified, input, compile, unit_test, two_runs, lint*, semantics, project, unit tests; semantics; java lib, objects, mixed_sources; manual_pages, docs_contents.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

Commit 3777580ae on a611e6300.

- Each file is read on threads, once for all commands; analysed and lowered there. What looks at all programs together runs after the threads have ended. One `unsafe impl Send` (`Made` in refusals.rs) hands over the trees: its reason is written there, the reviewer should look at it.
- Read apart for java: classes, and sources which name `__jvm`/`__native` (HRLHLHCOMP0N). One after the other: `--jobs 1`, and `WITH DATA`.
- Same bytes: both 64-program projects compared with the output of the version before (cmp), and `on_threads_as_one_after_the_other` compares with `--jobs 1`.
- Times against plain check: 64 programs of 3,000 lines run 7.5 s against 3.0 (2.5), all three 9.6 s (3.2); 8 of 10,000 lines 2.1 and 3.1; 2 of 30,000 2.3 and 3.3; one program 1.0 to 2.1 and 1.1 to 3.3. Load average 22 to 92.
- Tests: workspace check 0 warnings; cli (check_for 16, json, unspecified, compile, unit_test, bad_bytes, input, unit tests), java, semantics, interp objects: 1,348 passed, 0 failed; manual_pages and docs_contents passed.
- Not tested: two_runs, NIST, golden, the full suite, Windows.

### Review

2026-12-27 11:50 cobol-reviewer, 3777580ae on a611e6300, by reading only: **RETURNED**, one finding. The `unsafe impl Send` is sound.

Finding (order of diagnostics depends on the threads):

- A notice accepted while a file is read stays in the thread when the file cannot be parsed, and is told of another file. run.rs `each_lowered` takes `take_reached()` only after lowering; for a source which `read` gives as `None` it does `continue`, and refusals.rs `Readers::one` has just put the notices back with `note`. They then go to the next file of the same thread.
- Case: `--dialect mf --sql oracle --unspecified USQ052=unguaranteed --for run`, A.cbl with a tab in EXEC SQL and a syntax error after which it cannot be parsed, then B.cbl, C.cbl without either. `--jobs 1` warns of B; on threads the warning is told of whichever file that thread reads next, or of none. Both are wrong: it belongs to A.
- `run`, `compile` and `--jobs 1` had the wrong file before this commit; that the result changes from run to run is new.
- Fix: in the `else` branch of `each_lowered` take the notices and tell them of this file, before `continue` (the same for the `continue` after `inherit_data`). Test: that case in `on_threads_as_one_after_the_other`, and that the file is A.

`unsafe impl Send for Made`: sound.

- Into the threads: `work` has to be `Send`, so the compiler checks that `Options`, `Shared`, the files and the counters hold no `Rc`. Statics have to be `Sync`, and there is no other `unsafe impl Send/Sync` in the workspace crates (only in vendor/oracle, not used here).
- Out of the threads: every `Rc` was made by that thread. All its owners are in `Made`, in the readers (dropped when `work` returns) or in thread-locals. The only thread-local with an `Rc` of a tree is `COPIES` of cobaltite-java/src/syntax.rs.
- Thread-locals are gone before the trees are touched: `ScopedJoinHandle::join` waits for the end of the thread itself, with its destructors. The end of `scope` alone would not be enough; the code joins each one and collects all before it looks at any. Keep it so.
- Two threads have no owner in common: each parses its own files; what they share is `Arc` (grammars, rules).
- Addresses as keys (`prototyped`, `spaces_zero`, `definitions`): the nodes move with the model and are not copied, so the addresses stay right.
- Numbers: `Token::range_id` comes from one atomic counter of the process, so it is unique across threads. The marks of java `lines.rs` are made after the threads, by one thread. `FILLS_BINARIES` of the IR is read only while lowering.

Without unsafe:

- `Arc` for `Rc`: about 2,000 places in core, cobol, parser, semantics and ir, and the `Cell`s of `Tree` and `Token` (children, parent, island, skipped) would need locks or atomics. Slower for every parse, also without `--for`. Not worth it.
- Trees stay on their thread, only results leave: not enough, as `join`, `interp::refused`, the LLVM back end and `World` of Java need all programs at once. It works for a project in which a file is refused; a clean one would be read again serially (50 s and more for the 64 programs).
- So keep it. The comment is right; one sentence more would help: "a type with thread-bound state other than `Rc` must not be added to `One`".

The rest:

- Order: sorted by file number, and each file has its own sink. Apart from the finding it does not depend on the threads.
- Panic: told by the hook, passed on with `resume_unwind`, exit code 101, no JSON document, as in plain check. No test, as nothing can trigger it.
- Stack: 64 MB for the threads, as in plain check, and the thread which drops the trees has 64 MB too.
- `names_target`: nested recordings (cobaltite-project/src/cache.rs) are told to the outer one, so copybooks are seen with `--project` too. The test has only the way without a project.
- Small: threads which cannot start give exit code 2 here, 3 in plain check.

Merge with batch286: text conflicts in run.rs and check_for.rs. The `check_classes` block goes into `lowered_together` before `if code != 0`, under `if code == 0`, and `_sink` becomes `sink`; keep the UDT058 test, which now goes through the threads.

Not run: any test. Not checked: the times.


2026-12-27 12:00 cobol-reviewer, the merge with d093b7ca9 and T0822-review.patch, by reading only, nothing compiled: **PASS**, once it compiles and its tests pass.

- Finding closed: `tell_reached` comes before both `continue`s of `each_lowered`. Plain check had the same loss, corrected too (`semantic_of`, also after refused line endings). The test has check, --for run, java and all three, with `--jobs` 1 and 3, and the text output.
- Merge: no conflict markers. run.rs and check_for.rs have the functions of both sides. `check_classes` is in `lowered_together` with `sink`, and java gives its errors the file of their source. Not compared: the other files of the merge, which git merged itself.

Not run: any test.

## Notes for others
- run.rs overlaps T0814 (`lowered_with` is split into `each_lowered` and `lowered_together`): its `check_classes` block belongs in `lowered_together`, before `if code != 0`, which has `sink` for it.
- Plain `check` tells "ITEM is not defined" for an item which a class gets by WITH DATA from another source (check does not copy it; run does): a wrong error, worth a task.
