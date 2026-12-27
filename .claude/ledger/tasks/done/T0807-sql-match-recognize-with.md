---
id: T0807
title: Pro*COBOL - MATCH_RECOGNIZE and a query in parentheses that starts with WITH, with host variables, refuse the program (also EXTERNAL, ANALYTIC VIEW, JOIN TO ONE, GRAPH_TABLE)
state: merged
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.0
actual_min: 15
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0805]
claims: [SQL.kg FROM clause and subquery]
commits: [43e69bb4b]
---

## Brief

Valid Oracle SQL that blocks a program. First the WITH query in parentheses (the most common), then row_pattern_clause (12.1), then the rest as far as it is cheap. By version, from the SQL Language Reference; specs, tests, run and Java; the "not yet" list of `docs/using/input/sql.md` in three languages gets shorter. What is left stays refused with its reason.

## Time

- 2026-12-27 08:23 → 08:36 procobol-engineer, code first; without 08:27 to 08:29, which are of T0805.
- 2026-12-27 08:40 → 08:44 procobol-engineer, the points of the review

## Log

- 2026-12-27 08:23 pm: created from the report of T0805.

- 2026-12-27 08:36 procobol-engineer: written, not compiled, no test run: patches/T0807.patch, on top of patches/T0805.patch (both on dcab5fcc4; applied together they give the worktree). Needs EC2.

- 2026-12-27 08:44 procobol-engineer: both points of the review done, patches/T0807.patch refreshed (on T0805.patch). Not compiled, no test run.

- 2026-12-27 10:25 procobol-engineer: on the box (~/logs/t0805-*.log), the three together: workspace check 0 warnings; parser, grammars, graph, semantics, lint, description 876/0; golden full 0 differ; cli graph and manual_pages 68/0. Red: tables_of_from_with_host_variables (run and Java, the only one): GRAPH_TABLE with a host variable in its WHERE is not refused. Next: read the parentheses of GRAPH_TABLE as one balanced unknown text (SQL.kg), rerun, then the Oracle test. Corrected on the box and in the patches: SQL.kg did not load (toOneTable), COLUMNS of GRAPH_TABLE was taken as an alias.

- 2026-12-27 10:50 procobol-engineer: committed as 43e69bb4b on 9d75ff0c2; checked by itself in the same way. Oracle takes :K in MEASURES (the guide says so) and, in Java, {2,3} alone in the escape. Test corrected: the answer of a query which begins with WITH. Tip of the three (d98490e96): workspace check 0 warnings; parser, grammars, graph, semantics, lint, description, interp 2443/0; java sql 344/0; cli graph and manual_pages 68/0; golden full 0 differ; Oracle (AL32UTF8) tables_of_from_with_host_variables_with_the_database green in run and Java, 15 queries. The last change after these runs is one sentence of the guide (en, zh, ja). Whole Oracle suite, NIST, full suite: not run. Time on the box 09:31 to 10:50 is shared with T0782/T0775, mostly waiting, so not added to actual_min.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Not compiled, no test run.

- WITH in parentheses: `subquery` takes `withSelectStatement`; also INSERT INTO T WITH ... SELECT (refused before with a host variable) and INSERT ALL; a query of WITH can be VALUES (23) and have SEARCH and CYCLE.
- MATCH_RECOGNIZE: `rowPatternClause`, all clauses; no host variable in PATTERN. FINAL and RUNNING only before FIRST, LAST and aggregates, so both stay names.
- Names of WITH hold in their own query only (`dataflow::query_of_with`), in the lists of tables and in the graph; `own_select` instead of "the first query below", which would have taken that of the WITH. The variables of a pattern are rows of its table; what the result of MATCH_RECOGNIZE gives is `sql-name`.
- A DML table whose query has WITH in FROM or MATCH_RECOGNIZE: the database decides (tests in subquery_as_the_table).
- Java: the JDBC driver takes ? as a parameter and { as an escape, so such a PATTERN goes in its own escape (`CobolDatabase.forDriver`; JDBC Developer's Guide 23, A.4.4); the offset of a parse error is then unknown in Java.
- JOIN TO ONE is in T0805. Still refused with a host variable, in the guide with the reason and tested: GRAPH_TABLE, ANALYTIC VIEW, EXTERNAL, FUNCTION or PROCEDURE in WITH.
- On EC2: the list of T0805, and -p cobaltite-java --test sql the_pattern_of_match_recognize_in_java; Oracle: tables_of_from_with_host_variables_with_the_database (4 new queries, one with ?? and {2,3} in Java).
- Least certain until run: the signs of a pattern as tokens (^ $ ?? {- -}), the speed of nested WITH, the escape at the real driver.

### Review

2026-12-27 08:39 cobaltite-reviewer, the patch of 08:36 on T0805.patch, by reading; nothing compiled or run. **RETURNED** for points 1 and 2.

1. Wrong report in strict mode with SQLCHECK=SEMANTICS (`pro_cobol/semantics.rs`, `objections`). MATCH_RECOGNIZE now lets the alias be read as that of the table, and the check of qualified names does not look at OTHER_SOURCES. With DECLARE EMP TABLE (EMPNO, ENAME, DEPTNO), `SELECT M.N INTO :X FROM EMP MATCH_RECOGNIZE (ORDER BY EMPNO MEASURES COUNT(*) AS N PATTERN (B) DEFINE B AS B.EMPNO > 1) M` gets "M.N: N is no column of the DECLARE TABLE of EMP". Before the patch the alias was not read, so nothing was reported. The source must have no known columns where its tableReference has `rowPatternClause`; the same for `pivotOrUnpivot` (wrong before this patch too), `hierarchiesClause` and `correlationColumns`. Needs a test for the qualified name.
2. The guide (en, zh, ja) says that a host variable can be in MEASURES. The manual does not: a pattern measure expression "can contain only the following elements": literals, columns, CLASSIFIER, MATCH_NUMBER, navigation and aggregate functions (SQL Language Reference 26, page 107 of chapter 19; 12.1, 19-45). DEFINE takes a condition "as described in Conditions" (page 112), which has no such list. Sending it to the database is right; the guide must say that the list of the manual has no host variable and that the database decides. If the Oracle test (`FINAL LAST(X.A) + :K`) passes, it can say that Oracle Database Free takes it.

In order, by reading: names of WITH (nested, hiding a table, recursion, INSERT ... WITH, cursors, with tests); PATTERN with numbers only (page 62); `forDriver` leaves a text without such a pattern as it is, and skips quotes and comments; the offset is dropped in `in`; 12.1 and 23; `WITH (hints)` after INSERT INTO; zh and ja agree with en.

Not blocking:
- The Developer's Guide, A.4.4, tells of `?` only, not of `{`; the Oracle case with `{2,3}` has to show it. The page is not in `reference/`, and its present address is release 26, not 23.
- The guide says that queries of WITH can be VALUES, SEARCH and CYCLE next to WITH in parentheses; page 64 has VALUES and recursion unsupported in a nested WITH.
- `WITH T1 AS (SELECT * FROM T1)`, without a list of columns: T1 is taken as the query itself, so the table is in no list. It was so before the patch.

### After the review

- Point 1: a table with rowPatternClause, pivotOrUnpivot, hierarchiesClause or correlationColumns has no known columns (`OWN_COLUMNS` in pro_cobol/semantics.rs); the table must still be declared. Tests with qualified names for each in `sqlcheck_semantics_of_pro_cobol`; the guide's "Not checked" has it.
- Point 2: the guide (en, zh, ja) says that a host variable in MEASURES goes to the database, which decides (page 107; 12.1, 19-45). The Oracle test has three queries of their own now: `??` alone, `{2,3}` alone (the escape for a brace), and :K in MEASURES. If the last fails, its answer goes into the test and the guide.
- The guide has the limits of a nested WITH (page 64).
- A.4.4 of the JDBC guide 26 is in reference/oracle/jdbc-26-developers-guide/ (main checkout), with README and checksum lines in the patch; synced to S3. The address with 23 leads to the same page.
- On EC2 also: -p cobaltite-parser --test dialects sqlcheck_semantics_of_pro_cobol.

### Review, second round

2026-12-27 08:46 cobaltite-reviewer, the two points and the plain table beside, the patch of 08:44, by reading; nothing compiled or run. **PASS**, on condition of the runs on EC2 (those in Result and After the review, golden full, the Oracle test in `run` and Java).

1. Closed: `OWN_COLUMNS` drops the columns of the one tableReference which has the clause. Another table beside it keeps its own: E.JOB of a plain EMP E beside EMP MATCH_RECOGNIZE is still reported, and an undeclared table too; both have a test, and so has each of the five clauses. Unqualified columns of such a statement are not checked; the guide has it.
2. Closed: the guide (en, zh, ja) has DEFINE by page 112, MEASURES as decided by the database (page 107), and the limits of a nested WITH. The numbers expected in the three new Oracle queries (4, 6, 9) are right by hand. Whether the driver takes `{` in the escape, and the database :K in MEASURES, only the run shows.

The checksum of the JDBC page agrees with the file in `reference/`.

### Review of the commit

2026-12-27 10:50 cobaltite-reviewer, 43e69bb4b, by reading; the runs are those of the engineer's log (T0810). **PASS**.

- The answers for WITH in the table of DELETE agree with `target_subquery` and `not_updatable`: "is not a SELECT" for the subquery itself, "has a query with WITH" for one in its FROM.
- "Oracle Database Free takes one" (MEASURES) is in en, zh and ja alike and rests on the query with :K in MEASURES of the Oracle test, green in run and Java by the log.

## Notes for others

- pro_cobol/semantics.rs looks up a qualifier in all tables of the statement, not by scope: with (SELECT ...) E in FROM and EMP E in a subquery, E.N is checked against EMP. Seen by reading, not changed.

- Dynamic SQL: `binds` (cobaltite-description, sql.rs) and `CobolSql.bindsOf` count a ? of a PATTERN in a prepared text as a bind variable, so such a text gets a wrong count. Not changed here.
- lint.sql.host-length (`find_node` in cobaltite-lint, rules/sql.rs) takes for a cursor FOR WITH ... the first query below it, that of the WITH, not the one which gives the rows. Seen by reading, not changed.
