---
id: T0029
title: "Java: statements still refused and missing pieces"
owner: java-engineer
state: merged
priority: medium
size: M
estimate_h: 2.0
actual_min: 129
progress: 100
started: 2026-12-21
finished: 2026-12-24
worktree: ../koopa-rs-t0029-java-refused-p
branch: t0029-java-refused-p
depends: []
claims:
  - crates/cobaltite-java/**
  - crates/cobaltite-ir/src/syntax.rs (copies only)
  - apps/cobaltite-cli/tests/nist.rs (operator line)
evidence: [HRLHLHPDF80D, HRLHLHPDF40G, HRLHLHPDF902, HRLHLHCOMP02, HRCDRHCDIR5H, HRLHLHPDF40J]
commits: [86958008e, bf6293188, d0bdc3976, 8cc6c350b, b7b6e9b73, 1b7b37624, 5475b23ba, 82687bd82, cb3849072, 36b0186ba, 44d617db8]
updated: 2026-12-24 10:39
---

## Brief

todo.md "Translating to Java": DISPLAY of a number with P; MOVE of an edited item with P to a number; INSPECT REPLACING/CONVERTING in a signed number; INITIALIZE REPLACING of a group with OCCURS/REDEFINES; Cobol.edit using Editing::symbol_codes; RECORD CONTAINS larger than records; the same copybook several times in the PROCEDURE DIVISION; CALL of a program not given; programs needing --input, --debugging or an operator; files translated together with different dialects/rules/encodings. Check each with NIST Java.

## Time

- not recorded: done outside the ledger by earlier sessions (before the ledger was in use); excluded from calibration
- 2026-12-24 04:26 → 04:31 java-engineer (5 min)
- 2026-12-24 04:31 → 04:57 java-engineer (26 min)
- 2026-12-24 04:57 → 05:01 java-engineer (4 min)
- 2026-12-24 05:06 → 05:14 java-engineer (8 min)
- 2026-12-24 05:25 → 05:28 java-engineer (3 min)
- 2026-12-24 07:00 → 07:17 java-engineer (17 min)
- 2026-12-24 07:17 → 07:19 java-engineer (2 min)
- 2026-12-24 09:27 → 10:15 java-engineer (40 min; about 8 min of waiting for box setup left out)
- 2026-12-24 10:17 → 10:35 java-engineer (18 min, review fixes)
- 2026-12-24 10:37 → 10:39 java-engineer (6 min, re-review docs)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:30 pm: backfilled from batch 186 (main 2bd51970e), done outside the ledger on branch coverage (86958008e): DISPLAY of a number with P; MOVE of an edited item with P to a number; INSPECT REPLACING/CONVERTING in a signed number; INITIALIZE REPLACING of a group with OCCURS or REDEFINES. NIST in Java unchanged (GC 383, IBM 380, ISO1985 382).
- 2026-12-21 22:30 pm: progress 40% = 4 of 10 items of the brief. Left: Cobol.edit with Editing::symbol_codes; RECORD CONTAINS larger than the records; the same copybook several times in the PROCEDURE DIVISION; CALL of a program not given; programs needing --input, --debugging or an operator; files translated together with different dialects, rules or encodings.
- 2026-12-24 04:26 java-engineer: session start (scope: P scaling, INSPECT in a signed number). The four brief items are already in main (86958008e). What todo.md still lists for P: Micro Focus DISPLAY of a number with P at its end (run.display-numbers = "micro-focus") is refused in Java. Working on that.
- 2026-12-24 04:29 java-engineer: texts.rs shown_as_stored: Micro Focus style shows a number with P from its stored digits (storage(n)), as display_as in cobaltite-runtime moves.rs (no P zeros, no point; HRLHLHPDF80D conversion to USAGE DISPLAY, HRLHLHPDF40G P no character). Only national stays refused there. New test micro_focus.rs display_of_numbers_with_p_hrlhlhpdf80d_hrlhlhpdf40g (zoned trailing/leading separate/embedded, leading P, COMP, COMP-5, COMP-3, no VALUE). Docs java.md, compatibility.md (en/zh/ja), todo.md.
- 2026-12-24 04:30 java-engineer: EC2: cargo check --locked --workspace --tests 0 warnings; manual_pages 3/3; cobaltite-java --test micro_focus 60/60. Commit bf6293188. NIST Java not run (batch). Progress stays 40% = 4 of 10 brief items (item 1 now fully closed, MF included); no new size estimate needed: the other 6 items remain at about 1.5 h.

- 2026-12-24 04:31 → session 2 (PM: continue with Cobol.edit, CALL of a program not given, copybook several times).
- 2026-12-24 04:38 java-engineer: d0bdc3976: Cobol.edit is a port of Editing::edit_by_symbols and takes the symbol_codes + digits + scale (texts.rs edited/edited_size; Cobol.java). New test programs.rs editing_by_symbol_codes_hrlhlhpdf40g (also DECIMAL-POINT IS COMMA). EC2: check 0 warnings; all cobaltite-java tests passed (22 binaries, 0 failed). Docs java.md en/zh/ja, todo.md. Progress 50% (5 of 10).
- 2026-12-24 04:49 java-engineer: 8cc6c350b: CALL of a literal program not given: ON EXCEPTION/ON OVERFLOW or run ends with statements::no_program, as interp `call` without description; with EXEC SQL in the run unit Cobol.checkUnknown of area-member args first (check_known); non-area group holding members refused; note emitted; CBLTDLI/AIBTDLI/MQ* still refused. Tests: files_and_calls call_of_a_program_not_given_hrlhlhpdf902 (new), programs what_is_refused and gnucobol programs adjusted. EC2: check 0 warnings; manual_pages 3/3; all cobaltite-java tests passed (before the last narrowing to area members; files_and_calls rerun after it: ok). Not run in Java: the SQL branch (translation asserted only; generated code inspected). Progress 60% (6 of 10).
- 2026-12-24 04:56 java-engineer: b7b6e9b73: the same copybook several times in the PROCEDURE DIVISION: syntax.rs position() carries copied_at (a port of cobaltite-ir syntax::copies, cached per tree root), lib.rs At key includes the COPY chain; comments keep a file-place key; is_set_in_loop compares by file place (conservative). Test programs.rs same_copybook_several_times_hrlhlhcomp02 (with REPLACING). EC2: check 0 warnings; all cobaltite-java tests passed (programs 33/33 after the last message change). Progress 70% (7 of 10). Note: in session 2 I did not re-add my ec2.md line (oversight); nothing left running; worktree target/tmp and release removed.
- 2026-12-24 05:00 java-engineer: PM decision: 1b7b37624: cobaltite-ir `copies`/`Copies` made pub (pub(crate) → pub in syntax.rs, `pub use syntax::{copies, Copies};` in lib.rs, needed to reach the private module); the copy in cobaltite-java/src/syntax.rs deleted, copied_at uses Copies::token. EC2: check 0 warnings; all cobaltite-java tests passed (22 binaries).
- 2026-12-24 05:13 java-engineer: review fixes 5475b23ba: copies by Call::copy_of (address); check_known_places when tracks_unknown plus checkUnknown for is_viewed items when SQL; with a description (SQL or parameters) the run ends with Calls::next message before ON EXCEPTION (found by the new test: the interpreter does so); Cobol.edit Z/L pad '0'; java.md ON EXCEPTION wording (en/zh/ja). Tests: sql.rs call_of_a_program_not_given_checks_what_it_gives_hrlhlhpdf902 (new), copybook test + nested COPY and PERFORM VARYING. EC2: check 0 warnings, manual_pages ok, all cobaltite-java tests passed. Not done: exact MQ names (cobaltite-description is no dependency of cobaltite-java; starts_with("MQ") refuses more, never less).
- 2026-12-24 05:27 java-engineer: batch 235 red fix 82687bd82: apps/cobaltite-cli/tests/unit_test.rs errored suite in Java now compared with the interpreted run (code, output, report equal; stderr = interpreted stderr + the translation note). EC2: check 0 warnings; cobaltite-cli --test unit_test 7/7. No other cli test expected the old refusal (grep).
- 2026-12-24 07:00 java-engineer: session 3 (PM: remaining 3 items, no box). Worktree fast-forwarded to main b6eaf4964.
- 2026-12-24 07:10 java-engineer: (6) RECORD CONTAINS larger than the records, UNCOMMITTED (no box): files.rs has_longer_area (longest record < clause, or all records fixed at the clause and one shorter) → find_areas makes the records an area of record.size; find_passing_records leaves such files out; WRITE/REWRITE of a record shorter than a fixed length (writes_whole_area, not Lines/Print, no length item) writes area_text whole, as connection::record_bytes without length; declare_area copies the bytes after the first record from ir.memory (interp storage is longest_by_clause long, starts as IR memory). lib.rs refusal kept only for SORT files. Tests: gnucobol.rs lengths_by_record_contains (new; GC+IBM; sequential, line sequential, relative, two records, 2 TO 3; WRITE/READ INTO/REWRITE), pages_and_lengths_of_files now checks the SD refusal only; micro_focus.rs record_contains_more_than_the_records_hrcdrhcdir5h_hrlhlhpdf40j (new). Docs: java.md en/zh/ja, compatibility.md Java table en/zh/ja (new ✔ row, ✘ row narrowed to SORT files), todo.md line removed.
- 2026-12-24 07:13 java-engineer: (9) partly, UNCOMMITTED: STOP with a literal translated (was refused): statements.rs pause → Cobol.pause(text) (outPrintln + typedLine; with a description it goes on at once, as interp has_operator is false without accept = "standard-input", which Java's description never takes). Test programs.rs stop_with_a_literal (new, GC+IBM, as the interpreter's test), refusal line removed from what_is_refused. Docs java.md/compatibility.md en/zh/ja. Still open in (9): --debugging (IR puts End::Debug inside statements; statement-based translation has no place for it; estimate 6+ h), nist.rs still skips OBNC1M for Java (1-line change in apps/cobaltite-cli/tests/nist.rs, outside my claims), --input (only CM programs, communication module refused anyway, and DB205A). todo.md item refined.
- 2026-12-24 07:15 java-engineer: (10) not started: needs apps/cobaltite-cli/src/java.rs (outside claims: per-source rules for analyze, which now all get the first's rules) and per-class runtime settings (Cobol.readsLowBits/stopsWith163 are set once by main; cobaltite_runtime::set_invalid_zoned is global during translation; one utf8 option). Estimate 3-5 h.
- 2026-12-24 07:16 java-engineer: ready for box. EC2 commands (worktree t0029-java-refused-p; register in ec2.md first):
  - `ec2.sh t0029-java-refused-p 'export CARGO_INCREMENTAL=0; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c; cargo test --locked -p cobaltite-java --no-fail-fast 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED"; rm -rf target/tmp'`
  - Expect: 0 warnings; 22 test result lines, 0 failed (new: gnucobol lengths_by_record_contains, micro_focus record_contains_more_than_the_records_hrcdrhcdir5h_hrlhlhpdf40j, programs stop_with_a_literal).
  - Progress 80% = 8 of 10 brief items done or done-pending-test ((6) whole, (9) counted as not done); remaining (9) and (10) about 9-11 h together, larger than the 2 h estimate.

- 2026-12-24 07:19 java-engineer: PM: claims extended to apps/cobaltite-cli/tests/nist.rs; items (9 --debugging) and (10) moved to new tasks, T0029 closes after the box run. UNCOMMITTED: nist.rs no longer leaves OBNC1M out for Java (operator dropped from the not-tried list, module comment); todo.md operator line removed. Box run additionally: NIST Java of OBNC1M (`COBALTITE_NIST=OBNC1M COBALTITE_NIST_JAVA=1 cargo test --locked --release -p cobaltite-cli --test nist --no-fail-fast -- --nocapture`, grep OBNC1M in target/tmp/nist-java/*/java.tsv) or leave it to the batch.

- 2026-12-24 09:41 java-engineer: session 4 (box approved 09:24): /var/lib/tools is a file on this box (test -d never true); first box run started (check, cobaltite-java, manual_pages). nist.rs module comment reflowed to 100 columns.
- 2026-12-24 10:00 java-engineer: box run 1: check 1 warning (unused `refused` in gnucobol.rs, removed); java 20/22 green: gnucobol lengths_by_record_contains used I-O on LINE SEQUENTIAL (refused in Java; that case now without REWRITE); micro_focus giving_to_the_system: Cobol.pause named CobolDescription, which is only written with EXEC SQL, so javac failed without it. Fix: Cobol.pause finds CobolDescription by name; without it a described run refuses STOP with a literal at run time (docs java.md en/zh/ja). New common::java_run_without (runtime classes left out of the class path); stop_with_a_literal now also checks: description format 1 goes on, accept refused, no CobolDescription refused.
- 2026-12-24 10:05 java-engineer: NIST Java OBNC1M: javac failed (`return Paragraph.STOP_WRITE_GF_n` in a void method): procedures.rs flow_of and ends_there took every STOP as ending the run. Fix: Translator::pauses (statements.rs) used there too; test stop_with_a_literal adds STOP literal followed by GO TO (as OBNC1M).
- 2026-12-24 10:14 java-engineer: EC2: cargo check --locked --workspace --tests 0 warnings; cobaltite-java all 23 test binaries ok; manual_pages 3/3; NIST Java COBALTITE_NIST=OBNC1M 5/5 tests ok, OBNC1M `same` in GC, IBM, ISO1985. Commit cb3849072. target/tmp and target/release deleted. Progress 100% of what T0029 keeps ((9) --debugging and (10) moved to new tasks by the PM).
- 2026-12-24 10:31 java-engineer: review fixes (PM): (1) reflection gone: main of a run with STOP and a literal reads the description before the program starts (`Cobol.describedRun`), so `accept` is refused before anything runs; class with `CobolDescription.` sets uses_sql, so runtime() writes CobolDescription and its classes. Test stop_with_a_literal builds a real `cobaltite java` output (classes + runtime(&classes)) without EXEC SQL: no description, format-1 description, accept refused with empty stdout. java_run_without removed. calls.rs gap (non-SQL programs ignore the description) put in todo.md. (2) Pages: SC27-8713-03 p. 457 (STOP) and pp. 186-187 (RECORD clause) in the tests and the compatibility row (en/zh/ja, + HRLHLHPDF40J, HRCDRHCDIR5H). Also: areas.rs short IR memory is now an error; lib.rs no-records case is unreachable (lowering says "F has no records"; test pins it); STOP literal refused at translation in a run with screen operations (DISPLAY/ACCEPT on the screen are already refused; CALL X"AF" test).
- 2026-12-24 10:35 java-engineer: EC2: check --workspace --tests 0 warnings; cobaltite-java all 23 binaries ok (gnucobol 37, programs 34); NIST Java OBNC1M same x3 (5/5). Commit 36b0186ba. target/tmp, target/release removed.
- 2026-12-24 10:39 java-engineer: re-review (docs/comments) 44d617db8: Java STOP row cites SC27-8713-03 p. 457 and the screen refusal (en/zh/ja); java.md page moved to the STOP sentence; areas.rs error commented as an invariant guard (lower.rs longest_by_clause); separately translated callee with STOP literal waits despite COBALTITE_INPUT: noted in todo.md (English only, todo has no zh/ja) and java.md, not refused. cargo check -p cobaltite-java --tests clean.
## Result

- Session 2026-12-24: bf6293188 on t0029-java-refused-p: Micro Focus DISPLAY of a number with P translated (was refused). Tests: check 0 warnings, manual_pages 3/3, java micro_focus 60/60. NIST Java to be run in the batch.
- Brief items 1–4 (P DISPLAY, MOVE edited with P, INSPECT in a signed number, INITIALIZE REPLACING) are done (86958008e, bf6293188).
- Session 2 (2026-12-24 04:31–04:57): d0bdc3976 Cobol.edit by Editing::symbol_codes; 8cc6c350b CALL of a program not given; b7b6e9b73 the same copybook several times in the PROCEDURE DIVISION. Each: check 0 warnings, all cobaltite-java tests green (22 binaries), manual_pages 3/3. NIST Java not run (batch); b7b6e9b73 changes how every statement finds its IR operations, so the batch NIST Java run matters for it.
- Done: items 1-5, 7, 8 (7 of 10). Open, each separate: (6) RECORD CONTAINS larger than the records; (9) programs needing --input, --debugging or an operator; (10) files translated together with different dialects, rules or encodings.
- 1b7b37624: the duplicate of `copies` is gone (cobaltite-ir exports it).
- 5475b23ba: review fixes of 8cc6c350b (copy matching, check_known of all arguments, description present, edit padding, doc wording).
- Notes for review: texts.rs edited_size counts digits from the codes only for an edited place without an item (report items); the COPIES cache in syntax.rs keeps the last tree root alive until another is asked about; MQ names matched by prefix.
- Not tested in Java execution (superseded by 5475b23ba, which runs the SQL case): the EXEC SQL branch of the not-given CALL (Cobol.checkUnknown of the arguments), only its translation.
- Session 3 (2026-12-24 07:00–07:17, no box): UNCOMMITTED in the worktree, waiting for the box: (6) RECORD CONTAINS larger than the records (all but SORT files) and STOP with a literal (part of 9). Open: (9) --debugging in Java and nist.rs trying OBNC1M; (10) different dialects/rules/encodings (needs apps/cobaltite-cli/src/java.rs).

- Session 4 (2026-12-24 09:27–10:15, box): cb3849072 on t0029-java-refused-p: RECORD CONTAINS longer than the records (all but SORT files), STOP with a literal (Cobol.pause; flow analysis no longer takes it as the end; described run without EXEC SQL refuses it at run time), nist.rs tries OBNC1M in Java (same in all 3 dialects). Tests: check 0 warnings, cobaltite-java 23/23 binaries, manual_pages 3/3, NIST Java OBNC1M same. Notes for review: tests/common/mod.rs java_run_without copies the runtime classes minus those left out; Cobol.pause finds CobolDescription by reflection because it is written only with EXEC SQL.
- T0029 closes here: (9) --debugging and (10) different dialects/rules/encodings are in the new tasks the PM created.

- Review fixes 36b0186ba: description read by main before the run (no reflection), screen refusal, areas.rs error, page citations (SC27-8713-03 p. 457, pp. 186-187), todo.md item for non-SQL programs ignoring the description. Tests: check 0 warnings, cobaltite-java 23/23, NIST Java OBNC1M same.

## Notes for others
- 2026-12-24 07:16 java-engineer: need (PM): to let NIST Java try OBNC1M, apps/cobaltite-cli/tests/nist.rs line ~506 must drop `(operator.is_some(), "an operator")` from the Java "not tried" list (and the module comment): outside my claims, not edited. Item (10) needs apps/cobaltite-cli/src/java.rs too.
- 2026-12-24 05:00 java-engineer: resolved by 1b7b37624 (PM decision). Was: crates/cobaltite-java/src/syntax.rs now has a copy of `copies` of crates/cobaltite-ir/src/syntax.rs (outside my claims, so not shared). If cobaltite-ir made `copies` (or `Lowerer::source_place`) public, Java could call it and the copy could go; until then the two must stay equal.
- 2026-12-24 04:25 pm: dispatched from main 84d7f25b8 (user asked for more parallel work; box up).
- 2026-12-24 04:31 pm: bf6293188 verified (small, tests green, trailer, clean); accepted for the next batch without separate review. Continuing with the next brief items on the same branch while the box is up.
- 2026-12-24 04:57 pm: d0bdc3976 8cc6c350b b7b6e9b73 reported (7/10 items). Decision: make cobaltite-ir syntax::copies public and drop the Java copy (claims extended to that fn); review after.
- 2026-12-24 05:01 pm: 1b7b37624 verified (trailers on all 4, clean); review of bf6293188..1b7b37624 dispatched.
- 2026-12-24 05:06 pm: review: 2 confirmed bugs in 8cc6c350b (BY CONTENT copy match calls.rs:484; unknown bytes unchecked without SQL calls.rs:481) + java.md:501 wording; sent back with optional nits.
- 2026-12-24 05:12 pm: bf6293188 merged in batch 234; later commits still in review fixes.
- 2026-12-24 05:13 pm: 5475b23ba verified (trailer, clean); both review bugs fixed; branch tip ready for batch 235 (task stays open for 3 items).
- 2026-12-24 05:25 pm: batch 235 red: cli unit_test.rs:247 still expects the old Java CALL refusal (8cc6c350b). Sent back; batch reruns with the fix (+ T0353).
- 2026-12-24 05:28 pm: 82687bd82 verified (unit_test.rs only, trailer); batch 235 rerun with it + T0353.
- 2026-12-24 05:41 pm: 5475b23ba+82687bd82 merged in batch 235; 3 brief items still open.
- 2026-12-24 06:59 pm: remaining 3 items dispatched (code-only until next box); worktree merged main first.
- 2026-12-24 07:15 pm: items 6 and part of 9 coded, untested (needs box). Claims + nist.rs. Items 9 (--debugging) and 10 (mixed files) split to T0371/T0372.
- 2026-12-24 09:27 pm: box i-02654fcefdec8f109 up (user approved 09:24); re-dispatched to test and commit.
- 2026-12-24 10:14 pm: verified cb3849072; review dispatched.
- 2026-12-24 10:16 pm: review: must-fix CobolDescription by reflection refuses after execution -> emit at source; test page IDs; doubts areas.rs:589, lib.rs:331, screen branch. Sent back.
- 2026-12-24 10:35 pm: fixes 36b0186ba verified; quick re-review dispatched.
- 2026-12-24 10:37 pm: re-review: code fixed; doc must-fix (compat row source + screen refusal, java.md citation place), areas.rs comment/test, subprogram note. Sent back.
- 2026-12-24 10:39 pm: 44d617db8 verified -> ready-to-merge (batch 238).
- 2026-12-24 13:55 pm: merged in batch 238 (main e97aa4423, pushed). Worktree and branch removed.
