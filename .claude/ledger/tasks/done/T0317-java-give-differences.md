---
id: T0317
title: "Java description give: JUSTIFIED RIGHT, pointer/float items refused, 'initialized' zeroes numeric-edited (as Rust)"
owner: java-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 46
progress: 100
state: merged
worktree: ../koopa-rs-t0317-java-give
branch: t0317-java-give
depends: T0299, T0312
claims: crates/cobaltite-java runtime (CobolSql/CobolDescription give paths), java sql tests
evidence: tasks/T0299-java-description-texts.md (Result)
updated: 2026-12-23 12:43
commits: [226167654, dd05f111e, f5ab5e3a6]
---

## Brief

T0299 found three places where Java's description `give` differs from the Rust interpreter (given.rs give_in): JUSTIFIED RIGHT is ignored; pointer and floating items accept text that Rust refuses; `rest = 'initialized'` does not zero numeric-edited items. Make Java do what Rust does, with cross-check tests (run vs Java) for each, citing the description-file docs/manual pages Rust's behaviour rests on. Docs en/zh/ja if java.md lists differences.

## Time
- 2026-12-23 11:49 → 12:20 java-engineer (31 min)
- 2026-12-23 12:26 → 12:41 java-engineer (15 min)

## Log

- 2026-12-23 pm: created from T0299 Result.
- 2026-12-23 11:49 java-engineer: started; scope = 3 brief items + 5 relayed notes (unknown-param msg/ExceptionInInitializerError, Å helper order, EXTERNAL unused, parm area 2+len, checkUnknown after T0315).
- 2026-12-23 11:56 java-engineer: estimate: size S/1 h is too small for 8 items (parameters fill needs the interpreter's item set: kinds, tables, other areas); remaining about 4 h.
- 2026-12-23 11:59 java-engineer: Å "order dependence" found: not the helpers. T0313's lone copy had U+00C5 (editor NFC of U+212B ANGSTROM SIGN, which Shift_JIS has as X'81F0'); names_client() keeps U+212B, so "Å is not defined". New test class_names_refused_in_a_thread_of_their_own_clbase06 (fresh thread, \u{212B} escapes); with U+00C5 reproduced the failure on EC2.
- 2026-12-23 12:12 java-engineer: commit 226167654: parameters from IR data items (kinds/tables/BASED/ZERO bytes) → JUSTIFIED, pointer/float, initialized numeric-edited + tables, numbers, subscripts, other-area/later-parameter refusals, names as Java strings (unknown-param msg whole); data.rs makes unused EXTERNAL records (interp does at load); CobolUnit unwraps ExceptionInInitializerError. Also touched (outside narrow claim, needed): procedures.rs, data.rs, apps/cobaltite-cli/tests/unit_test.rs. EC2: cargo check workspace --tests 0 warnings; cobaltite-java all 24 result lines green (before data.rs); messages external 2/2; unit_test external 1/1; new tests fail without the fixes (verified). NIST Java not run (batch). progress 70.
- 2026-12-23 12:14 java-engineer: full cobaltite-java after data.rs: 22 result lines, 483 passed, 0 failed.
- 2026-12-23 12:16 java-engineer: checkUnknown (T0315): merged d5b1e6ccc locally (3 compatibility.md conflicts resolved), then aborted: the fix is not local. SQL not-known marks (Executing.notKnown → Cobol.unknownMark) are range marks checked in Area.text(), which has no name; they do not travel with MOVE (the test's MOVE ORASTXT TO Q / DISPLAY Q fails in Java at the MOVE, in the interpreter at DISPLAY naming Q); named checks (Cobol.known) exist only where tracks_unknown (first program with parameters). Needs a design: notKnown as unknown characters + named checks in programs with EXEC SQL; text_of refuses some places (scaled numbers), so enabling checks there risks refusing SQL programs that translate now. Left Open.
- 2026-12-23 12:19 java-engineer: commit dd05f111e: parm shorter than the parameter: the rest is made not known (reading stops, other words; writing not refused), test description_parm_shorter_than_the_parameter, java.md en/zh/ja. EC2: check workspace 0 warnings; sql 154/154, messages 10/10, descriptions 1/1. progress 90 (7 of 8 items; checkUnknown open).
- 2026-12-23 12:40 java-engineer: review fixes, commit f5ab5e3a6 (replaces dd05f111e's "rest not known"): Cobol.reach before each statement of the first program with parameters (unknown.rs reach_before, statements.rs) checks every parameter place read or written against what it was called with (parm 2+len, each parameter's record, none for a left-out one when not recording), in the interpreter's words (beyond_parameter / missing_parameter); sliding or cut+part places refused. Items built in static itemsN() methods of 100 each (CobolSql.items joins), so main stays < 64 KB. fillParameter sizes by record (described.rs 325-327); a ZERO that does not move panics as an internal error. Pointer test cites HRLHLHPDF40Q, HRLHLHCLANU944. ja java.md: インタプリタ throughout. Tests: description_parm_shorter_than_the_parameter (DISPLAY C, MOVE SPACES TO C, MOVE C TO W, C(1:4) ok, C(1:5) refused, INITIALIZE P, CALL USING P, IF C = SPACES), description_parameters_shorter_than_their_area (REDEFINES X(10) over record X(4); Q left out), description_parameters_of_a_program_with_many_items (5000 items), messages missing parameter without recording. EC2: check workspace --tests 0 warnings; cobaltite-java all ok (sql 156/156); after commit sql description_ 15/15, cli unit_test external 1/1. progress 90.

## Result

Commits 226167654, dd05f111e, f5ab5e3a6 on t0317-java-give (from main 17fa24f09).

Done:
- Brief: JUSTIFIED RIGHT, pointer (bytes only) and floating point (numbers only), `rest = "initialized"` ZERO into numeric-edited and every table occurrence — by giving CobolSql.parameters the interpreter's items (IR `data`: kind JSON, tables, BASED, ZERO bytes computed with cobaltite_runtime::move_to) and porting given::fill_parameter/find/give_in onto CobolDescription.give. Side gains: numbers into number items (was "not supported in Java"), subscripts, `value` uses the record, ordered OF groups, other-area / later-parameter names refused with the interpreter's words, Japanese names match (names were UTF-8 bytes).
- T0312 notes: unknown-parameter message now whole in Java (test asserts it); CobolUnit.run unwraps ExceptionInInitializerError; unused EXTERNAL records made at object creation as the interpreter does at load (data.rs).
- T0313 note: no order dependence — the lone copy used U+00C5 for U+212B; regression test in a fresh thread.
- T0299 note + review: Java bounds parameters as the interpreter does: Cobol.reach refuses any read or write past what the program was called with (parm 2+len; each parameter's record, sized by record as described.rs does, so a longer LINKAGE REDEFINES is refused past it; a left-out parameter when not recording: "is used, but the program was called without it"); same messages as range_at.
- Review: items made in static itemsN() methods (100 each), main stays under 64 KB; ZERO that does not move is an internal error; pointer test cites pages; ja wording unified.
- Tests: sql.rs description_parameters_as_the_interpreter_fills_them, _justified_right, _pointers_and_floating_point, _with_japanese_names, description_parm_shorter_than_the_parameter, description_parameters_shorter_than_their_area, description_parameters_of_a_program_with_many_items; messages missing parameter without recording; messages_in_source_encoding external_record_described_longer_later_and_not_used_hrlhlhpdf409 + full unknown message; names_in_source_encoding class_names_refused_in_a_thread_of_their_own_clbase06; cli unit_test external_record_longer_in_a_called_program_in_java_hrlhlhpdf409.
- Docs en/zh/ja: java.md (parameters items, parm), compatibility.md EXTERNAL row.
- Outside the narrow claim (needed): crates/cobaltite-java/src/procedures.rs, data.rs, statements.rs, unknown.rs, Cobol.java, CobolUnit.java, apps/cobaltite-cli/tests/unit_test.rs.

Tests: EC2 check workspace --tests 0 warnings; cobaltite-java all green (sql 156/156); cli unit_test external 1/1.
Not run: NIST Java (data.rs EXTERNAL and the reach checks touch translations; batch should run it), golden (no grammar change).

Open:
- checkUnknown / oraca_groups_with_orastxtc_not_known_8_22 stays NOT_YET (T0315 now in main 9bf5f0934): needs a design (see 12:16 log) — suggest a separate task.
- Parameter places that slide (OCCURS DEPENDING ON) or are both cut and partial are refused by the translator, not bounded at run time.

## Notes for others
- 2026-12-23 10:41 pm: from T0312 (tasks/T0312-java-external-longer-record.md): after T0299+T0312 merge, make tests/messages_in_source_encoding.rs check the full unknown-parameter message on the Java side too; CobolUnit.java runner should handle ExceptionInInitializerError like the generated main.
- 2026-12-23 11:09 pm: from T0313: cobaltite-java test helpers depend on order (the Å refusal case fails alone in a new thread: "Å is not defined"); find and fix.
- 2026-12-23 11:19 pm: from T0312: Java creates an EXTERNAL record only in programs that use it; check whether the interpreter creates it for unused declarations too (a later longer description would then fail there); make Java match, cross-check test.
- 2026-12-23 11:26 pm: from T0299: Java parm area is the whole parameter, the interpreter gives only 2+length bytes (reading beyond fails there); make Java match.
- 2026-12-23 11:48 pm: dispatched from main 17fa24f09.
- 2026-12-23 11:48 pm: from T0315: Java Cobol.checkUnknown names the marked field (ORASTXTL) instead of the group being read (ORASTXT) and prefixes a file position; make it match the interpreter and take oraca_groups_with_orastxtc_not_known_8_22 off NOT_YET in java tests/sql.rs (after T0315 merges; branch from main then).
- 2026-12-23 12:22 pm: 226167654 dd05f111e verified (trailers, clean, no downstream wording, 14 files); edits outside claims accepted (procedures.rs, data.rs, CobolUnit.java, unit_test.rs). Review dispatched. checkUnknown redesign -> T0326 (planned). NIST Java must run in the batch (data.rs).
- 2026-12-23 12:26 pm: review ac2567689 (25 min): 2 confirmed defects (parm beyond 2+len not refused in Java; main may exceed 64 KB with all IR items) + doubts (REDEFINES size, ZERO null fallback, page cite, ja wording). Sent back to author.
- 2026-12-23 12:42 pm: f5ab5e3a6 verified (trailer, clean, no downstream wording): parm/parameter bounds like the interpreter (Cobol.reach), items in itemsN() chunks with a 5000-item test, doubts a-d done. checkUnknown -> T0326. ready-to-merge, batch 226; NIST Java must run.
- 2026-12-23 13:07 pm: merged in batch 226 (main a9d624e4b, 3011/0).
