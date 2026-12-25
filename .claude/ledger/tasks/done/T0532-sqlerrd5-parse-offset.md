---
id: T0532
title: "Pro*COBOL: SQLERRD(5) (parse error offset) is never set; programs read a stale value"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 106
progress: 100
state: merged
updated: 2026-12-25 19:02
commits: 9fae72380 8df1b0dc7 0d8ca0313 f804d2956
worktree: ../koopa-rs-t0532-sqlerrd5
branch: t0532-sqlerrd5
depends: T0473
claims: crates/cobaltite-description sql (SQLCA tell), Java CobolSql tell, tests, docs/using/input/sql.md
---

## Brief

From T0473 (tasks/T0473-sqlerrd1.md, Result item C): SQLERRD(5) should hold the offset of a parse error, as the Pro*COBOL Programmer's Guide says (find the page; the T0473 record names the SQLCA pages). Cobaltite never sets it, so a program reads a stale value: a wrong result. Set it from the database's parse error offset (ODPI-C/JDBC) and in the answers path, Rust and Java equal with cross-check tests. Where a page is silent (e.g. which statements reset it to 0), register a point (ask the PM for a USQ code), literal decide, tests at default and non-default level. Tests name the page IDs; docs en/zh/ja. Start after T0473 is merged (same tell code).

## Time
- 2026-12-25 16:54 → 17:37 procobol-engineer (43 min)
- 2026-12-25 17:35 → 17:41 reviewer (6 min)
- 2026-12-25 18:48 → 18:50 reviewer (re-review, 12 min)
- 2026-12-25 18:56 → 18:56 reviewer (re-review 2, 3 min)
- 2026-12-25 17:37 → 17:49 procobol-engineer (12 min)
- 2026-12-25 18:06 → 18:48 procobol-engineer (42 min)
- 2026-12-25 18:50 → 18:56 procobol-engineer (6 min)
- 2026-12-25 18:59 → 19:02 procobol-engineer (3 min)

## Log

- 2026-12-25 pm: created from T0473 report.
- 2026-12-25 16:54 procobol-engineer: started; reading T0473 Result and the code.
- 2026-12-25 17:12 procobol-engineer: evidence: Pro*COBOL 19 8.3.3.4 p. 8-7/8-8: offset in SQLERRD(5) on a parse error; "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero". Silent: which text the offset counts in (the precompiler rewrites static SQL; ODPI gives bytes of the text sent), and whether statements Oracle may not parse (FETCH, CLOSE, ...: the set of USQ028) set it. Plan: SqlArea.offset + reads_offset (IR), Ending.parse_offset with the text parsed, answers key `parse-offset`, Failed::Database offset from dpiErrorInfo.offset, JDBC OracleDatabaseException.getErrorPosition; USQ076 for the silent cases. Size is more than S: remaining estimate 4 h (database path in Rust and Java, tests). progress 10 (evidence + design).
- 2026-12-25 17:26 procobol-engineer: code done (IR SqlArea.offset/reads_offset; runtime; description Ending.offset/offset_in/from_database, answer key parse-offset, Failed::Database offset from dpiErrorInfo.offset, InText::failed attaches the sent text, tell -> parse_offset with USQ076; Java same: CobolDatabase.position via OracleDatabaseException.getErrorPosition/isSqlRewritten (javap ojdbc11 23.26.4), Failed.in/rewritten, parseOffset/offsetPoint; Unspecified.java regenerated). EC2: rules unspecified_sql 12/12, java unspecified 2/2, interp sql 189/189, java sql 217/217, description lib 55/55, check --workspace --tests clean. Docs en/zh/ja written. Oracle suite running. progress 75 (code+non-DB tests+docs; Oracle run and commit left).

- 2026-12-25 17:33 procobol-engineer: oracle-test.sh: description 68/68, oracle 21/22 (mine: DISPLAY of a variable named OFF refused; renamed WHERE-AT), oracle_sjis 8/8; rerun of parse_error_offset 1/1. manual_pages 3/3; check --workspace --tests and -p cobaltite-cli -p cobaltite-description --features oracle --tests: no warnings.
- 2026-12-25 17:36 procobol-engineer: committed 9fae72380 in t0532-sqlerrd5. progress 100.
- 2026-12-25 17:41 reviewer: review of 9fae72380: MUST-FIX. (1) sql.rs parse_offset and CobolSql.parseOffset leave SQLERRD(5) stale (Ok(None)/null) where USQ076 applies but uses.offset is false, instead of m.not_known; reads_offset (cobaltite-ir/src/sql.rs:2826) sees only SQLERRD names, so MOVE SQLCA TO SAVE-AREA or CALL ... USING SQLCA into a differently named LINKAGE after a FETCH or a rewritten-text parse error reads the old value silently (uses_message already counts SQLCA). (2) The offset-in-another-text refusal is never asserted at a refusing level (oracle test reaches it only at unguaranteed; CONNECT refuses first at default/measured): test it, or record it unreachable at refusing levels; plus the known no-offset gap. Doubts: the -6550 block test does not pin whether run took the exact or the USQ076 path; ODPI offset of non-parse runtime errors (ORA-01722) is taken as SQLERRD(5); COMMIT/FETCH execute before the !parses refusal (decidable up front; in practice CONNECT refuses first). Java not-yet refusal comes after a failed statement (no effect) and is tested by the -6550 case. Counts 313 / USQ 42 to recount at merge.
- 2026-12-25 17:49 procobol-engineer: fix round written, NOT tested, NOT committed (waiting for box; it stopped 17:46). (a) parse_offset/CobolSql.parseOffset now return Set or Unknown: refused, SQLERRD(5) is marked not known (oraca_not_known, the USQ035 pattern) and the program ends where it reads it, also via MOVE SQLCA; compiled programs refuse at the statement if they read it; accepted, warning counted only where read. reads_offset also counts SQLCA group use (IR). Java mirrors (unknownOffset + oracaNotKnown; the Java-only not-yet refusal is now also marked unknown). (b) This makes the refusals reachable at default/measured: oracle test now refuses at the host-variable DELETE (offset in another text) with stdout = first line, Rust and Java. (c) New oracle test parse_error_offset_without_offset_8_3_3_4_usq076: failing host-table INSERT (executeMany) and an interpreter block (RAISE_APPLICATION_ERROR, plsql = interpreter), default + measured refused, unguaranteed SQLCODE and 0 with 1 warning; Java for the table case. First run of it (before the redesign) failed because CONNECT refused first, which motivated (a). (d) -6550 doubt fixed: default level without the bind-variable DELETE runs to the end with the same lines (exact path). (e) interp test: COMMIT then DISPLAY shows output before the refusal at the read; MOVE SQLCA TO SAVE-SQLCA then DISPLAY refused at default/measured, ok at unguaranteed. Docs en/zh/ja updated (input/sql.md row, unspecified-behaviour USQ076 paragraph, compat footnote). Not done: ORA-01722 doubt (ODPI offset of runtime errors) left as noted. To run on next box: check workspace --tests, interp sql, java sql, description lib, then tools/oracle-test.sh in full. progress 85.
- 2026-12-25 18:48 procobol-engineer: box back. Java sql failed on MOVE SQLCA (Java ends at the MOVE of unknown storage, the interpreter at the use of the copy): moved to its own test sqlerrd5_through_the_sqlca_8_3_3_4_usq076, NOT_YET in Java with reason. First full oracle-test.sh: 3 failures: (1) cstop_abnormal_end_rolls_back: marking SQLERRD(5) unknown in every program made OPEN after COMMIT refuse ("storage not known"): marking now only where the program looks at SQLERRD(5) or the SQLCA (uses.offset), Rust and Java; (2) no-offset test expected 1 warning, the nested program shares the use, 3 (CONNECT, statement, COMMIT); (3) block -6550: run takes the USQ076 path (sent BEGIN ... END; differs from EXECUTE ... END), not the exact one: test now asserts the refusal at the default level. Rerun: check --workspace --tests clean, interp sql 190/190, java sql 218/218, manual_pages 3/3; full oracle-test.sh: description 68/68, 13/13, oracle 23/23, oracle_sjis 8/8. Committed 8df1b0dc7. progress 100.
- 2026-12-25 18:56 procobol-engineer: re-review must-fix: compile test parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076 (cli compile.rs): compiled program reading SQLERRD(5) after COMMIT stops at the statement (exit 3, stdout STARTED, "not supported in a compiled program which looks at them" + USQ076 text) at default and measured, runs at unguaranteed (0); a program with only EXEC SQL INCLUDE SQLCA runs at default (INCLUDE alone is no look). Docs en/zh/ja: known limit line (OPEN after a refused statement, as USQ035, fix T0556). cli compile usq076 1/1 + oraca_text 1/1, manual_pages 3/3, check cli --tests clean. Committed 0d8ca0313.
- 2026-12-25 19:02 procobol-engineer: the docs line was not in 0d8ca0313 (the shell replacement had silently not applied). Added with the editor in en/zh/ja unspecified-behaviour.md (USQ076: OPEN after a refused statement ends with "storage not known", fix T0556; INCLUDE SQLCA alone is no look). Committed f804d2956; git show --stat: the 3 files, +1 each.

- 2026-12-25 18:50 reviewer: re-review of 8df1b0dc7: MUST-FIX (one item). Earlier items 1 and 2 are fixed: Unknown is marked, the reads include SQLCA, both refusals reached at default and measured, the no-offset refusal is tested. Remaining: the compiled-program refusal (oraca_not_known with reads true, Memory::marks_unknown false, sql.rs tell) is a new refusal that no test reaches; add an apps/cobaltite-cli/tests/compile.rs case (a program reading SQLERRD(5) after CONNECT: refused at default and measured with the USQ076 text; runs at unguaranteed), as oraca_text_not_known_stops_a_compiled_program_8_22 does for the ORACA. Side effect 1 (file OPEN ends with storage not known): an over-refusal caused by unknown::places giving None for OPEN, shared with USQ035, so it is not a regression of this commit (9fae72380 refused at CONNECT); follow-up, plus one doc line in en/zh/ja saying so. Side effect 2 (Java ends at MOVE SQLCA, run at the use): acceptable, as Java refuses earlier with no other value, and NOT_YET with a reason is allowed; the Java message at the MOVE is not asserted (follow-up). Doubt: check that EXEC SQL INCLUDE SQLCA alone does not count as uses(SQLCA), or else every Pro*COBOL program with files would hit side effect 1.
- 2026-12-25 18:56 reviewer: re-review of 0d8ca0313: the compile test is good (it reaches the compiled refusal at default and measured with exit 3 and the USQ076 text after STARTED, runs at unguaranteed, and shows that INCLUDE SQLCA alone runs; its #[test] sits right). MUST-FIX: the commit touches only apps/cobaltite-cli/tests/compile.rs; the promised one-line note on the file OPEN storage-not-known limit (T0556) is in none of docs/, docs/zh/, docs/ja/ (git grep T0556 docs: nothing; worktree clean). Add it in en/zh/ja.
## Result

- SQLERRD(5) is set as Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7 says: the database offset (ODPI-C dpiErrorInfo.offset; JDBC OracleDatabaseException.getErrorPosition, by reflection), the answer key `parse-offset`, or 0 after a statement Oracle parses that succeeds.
- USQ076 `unspecified.sql.parse-error-offset`: refuse by default; measured has no source; unguaranteed takes the database offset or 0. It covers three cases:
  - statements Oracle may not parse (FETCH, CLOSE, CONNECT, COMMIT, ...; 10.2, 8-20);
  - an offset counted in a text other than the program's statement;
  - a database error that came with no offset.
- When USQ076 refuses (8df1b0dc7): SQLERRD(5) is marked not known, and the program ends where it reads the value. This happens only in a program that looks at SQLERRD(5) (subscript 5 or a non-literal subscript, not write-only) or at the SQLCA as a whole. A program that looks at neither keeps the old value, which it cannot see.
- Known effect: in a program that looks at SQLERRD(5), after an unknown point a statement that can use any storage (such as OPEN of a file) ends with "storage not known". The USQ035 marking behaves the same way. Fix: T0556. EXEC SQL INCLUDE SQLCA alone is no look (compile test).
- Tests:
  - interp sql `sqlerrd5_parse_error_offset_8_3_3_4_usq076`: run and Java; default, measured and unguaranteed; ORACLE and ANSI; write-only.
  - interp sql `sqlerrd5_through_the_sqlca_8_3_3_4_usq076`: MOVE SQLCA, then use of the copy; default, measured, unguaranteed. Listed as NOT_YET in Java: Java ends at the MOVE, the interpreter at the use of the copy.
  - rules `parse_error_offset_8_3_3_4_usq076`.
  - cli compile `parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076`: compiled refusal at default and measured, unguaranteed runs; INCLUDE SQLCA alone runs.
  - oracle `parse_error_offset_without_offset_8_3_3_4_usq076`: a failing host-table INSERT (executeMany; run and Java) and a block run by the PL/SQL interpreter (RAISE_APPLICATION_ERROR; run only); default and measured refused; unguaranteed gives SQLCODE and 0.
  - oracle `parse_error_offset_in_sqlerrd5_8_3_3_4`:
    - static DELETE gives -942 with offset 12;
    - DELETE with a host variable goes through USQ076;
    - EXECUTE IMMEDIATE gives offset 7;
    - SELECT gives 0;
    - default and measured run the static DELETE (-942, offset 12), then end where the program reads SQLERRD(5) after the DELETE with a host variable (offset in another text);
    - Java output is equal;
    - a failing block: run takes the USQ076 path, since the text sent (BEGIN ... END;) is not the statement as the program has it (EXECUTE ... END). Unguaranteed gives -6550 with offset 11; default ends at the read. Java refuses "not yet".
- Open:
  - Java gap: where Java rewrites the text (wrapped blocks, bytes binds, raw route, DBMS_SQL for LONG), it refuses "not supported in Java yet".
  - Not fixed: the ODPI offset of a runtime error that is not a parse error (ORA-01722) is stored as given.
  - MOVE SQLCA is not yet equal in Java (see above).
- Final tests (18:47): check --workspace --tests clean; interp sql 190/190; java sql 218/218; manual_pages 3/3; full oracle-test.sh: description 68/68, 13/13, oracle 23/23, oracle_sjis 8/8.
- Docs (en/zh/ja):
  - unspecified-behaviour.md (313 points, USQ 42);
  - using/input/sql.md;
  - evidence/sql.md;
  - the compatibility README footnote;
  - unspecified-inventory.tsv.

## Notes for others
- 2026-12-25 16:53 pm: dispatched after batch 265 (main 6c6a8c9d7).
- 2026-12-25 17:34 pm: 9fae72380 verified. Sent back: add the Oracle test reaching the no-offset refusal (failing host-table INSERT); rerun oracle suite. Review in parallel.
- 2026-12-25 17:39 pm: review 2 must-fix (stale SQLERRD(5) when SQLCA read as a group; another-text refusal untested at refusing level). Sent back with the no-offset test.
- 2026-12-25 17:47 pm: fix round written, untested; needs ~15 min box (check, interp/java sql, description lib, full oracle-test.sh).
- 2026-12-25 18:48 pm: 8df1b0dc7 verified; re-review sent (ask about the file OPEN storage-not-known side effect).
- 2026-12-25 18:51 pm: re-review must-fix (compiled-program refusal untested). Sent back with the INCLUDE SQLCA check and a doc line. Follow-up T0556.
- 2026-12-25 18:56 pm: 0d8ca0313 verified; re-review sent.
- 2026-12-25 18:57 pm: re-review: test PASS, but the reported T0556 doc line was never committed (verified by git grep); sent back.
- 2026-12-25 18:58 pm: f804d2956 verified (line in en/zh/ja); reviewer condition met; ready-to-merge.
- 2026-12-25 19:17 pm: in batch 269.
- 2026-12-25 19:41 pm: merged in batch 269 (main 88b4df16d).
