---
id: T0817
title: AI loop - "check" reports what run, compile and java refuse before the run (it lowers nothing today, so an agent learns it only by running)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.5
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0817-check-refusals
branch: t0817-check-refusals
depends: [T0814]
claims: [apps/cobaltite-cli/src/{refusals,main,java,compile}.rs, apps/cobaltite-cli/tests/check_for.rs, crates/cobaltite-ir/src/lib.rs, crates/cobaltite-java/src/{lib,objects}.rs, crates/cobaltite-llvm/src/{lib,emit}.rs, docs/using/json.md, docs/ai/ai-loop.md]
commits: [a611e6300]
started: 2026-12-27 09:23
actual_min: 107
updated: 2026-12-27 11:10
---

## Brief

`check` is the first step of the AI loop, but does not lower the program: refusals such as UDT058 or a missing ABSTRACT override appear only at run/compile/java. Look first how `check` works and what the lowering costs in time (table in docs/ai/ai-loop.md); then design: an option (or the default) that lowers and reports every refusal as JSON diagnostics with code and place, all of them and not only the first, following the policy of unspecified behaviour. A program that can only be analysed must not become an error of `check` without the user asking: a severity or group of its own. Docs en/zh/ja, tests with several refusals in one program.

## Time

- 2026-12-27 09:23 → 2026-12-27 09:34 runtime-engineer (11 min)
- 2026-12-27 09:34 → 2026-12-27 11:10 runtime-engineer (96 min)

## Log

- 2026-12-27 09:22 pm: created from the second review of T0814.
- 2026-12-27 09:27 runtime-engineer: read check, run, compile, java, lowering. Findings: lowering already goes on after a refusal (per statement: `Lowerer::statements` in statements.rs keeps the first error of each statement and goes on; `lower` gathers those of all programs). It stops early only (a) where the dialect has no run-time rules, (b) in a program which is no program or has no PROCEDURE DIVISION, (c) within a statement (so the statements nested in a refused IF are not looked at), (d) MAPNAME, EBCDIC, the files of nested programs, LLVM and Java are asked only when all the rest passed.
- 2026-12-27 09:27 runtime-engineer: decisions, before the code. (1) Option `check --json --for run,compile,java` (any of them), not the default: a program which is only analysed keeps its result and exit code. With it a refusal is an error and exit 1, as the user asked for it. (2) Same kind, id, text and place as `run --json`: check calls the same functions (`run::lowered_with`, cobaltite-llvm, `java::translated`), there is no second list. (3) New field `refused_by` on each refusal; one which several commands give, or which check found itself as an error, is told once. (4) New object `for` in the document: for each command `refused`, `withheld`, `complete`; `complete` is false as soon as the command refuses something. (5) Follow-on reports: in a file with errors of check only refusals which name a construct of their own are told (a registered point, "not supported...", "it is not known how..."); the rest, such as "the length of X is not known" at each use, is counted in `withheld` (the drill had 61 of run against 15 of check). (6) LLVM and Java are cheap in-process (no clang, no javac), so all three are done now. What depends on which program starts, on --input or on the run-time configuration is not told: a subprogram checked alone would always be "refused".
- 2026-12-27 09:27 runtime-engineer: side finding: `java A.cbl B.cbl` names A.cbl for an error in B.cbl (position without file). Fixed in this task, as check would give a wrong place. run.rs and lower.rs are claimed by T0814 and stay untouched.
- 2026-12-27 09:34 runtime-engineer: code, tests (9 in check_for.rs, 2 in refusals.rs) and docs written, patch saved, nothing compiled. Progress 80 % = all written; the EC2 run and its corrections are left.

- 2026-12-27 11:10 runtime-engineer: both review findings fixed (shared `cobaltite_interp::refused`; index of the program with each error of `World::with`), the same refusal of two commands merged. Measuring showed a merge which grew with the square of the refusals (8 programs of 10,000 lines: 327 s, now 72 s) and, in the mistake phase, three follow-ons which got through: both fixed. Committed a611e6300.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Commit a611e6300 on dcab5fcc4; patch `C:/Users/lhttjdr/.cobaltite/patches/T0817.patch` is the same.

- `check --json --for run,compile,java`: every refusal as an error with `refused_by`, the object `for` (`refused`, `withheld`, `complete`), exit 1. Without the option nothing changes.
- Finding 1: `cobaltite_interp::refused` gives what `start` refuses of the programs alone (CHARSET, record BY REFERENCE, call convention 1024); `start` and check both ask it. json.md names `--mcs`, EXEC DLI and that compile accepts mixed CHARSET.
- Finding 2: errors of `World::with` and `rules_of_runs` have their file, in check and in `java A.cbl B.cbl`.
- The same refusal of two commands is one diagnostic with the text of run (same place, and same code or same reason).
- Tests: `cargo check --locked --workspace --tests` 0 warnings. 1,148 passed, 0 failed in cli (check_for, json, unspecified, compile, unit_test, bad_bytes, two_runs, refusals), rules (manual_pages, docs_contents), interp (options, micro_focus_conventions, ebcdic, programs), ir, llvm, java. After that only refusals.rs (index by place) and docs changed: check_for 13, json, unspecified, unit tests of the program, manual_pages, docs_contents run again, all passed. The full suite was not run.
- Mistake phase of tools/ai-loop: 7 errors, 61 withheld.
- Time: 1.8 to 2.3 times a plain check of one program for `run`, 2.8 to 3.6 for all three; whole project of 64 programs 23 and 66 times (files are read one after the other). Load average 19 to 390 while measuring: other tasks of the round.

### Review

2026-12-27 09:36, cobol-reviewer, by reading only: **RETURNED**, two findings.

Confirmed by reading:

1. `run` can be told `refused: 0, complete: true` while `run` refuses before the first statement. apps/cobaltite-cli/src/refusals.rs, `add`: for run it looks only at the lowering, but `start` of crates/cobaltite-interp/src/lib.rs (249 to 262) refuses more which depends on the sources alone and is not among the cases json.md names:
   - `cobaltite_ir::refused_call`: a CALL which the call convention 1024 refuses, UCA021 among them (HHMXCHMIXL19);
   - `undefined::refused_call`: a record of a file BY REFERENCE while a program of the run takes the address of a LINKAGE item;
   - programs with CHARSET"EBCDIC" and CHARSET"ASCII" in one run.
   With `--for run,compile` the first two come from compile only, so `refused_by` is ["compile"], which says that run accepts them. Let one function give what `start` refuses of the programs, and call it from both, with a test of each. compile accepts the CHARSET pair too, and the compiled program ends at its start (crates/cobaltite-native/src/lib.rs:233): name that in the docs, or refuse it.
   json.md names only EXEC SQL and EXEC CICS for `--input`. EXEC DLI, and a COMMUNICATION SECTION without `--mcs`, are refused by `start` in the same way: name them (en, zh, ja).
2. The wrong file for Java, in `check` and in `java A.cbl B.cbl`: the errors of `calls::World::with` (crates/cobaltite-java/src/lib.rs, the `?` after it) get no file. They are "there are several programs X" (calls.rs, `World::of`) and those of `rules_of_runs` (run_unit.rs). A second program X in B.cbl is told as A.cbl with the line of B.cbl. Give them the index of the program, as `unsupported_in` does now, with a test.

Doubt: when both back ends refuse the same thing, compile's text begins with "not supported when compiling: ", so once 1 is done the same CALL is told twice, for run and for compile. json.md should say so, or `accepts` should leave out what run told.

Good:

- As an agent reads it: `complete: false` with "run again until it is true" can be acted on. `withheld` is above 0 only when something else was told in the same file, so there is always something to fix.
- Kind, ID, text, place and policy are those of the commands' own functions. An accepted point is one warning and refuses nothing, in all three. Copybooks have the file, the line and the chain of COPY; the names agree between run, compile and java.
- Plain `check` and `lint` are as before, exit codes too: all that is new hangs on `--for`.
- Nothing is executed, written or connected to: no path to a database, --input, clang or javac.
- zh and ja agree with en.

Not run: any test. Not checked: the columns in the example, which its test compares.


2026-12-27 11:11 cobol-reviewer, second review of a611e6300, by reading only: **PASS**

- Finding 1 closed: `start` takes the first of `cobaltite_interp::refused`, check takes all. Tests at the place in check_for.rs: UCA021, record BY REFERENCE, CHARSET.
- Finding 2 closed: the errors of `World::with` (both calls) and `rules_of_runs` have the index of the program and get its file. Tests: check_for.rs (check and `java A.cbl B.cbl`), mixed_sources.rs (both errors of `rules_of_runs`).
- `start` refuses what it did before: same order, texts, positions, same first one. `compile` itself now lists all refused CALLs instead of the first.
- One diagnostic for two commands: right. It needs the same place, different commands, and the same code or the same text without the prefix; other faults stay apart. Limit, harmless: two faults of one registered point at one place, told by different commands, show only the first text.
- Follow-ons: a real refusal can be withheld (after one entry which is not understood, "the length of X is not known" of an unrelated X in the same source), but it is counted in `withheld`, and `complete` comes from whether the command accepted, so it is `false` then.
- Merge with T0814 (c1a461412): `git merge-tree` gives no text conflict, so nothing will point to these:
  - crates/cobaltite-java/src/lib.rs, `check_classes`: `map(|(_, e)| e)` drops the index of the source. The errors have to go through `in_file(.., options.files.get(k))` (k is the source, not the program, so not `placed`). Else an error in the second source has no file of its own, and those of run and java do not become one diagnostic.
  - run.rs: keep the `check_classes` block in `lowered_with`; check gets ABSTRACT and UDT058 from it. `not_executable` and `refusals::tell` do the same: keep one (can be later).
  - docs/using/methods.md line 9 (and zh, ja), "`check` does not report these refusals", becomes wrong: it does with `--for`.
  - Add a test: `check --for run,java` with UDT058 in the second of two sources gives one diagnostic with that file.

Not run: any test.

2026-12-27 11:36 cobol-reviewer, merge fixes in batch286 (d7f513026), by reading only: **PASS**. The `check_classes` errors of java get the file of their source; the block in run.rs `lowered_with` is kept; methods.md is right in en, zh and ja, and its links match the headings of json.md; check_for.rs `a_refusal_of_all_classes_together_has_its_file_udt058_hrlhlhpdfx06` holds it for run, compile and java. `not_executable` and `refusals::tell` are still two (can wait). Not run: any test.

## Notes for others

- run.rs (claimed by T0814): its block for lowering errors in `lowered_with` is the same as `refusals::tell`; once T0814 is merged it can call that.
- The notes of `java` (not errors) still name the first source when several are given (`cobaltite_java::Class::notes` have no file).
- `--for` over a whole project reads the files one after the other (`run::lowered_with`, `java::translated_into`), while plain check reads in parallel: 64 programs of 3,000 lines take 50 s instead of 2.6 s. Worth a task.
- `--for` has no text output, it needs `--json`. The drill of tools/ai-loop does not use it yet.
