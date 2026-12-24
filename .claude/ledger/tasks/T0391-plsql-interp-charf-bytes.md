---
id: T0391
title: "PL/SQL interpreter: model CHARF host binds in blocks as CHAR(item bytes), like T0387"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 36
progress: 85
state: running
worktree: ../koopa-rs-t0391-plsql-interp-charf-bytes
branch: t0391-plsql-interp-charf-bytes
depends: T0387
commits: [85cf668a6]
claims: crates/cobaltite-plsql/src/run.rs and its tests; added 05:10 (no running task holds them): crates/cobaltite-description/src/sql/interpreted.rs (TableKind mapping, charsets_differ, refusal), to_database.rs (given_values pub(crate)), apps/cobaltite-cli/tests/oracle.rs (interpreter runs of the USQ051 test), crates/cobaltite-interp/tests/sql/cases.rs and crates/cobaltite-java/tests/sql.rs (NOT_YET) for the interpreter tests, docs (interpreters, unspecified-behaviour, evidence/plsql, compatibility; en/zh/ja)
updated: 2026-12-25 06:33
---

## Brief

T0387 binds CHARF host tables and scalars in PL/SQL blocks as CHAR(n), n = item bytes (Pro*COBOL 19c 4.1.2.2, 6.6), with USQ048 for an over-long value. The interpreter still models a CHARF table as CHAR(2000) (cobaltite-plsql run.rs:10864, as noted in T0387). Make it follow T0387's binding and USQ048, and add tests that compare it with the database runs of T0387.

## Time

- 2026-12-25 05:05 → 05:27 procobol-engineer (22 min, code, tests and docs written; untested)
- 2026-12-25 06:19 → 06:33 procobol-engineer (box tests, fix, commit)
- 2026-12-25 06:40 → (open) procobol-engineer (review fixes)
- 2026-12-25 06:34 → 06:37 reviewer (3 min, review of 85cf668a6)

## Log

- 2026-12-24 pm: created from T0387's notes.
- 2026-12-25 05:10 procobol-engineer: started 05:05; read run.rs (table_element CHAR(2000), scalar CHARF as VARCHAR2(32764)), interpreted.rs (TableKind::Charf(n) mapped to Char; charsets_differ not overridden, so false), to_database USQ051 places, T0384-afc.out / T0387-afcm.out. state running.
- 2026-12-25 05:25 procobol-engineer: code written, uncommitted, not compiled (worktree t0391-plsql-interp-charf-bytes). run.rs: `TableKind::Charf(u32)` -> element CHAR(n) (Char stays CHAR(2000) for VAR STRING etc.); scalar `BindKind::Char(n)` -> CHAR(n), value as it came (was VARCHAR2(32764)). interpreted.rs: maps description `TableKind::Charf(n)`; `charsets_differ` override = NLS_LANG or the `connect` database not AL32UTF8 (the interpreter counts CHAR bytes in UTF-8), so USQ051 refuses before at default as for Oracle; new refusal `charf_given_unsized` (execute_answered for blocks/CALL, execute_block_answered) at `measured` for a block that may give a CHARF a value there (`given_values` of to_database.rs made pub(super)). Tests: cobaltite-plsql sessions.rs `a_charf_bind_is_a_char_of_its_bytes_guid_c6e97cc3`, `a_charf_host_table_is_a_table_of_char_of_its_bytes_guid_f737a34f`; cobaltite-interp cases.rs new `charf_host_variables_by_the_interpreter_guid_c6e97cc3` (lengths, blank-padded compare, table padding, handler, USQ051 default/measured, JA16SJIS default/measured for scalar, table, CALL; read-only runs), Java NOT_YET entry; adapted `blocks_of_pl_sql_by_the_interpreter` (TOO_LONG now with PICX=VARCHAR2; CHARF over-long is USQ051), `texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` and `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104` (PICX=VARCHAR2, as a CHARF given value at JA16SJIS is USQ051 now); comment of host_tables test. Oracle: tests/oracle.rs `Usq051::run_with(.., interpreter)` and `the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3` (database vs interpreter equal output; over-long both USQ051 both levels; JA16SJIS default both before, measured database cut vs interpreter refusal). Its case D (element over-long inside a VALUE_ERROR handler) is the measurement of whether Oracle raises "host bind array too small" at the assignment or at copy-back; the interpreter raises at the assignment (CHAR(n) semantics). Docs en/zh/ja: interpreters.md, unspecified-behaviour.md (USQ051 interpreter bullet, Not yet now Java only), evidence/plsql.md, compatibility README PICX bullet.
- 2026-12-25 05:27 procobol-engineer: waiting for box. Remaining (est. 1.0 h incl. fixes): `cargo check --locked --workspace --tests`; `-p cobaltite-plsql --test sessions`; `-p cobaltite-interp --test sql` (charf_, blocks_of_pl_sql, texts_for_the_interpreter, dynamic_text_with_its_codes_by_the_interpreter, host_tables_in_blocks); `-p cobaltite-java --test sql` (NOT_YET list check); `-p cobaltite-description --lib`; `-p cobaltite-rules --test manual_pages`; then tools/oracle-test.sh (cli oracle incl. .interpreter programs, the new test, oracle_sjis interpreter tests). Then commit.
- 2026-12-25 06:28 procobol-engineer: box (PM 06:19). Fixed `unsized` (reserved word) in cases.rs. check --workspace --tests: 0 warnings, 0 errors. plsql all green (sessions incl. 2 new), description --lib 40/40, interp --test sql 155/155, java --test sql 182/182, rules manual_pages 3/3. tools/oracle-test.sh (with JA16SJIS) running.
- 2026-12-25 06:33 procobol-engineer: tools/oracle-test.sh (JA16SJIS too): description-oracle 50/50, mq 13/13, cli oracle 15/16, oracle_sjis 6/6. The failure was the new test: PIC 9 L1 without VALUE held X'00' ("no valid number"); VALUE 0 added, rerun the_interpreter_binds_... 1/1. Case D: Oracle catches the over-long element's VALUE_ERROR in the block's handler (SQLCODE 0, L1 9, element unchanged), so it is raised at the assignment, as the interpreter does. Committed 85cf668a6. target/tmp removed, ec2.md line removed.

- 2026-12-25 06:37 reviewer: verdict on 85cf668a6: CHANGES REQUESTED (2 must-fix). (1) interpreted.rs:689-699 `unsized_charf`/`charsets_differ`: with NLS_LANG = database = JA16SJIS (the downstream setup) Oracle's charsets_differ is false (no cut, ORA-06502), but the interpreter's is true, so every block/CALL giving a PIC X a value is refused at default by USQ051 with the false text "with NLS_LANG in another character set than the database" (to_database.rs usq051_before). That case is an interpreter gap (CHAR bytes counted in UTF-8, not in the client set), not the cut of USQ051: refuse it with the interpreter's own message at every level (or count CHAR bytes in the client set), and test it (oracle_sjis, JA16SJIS database); the `a database in X` branch has no test at all. (2) docs/zh/using/input/interpreters.md:147 and docs/ja/using/input/interpreters.md:148 link `../../unspecified-behaviour.md#points-of-exec-sql`; the zh/ja anchors are `#exec-sql-的点` / `#exec-sql-の点` (the break T0432 just fixed; split.mjs --check flags it). Checked OK: CHAR(n) binding of scalars and table elements in run.rs; refusal before anything runs; default and measured both reached by tests (scalar, table, CALL); the 3 changed interp tests are real consequences (CHARF given a value with NLS_LANG JA16SJIS without connect = USQ051 before; over-long CHARF = ORA-06502/USQ051), the CHARF cases moved to the new test; case D measured and matched; registry `refuse, measured` matches the status line; en/zh/ja changed; Java NOT_YET with reason; no vendor-compiler comparison.

## Result

Committed 85cf668a6 (branch t0391-plsql-interp-charf-bytes). The interpreter binds a CHARF variable or table element in a block as CHAR(item bytes), as the database path does; over-long = ORA-06502 at the assignment (case D measured: a handler catches it for an element too), USQ051 when it ends the block; with NLS_LANG or the database not AL32UTF8, USQ051 before at default and an interpreter refusal at measured. Tests: check 0 warnings; plsql, description lib 40/40, interp sql 155/155, java sql 182/182, manual_pages 3/3; Oracle 50/50, 13/13, cli 16/16 (the new test after the VALUE fix), sjis 6/6. Docs en/zh/ja. Open: the element error text differs ("character string buffer too small" vs the database "host bind array too small"), documented.

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:26 pm: waiting for box (~1 h incl. Oracle). Review must check: interpreter CHARF given a value under JA16SJIS now USQ051 (3 existing tests changed) - matches the database path (T0387)?
- 2026-12-25 06:33 pm: 85cf668a6 checked; review dispatched. Oracle full run 15/16 (the new test, fixed and rerun alone 1/1); batch merge test reruns all Oracle.
- 2026-12-25 06:37 pm: review 2 must-fix sent back (same-charset JA16SJIS falsely USQ051: count bytes in the client set preferred; zh/ja anchors).
