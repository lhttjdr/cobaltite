---
id: T0805
title: Pro*COBOL - LATERAL, CROSS/OUTER APPLY and NATURAL JOIN after an alias with a host variable are valid Oracle SQL, but the program is refused as not understood
state: merged
priority: high
owner: procobol-engineer
size: M
estimate_h: 1.0
actual_min: 14
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0785]
claims: [SQL.kg FROM clause]
commits: [9d75ff0c2]
---

## Brief

`SQL.kg` has no LATERAL, APPLY, nor NATURAL JOIN after an alias; with a host variable in that text `lower.rs` (`is_only_text`) refuses the whole program. Draw the join_clause of the SQL Language Reference (12.1 on for LATERAL/APPLY, by version), specs and tests, run and Java. Look through the rest of table_reference/join_clause for further gaps of the same kind (PIVOT, partition outer join, FLASHBACK, TABLE(), ONLY, XMLTABLE) and take what is small.

## Time

- 2026-12-27 08:11 → 08:23 (12 min) procobol-engineer, code first.
- 2026-12-27 08:27 → 08:29 (2 min) procobol-engineer, the points of the review.

## Log

- 2026-12-27 08:11 pm: created from the report of T0767; based on the joined tree dcab5fcc4 (not in main yet).

- 2026-12-27 08:23 procobol-engineer: written, not compiled, no test run: patches/T0805.patch on dcab5fcc4. Blocked: needs EC2.

- 2026-12-27 10:25 procobol-engineer: on the box (~/logs/t0805-*.log), the three together: workspace check 0 warnings; parser, grammars, graph, semantics, lint, description 876/0; golden full 0 differ; cli graph and manual_pages 68/0. Red: tables_of_from_with_host_variables (run and Java, the only one): GRAPH_TABLE with a host variable in its WHERE is not refused. Next: read the parentheses of GRAPH_TABLE as one balanced unknown text (SQL.kg), rerun, then the Oracle test. Corrected on the box and in the patches: SQL.kg did not load (toOneTable), COLUMNS of GRAPH_TABLE was taken as an alias.

- 2026-12-27 10:50 procobol-engineer: committed as 9d75ff0c2; checked by itself: check 0 warnings, parser, graph, semantics, lint, interp sql green. Changed since the review: a syntax error in toOneTable of SQL.kg; GRAPH_TABLE (...) is read as `graphTable`, its parentheses one unknown text, so that COLUMNS is no alias and a host variable in it, also in its WHERE, refuses the program. Tip of the three (d98490e96): workspace check 0 warnings; parser, grammars, graph, semantics, lint, description, interp 2443/0; java sql 344/0; cli graph and manual_pages 68/0; golden full 0 differ; Oracle (AL32UTF8) tables_of_from_with_host_variables_with_the_database green in run and Java, 15 queries. The last change after these runs is one sentence of the guide (en, zh, ja). Whole Oracle suite, NIST, full suite: not run. Time on the box 09:31 to 10:50 is shared with T0782/T0775, mostly waiting, so not added to actual_min.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Not compiled, no test run.

- Taken in SQL.kg: LATERAL, CROSS/OUTER APPLY, NATURAL JOIN after an alias and after ON; TABLE (...) (+), THE (query), table functions without TABLE; ONLY, CONTAINERS, SHARDS, HIERARCHIES; PARTITION FOR, SUBPARTITION (also in UPDATE, DELETE, INSERT), partition before SAMPLE; PERIOD FOR; names, COUNT(*), lists, query and ANY in PIVOT, literals in UNPIVOT; (VALUES ...) V (A, B); XMLTABLE.
- Strict mode, new forms by version: PARTITION FOR 11.1, PERIOD FOR 12.1, table function without TABLE 18, VALUES 23. LATERAL and APPLY (12.1) were there.
- Changed besides refusals: FROM T NATURAL JOIN U had NATURAL as the alias of T, and TABLE (...), LATERAL (...) a table of that name in the lists of tables; the graph now resolves T.K in a lateral query, and a CROSS APPLY F(...) is no unread text (one expectation in graph.rs changed). The subquery of a DML table whose FROM is TABLE (SELECT ...) alone stays "the database decides".
- Not taken, in the guide as not yet: MATCH_RECOGNIZE, GRAPH_TABLE, EXTERNAL, ANALYTIC VIEW, JOIN TO ONE, and ( WITH ... SELECT ) in parentheses (needs the graph, which takes the first query below it).
- On EC2: check; -p cobaltite-parser --test sql_syntax --test sql_update --test sql_insert --test dialects --test issues; -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint; -p cobaltite-interp --test sql; -p cobaltite-java --test sql; -p cobaltite-cli --test graph; -p cobaltite-rules --test manual_pages; golden full (grammar change); Oracle: tables_of_from_with_host_variables_with_the_database.
- Least certain until run: that rules defined in `where` see each other as used here, backtracking of the parenthesised lists in PIVOT and UNPIVOT, speed of FROM with the new alternatives (golden, speed.rs).

### Review

2026-12-27 08:27 cobaltite-reviewer, by reading only; nothing compiled or run. **RETURNED**, for points 1 to 3; the rules themselves are right.

Confirmed by reading:
1. **JOIN TO ONE is taken for a table TO with the alias ONE.** `correlationColumns` is new after an alias, so `FROM T JOIN TO ONE (U)` and `(U, V)` parse whole: table TO, alias ONE, columns U and V. ON is optional there ("ON clauses are optional", SQL Language Reference 26, page 88 of chapter 19). Before, `(U, V)` was unread text: the graph said `sql-text`, and a host variable in it was refused. Now the list of tables has TO instead of U and V, without a sign that something is missing, and the guide's "refused" is wrong for this form. Keep `TO ONE (` from being a tableReference after JOIN, with a case in names_of_tables_in_from and in graph.rs. With aliases, as in the manual's example (`oe.Orders o, ...`), it stays unread.
2. **A table with a hint which `tableHintAlone` does not list is now a function, and leaves the lists of tables.** `functionArgument` takes any text, so `FROM T (HOLDLOCK)`, `T (NOLOCK, HOLDLOCK)`, `T (FASTFIRSTROW)` are `tableFunction`: T is no longer reported. Before, T was a table and the hint `sql-text`. The Transact-SQL pages have these hints with WITH only, so whether old programs with OpenESQL have the form is not shown by a manual here; the loss of T is. Do not take a function where all arguments are names of hints (HOLDLOCK, FASTFIRSTROW and the listed ones, INDEX(...)), or keep the table. The same for `T A (HOLDLOCK)`, now `correlationColumns`.
3. **Claims of the guide without a test** (en, zh, ja): that GRAPH_TABLE, EXTERNAL, ANALYTIC VIEW, JOIN TO ONE and a parenthesised WITH are refused with a host variable (only MATCH_RECOGNIZE is tested; 1 shows why it matters, and GRAPH_TABLE and EXTERNAL now begin as a `tableFunction`, so their refusal hangs on an `unknown` in it); SHARDS with a host variable; SUBPARTITION FOR; APPLY as a name; PARTITION FOR in UPDATE, DELETE and INSERT.

Looked for and in order:
- Names which are not reserved: PARTITION, SUBPARTITION, PERIOD, HIERARCHIES, THE, TABLE, ONLY, CONTAINERS, SHARDS, LATERAL, XMLTABLE each need what follows them, else they stay a name or an alias; NATURAL and OUTER only before JOIN and APPLY. `(VALUES V JOIN ...)` with a table called VALUES no longer parses, but VALUES is reserved in Oracle.
- Versions: the quoted sentence on TABLE is in the PL/SQL Language Reference 18 and not in 12.1 or 12.2; PERIOD FOR in 12.1; a function after APPLY is reported as APPLY only.
- Other databases: Db2 and PostgreSQL `TABLE (SELECT ...) AS X`, `(VALUES ...) AS X (A)` and `X (A, B)` are read better than before. PostgreSQL `LATERAL f(...)` is misread, as it was.
- The lists of tables: TABLE, LATERAL and the name of a function are no tables; the tables inside them, in ONLY and in CONTAINERS are. A lateral query and one after APPLY see the tables beside them, a derived table still not.
- PIVOT and UNPIVOT: each alternative fails before anything after it is taken; the subquery has its lookahead. en, zh and ja equal.

For EC2, not for reading: the rules in `where` as used, the speed, golden full.

### After the review (2026-12-27 08:29)

procobol-engineer; not compiled, no test run. patches/T0805.patch refreshed.

1. JOIN TO ONE is drawn (`joinToOne`, SQL Language Reference 26, page 47 of chapter 19): the tables in it are tableReferences, ON can be left out, a comma or a join between them; after JOIN, TO ONE ( is never a table. `table_references` gives its tables. Strict mode: new form JOIN TO ONE, 26. Tests: sql_syntax (2 specs, 4 names), dialects (1 row), graph (2), cases (1).
2. A list of hints alone (also HOLDLOCK, FASTFIRSTROW, READCOMMITTEDLOCK, FORCESCAN, INDEX, FORCESEEK) is neither a function nor names of columns; the table stays, the text not listed in tableHintAlone is sql-text as before. A mixed list, F(NOLOCK, B), is a function. Tests: names_of_tables_in_from (5), columns_beside_table_hints (2), tables_and_columns_left_out (1).
3. Tests at the place: refused with a host variable MATCH_RECOGNIZE, GRAPH_TABLE, EXTERNAL, EXTERNAL MODIFY, ANALYTIC VIEW; SHARDS, SUBPARTITION FOR, APPLY as a name; PARTITION FOR in UPDATE, DELETE, INSERT (specs and executed). The guide no longer tells of the parenthesised WITH here; T0807 has it.

`flashbackQuery` is now a rule of its own at the top level, as JOIN TO ONE uses it.

### Review, second round

2026-12-27 08:35 cobaltite-reviewer, the three points only, the patch of 08:29, by reading; nothing compiled or run. **PASS**, on condition of the runs on EC2 (check, sql_syntax, dialects, graph, interp and Java SQL, manual_pages, golden full, the Oracle test).

1. Closed: after JOIN, `TO ONE (` is never a table; the tables inside reach `table_references` and the graph (T1, T2, T3 in the test). `JOIN TO ONE ON ...` keeps TO as a table. The rule agrees with the text of page 88 and its examples; the drawing on page 47 was not looked at in this review.
2. Closed: `T (HOLDLOCK)`, `T (NOLOCK, HOLDLOCK)` and `T A (HOLDLOCK)` keep T as a table, with `sql-text` for the hint not listed.
3. Closed: each claim of the guide has a test at its place, the five refusals with a host variable too; en, zh and ja agree.

Not blocking: a function whose arguments are all columns named as hints, `F(SNAPSHOT)`, is read as a table F with a hint. No test has it.

### Review of the commit

2026-12-27 10:50 cobaltite-reviewer, 9d75ff0c2 as it is in the tip d98490e96, by reading; the runs are those of the engineer's log (T0810). The patches of 08:29 were overwritten, so the named places were read in the commit, not in a diff against them. **PASS**.

- `graphTable`: one unknown text up to the closing parenthesis; nested parentheses are balanced, a quoted text is one token. Without "(" GRAPH_TABLE stays a name. The alias is what follows the parentheses (V, not COLUMNS). Tests for these, except for a parenthesis in quoted text; the refusal with a host variable is in cases.rs.
- `toOneTable`: the parentheses around `correlationName: identifier` do not change what is read.

## Notes for others
