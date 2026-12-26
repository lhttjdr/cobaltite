---
id: T0770
title: Java - a CALL with fewer arguments than parameters is refused at translation, run executes it
state: merged
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 23
progress: 100
updated: 2026-12-27 01:33
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0682]
claims: [crates/cobaltite-java/src/calls.rs and what a missing parameter is in the Java runtime]
commits: [b517bde34, 53b2341ab]
---

## Brief

crates/cobaltite-java/src/calls.rs:471, :585 and `needed` at :700 (also on main): the CALL is refused if the program names the missing parameter at all. It blocks programs that test the number of arguments first. Java must do what run does: the program runs, and use of the missing parameter ends it with the same message (statements.rs:427 of cobaltite-runtime). OMITTED and ADDRESS OF as in run. Cross-check tests; docs in en/zh/ja, "Not supported yet" of Java corrected.

## Time

- 2026-12-26 21:17 → 21:21 runtime-engineer (stopped by the token limit)
- 2026-12-27 00:32 → 00:36 runtime-engineer
- 2026-12-27 00:39 → 00:40 runtime-engineer (review: two tests)
- 2026-12-27 00:46 → 01:33 runtime-engineer (EC2, one session for T0756, T0681, T0682, T0770; 14 min of it here)

## Log

- 2026-12-27 01:33 runtime-engineer: tested on EC2, committed 53b2341ab.
- 2026-12-27 00:40 runtime-engineer: after the review: test beside entryCallback and SortedCollection; WHENEVER ... DO CALL is translated (its CALL ends a block), so "the CALL is in another statement" is an internal error now; T0770.patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-27 00:36 runtime-engineer: code, tests and docs written, T0770.patch saved, nothing compiled; blocked: needs EC2.
- 2026-12-26 21:05 pm: created from the second review of T0681/T0682.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

A CALL with fewer arguments is translated: the caller sets the field `argumentsGiven` of the program, and `Cobol.given` ends the run with the interpreter's words before the statement, or at the comparison, which uses the parameter (new `crates/cobaltite-java/src/missing.rs`; calls.rs, statements.rs, texts.rs, data.rs, procedures.rs, lib.rs, Cobol.java).

Still refused at translation: a missing parameter used in other statements (argument of a CALL, STRING, UNSTRING, READ INTO, PERFORM TIMES, EXEC SQL), in a division, power, function or ON SIZE ERROR computation, in a file description or in a contained program; programs with class library classes which call programs; INVOKE. OMITTED and ADDRESS OF: unchanged.

Tests (crates/cobaltite-java/tests/micro_focus.rs): `fewer_arguments_tested_first_...`, `fewer_arguments_end_the_run_...`, `fewer_arguments_refused_where_nothing_checks_...`, `fewer_arguments_refused_beside_callbacks_...`, and `call_as_...` changed; crates/cobaltite-interp/tests/sql/cases.rs `whenever_do_call_with_fewer_arguments_hrlhlhpdf620s001` (run, and Java through its tests/sql.rs).

Docs (en/zh/ja): translation/java.md, using/calls.md, dialects/compatibility/execution.md; inventory lines.

Patch: `C:/Users/lhttjdr/.cobaltite/patches/T0770.patch`, on top of T0681.patch (base 2189b8564). The worktree holds both.

EC2: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-java`; `cargo test --locked --no-fail-fast -p cobaltite-interp --test sql whenever_do_call`; `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test docs_contents`; and those of T0681, Result.

### EC2, 2026-12-27 01:33

Committed in 53b2341ab, on b517bde34. Changed on EC2: tests only (expected texts, one refusal case of files_and_calls.rs which Java now translates), and a private field in the internal error.

Tests on the final tree: check 0 warnings; rules, ir, native, parser, java, cli, interp sql and micro_focus_prototypes: 0 failed. Before the last docs and spec changes: grammars, semantics, all of interp, golden full with NIST: 0 failed (NIST Java and compiled skipped, for the merge batch).

## Notes for others

- Found by reading, not changed: `Cobol.reach` for the first program (parameters of the description) checks the places of a whole condition before the statement, also those which AND or OR leave out.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.
- 2026-12-27 00:36 pm: review started.

### Review

2026-12-27 00:39 reviewer, T0770.patch on T0681.patch, base 2189b8564 (by reading, nothing compiled): **RETURN**, two missing tests; no defect found in the code.

1. crates/cobaltite-java/src/missing.rs, `cannot_miss`: two of its three reasons have no test at their place: "the class library can call programs too" (a program with fewer arguments beside one that uses Callback or SortedCollection) and "the CALL is in another statement" (WHENEVER ... DO CALL with fewer arguments). If no program can reach the second, make it an internal error.

Checked:
- A missing parameter read silently: none found. Statements outside the list, contained programs and files are refused by `unchecked`; conditions (IF, EVALUATE with and without `switch`, PERFORM UNTIL, SEARCH, condition names) all go through `test` or `given_first`. The conditions whose places `data::condition` leaves out (LIKE, instance-of, omitted) are refused by Java anyway, as are places that depend on an OCCURS DEPENDING ON not at the end.
- Place and message: as run. If a statement has two errors at once, another one can be told first; the run ends at the same statement.
- Refusals: all at translation.
- Programs that translate on main: none lost. `cannot_miss` refuses only where `needed` did.
- Recursion: the number is put back after the call; a later CALL sets its own.

Open point on `Cobol.reach`: yes, a difference from run on main, not from this patch. `reach_before` (crates/cobaltite-java/src/unknown.rs:205) takes the places of the whole condition, while run evaluates the second side of AND and OR only if it matters. First program with parameters from the description, the second left out: `IF N > 1 AND T = 'ab'` with N = 1 goes on in run and ends in Java with "T is used, but the program was called without it". A task of its own; the way of `given_condition` fits.
- 2026-12-27 00:39 pm: review: code right, two tests to add; no new review.
- 2026-12-27 00:41 pm: complete; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 01:33 pm: committed, tests green; short review of the grammar point.

### Review 2

2026-12-27 01:34 reviewer, 53b2341ab, only what changed after the first review (by reading): **PASS**.

- Internal error in `cannot_miss`: right. Every caller finds the program as `Missing::of` does (by name, by item, entry points with 0, WHENEVER ... DO CALL as the end of a block of the program), so no source reaches it.
- Tests: the refusal beside entryCallback and SortedCollection is reached and checked, with the run of the interpreter and the translation with all arguments beside it. WHENEVER ... DO CALL with fewer arguments is in the shared SQL cases (interp tests/sql/cases.rs:9827).
- 2026-12-27 01:34 pm: PASS.
