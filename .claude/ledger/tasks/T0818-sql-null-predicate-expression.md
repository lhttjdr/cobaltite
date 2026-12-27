---
id: T0818
title: Pro*COBOL - an expression with a host variable before IS [NOT] NULL (:SP || 'X' IS NOT NULL) is refused as not understood
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 47
progress: 85
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0805]
claims: [nullPredicate in SQL.kg]
commits: [53c050ca5]
---

## Brief

`nullPredicate` in SQL.kg takes only a `comparand`; the SQL Language Reference (null_condition) takes an expr. Correct it, look at the other conditions (LIKE, BETWEEN, IN, IS OF, IS JSON) for the same gap; specs, tests, run and Java.

## Time

- 2026-12-27 10:59 → 11:38 procobol-engineer (much of it waiting for the box and the Oracle lock)
- 2026-12-27 11:46 → 11:54 procobol-engineer (after the review)
- 2026-12-27 13:04 → (open) procobol-engineer (second review)

## Log

- 2026-12-27 11:58 procobol-engineer: blocked, needs EC2. fixes of the review written, not compiled. C:/Users/lhttjdr/.cobaltite/patches/T0818.patch. Uncommitted in the worktree on 53c050ca5; the patches stack in the order T0812, T0818, T0826, T0820 (each is the difference to the one before; checked with git apply). Decisive tests: conditions_of_expressions_are_understood, collations_and_names_with_a_schema_are_understood, like_after_text_which_is_not_read (sql_syntax), conditions_of_expressions_with_host_variables (cases.rs, run and Java), columns_of_names_with_a_schema and tables_and_columns_left_out (cli graph), host_length_and_the_table_of_a_column (lint). To measure at Oracle AL32UTF8: conditions_of_expressions_with_host_variables_with_the_database (4 queries added: COLLATE before LIKE, IN and BETWEEN; SYS.DUAL.DUMMY). Tests to run (one run for all four, scratchpad run5.sh and ora5.sh have the commands): cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-description -p cobaltite-interp; -p cobaltite-java --test sql; -p cobaltite-cli --test graph --test lint; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full --release -p cobaltite-cli --test golden.

- 2026-12-27 11:38 procobol-engineer: committed as 53c050ca5 on 9ea9b2154. On the box (~/logs/t0818-*.log): workspace check 0 warnings; parser, grammars, graph, semantics, lint, description, interp 2446/0; java sql 345/0; cli graph and manual_pages 68/0; golden full 0 differ. After these runs only two comments of SQL.kg, the Oracle test and one clause of the guide changed; then sql_syntax 3/0, manual_pages 3/0 and the check again. Oracle (AL32UTF8): conditions_of_expressions_with_host_variables_with_the_database (19 queries) and tables_of_from_... green, run and Java. Not run: whole Oracle suite, JA16SJIS, NIST, full suite.

- 2026-12-27 10:03 pm: created from the report of T0767/T0795.

## Result

- After the review: COLLATE is a postfix operator of expressions (node collation) and columnReference has schemaQualifier and catalogQualifier, so both work before every condition with host variables and outside conditions. Before LIKE, text which is not read is taken again after an expression (AT TIME ZONE, ->> of PostgreSQL), and the column before it is kept.
- alias.column.attribute and schema.table.column look the same: SQLCHECK, data flow and lint.sql.host-length decide by the tables of the statement.

- SQL.kg: the operands of all conditions are expressions (list in the commit and in the guide). Also refused before and corrected: a group in parentheses followed by arithmetic, NOT x BETWEEN, REGEXP_LIKE with a host variable (the LIKE in its name was read as the operator), lists in lists.
- Tests: conditions_of_expressions_are_understood (sql_syntax.rs), conditions_of_expressions_with_host_variables (cases.rs, run and Java), and the Oracle test.
- Guide en, zh, ja: "Conditions with host variables" in input/sql.md.
- No specs under tests/diagrams changed, so no overview to regenerate.

## Notes for others

- Oracle Database Free 23.26.4: x IN (VALUES ...) with one expression on the left is ORA-63813, with a list on the left it works; the diagram (page 39 of chapter 6) has both. A name after the ")" is a syntax error (ORA-03049). The statement goes to the database, which decides.
- By reading, not done: CAST(x AS user_type) leaves "AS user_type" unread (no refusal, no host variable in it); strict mode has no version for LIKEC, LIKE2, LIKE4, MEMBER, SUBMULTISET and IN (VALUES ...) in SQL.

### Review

- 2026-12-27 11:41 reviewer, 53c050ca5, by reading only; nothing compiled or run: **RETURNED**, for one regression in LIKE. The rest is right.
- To fix, SQL.kg, `likePredicate`: before, the left side was `comparand [unknown]`, now an expression with nothing after it. With COLLATE before LIKE the rule fails, no other one fits, and `likeOfUnread` takes the whole left side as unread text:
  - :X COLLATE BINARY_CI LIKE A ran and is now "not understood", as the host variable is in the unread text;
  - A COLLATE BINARY_CI LIKE :X still runs, but A is no columnReference any more, so data flow (graph/src/sql.rs, which names COLLATE for this) and SQLCHECK lose the column. COLLATE is usual in OpenESQL for SQL Server too.
  - Let the left side have `[unknown: ...]` up to the operator after the expression, as `comparison` has it, and test both.
- In order: NOT before BETWEEN, also where the BETWEEN is of a later condition; a group before an operator; lists in lists; IN with a query, VALUES or a host variable; REGEXP_LIKE and names with LIKE. Host variables in conditions stay uses, as every one is a hostParameterSpecification as before. No code looks for the changed nodes by name.
- Not of this commit: COLLATE, or a name of three parts (SCOTT.EMP.ENAME), before IN, BETWEEN or IS NULL is not understood if a host variable is in the condition.

- 2026-12-27 13:02 reviewer, the uncommitted patch on 53c050ca5, by reading only; nothing compiled or run: **RETURNED**, for one false report which the names of three parts bring. The point of the first review is closed: COLLATE is an operator of every expression, and text which is not read can stand before LIKE again, with the column kept.
- To fix, semantics.rs, `objections`: for two names before the column the reading schema.table.column comes first, and `Source::is_named` takes any schema for a table which has none in FROM. SELECT E.DEPT.CITY FROM EMP E, DEPT, with DEPT an object column of EMP, is so reported as "E.DEPT.CITY: CITY is no column of ... DEPT". If the first name is an alias or table of the same query, take alias.column.attribute, or report nothing; test it. lint (`check_select`, with a test) and the graph (`Names::parts`) have this case right.
- In order: names of four parts, functions of a package, S.T.ROWID, COLLATE as an alias or column.
