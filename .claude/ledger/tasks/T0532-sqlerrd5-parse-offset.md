---
id: T0532
title: "Pro*COBOL: SQLERRD(5) (parse error offset) is never set; programs read a stale value"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 55
progress: 85
state: running
updated: 2026-12-25 17:49
commits: 9fae72380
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
- 2026-12-25 17:37 → 17:49 procobol-engineer (12 min)

## Log

- 2026-12-25 pm: created from T0473 report.
- 2026-12-25 16:54 procobol-engineer: started; reading T0473 Result and the code.
- 2026-12-25 17:12 procobol-engineer: evidence: Pro*COBOL 19 8.3.3.4 p. 8-7/8-8: offset in SQLERRD(5) on a parse error; "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero". Silent: which text the offset counts in (the precompiler rewrites static SQL; ODPI gives bytes of the text sent), and whether statements Oracle may not parse (FETCH, CLOSE, ...: the set of USQ028) set it. Plan: SqlArea.offset + reads_offset (IR), Ending.parse_offset with the text parsed, answers key `parse-offset`, Failed::Database offset from dpiErrorInfo.offset, JDBC OracleDatabaseException.getErrorPosition; USQ076 for the silent cases. Size is more than S: remaining estimate 4 h (database path in Rust and Java, tests). progress 10 (evidence + design).
- 2026-12-25 17:26 procobol-engineer: code done (IR SqlArea.offset/reads_offset; runtime; description Ending.offset/offset_in/from_database, answer key parse-offset, Failed::Database offset from dpiErrorInfo.offset, InText::failed attaches the sent text, tell -> parse_offset with USQ076; Java same: CobolDatabase.position via OracleDatabaseException.getErrorPosition/isSqlRewritten (javap ojdbc11 23.26.4), Failed.in/rewritten, parseOffset/offsetPoint; Unspecified.java regenerated). EC2: rules unspecified_sql 12/12, java unspecified 2/2, interp sql 189/189, java sql 217/217, description lib 55/55, check --workspace --tests clean. Docs en/zh/ja written. Oracle suite running. progress 75 (code+non-DB tests+docs; Oracle run and commit left).

- 2026-12-25 17:33 procobol-engineer: oracle-test.sh: description 68/68, oracle 21/22 (mine: DISPLAY of a variable named OFF refused; renamed WHERE-AT), oracle_sjis 8/8; rerun of parse_error_offset 1/1. manual_pages 3/3; check --workspace --tests and -p cobaltite-cli -p cobaltite-description --features oracle --tests: no warnings.
- 2026-12-25 17:36 procobol-engineer: committed 9fae72380 in t0532-sqlerrd5. progress 100.
- 2026-12-25 17:41 reviewer: review of 9fae72380: MUST-FIX. (1) sql.rs parse_offset and CobolSql.parseOffset leave SQLERRD(5) stale (Ok(None)/null) where USQ076 applies but uses.offset is false, instead of m.not_known; reads_offset (cobaltite-ir/src/sql.rs:2826) sees only SQLERRD names, so MOVE SQLCA TO SAVE-AREA or CALL ... USING SQLCA into a differently named LINKAGE after a FETCH or a rewritten-text parse error reads the old value silently (uses_message already counts SQLCA). (2) The offset-in-another-text refusal is never asserted at a refusing level (oracle test reaches it only at unguaranteed; CONNECT refuses first at default/measured): test it, or record it unreachable at refusing levels; plus the known no-offset gap. Doubts: the -6550 block test does not pin whether run took the exact or the USQ076 path; ODPI offset of non-parse runtime errors (ORA-01722) is taken as SQLERRD(5); COMMIT/FETCH execute before the !parses refusal (decidable up front; in practice CONNECT refuses first). Java not-yet refusal comes after a failed statement (no effect) and is tested by the -6550 case. Counts 313 / USQ 42 to recount at merge.
- 2026-12-25 17:49 procobol-engineer: fix round written, NOT tested, NOT committed (waiting for box; it stopped 17:46). (a) parse_offset/CobolSql.parseOffset now return Set or Unknown: refused, SQLERRD(5) is marked not known (oraca_not_known, the USQ035 pattern) and the program ends where it reads it, also via MOVE SQLCA; compiled programs refuse at the statement if they read it; accepted, warning counted only where read. reads_offset also counts SQLCA group use (IR). Java mirrors (unknownOffset + oracaNotKnown; the Java-only not-yet refusal is now also marked unknown). (b) This makes the refusals reachable at default/measured: oracle test now refuses at the host-variable DELETE (offset in another text) with stdout = first line, Rust and Java. (c) New oracle test parse_error_offset_without_offset_8_3_3_4_usq076: failing host-table INSERT (executeMany) and an interpreter block (RAISE_APPLICATION_ERROR, plsql = interpreter), default + measured refused, unguaranteed SQLCODE and 0 with 1 warning; Java for the table case. First run of it (before the redesign) failed because CONNECT refused first, which motivated (a). (d) -6550 doubt fixed: default level without the bind-variable DELETE runs to the end with the same lines (exact path). (e) interp test: COMMIT then DISPLAY shows output before the refusal at the read; MOVE SQLCA TO SAVE-SQLCA then DISPLAY refused at default/measured, ok at unguaranteed. Docs en/zh/ja updated (input/sql.md row, unspecified-behaviour USQ076 paragraph, compat footnote). Not done: ORA-01722 doubt (ODPI offset of runtime errors) left as noted. To run on next box: check workspace --tests, interp sql, java sql, description lib, then tools/oracle-test.sh in full. progress 85.

## Result

- SQLERRD(5) is set as Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7 says: the database offset (ODPI-C dpiErrorInfo.offset; JDBC OracleDatabaseException.getErrorPosition, by reflection), the answer key `parse-offset`, or 0 after a statement Oracle parses that succeeds. This happens only when the program reads SQLERRD(5): subscript 5 or a non-literal subscript, not write-only.
- USQ076 `unspecified.sql.parse-error-offset`: refuse by default; measured has no source; unguaranteed takes the database offset or 0. It covers three cases:
  - statements Oracle may not parse (FETCH, CLOSE, CONNECT, COMMIT, ...; 10.2, 8-20);
  - an offset counted in a text other than the program's statement;
  - a database error that came with no offset.
- Tests:
  - interp sql `sqlerrd5_parse_error_offset_8_3_3_4_usq076`: run and Java; default, measured and unguaranteed; ORACLE and ANSI; write-only.
  - rules `parse_error_offset_8_3_3_4_usq076`.
  - oracle `parse_error_offset_in_sqlerrd5_8_3_3_4`:
    - static DELETE gives -942 with offset 12;
    - DELETE with a host variable goes through USQ076;
    - EXECUTE IMMEDIATE gives offset 7;
    - SELECT gives 0;
    - default and measured refuse at CONNECT;
    - Java output is equal;
    - a failing block gives -6550 with an offset in run, and Java refuses "not yet".
- Open:
  - No test reaches the "database gave no offset" place (from_database without an offset: host-table executeMany, PL/SQL interpreter errors). Follow-up: an Oracle test with a failing host-table INSERT.
  - Java gap: where Java rewrites the text (wrapped blocks, bytes binds, raw route, DBMS_SQL for LONG), it refuses "not supported in Java yet".
  - The full Oracle suite ran before the variable rename in my test; after the rename only that test was rerun.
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
