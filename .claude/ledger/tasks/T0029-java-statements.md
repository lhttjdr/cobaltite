---
id: T0029
title: "Java: statements still refused and missing pieces"
owner: java-engineer
state: review
priority: medium
size: M
estimate_h: 2.0
actual_min: 5
progress: 40
started: 2026-12-21
finished:
worktree: ../koopa-rs-t0029-java-refused-p
branch: t0029-java-refused-p
depends: []
claims:
  - crates/cobaltite-java/**
evidence: [HRLHLHPDF80D, HRLHLHPDF40G]
commits: [86958008e, bf6293188]
updated: 2026-12-24 04:31
---

## Brief

todo.md "Translating to Java": DISPLAY of a number with P; MOVE of an edited item with P to a number; INSPECT REPLACING/CONVERTING in a signed number; INITIALIZE REPLACING of a group with OCCURS/REDEFINES; Cobol.edit using Editing::symbol_codes; RECORD CONTAINS larger than records; the same copybook several times in the PROCEDURE DIVISION; CALL of a program not given; programs needing --input, --debugging or an operator; files translated together with different dialects/rules/encodings. Check each with NIST Java.

## Time

- not recorded: done outside the ledger by earlier sessions (before the ledger was in use); excluded from calibration
- 2026-12-24 04:26 → 04:31 java-engineer (5 min)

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

## Result

- Session 2026-12-24: bf6293188 on t0029-java-refused-p: Micro Focus DISPLAY of a number with P translated (was refused). Tests: check 0 warnings, manual_pages 3/3, java micro_focus 60/60. NIST Java to be run in the batch.
- Brief items 1–4 (P DISPLAY, MOVE edited with P, INSPECT in a signed number, INITIALIZE REPLACING) are done (86958008e, bf6293188).
- Open, each a separate item: (5) Cobol.edit with Editing::symbol_codes; (6) RECORD CONTAINS larger than the records; (7) the same copybook several times in the PROCEDURE DIVISION; (8) CALL of a program not given; (9) programs needing --input, --debugging or an operator; (10) files translated together with different dialects, rules or encodings.

## Notes for others
- 2026-12-24 04:25 pm: dispatched from main 84d7f25b8 (user asked for more parallel work; box up).
- 2026-12-24 04:31 pm: bf6293188 verified (small, tests green, trailer, clean); accepted for the next batch without separate review. Continuing with the next brief items on the same branch while the box is up.
