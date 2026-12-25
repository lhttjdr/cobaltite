---
id: T0540
title: "OpenESQL: statement prefixes are not parsed"
owner: grammar-engineer
priority: high
size: S
estimate_h: 2
actual_min: 39
progress: 100
state: merged
commits: [90d93331c, 89bb2add6]
updated: 2026-12-25 19:37
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0540-openesql-grammar
branch: t0540-openesql-grammar
depends: T0511
claims: crates/cobaltite-grammars/kg (EXEC SQL OpenESQL), parser tests, to_odbc.rs dispatch
---

## Brief

Split from T0511 (tasks/T0511-openesql-cursors-connections.md, Result/Open). OpenESQL statement prefixes (see the T0511 brief and the HRDBRHESQL pages) are not parsed yet. Grammar work: COBALTITE_GOLDEN=full, -p cobaltite-semantics -p cobaltite-interp; then execute them through ODBC or refuse with a test. Points: ask the PM for a USQ code. Java refuses ODBC kinds before running (NOT_YET, T0514). Tests via tools/odbc-test.sh naming the page IDs; docs en/zh/ja. Start after T0511 is merged.

## Time
- 2026-12-25 19:05 → 19:25 grammar/runtime agent (20 min)
- 2026-12-25 19:24 → 19:31 reviewer (7 min, review of T0546+T0540)
- 2026-12-25 19:35 → 19:37 reviewer (2 min, re-review of 89bb2add6)
- 2026-12-25 19:31 → 19:41 grammar/runtime agent (10 min, review fixes)

## Log

- 2026-12-25 pm: split from T0511.
- 2026-12-25 19:12 agent: syntax from omn1742951800388 (HCOSS: [NOPLAN] [MAINFRAME] [NODIALECT], NOPLAN first) and pul1742952785439 (HCOPG). Grammar: SQL.kg statementPrefix, Cobol.kg execSQLStatement takes ( sql::statementPrefix )* before sqlStatement (outside it, so the text sent and every sqlStatement walker are unchanged). IR: Lowerer::statement_prefixes in host_declarations (all EXEC SQL, both divisions): [MAINFRAME]/[NODIALECT] refused (yke1742951800539, tko1742951800123), [NOPLAN] runs as without (docs decision), refused with TARGETDB=POSTGRESQL (new OpenEsqlOptions.target_postgresql) and without OpenESQL. Strict mode (open_esql.rs) reports each prefix (VC 11 has no DIALECT). Parser tests ok (openesql 2/2, dialects other_precompilers 1/1); full batch running. progress 70.

- 2026-12-25 19:25 agent: EC2: check --workspace --tests 0 warnings; parser 20 binaries ok, grammars ok, rules ok (manual_pages after removing the 5 prefix pages from manual_pages_exempt.tsv), semantics+interp ok, interp sql 202/202, java sql prefix+describe 7/7 (full 230/231 run had only this test, since fixed), odbc-test 13/13 + 26/26 (one failure was a leftover cbl_odbc_my table from a concurrent run; dropped, green), golden full cobol85 510/510 + pp 459/459 0 differ, NIST samples 5/5. Committed 90d93331c. progress 100.

- 2026-12-25 19:31 reviewer: CHANGES (review of 28f81368d + 90d93331c). Must-fix: compatibility README note 19 still lists "DESCRIBE SELECT LIST FOR and BIND VARIABLES FOR, ..., the statement prefixes ... are not yet" (en docs/dialects/compatibility/README.md:443; zh and ja :319, 语句前缀 / 文の接頭辞), contradicting the sentences added in the same note; remove both from the not-yet list in en/zh/ja. Checked OK: prefixes refused in lowering (host_declarations, both divisions), so in Java too (ir::lower); grammar only takes [NOPLAN|MAINFRAME|NODIALECT], [PLAN] tested; PGSQL/PGSQLAWS refused earlier, so target_postgresql=POSTGRESQL matches the docs; the 5 pages leave manual_pages_exempt and are cited in the test. Doubts: (1) TARGETDB=POSTGRESQL plain refusal: the T0538 precedent does not fit (there G 3-11/9-10 settle the error; here the docs say no page says which holds), so under design.md it is a point (refuse by default, unguaranteed accepts): recommend a USQ code as follow-up, not blocking; (2) EXEC SQL [NOPLAN] INCLUDE ... is not expanded (sql_include.rs is_sql_include wants INCLUDE right after SQL) while [NOPLAN] is accepted: untested; in WORKING-STORAGE possibly skipped silently.

- 2026-12-25 19:41 agent: review fixes, commit 89bb2add6. (1) note 19 not-yet list (en/zh/ja) now: stored procedures, host tables, WHERE CURRENT OF, INIT, Java. (2) [NOPLAN] INCLUDE confirmed unexpanded (sql_include.rs takes INCLUDE only right after EXEC SQL), so its member would be left out silently; no page gives a prefix for INCLUDE (omn1742951800388), so Lowerer::statement_prefixes refuses any prefix before INCLUDE (both divisions), tested in statement_prefixes_of_open_esql_omn1742951800388 (WS [NOPLAN] INCLUDE MYREC, procedure [NOPLAN] INCLUDE SQLCA; interp and Java); openesql.md en/zh/ja say so. TARGETDB=POSTGRESQL point left to T0560. EC2: check --workspace --tests 0 warnings, interp sql 202/202, java sql statement_prefixes 1/1, rules manual_pages 3/3, parser openesql 2/2. Grammar unchanged, no golden rerun.

- 2026-12-25 19:37 reviewer: PASS for 89bb2add6. Note 19 not-yet list in en/zh/ja no longer has the DESCRIBE forms or the prefixes. statement_prefixes refuses any prefix before INCLUDE (after the OpenESQL and MAINFRAME/NODIALECT checks, before TARGETDB), at lowering, in both divisions; test cases WORKING-STORAGE [NOPLAN] INCLUDE MYREC and procedure [NOPLAN] INCLUDE SQLCA check the message; Java shares the lowering. openesql.md en/zh/ja equal, CJK spacing fine. TARGETDB=POSTGRESQL point moved to T0560.

## Result
Commit 90d93331c on t0540-openesql-grammar (after T0546 28f81368d). Statement prefixes parsed: SQL.kg statementPrefix ([NOPLAN] | [MAINFRAME] | [NODIALECT], omn1742951800388, pul1742952785439), Cobol.kg execSQLStatement ( sql::statementPrefix )* before sqlStatement (outside it: text sent and sqlStatement walkers unchanged). Golden unchanged (0 differ). Lowering (Lowerer::statement_prefixes, called from host_declarations for every EXEC SQL, both divisions): [NOPLAN] runs as without (docs decision, openesql.md); refusals, each tested in statement_prefixes_of_open_esql_omn1742951800388 (interp + Java): [MAINFRAME]/[NODIALECT] (yke1742951800539, tko1742951800123; procedure and working-storage), [NOPLAN] with TARGETDB=POSTGRESQL (new OpenEsqlOptions.target_postgresql; ogr1742952786371), any prefix without OpenESQL (Db2 and Pro*COBOL). Strict mode (open_esql.rs beyond_the_pages) reports each prefix (VC 11 has no DIALECT, HRDBRHSQLO03): test other_precompilers_in_open_esql. Parser test statement_prefixes_omn1742951800388. Docs en/zh/ja: using/input/openesql.md (tests line, "not parsed yet" removed), compatibility README note 19; todo.md item narrowed. No diagram spec changed, so no overview regeneration. Open: the refusals are plain (not registered points); the TARGETDB=POSTGRESQL one rests on pages that disagree and could be a USQ point, and the accepted [NOPLAN] is a docs decision; no USQ code taken (PM assigns). Review fixes 89bb2add6: note 19 not-yet list corrected (en/zh/ja); a prefix before INCLUDE is refused (it was not expanded), tested in working-storage and procedure; TARGETDB=POSTGRESQL point moved to T0560.

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0540-openesql-grammar. One agent: T0546, T0540. to_odbc.rs shared with t0539 (different functions: describe/dispatch only).
- 2026-12-25 19:25 agent: merge note: 90d93331c adds `target_postgresql` to OpenEsqlOptions (crates/cobaltite-rules/src/options.rs: field, the one-line Default literal, the TargetDb arm); other branches adding fields to that literal conflict on one line: take both fields.
- 2026-12-25 19:24 pm: commits verified; review dispatched. PM: SQLNAME of a parameter stays in USQ074 (same describe topic); TARGETDB=POSTGRESQL contradiction stays a plain refusal at every level (as T0538), with the contradiction recorded in evidence; [NOPLAN] acceptance stands. Web search for parameter SQLNAME added to T0547.
- 2026-12-25 19:31 pm: review: note 19 must-fix + [NOPLAN] INCLUDE doubt sent to author. PM accepts reviewer: TARGETDB=POSTGRESQL contradiction becomes a point (T0560).
- 2026-12-25 19:36 pm: 89bb2add6 verified; re-review sent.
- 2026-12-25 19:37 pm: re-review PASS; ready-to-merge at 89bb2add6.
- 2026-12-25 19:42 pm: in batch 270.
- 2026-12-25 20:00 pm: batch 270 red only through T0552; stays ready-to-merge, rerun pending.
- 2026-12-25 20:20 pm: merged in batch 270 (main 5b64b76ce).
