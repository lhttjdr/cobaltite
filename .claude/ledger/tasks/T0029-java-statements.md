---
id: T0029
title: "Java: statements still refused and missing pieces"
owner: java-engineer
state: running
priority: medium
size: M
estimate_h: 2.0
actual_min: 46
progress: 70
started: 2026-12-21
finished:
worktree: ../koopa-rs-t0029-java-refused-p
branch: t0029-java-refused-p
depends: []
claims:
  - crates/cobaltite-java/**
  - crates/cobaltite-ir/src/syntax.rs (copies only)
evidence: [HRLHLHPDF80D, HRLHLHPDF40G, HRLHLHPDF902, HRLHLHCOMP02]
commits: [86958008e, bf6293188, d0bdc3976, 8cc6c350b, b7b6e9b73, 1b7b37624, 5475b23ba, 82687bd82]
updated: 2026-12-24 05:28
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

## Result

- Session 2026-12-24: bf6293188 on t0029-java-refused-p: Micro Focus DISPLAY of a number with P translated (was refused). Tests: check 0 warnings, manual_pages 3/3, java micro_focus 60/60. NIST Java to be run in the batch.
- Brief items 1–4 (P DISPLAY, MOVE edited with P, INSPECT in a signed number, INITIALIZE REPLACING) are done (86958008e, bf6293188).
- Session 2 (2026-12-24 04:31–04:57): d0bdc3976 Cobol.edit by Editing::symbol_codes; 8cc6c350b CALL of a program not given; b7b6e9b73 the same copybook several times in the PROCEDURE DIVISION. Each: check 0 warnings, all cobaltite-java tests green (22 binaries), manual_pages 3/3. NIST Java not run (batch); b7b6e9b73 changes how every statement finds its IR operations, so the batch NIST Java run matters for it.
- Done: items 1-5, 7, 8 (7 of 10). Open, each separate: (6) RECORD CONTAINS larger than the records; (9) programs needing --input, --debugging or an operator; (10) files translated together with different dialects, rules or encodings.
- 1b7b37624: the duplicate of `copies` is gone (cobaltite-ir exports it).
- 5475b23ba: review fixes of 8cc6c350b (copy matching, check_known of all arguments, description present, edit padding, doc wording).
- Notes for review: texts.rs edited_size counts digits from the codes only for an edited place without an item (report items); the COPIES cache in syntax.rs keeps the last tree root alive until another is asked about; MQ names matched by prefix.
- Not tested in Java execution (superseded by 5475b23ba, which runs the SQL case): the EXEC SQL branch of the not-given CALL (Cobol.checkUnknown of the arguments), only its translation.

## Notes for others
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
