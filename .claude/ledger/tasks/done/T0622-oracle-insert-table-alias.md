---
id: T0622
title: "Pro*COBOL static SQL: INSERT INTO t alias (cols) VALUES refused as not understood"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 37
commits: 329cd35fb
progress: 100
state: merged
started: 2026-12-26 02:56
worktree: ../koopa-rs-t0622-insert-alias
branch: t0622-insert-alias
depends: T0605
claims: crates/cobaltite-grammars/kg/SQL.kg (insertStatement), src/{pro_cobol*,open_esql.rs} (alias of INSERT), cobaltite-ir/src/sql.rs (one refusal), cobaltite-graph/src/sql.rs, parser/tests/sql_insert.rs (new), interp/tests/sql/cases.rs (one test), cli/tests/oracle.rs (one test), cli/tests/graph.rs (two tests), docs using/input/sql.md, ai/graph-export/README.md (one line)
---

## Brief

Seen in T0605: insertStatement in SQL.kg has no t_alias, so static INSERT INTO t alias (cols) VALUES ... is refused as "not understood". Check the INSERT page of the SQL Language Reference (every version held in reference/) first: insert_into_clause, multi-table INSERT, and the alias with a subquery or RETURNING. If valid, add it with tests naming the page (grammar, run against Oracle, Java), golden full, docs en/zh/ja and the compatibility table if a claim changes.

## Time
- 2026-12-26 02:56 → 2026-12-26 03:28 procobol-engineer (32 min)
- 2026-12-26 03:34 → 2026-12-26 03:35 procobol-engineer (1 min)
- 2026-12-26 03:38 → 2026-12-26 03:41 procobol-engineer (3 min)
- 2026-12-26 03:43 → 2026-12-26 03:44 procobol-engineer (1 min)

## Log

- 2026-12-26 02:18 pm: created from the T0605 report.
- 2026-12-26 03:00 procobol-engineer: evidence: t_alias is in insert_into_clause::= of INSERT in every SQL Reference from 9.0.1 (16-56) to 26 (chapter 18), in table_expression_clause::= of 8.1.5 (7-512, 7-517) to 8.1.7; 8.0 (4-452) has none; no AS; "You cannot specify t_alias during a multitable insert" (16-60 of 9.0.1 to 26). The INSERT of the Pro*COBOL guide (19, E.30) draws no alias; other SQL of the database is taken by the SQL Reference already (LOG ERRORS etc.), so this is too.
- 2026-12-26 03:06 procobol-engineer: grammar, strict mode (before 8.1.5, OpenESQL), SQLCHECK columns, graph columns, refusal without Pro*COBOL, tests and docs written; interp sql 224 of 224 before the last fix of the parser tests (progress: steps of the brief).
- 2026-12-26 03:21 procobol-engineer: parser, grammars, semantics, ir, interp, java, graph, lint: 2293 passed, 0 failed (with manual_pages); the workspace check at 03:07 had no warnings (before the last edits of SQL.kg and of the tests; the later builds of the crates above printed none).
- 2026-12-26 03:25 procobol-engineer: a_name_for_the_table_of_insert_t0622 passes on Oracle Free 23.26.4, run and Java (1 of 1; three earlier runs failed on the test itself: two on lines over 72 columns, one on the code which I had guessed for INSERT ALL: measured ORA-00928, not ORA-00926). cli graph test: 48 passed at 03:09.
- 2026-12-26 03:26 procobol-engineer: a first golden full lost its log to the sync of another command of mine, so its result is unknown; the second was cut off as the box was stopped (user decision). NIST: only the default sample ran, 5 passed, "skipped: COBALTITE_NIST_JAVA is not 1".
- 2026-12-26 03:28 procobol-engineer: blocked: needs EC2. All is written and uncommitted in the worktree.
- 2026-12-26 03:35 procobol-engineer: review fixed, not compiled or run (no EC2): the graph resolves the list of columns and RETURNING of an INSERT by its own table and name first (cobaltite-graph sql.rs, insert_table); with a subquery of one table and no renamed columns as the target the write is recorded beside the read; 9 cases in cli graph columns_by_the_name_of_the_table_of_insert, the one of the review among them. The comment of the Oracle test, the compatibility line and the sql.md rows (without Pro*COBOL) corrected, en/zh/ja. Progress stays 90.
- 2026-12-26 03:40 procobol-engineer: second review fixed, not compiled or run (no EC2), all in cobaltite-graph sql.rs: the name of the table of UPDATE and DELETE is taken from the parent of targetTable (correlationName; in a PL/SQL block it is a bare identifier, plsqlUpdate / plsqlDelete of SQL.kg); names are kept per statement, and a qualifier is looked up in the nearest query, UPDATE or DELETE around the column first, so that a subquery with the same name does not overwrite the outer one (one map per statement was not enough for UPDATE T1 E SET E.A = (SELECT E.B FROM T2 E)); a name of a derived table hides an outer one and gives no edge. Unqualified columns in the list of an INSERT are of its table. Tests in cli graph.rs: 2 more cases for INSERT (11), new columns_by_the_name_of_the_table_of_update_and_delete (7 cases). An unqualified B in INSERT INTO T1 (A) SELECT B FROM T2 has no edge, as before (two tables in the statement).
- 2026-12-26 03:40 procobol-engineer: existing expectations read: graph/sql/expected.jsonl has only statements with one table and no alias; project.rs (INSERT INTO INVOICE (ID) SELECT ID FROM SHOP.CUSTOMER) checks tables and verbs, no columns. None had to change. docs/ai/graph-export/README.md (en/zh/ja): the bullet on unqualified columns now names the list of INSERT.
- 2026-12-26 03:44 procobol-engineer: third review fixed, not compiled or run: the names of tables are taken without white space in insert_table, name_table and names_in_statement (table_text); columns are read by their parts, so white space around the dot and the (+) of an outer join are not in the name either (K (+) was the column name before). Test columns_of_names_with_white_space, 5 cases, two over two lines. T0631 follows in the same files.
- 2026-12-26 04:26 procobol-engineer: EC2: graph, backend, parser, grammars, ir, interp, semantics 1986 passed with manual_pages, 0 failed (106 test results); cli graph 52 and project 5 passed; golden full 0 differ (510 and 459 files of COBOL 85); check of the workspace and with feature oracle: 0 warnings. NIST left to the batch. Committed 329cd35fb (T0622 and T0631 in one commit, the graph changes are in the same functions).

## Result

Committed 329cd35fb, all related tests and golden full green. INSERT INTO t alias is taken for Pro*COBOL, static and in PL/SQL blocks, by run and Java. NIST with Java is left to the batch. The time of the EC2 round is recorded in T0631.

Limits, as before this task: in INSERT ALL / FIRST or after AS a name is refused before the run only if the statement has a host variable; without one the text goes to the database, which gives the error. The same holds for text not understood in any SQL. An alias named PARTITION, SUBPARTITION, INCLUDE, OUTPUT, EXEC or EXECUTE is not taken, as these begin clauses here or in other databases.

## Notes for others
- 2026-12-26 02:55 pm: dispatched from e6e325617 (T0605) in t0622-insert-alias; estimate 0.7 h.
- 2026-12-26 03:28 procobol-engineer: one test each was added in interp/tests/sql/cases.rs (T0577 claims the interp SQL) and a new file in parser/tests (T0621 claims that folder); no existing test there was edited.
- 2026-12-26 03:28 procobol-engineer: not in the grammar and not looked into: INSERT ... SET and BY NAME / BY POSITION (insert_set_clause, by_name_position_clause, SQL Language Reference 26, INSERT).
- 2026-12-26 03:29 pm: review of the uncommitted working tree dispatched, before the EC2 round.

## Review

- 2026-12-26 03:34 rules-reviewer: uncommitted work on e6e325617 MUST-FIX (1).
  1. crates/cobaltite-graph/src/sql.rs:78-83 (aliases_in): the INSERT alias goes into the one flat alias map of the statement and the query's tableReference overwrites it. INSERT INTO T1 E (E.A) SELECT E.B FROM T2 E: E.A resolves to T2 (WRITES column:T2.A, T1.A lost); new wrong edge. Resolve insertColumns (and RETURNING) by the INSERT's own table and alias first; add this statement to columns_by_the_name_of_the_table_of_insert in graph.rs.
  Doubts: doc comment of the new test in cli tests/oracle.rs ("as Cobaltite does not run the static one") is wrong without a host variable; alias of a subquery target is not recorded in the graph (missing write); the compatibility line should also name a_name_for_the_table_of_insert_by_version; sql.md rows should say what happens without Pro*COBOL (refused with a host variable, else sent).
- 2026-12-26 03:34 pm: sent back; INSERT ... SET / BY NAME -> T0627.
- 2026-12-26 03:36 pm: fixes reported; re-review of the uncommitted graph change dispatched.
- 2026-12-26 03:38 rules-reviewer: re-review of the uncommitted fixes (read only, not built): MUST-FIX (1). The earlier MUST-FIX and the four doubts are settled.
  1. cli tests/graph.rs, columns_by_the_name_of_the_table_of_insert, case 5 (block with DELETE FROM T2 E WHERE E.B = 1) expects READS column:T2.B, which the code cannot give: correlationName is a child of deleteStatement / updateStatement (SQL.kg 778-780, 838-840), not of targetTable (4601), so aliases_in (graph sql.rs:110-115) never records the alias of UPDATE and DELETE; E.B resolves to nothing and the test fails. The loss is older than this task. Fix: take the alias of targetTable from its parent, as semantics.rs:129 does, and build the alias map per statement, not per block (else two statements of a block with the same alias overwrite each other).
  No compile error found by reading. INSERT ALL and MERGE: no change from HEAD. Several INSERTs in a block: each resolved by its own table.
  Doubt, older: an unqualified column in the list, INSERT INTO T1 (A) SELECT B FROM T2, still gives no write edge as the statement has two tables; insert_table now knows it is of T1.
- 2026-12-26 03:38 pm: re-review MUST-FIX (alias of UPDATE/DELETE lost in the graph, older defect) sent back; scope + write edge of the unqualified INSERT ... SELECT list.
- 2026-12-26 03:41 pm: fixes reported (scoped lookup of qualifiers); last re-review of graph/src/sql.rs dispatched.
- 2026-12-26 03:44 rules-reviewer: last re-review of graph/src/sql.rs (read only, not built): MUST-FIX (1, small). The finding of 03:38 is settled.
  1. graph sql.rs, insert_table and name_table: the table is all_text_upper, which keeps white space, but the tables of `out` come from sql_tables, which takes it out (dataflow.rs:910, joined). INSERT INTO S . T1 (A) VALUES (1), or the name over two lines, gives "S . T1", which is not found in `out`: WRITES column:S.T1.A is lost; HEAD has it (the only table). Same for SELECT T1.A FROM S .T1 (name_table records the last part T1 with the spaced name; HEAD found S.T1 by its end). Fix: take white space out of the table name in both (and in names_in_statement), and add one case with S . T1.
  Older, the same at HEAD, for a task of its own: MERGE names are in mergeTargetCorr and mergeAlias, not correlationName, so columns by them have no edge; and MERGE INTO T1 Q USING (SELECT Q.B FROM T2 Q) S ON (Q.K = S.K) gives READS T2.K, a wrong edge (names_in_statement takes the inner Q). UPDATE ... FROM of OpenESQL: FROM is skipped text, its tables and their columns have no edge.
  Read and right: correlated subquery, same name inside and outside, UNION, WITH, derived tables, FOR UPDATE OF, WHERE CURRENT OF, blocks, the unqualified INSERT list. No compile error found by reading.
- 2026-12-26 03:42 pm: last fix (white space in table names) sent to the author with T0631; no further review of T0622 if the new case is green.
- 2026-12-26 03:45 pm: written; review of the change since the last review dispatched.
- 2026-12-26 03:47 pm: review PASS incl. the last change; ready for the EC2 round of batch 279.
- 2026-12-26 04:27 pm: 329cd35fb verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
