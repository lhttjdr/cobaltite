---
id: T0663
title: Micro Focus - run-time routines ignore RETURNING/GIVING of their CALL silently
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 54
depends: [T0661]
started: 2026-12-26 17:31
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0663-routines-returning
updated: 2026-12-26 19:15
---

## Brief

Read, not measured (review of T0661): in run the routines for unit tests, DL/I, Oracle (SQLLIB), OpenTP1 and the MQI ignore RETURNING of the CALL, numbers too (Machine::call, interp lib.rs about 1025): the item keeps its old value, silently. Trace native and Java. Find per routine family what its manual returns (a value by RETURNING, or RETURN-CODE only); set the item, or refuse before the call. Tests per family; docs en/zh/ja.

## Time

- 2026-12-26 17:31 → 2026-12-26 18:04 runtime-engineer: 33 min for T0663 and T0684 together, 25 booked here, 8 in T0684 (split by estimate)
- 2026-12-26 18:10 → 2026-12-26 18:20 runtime-engineer: rework after the review, with T0684: 6 min booked here, the rest there (split by estimate)
- 2026-12-26 18:23 → 2026-12-26 18:32 runtime-engineer: second rework, with T0684: 3 min booked here, 6 there (split by estimate)
- 2026-12-26 18:37 → 2026-12-26 19:15 runtime-engineer: EC2 tests, commit and merge, both tasks together, 20 min booked here (split by estimate)

## Log

- 2026-12-26 11:46 pm: created from the review of T0661.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 18:04 runtime-engineer: evidence. HRLHLHPDF804: GIVING for a called program which returns no value is an error. No family gives a value back: unit tests GUID-4F11D926, GUID-E42A30E9, GUID-7412461D, GUID-655B7E7E; DL/I SC18-9698-01 pp. 45-48; SQLLIB Pro*COBOL 10.2 A-2; OpenTP1 3000-3-D55-A0 p. 39; MQI 9.4 reference p. 201. Search record: docs/evidence/README.md, "RETURNING of a CALL of a run-time routine". CALL X"AF" (HRCLRHCALL6W, USING only) had the same defect in the lowering.
- 2026-12-26 18:04 runtime-engineer: traced by reading: the item kept its value silently in run, native and Java (Java: unit tests and SQLLIB only; it has no DL/I, OpenTP1 or MQI).
- 2026-12-26 18:04 runtime-engineer: written, not compiled: new point UCA040 (refuse; unguaranteed keeps the item with a warning). Refused before the routine does anything; compiled programs and Java refuse at the accepted level too, as they cannot give the warning.
- 2026-12-26 18:04 runtime-engineer: `cobaltite test` did not print the warnings of points accepted while running; it does now without --json (apps/cobaltite-cli/src/unit_test.rs), as UCA040 is the first which reaches it there.
- 2026-12-26 18:04 runtime-engineer: estimate of the rest: 0.5 h with the box (compile errors, the tests below, commit). Progress 75 % = code, tests and docs written and read twice, nothing compiled.
- 2026-12-26 18:20 runtime-engineer: review 1: the GIVING cases of dli.rs and sql/cases.rs run with the rules of Micro Focus.
- 2026-12-26 18:20 runtime-engineer: review 2: `unguaranteed` works in compiled programs (`note`, told by `Ctx::exit`) and in Java (`CobolSql.noted`; `CobolUnit` had no place to print and got one, as CobolFile has). Nothing is refused there any more at that level. Messages, docs (en, zh, ja) and tests changed.
- 2026-12-26 18:20 runtime-engineer: minor 4 to 6: the sentence on `rest`; mfunit.md tells of the warnings of `cobaltite test` and of --json (tested); refusals of AIBTDLI, SQLGLS and SQLROWIDGET tested. Pro*COBOL 10.2 A-2, paragraph read: "The contents of the RETURN-CODE special register (for those systems that support it) are unpredictable after any SQL statement or SQLLIB function."
- 2026-12-26 18:20 runtime-engineer: inventory: line numbers of moved places and the counts (656 rows, 58 undefined, UCA 23) corrected in the three languages.

- 2026-12-26 19:15 runtime-engineer: commits: 0c72887d5 (T0663 and T0684, on bcccd3e02), aa6c85f30 (merge of t0677-prototypes 27fbc5d67). Green on EC2: cargo check 0 warnings, and with the feature mq; rules, description, ir, interp, java, cli as listed in T0663, the queue manager tests (14 and 8). Merged tree: check 0 warnings, the related tests of both.
- 2026-12-26 19:15 runtime-engineer: beyond compile fixes: two tests corrected (objects.rs: Kennel names itself in CLASS-CONTROL; java sql.rs: the object reference is compared by its bytes, as Java makes no accessor for one inside a group of a description). In the merge: 24 rows for UCA030 to UCA037 in Unspecified.java, and the counts of the inventory (664 rows).

## Result

Committed with T0684: 0c72887d5, merged with t0677-prototypes in aa6c85f30.

- Behaviour: an item after RETURNING or GIVING of a CALL of the unit test routines, DL/I, SQLLIB, OpenTP1, the MQI and X"AF" is refused (UCA040). RETURNING OMITTED, and DL/I, OpenTP1 and MQI names which `calls` of the description answers, are as before.
- Does it stop programs which run on main? Yes, one kind: those which give such an item and do not depend on it. The manual calls the phrase an error there. `--unspecified UCA040=unguaranteed` runs them as before, with a warning, in `run`, `cobaltite test`, compiled programs and Java.
- Tests: dli.rs, micro_focus_conventions.rs, sql.rs and sql/cases.rs (also run by Java) of cobaltite-interp; tests/mq.rs of cobaltite-description; unit_test.rs (run, compiled, Java), opentp1.rs, compile.rs (run against compiled, DL/I and SQLLIB), mq_mode.rs (ignored, needs the queue manager) of cobaltite-cli.

Tests to run on EC2 (both tasks), all with --locked --no-fail-fast:

1. `cargo check --locked --workspace --tests` (0 warnings); also with `--features mq` for cobaltite-cli.
2. `-p cobaltite-rules --test unspecified --test unspecified_sql --test manual_pages`
3. `-p cobaltite-description`, `-p cobaltite-ir`
4. `-p cobaltite-interp --test dli --test micro_focus_conventions --test sql --test objects --test described --test description_texts_in_source_encoding --test entries`
5. `-p cobaltite-java --test unspecified --test sql --test objects --test micro_focus --test files_and_calls`. If `unspecified` differs: the rows of UCA040 in Unspecified.java are by hand, write them with COBALTITE_WRITE_UNSPECIFIED=1.
6. `-p cobaltite-cli --test compile --test unit_test --test opentp1 --test mq_mode --test unspecified`
7. tools/mq-test.sh for `returning_of_a_call_uca040_hrlhlhpdf804_p201` (ignored without the queue manager).

Second rework, 18:32 (written, not compiled):

- Minor 8: Java has one list of notices, `Cobol.noted`; CobolSql and CobolUnit use it (CobolFile keeps its own, for other points). Test: `warning_uca040_of_two_kinds_of_routines_is_told_once_…` in unit_test.rs: "(reached 2 times)" in run, compiled and Java, also where the second routine ends the run.
- Minor 9: `warning_uca040_before_a_run_time_error_…` in compile.rs (run against compiled), and a second part of `returning_of_a_call_of_sqllib_accepted_warns_uca040_…` in java/tests/sql.rs.
- Docs: the paragraphs added or changed here have conclusions only, without task ids; the anchor in evidence is `returning-of-a-call-of-a-run-time-routine`.

## Notes for others

- T0677, third round: `Machine::call` and `leave` again (new `returned_first`, `pending_returned`, `Frame::first_returned`), llvm `call_found_to` and the check in SetObject.
- T0677 (CALL paths). Touched: interp `Machine::call`, `call_unit_test`, `call_dli`, `call_oracle`, `call_opentp1`, `call_mq` (one more parameter, `returning`), new `returning_from`, `returned_at` (set in `leave`, reset in `call` and `invoke`; T0684); ir calls.rs, the lowering of CALL (X"AF", and a block between the CALL and NOT ON EXCEPTION for T0684); llvm `described`, `unit_call`, `unit_routine`, `dli_call`, `oracle_call`, `mq_call`, `call_found_to`, `invoke`, new `returned_to`; Java `call_program`, `call_unit_routine`, `call_one`, `invoke`. The code is UCA040, so that UCA023 and on stay free.
- T0685 changes Unspecified.java and unspecified-inventory.tsv too, T0686 CobolSql.java: small conflicts. The count of points in docs/unspecified-behaviour.md (402, UCA 9) has to be added up at the merge.
- PM: reference/ibm/ims-10-application-programming-guide-sc18-9698-01.pdf is in the main checkout (not in git); its rows in reference/README.md and SHA256SUMS are in the patch.
- PM, possible task: `cobaltite test --json` with the interpreter does not tell the points accepted while running (with --compiled and --java they are in `errors`); the text output does.

## Review

2026-12-26 18:09 reviewer. Read only (uncommitted diff on bcccd3e02), nothing compiled or run. T0663: RETURN (findings 1, 2). T0684: RETURN (finding 3).

Confirmed by reading:

1. Tests which will fail: crates/cobaltite-interp/tests/dli.rs:552 (`'CBLTDLI'` with `GIVING R`) and crates/cobaltite-interp/tests/sql/cases.rs:5505 (`"SQLPRC" ... GIVING R`, also run by cobaltite-java) use the default dialect, IBM (`#[default] Ibm`), whose `by-value = "as-described"` (IBM-run.toml:57) takes only `RETURNING` (`returning_phrase`, crates/cobaltite-ir/src/calls.rs:689-692: `unsupported`). The lowering fails, so the helpers panic before the CALL. Run the GIVING cases with the rules of Micro Focus.
2. "Compiled programs and Java cannot give the warning" is not so, and it is the only reason for refusing at `unguaranteed`.
   - Compiled: `Ctx::exit` (crates/cobaltite-native/src/described.rs:215-227) prints every notice of `take_reached()` as `warning: ... (reached n times)`, and `fail` ends there too. `cbl_returning_from` (crates/cobaltite-native/src/programs.rs:805) needs only `note(&notice)` and to return.
   - Java, SQLLIB: CobolSql.java:57-72 prints the notices when the run ends (`noted`, used at 13075 and 13221). For the unit test routines no such place was found in what was read (CobolUnit was not opened).
   - Scenario: `--unspecified UCA040=unguaranteed` with `CALL 'CBLTDLI' ... RETURNING R` runs with `run` and ends with 3 when compiled. docs/unspecified-behaviour.md, "The interpreter, Java and compiled programs": the three must do the same at every level.
   - The false reason is in the message, in unspecified-behaviour.md and native.md (en, zh, ja), and pinned by compile.rs, unit_test.rs and java/tests/sql.rs. emit.rs:3664-3671 (UCA018, T0595) gives the same reason: a follow-up for the PM.
3. T0684, the check after RETURNING finds the item a second time (calls.rs:369-375, objects.rs:432; `set_object` in interp objects.rs:171, `self.place(to)` in llvm emit.rs:2258). With RETURNING in the header, `place_returning` (interp lib.rs:1117) fixes the place at the CALL, and main does not look at the subscript again.
   - Scenario: `01 T OBJECT REFERENCE Dog` in a table of 3, `CALL "NEXT" USING I RETURNING T(I)`, and NEXT sets I to 4 or 0. It runs right on main and now ends with the error for the subscript. If I stays in range, another element is checked, and a wrong class in the right one goes through.
   - Check the place which the CALL used, or do not check an item with subscripts and say so. Add a test, for INVOKE too.

Minor:

4. docs/using/input/README.md:350 (zh and ja line 335): the new sentence stands between `rest` and "Without that it is an error" (没有它就是错误, 指定がなければ), which now seems to speak of NULL. Put it after.
5. `cobaltite test` now prints the warnings of accepted points (apps/cobaltite-cli/src/unit_test.rs:316-320). Tested, but no doc tells it, nor that `--json` leaves them out.
6. No test reaches the refusal for AIBTDLI, SQLGLS and SQLROWIDGET. They share the code of tested names.

Asked, and found right:

- HRLHLHPDF804 (Enterprise Developer 2.1 en; 11.0 ja has the same): "It is an error to specify the GIVING phrase for a called program that does not return a value." Opened: the four GUID pages (output parameters: なし), HRCLRHCALL6W (USING only), 3000-3-D55-A0 p. 39 (RETURN-CODE not set, 不定), mq94.refdev.pdf p. 201 (all functions return void). In SC18-9698-01 `rc=` is only in the format for C. Pro*COBOL 10.2: only the heading "RETURN-CODE Special Register May Be Unpredictable" (A-2) was seen, not the paragraph. No value was found in any family, so the refusal at the default is right.
- Other CALLs do not reach it: user programs, ENTRY and class extensions are found first; DL/I, OpenTP1 and the MQI need their part of the description and no `calls` entry, SQLLIB needs Pro*COBOL. CBL_* and C functions are in no list.
- Refused before the routine does anything, in run, compiled and Java.
- Compile errors: none found by reading, Rust and Java. Cargo.lock goes with Cargo.toml, and cobaltite-description does not depend on cobaltite-java.
- T0684 points 1 and 3: Rust and Java alike, tests on both sides. Class check: NULL, subclasses and classes not among the sources pass; apart from finding 3 it stops only what SET refuses.
- Docs in en, zh and ja, version table changed, no list of open work, no comparison with vendor compilers.

### Second review

2026-12-26 18:23 reviewer. Read only (uncommitted diff on bcccd3e02), nothing compiled or run. T0663: PASS. T0684: RETURN (finding 7).

Findings 1 to 6 are fixed; 3 for the standard call convention only.

Confirmed by reading:

7. Compiled programs, call convention 1024: the check reads a place which was never stored.
   - `call_found` (crates/cobaltite-llvm/src/emit.rs:3684-3688) passes `all.returning(returning)`, which is `Returning::Nothing` when the CALL has an item (crates/cobaltite-ir/src/conventions.rs:95-97). So `settled` stays `None` in `call_found_to` (3803-3926), and `@returned_at` is not stored.
   - The lowering still adds the check (`returned_object`, calls.rs:639, does not look at the convention; `returning_phrase` and `check_returned_item` take an object reference with 1024). emit.rs:2261-2266 then loads null, and `cbl_set_object` writes through it (`put`, crates/cobaltite-native/src/objects.rs:1028): a crash. After an earlier CALL or INVOKE which stored a place, that item is checked instead, and a wrong class goes through.
   - Scenario: `$SET DEFAULTCALLS"1024"`, `01 D OBJECT REFERENCE Dog` with Dog among the sources, `CALL "MAKER" RETURNING D`, MAKER with `PROCEDURE DIVISION RETURNING L`. The check is new here, so it is a regression.
   - The interpreter does not crash, but falls back to `range(to)` and reads the subscript again (finding 3). Java refuses 1024, and INVOKE with 1024 is refused (UCA021).
   - Store the place of the first argument in this case, in both, and add a fixture with an object reference and 1024: the right class, a wrong one, and a subscript which the called program changes.

Minor:

8. Java keeps the notices of CobolSql and CobolUnit in separate maps. A test case with an accepted SQLLIB call and an accepted unit test routine tells UCA040 twice; run and compiled programs tell it once with "(reached 2 times)".
9. No test seen has the UCA040 warning followed by a run-time error. By reading it is told once: `fail` ends in `Ctx::exit`, and Java tells it in a shutdown hook.

Asked, and found right:

- Told once after STOP RUN and GOBACK: `exit` drains `take_reached`; Java adds one hook per class.
- Settled place with the standard convention: table elements in run, compiled and Java, with tests; LINKAGE items and recursive programs use the place taken at the CALL, and it is stored last, so nested calls do not disturb it. A program which is active cannot be CANCELled. Reference-modified items get no check.
- No compile error found by reading.

To watch on EC2 (doubts): java/tests/sql.rs expects stderr to be exactly the one warning; interp/tests/dli.rs expects only UCA040 with `unguaranteed` for all points; object references in a table are new in the Java tests.

For the PM: emit.rs:3691-3706 (UCA018, T0595) still says that compiled programs cannot give the warning, which is not so.

### Third review

2026-12-26 18:32 reviewer. Only findings 7 to 9 and what their fixes changed. Read only, nothing compiled or run. T0663: PASS. T0684: PASS. Both still need the EC2 tests listed in Result.

- 7 fixed. Compiled: the pointer of the first argument is stored after the program leaves (crates/cobaltite-llvm/src/emit.rs, `call_found_to`), and a null one makes the check find the item itself, which ends the run for an omitted parameter. run: the place is taken before the program is entered, kept in its frame and set in `leave`, so nested calls do not disturb it. It is also set for a CALL which UCA018 accepts and for an ENTRY.
- 7, tests: by literal and by name, right and wrong class, subscript changed to another occurrence, 0 and 4, NULL before any object came back, omitted parameter, UCA018 accepted (run only; compiled refuses it).
- 8 fixed: one list and one shutdown hook in `Cobol.noted`; the unit test routines and SQLLIB both use it. Test: "(reached 2 times)" in run, compiled and Java.
- 9 fixed: a run-time error after the warning is tested for run, compiled and Java, with the order and the count.
- No new finding. No compile error found by reading.

### Final review

2026-12-26 19:17 reviewer. Commit 0c72887d5 and merge aa6c85f30, only the two corrected tests and the merged CALL paths. Read only. PASS.

- 0c72887d5 differs from the patch reviewed before in those two tests only; both still check what they did.
- Merge: the convention which a prototype gives reaches `returning_phrase`, `End::Call` and so `returning_first` in run and compiled; the prototype is checked before the run, the object after the CALL and before NOT ON EXCEPTION.
- Gap, not blocking: no test found has a prototype and an object reference after RETURNING together, with either convention.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
