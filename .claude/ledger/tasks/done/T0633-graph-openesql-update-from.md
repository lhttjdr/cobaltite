---
id: T0633
title: "OpenESQL UPDATE ... FROM: the grammar skips the FROM in SET, so its tables and columns have no edge in the graph"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 23
progress: 100
started: 2026-12-26 05:31
state: merged
commits: 4995404c0
updated: 2026-12-26 09:57
worktree: ../koopa-rs-t0633-graph-sql-edges
branch: t0633-graph-sql-edges
depends: T0631, T0624
claims: crates/cobaltite-grammars/kg/SQL.kg (updateStatement), crates/cobaltite-graph/src/sql.rs, apps/cobaltite-cli/tests/graph.rs, docs/ai/graph-export/README.md, crates/cobaltite-semantics/src/dataflow.rs, crates/cobaltite-semantics/tests/dataflow.rs, crates/cobaltite-parser/tests/sql_update.rs, reference/README.md, reference/SHA256SUMS, crates/cobaltite-graph/src/lib.rs (FORMAT), crates/cobaltite-interp/tests/sql/cases.rs (appended), docs/using/input/openesql.md, docs/ai/graph-export/*.md
---

## Brief

From T0631 (point 3). Parse the FROM (and joins) of UPDATE for the databases of OpenESQL that have it, by what the Micro Focus manual says is passed to the database; check first that Pro*COBOL still refuses or passes it as before. Then the graph: tables and columns read through it, with tests next to columns_of_update_with_other_tables; docs en/zh/ja. Golden full.

## Time
- 2026-12-26 05:31 → 2026-12-26 05:50 grammar-engineer (10 min of 19, shared with the other task of the worktree)
- 2026-12-26 05:54 → 2026-12-26 06:04 grammar-engineer (5 min of 10, shared with T0635)
- 2026-12-26 09:32 → 2026-12-26 09:57 grammar-engineer (8 min; 25 shared by T0633, T0635 and T0646, about 3 of them waiting for the Oracle lock)

## Log
- 2026-12-26 05:31 started; evidence: HRDBRHESQL11 (Visual COBOL 11.0) passes UPDATE to the ODBC driver and sends to its documents; so UPDATE and DELETE of Transact-SQL and PostgreSQL 17, from_using_clause of Oracle 23ai (ch. 19 p. 152, ch. 15 p. 221), DISTINCT predicate of Db2 12 (SC27-8859-02 p. 309). Pages stored in reference/microsoft/sql-server-tsql and reference/postgresql/17, with README rows and SHA256SUMS.
- 2026-12-26 05:50 code, tests and docs (en/zh/ja) written, uncommitted. NOT compiled and NOT run: the box is stopped. Reviewed by reading only. Progress 80 %: what is left is compile, tests, commit.
- 2026-12-26 06:04 review of 05:54 worked in, still uncommitted, NOT compiled and NOT run. (1) text outside sqlStatement, all of it where nothing matches, and a literal of EXECUTE IMMEDIATE / PREPARE which is not understood give `sql-text` (the latter was `sql-dynamic`); table hints are in the grammar: `tableHints` after a table in FROM and after the table of UPDATE and DELETE, `tableHintAlone` for `FROM T (NOLOCK)`. (2) queries as sources are followed (`Source`, `column_of_query`): a listed name is of no table, `*` of its table, else `sql-name`. (3) test host_variables_in_from_of_update_hrdbrhesql11 appended to cases.rs (run and Java), docs line in openesql.md en/zh/ja. FORMAT 16 with docs and old_base_format_is_refused. Licence in the postgresql/17 row; 4 more Transact-SQL pages.
- 2026-12-26 06:08 one patch with T0635 (cannot be split): C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/T0633-and-T0635.patch (applies to 43bb80a51).
- 2026-12-26 09:57 grammar-engineer: EC2 on the committed code: check --workspace --tests 0 warnings (and cli with --features oracle); parser, grammars, graph, semantics, interp, ir, backend, lint, java, lsp 2779/2779 in 148 binaries; cli graph, project, mq_mode, lint, nist (samples) 89/89; rules manual_pages 3/3, unspecified_sql 21/21; golden full 3/3; Oracle task slot is_distinct_from 1/1. target/tmp and /dev/shm/t0633 removed. After the test runs only docs and one comment changed (check and rules run again). Committed as 4995404c0 (one commit for the three tasks). two changes after the reviews, found by the first run: (1) SQL.kg: WITH in parentheses no longer ends the WHERE, HAVING, CONNECT BY or join ON around it (before, K IN (SELECT K FROM U WITH (NOLOCK)) was cut there and left as text); (2) graph sql.rs is_word_of_unread also looks behind an expression which the name ends, so INTERVAL in B + INTERVAL 1 DAY gives no false column.

## Result
- SQL.kg: `fromUsingClause` in UPDATE and DELETE (also in PL/SQL blocks), `distinctPredicate`; text of SET that is not understood ends before FROM/USING.
- Graph: tables of FROM/USING are read, their columns by scope; `UPDATE E ... FROM T1 AS E` writes T1.
- The statement's `unknown` has two new reasons: `sql-text` (something is not read) and `sql-name` (whose column, or which table is changed, the text does not tell).
- Behaviour changed beyond the brief: columns are resolved by the scope around them, so `INSERT INTO T1 (A) SELECT B FROM T2` now reads T2.B (three old expectations in columns_by_the_name_of_the_table_of_insert changed for this).
- Strict Pro*COBOL is token based (forms.rs, DIRECT_JOIN) and was not touched; other_tables_in_strict_mode expects one report at 19 and 21, none at 23, 26 and OpenESQL.
- Tests: crates/cobaltite-parser/tests/sql_update.rs (new), other_tables_of_a_statement (semantics), columns_of_update_with_other_tables and tables_and_columns_left_out, columns_of_queries_as_sources, columns_beside_table_hints (cli graph), table_hints (sql_update.rs), host_variables_in_from_of_update_hrdbrhesql11 (cases.rs).

## EC2 commands
Refreshed 2026-12-26 06:14, now with T0646 (its tests are in sql_update.rs and dialects.rs; commands 2 and 5 cover it, and 7 asks the database). Fast first look before the long ones: `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-parser --test sql_update --test dialects --test sql_insert --test openesql` and `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-cli --test graph`.
Each as `ec2.sh t0633-graph-sql-edges '<cmd>'`, for T0633, T0635 and T0646 together; filter `test result|FAILED|panicked|error:|overflow|signal`.
1. `CARGO_INCREMENTAL=0 cargo check --locked --workspace --tests` (0 warnings)
2. `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-interp -p cobaltite-ir -p cobaltite-backend -p cobaltite-lint -p cobaltite-java -p cobaltite-lsp`
3. `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test project --test mq_mode --test lint`
4. `CARGO_INCREMENTAL=0 COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden`
5. `CARGO_INCREMENTAL=0 cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified_sql` (the second reads cases.rs)
6. NIST (`-p cobaltite-cli --test nist`) with the batch.
7. T0646, task slot: `bash tools/oracle-test.sh is_distinct_from` (wait for /run/oracle-ready first; 1 test in oracle.rs, others filtered out)

## Notes for others
- 2026-12-26 03:45 pm: created from T0631.
- 2026-12-26 03:47 pm: from the review of T0631: until the FROM is read, the export has no mark that something is left out; put a reason in the statement's unknown for whatever stays uncovered.
- 2026-12-26 03:48 pm: IS DISTINCT FROM is not in SQL.kg (skipped text, its column has no edge): add it with the UPDATE ... FROM change.
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0633-graph-sql-edges, code first without the box (batch 280).
- 2026-12-26 05:50 grammar-engineer: blocked, needs EC2 (commands above); then commit, both tasks in one.
- 2026-12-26 05:50 grammar-engineer: open, not in this change: strict Pro*COBOL before 23 reports the FROM of IS DISTINCT FROM in UPDATE/DELETE as a direct join (forms.rs, by tokens) and does not report the predicate in SELECT, though the SQL Language Reference has no IS DISTINCT FROM.
- 2026-12-26 06:04 grammar-engineer: hints after the table of INSERT and MERGE stay unread (`sql-text`; sql_insert.rs pins `INSERT INTO T WITH (TABLOCK)` as text). (LEVEL and UID: settled in T0635, they give `sql-name`.) B in `TRIM(LEADING '0' FROM B)` has no edge (`sql-text`).
- 2026-12-26 05:50 grammar-engineer: INSERTED./DELETED. columns in OUTPUT have no edge (`sql-name`).
- 2026-12-26 05:51 pm: written; review dispatched.

## Review

- 2026-12-26 05:54 rules-reviewer: uncommitted change on 43bb80a51 (read only, not built): MUST-FIX (3).
  1. graph sql.rs, analyze_one: when sqlStatement does not match at all there are no reasons, so the statement is left out silently. UPDATE T1 WITH (ROWLOCK) SET A = 1 (table hint of SQL Server): updateStatement needs SET after the name, execSQLStatement keeps only unknown (Cobol.kg 6161), exec.child_named("sqlStatement") is None: no edge and no unknown. Fix: text left in execSQLStatement outside sqlStatement gives sql-text; the same for the text of EXECUTE IMMEDIATE / PREPARE; one test case each.
  2. graph sql.rs, queries as sources (Scope, owner_by, owner_of_read):
     a. silent loss: SELECT S.A INTO :X FROM (SELECT * FROM T1) S, and WITH Q AS (SELECT * FROM T1) SELECT Q.A FROM Q: A is a column of T1, but owner_by gives NoTable, so no edge and no reason. INSERT ALL already looks for the asterisk. Fix: a name taken from a query whose list has * is of its only table, else Unknown.
     b. false alarm: SELECT Z INTO :X FROM (SELECT A Z FROM T1) is fully read, but only_table is None for a query, so it gets sql-name. If the only source is a query without *, it is NoTable. Test both in tables_and_columns_left_out.
  3. The run changes, without a test: lower.rs refuses a not understood text which has a host variable (is_only_text, ir sql.rs:198). UPDATE T1 SET A = 1 FROM T2 JOIN T3 ON T2.K = :N, and WHERE B IS DISTINCT FROM :N, were refused before the run and now go to the database, in run and Java. That is right for OpenESQL and Oracle 23, but needs a case in interp/tests/sql/cases.rs (host variables in the order of the text) and a line in the docs.
  Right by reading: aliases of UPDATE E ... FROM T1 AS E, self joins, T1.B of a FROM with other tables, FROM in EXTRACT/TRIM/SUBSTRING (nested), WHERE CURRENT OF, FROM taken out of the WHERE/HAVING limits, INSERT INTO T1 (A) SELECT B FROM T2 reads T2.B (the query does not see T1; the 3 changed expectations are right). No compile error found. SHA256SUMS: the 12 changed lines match the files.
  FORMAT: reuse is safe (the key of a unit has the hash of the executable, units.md 29). But every earlier change of what the lines say got a new number (43f149e37, a new unknown reason, was 14; f044d5ab8 was 15), and an indexer which reads only the format sees nothing. Recommended: 16, with the status line in en/zh/ja; decision of the PM.
  Doubts: the README row of postgresql/17 has no licence (PostgreSQL Licence); that of SQL Server has.
- 2026-12-26 05:54 pm: MUST-FIX sent back; export FORMAT goes to 16 (precedent 43f149e37).
- 2026-12-26 06:03 pm: fixes reported; re-review dispatched.

- 2026-12-26 06:06 rules-reviewer: re-review of the uncommitted fixes (read only, not built): PASS. The 3 points of 05:54 are settled; FORMAT 16 in code, docs (en/zh/ja) and old_base_format_is_refused; licence row there.
  Read and right: tableHints only after a table of FROM and of UPDATE/DELETE and only with "WITH (", so no CTE, WITH UR, WITH CHECK OPTION/READ ONLY and no column list of INSERT is taken; tableHintAlone only for its fixed words; no Oracle statement changes. A WITH query which names itself ends (DEPTH 16, and UNION with * stops at once). No compile error found.
  Doubt: a column without a qualifier right before unread text, as C in WHERE B = C OPTION (MAXDOP 1), has lost its edge of HEAD (is_word_of_unread); the statement has sql-text and sql-name, so not silently.
- 2026-12-26 06:06 pm: re-review PASS; ready for the EC2 round of batch 280.

- 2026-12-26 09:58 rules-reviewer: commit 4995404c0, the two fixes of the test run (read only): PASS.
  WITH in parentheses: WITH UR, CS and the like after a condition still end it (not nested there); WITH CHECK OPTION / READ ONLY of a subquery ends the WHERE of that subquery as before; a query with WITH in a subquery no longer cuts the condition around it. Cases for WHERE, ON and WITH UR are in sql_update.rs.
  INTERVAL: a real column INTERVAL keeps its edge unless unread text follows it, and then the statement has sql-text and sql-name, so not silently.
  Not blocking: HAVING and CONNECT BY were changed in the same way but have no case (a subquery with WITH (NOLOCK) in each); add them with the next change of sql_update.rs.
- 2026-12-26 09:59 pm: re-review of the late fixes PASS; merged into batch280 (e3b537a86).
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
