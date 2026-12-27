---
id: T0827
title: check says "ITEM is not defined" for an item a class gets by WITH DATA from another source, run accepts it
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 23
started: 2026-12-27 11:48
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0817-check-refusals
branch: t0817-check-refusals
depends: [T0822]
claims: [name check of inherited data in check.rs]
commits: [e1dfc5323]
---

## Brief

Report of T0822. Plain `check` reads each file alone; when the superclass with the data is in another source of the same call or project, use it as `run` does; when it is not there, say that the class was not found instead of that the item is not defined. Text and JSON, tests with the page of WITH DATA, docs.

## Time
- 2026-12-27 11:48 → 2026-12-27 11:56 runtime-engineer (8 min, with the merge and the finding of T0822)
- 2026-12-27 13:01 → 2026-12-27 13:04 runtime-engineer (3 min)
- 2026-12-27 13:37 → 2026-12-27 13:49 runtime-engineer (12 min, on EC2)

## Log

- 2026-12-27 11:48 pm: created from the report of T0822.
- 2026-12-27 11:48 runtime-engineer: started; first the merge of d093b7ca9 (run.rs, check_for.rs) and the finding of the review of T0822.
- 2026-12-27 11:56 runtime-engineer: written, nothing compiled or tested: needs EC2. Decided: check takes the other class in any order and from the whole project; not found is a warning (compiling may have made its files), private data is an error; run keeps its order.
- 2026-12-27 13:04 runtime-engineer: findings of the review done, untested, needs EC2; T0827.patch is new (on T0822-review.patch). `lint::File` keeps only `Copied` (places, no tree). `source_of`: given sources, then the project; several in one step, an unreadable source, the same source and a circle each have a text of their own at CLASS-ID, as a warning. Tests: `several_sources_have_the_class_11_3_2_1`, `the_class_cannot_be_used_15_2_1`, `what_cannot_be_inherited_hrlhlhooxt02`. The runs under Result hold.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

Commit e1dfc5323 on f69f57e76. Green: workspace check 0 warnings; cli with_data 8, check_for, json, unspecified, input, compile, unit_test, two_runs, lint*, unit tests; semantics; interp objects, pcw; java objects, mixed_sources; manual_pages, docs_contents. One test source corrected: its CLASS-ID line was longer than column 72, so WITH DATA was cut off. Speed: see T0828. With the batch: golden full, NIST, full suite.

### Review

2026-12-27 12:00 cobol-reviewer, T0827.patch, by reading only, nothing compiled: **RETURNED**, two findings.

1. It should not compile. apps/cobaltite-cli/src/lint.rs: `File` now holds `Option<Inherited>`, `Inherited::lacks` is `Vec<Issue>`, and `Issue::node` is `Rc<Tree>`. `File` is in `Semantic::lint`, which the threads of `scan::on_threads` give back, and that asks for `R: Send`. Fix: `File` keeps only the set of places (`copied`), which is all that `is_of_another` needs. No `unsafe` for this one: a tree would really leave its thread.
2. Wrong data where two sources have a class of the same file name. with_data.rs `source_of` puts all sources whose file is named like the class first, given or not, and takes the first which has the class, without a word.
   - A given source loses to one of the project: `check --project . new/acct2.cbl Savings.cbl`, where acct2.cbl has the class "account" and the project also has old/Account.cbl. Check takes the data of old/Account.cbl, `run` that of acct2.cbl. An item only in the new one is then the error "ITEM is not defined" (exit code 1), and one only in the old one is not told.
   - Two in the project (old/ and new/, or two applications): the first in the order of the files wins, with the same results.
   - Fix: first the given sources, then the project, in each step those named like the class first. If a step has several with the class, say so at CLASS-ID (`check.objects.inherited-data`, uncertain, with the files) and do not check the names, as for a class which is not found. A test of each.

The questions:

- Errors which `run` finds: kept. Private data, a class missing in CLASS-CONTROL and 17.3 are errors; what is "not supported" and an absent class are warnings here and errors of `run`. A wrong order of the sources is only refused by `run` (documented; `--for run` tells it). What is wrong in copied entries is told of the other source; if that is not among the given ones, it is not told, as documented. Undefined names of a class whose data is not known are hidden until that is put right, and the warning says so.
- Incremental results of the indexer: still right, nothing to add to the keys. cobaltite-backend and cobaltite-graph never copy WITH DATA (no call of `inherit_data`), and without the mark `lacks_data` is false, so their results are as before and do not depend on the superclass. The other side: `analyze`, the desktop application and the language server still do not know the inherited items. When that is done, the source of the superclass, and of its superclass, has to go into the key. Worth a task.
- Threads: a file which waits is read again on the main thread, and what it had said is dropped, not told twice. The notices and the encoding of the thread are put back after other sources are read.

Small:

- A superclass which is there but cannot be parsed is told as "was not found in the sources given or in the project". Say that it could not be read.
- No test in check for: a class missing in CLASS-CONTROL, WORKING-STORAGE of an object (15.2.1), no OBJECT paragraph, data in an extension (17.3), and both classes in one source, whose text "does not come before it" is odd there.

Not run: any test.


2026-12-27 13:05 cobol-reviewer, second look at the new T0827.patch, by reading only, nothing compiled: **PASS**, once it compiles and its tests pass.

- Finding 1 closed: `lint::File` keeps only `Copied`, a set of places; no tree leaves its thread.
- Finding 2 closed: the given sources come first, then the project; several in one step are named at CLASS-ID and none is taken. Tests of both, in both orders, and of one file given twice.
- Unreadable superclass, the class in the same source, and a circle each have their own text and test. The circle comes out right from either end, and the mark kept for a source does not depend on which one is checked first.
- The refusals without a test in check have one now (CLASS-CONTROL, 17.3, no OBJECT paragraph, WORKING-STORAGE).
- To watch on the box, as only a run tells: that the broken source in `the_class_cannot_be_used_15_2_1` really does not parse, and `$SET OOCTRL(+W)` in `what_cannot_be_inherited_hrlhlhooxt02`.
- Small, can wait: every source with a CLASS-ID in the step is now parsed, on the main thread, to see whether several have the class. With `--project`, one file with WITH DATA in a project of many classes gets slower; measure it once. json.md (en, zh, ja) names only "not found" and "cannot be inherited" for the ID; the other causes are in oo-micro-focus.md.

Not run: any test.

## Notes for others
- A file with WITH DATA is parsed twice by check on threads, the second time on the main thread, one after the other.
- 2026-12-27 13:05 pm: second look PASS; waits for the box. json.md (en, zh, ja) should list the new causes for the id: with T0828. Measure --project with many classes once.
