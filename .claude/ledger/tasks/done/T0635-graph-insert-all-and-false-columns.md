---
id: T0635
title: "Graph: INSERT ALL / FIRST has no edge to its target tables; SYSTIMESTAMP and PL/SQL variables become columns read"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 25
progress: 100
started: 2026-12-26 05:31
state: merged
commits: 4995404c0
updated: 2026-12-26 09:57
worktree: ../koopa-rs-t0633-graph-sql-edges
branch: t0633-graph-sql-edges
depends: T0631
claims: crates/cobaltite-graph/src/sql.rs, crates/cobaltite-graph dataflow.rs (collect_tables), apps/cobaltite-cli/tests/graph.rs, docs/ai/graph-export/README.md, crates/cobaltite-semantics/src/dataflow.rs, crates/cobaltite-semantics/tests/dataflow.rs, crates/cobaltite-parser/tests/sql_update.rs, reference/README.md, reference/SHA256SUMS
---

## Brief

Older defects found in the review of T0631; the indexer reads these edges.
1. INSERT ALL / FIRST INTO T1 (A) ...: T1 has no table edge and T1.A no column edge (collect_tables in dataflow.rs).
2. SYSTIMESTAMP (and the other functions without parentheses of the SQL Language Reference) and the variables and parameters declared in a PL/SQL block become READS of columns of the only table.
Tests per case next to the column tests; docs en/zh/ja. Can go with T0633.

## Time
- 2026-12-26 05:31 → 2026-12-26 05:50 grammar-engineer (9 min of 19, shared with the other task of the worktree)
- 2026-12-26 05:54 → 2026-12-26 06:04 grammar-engineer (5 min of 10, shared with T0633)
- 2026-12-26 06:05 → 2026-12-26 06:08 grammar-engineer (3 min)
- 2026-12-26 09:32 → 2026-12-26 09:57 grammar-engineer (8 min; 25 shared by T0633, T0635 and T0646, about 3 of them waiting for the Oracle lock)

## Log
- 2026-12-26 05:31 started; evidence: SQL Language Reference 26 ch. 18 (multi_table_insert), ch. 7 (functions without parentheses), ch. 3 (pseudocolumns); PL/SQL Language Reference 26 appendix B "Column Name Precedence", ch. 14.
- 2026-12-26 05:50 code, tests and docs (en/zh/ja) written, uncommitted. NOT compiled and NOT run: the box is stopped. Reviewed by reading only. Progress 80 %.
- 2026-12-26 06:04 review of 05:54 worked in, still uncommitted, NOT compiled and NOT run. (1) RETURNING of INSERT: functions, then variables (`sql-name`), then the table. (2) reserved words of both Oracle and Transact-SQL (NULL, DEFAULT, DISTINCT, ...) are no columns. Looked through the operands of the expression grammar: ESCAPE, interval qualifiers, DATE and TIMESTAMP literals, CURRENT OF, PRIOR, LEVEL have nodes of their own; a word before unread text (LEADING / TRAILING / BOTH, INTERVAL 1 DAY) and the type of CONVERT(DATETIME, A) give `sql-name`, the element name of XMLELEMENT nothing. Cases in names_which_are_no_columns and tables_and_columns_left_out.
- 2026-12-26 06:08 last fix: ASC and DESC are in RESERVED_ELSEWHERE (not reserved in Db2, SC27-8859-02); UID always, and LEVEL where no query around it has CONNECT BY, give `sql-name` (can_be_column); 5 cases in tables_and_columns_left_out, docs line en/zh/ja. Not compiled, not run. One patch with T0633, as sql.rs, graph.rs and the docs cannot be split: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/T0633-and-T0635.patch (applies to 43bb80a51).
- 2026-12-26 09:57 grammar-engineer: EC2 on the committed code: check --workspace --tests 0 warnings (and cli with --features oracle); parser, grammars, graph, semantics, interp, ir, backend, lint, java, lsp 2779/2779 in 148 binaries; cli graph, project, mq_mode, lint, nist (samples) 89/89; rules manual_pages 3/3, unspecified_sql 21/21; golden full 3/3; Oracle task slot is_distinct_from 1/1. target/tmp and /dev/shm/t0633 removed. After the test runs only docs and one comment changed (check and rules run again). Committed as 4995404c0 (one commit for the three tasks). two changes after the reviews, found by the first run: (1) SQL.kg: WITH in parentheses no longer ends the WHERE, HAVING, CONNECT BY or join ON around it (before, K IN (SELECT K FROM U WITH (NOLOCK)) was cut there and left as text); (2) graph sql.rs is_word_of_unread also looks behind an expression which the name ends, so INTERVAL in B + INTERVAL 1 DAY gives no false column.

## Result
- INSERT ALL / FIRST: each INTO writes its table and listed columns; VALUES and WHEN are resolved to the query. Also INSERT of a record and UPDATE SET ROW of PL/SQL write their tables. `collect_tables` is in crates/cobaltite-semantics/src/dataflow.rs, not cobaltite-graph (claims corrected).
- No column edge for Oracle's functions without parentheses, pseudocolumns, the datepart of DATEADD and the like, aliases in ORDER BY, and PL/SQL variables, parameters and records.
- A PL/SQL variable in a condition or in SET gives `sql-name`, as a column of that name would take precedence (appendix B). So do CURRENT_USER, SESSION_USER, CURRENT_TIME and the like (functions in SQL Server or PostgreSQL, possible columns in Oracle).
- Tests: columns_of_multitable_insert, names_which_are_no_columns, tables_and_columns_left_out (cli graph), other_tables_of_a_statement (semantics).
- EC2 commands: those in T0633, one run for both.

## Notes for others
- 2026-12-26 03:47 pm: created from the review of T0631.
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0633-graph-sql-edges, code first without the box (batch 280).
- 2026-12-26 05:50 grammar-engineer: blocked, needs EC2; open points are in T0633.
- 2026-12-26 05:51 pm: written; review dispatched.

## Review

- 2026-12-26 05:54 rules-reviewer: uncommitted change on 43bb80a51 (read only, not built): MUST-FIX (2), both wrong edges.
  1. graph sql.rs, Names::owner: RETURNING of INSERT is taken before the functions and the variables. INSERT INTO T1 (A) VALUES (1) RETURNING SYSTIMESTAMP INTO :X gives READS column:T1.SYSTIMESTAMP; in a block, RETURNING N with N declared gives READS column:T1.N where UPDATE gives sql-name. Fix: this branch only for write; for RETURNING first FUNCTIONS, FUNCTIONS_ELSEWHERE and declared_around, then the table.
  2. NULL and DEFAULT are columnReference (columnReference takes any word, and comparand has no NULL, SQL.kg): UPDATE T1 SET A = NULL gives READS column:T1.NULL, SET A = DEFAULT READS column:T1.DEFAULT; the same for ELSE NULL and NVL(A, NULL). Also LEADING, TRAILING and BOTH as the first word of TRIM. Older, but it is point 2 of the brief and very common. By reading, not run: a test case confirms it. Fix in the graph (reserved words, never a name without quotes) or in SQL.kg.
  Right by reading: INSERT ALL / FIRST with WHEN and ELSE, * in its query, ROWNUM/SYSDATE/NEXTVAL (own nodes), records and SET ROW, scopes of nested blocks and parameters. A variable with the name of a possible column: no edge and sql-name is right, as the column takes precedence (appendix B) and the text has no table definition.
- 2026-12-26 05:54 pm: MUST-FIX sent back; export FORMAT goes to 16 (precedent 43f149e37).
- 2026-12-26 06:03 pm: fixes reported; re-review dispatched.

- 2026-12-26 06:06 rules-reviewer: re-review of the uncommitted fixes (read only, not built): MUST-FIX (1, one line). The 2 points of 05:54 are settled.
  1. graph sql.rs, RESERVED has ASC and DESC, which are not reserved words of Db2 (SC27-8859-02, appendix, "Reserved words", from page 2385: the other 40 or so words are all there). SELECT DESC INTO :X FROM T1 with Db2 loses READS column:T1.DESC, which HEAD has, without a reason. Fix: move both to RESERVED_ELSEWHERE (sql-name), correct its comment, one case in tables_and_columns_left_out.
  LEVEL and UID as columns: a reason is cheap. In walk of analyze_one visit pseudocolumn too: LEVEL without a hierarchy node in any query around it (Oracle needs CONNECT BY for it) and UID always give sql-name. UID of Oracle then has a reason too, which is rare and harmless. Not required, as the limit is documented, but LEVEL is a common column name; recommended with the fix.
- 2026-12-26 06:06 pm: one small fix sent back (ASC/DESC, LEVEL/UID); then ready.
- 2026-12-26 06:07 pm: last fix reported; ready for the EC2 round of batch 280.
- 2026-12-26 09:59 pm: re-review of the late fixes PASS; merged into batch280 (e3b537a86).
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
