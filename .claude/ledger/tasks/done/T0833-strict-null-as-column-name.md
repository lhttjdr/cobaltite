---
id: T0833
title: Pro*COBOL strict mode - NULL where a column is named (INSERT INTO T (NULL), CREATE TABLE T (NULL NUMBER)) is not reported
state: merged
priority: medium
owner: procobol-engineer
size: XS
estimate_h: 0.2
actual_min: 14
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0818]
claims: [is_null in pro_cobol.rs]
commits: [d3b0a15e2]
---

## Brief

`is_null` (pro_cobol.rs, about line 1021) skips every unqualified columnReference NULL. Skip it only in an expression, not under insertColumns, columnList or a column definition; tests for both statements. Only invalid SQL is affected.

## Time

- 2026-12-27 13:50 → 13:51 procobol-engineer
- 2026-12-27 14:59 → 14:59 procobol-engineer (after the review)
- 2026-12-27 16:11 → 16:23 procobol-engineer (runs on the box)

## Log

- 2026-12-27 16:23 procobol-engineer: committed as d3b0a15e2 on main 2e8aa757f, the reviewed patch unchanged. Runs (~/logs/t0833-*.log): parser, grammars, graph, semantics, lint, interp 2407/0; java sql 352/0; cli graph 66/0; golden full 0 differ; workspace check 0 warnings. Not run: NIST, Oracle, full suite.

- 2026-12-27 14:59 procobol-engineer: blocked, needs EC2. Points of the review written, not compiled: a row for each node of COLUMNS_NAMED, valid ALTER TABLE ... MODIFY (A NULL), and the list of JOIN ... USING is a columnList in SQL.kg, so NULL there is reported too. Worktree on main 2e8aa757f, uncommitted; C:/Users/lhttjdr/.cobaltite/patches/T0833.patch is against it. To run, as SQL.kg changed: -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-interp, cobaltite-java --test sql, cobaltite-cli --test graph, golden full, workspace check. Decisive: sqlcheck_semantics_of_pro_cobol.

- 2026-12-27 13:51 procobol-engineer: blocked, needs EC2. Written, not compiled, uncommitted in the worktree on 7bd8efb6d: C:/Users/lhttjdr/.cobaltite/patches/T0833.patch. To run: -p cobaltite-parser --test dialects (sqlcheck_semantics_of_pro_cobol), -p cobaltite-grammars, workspace check.

- 2026-12-27 13:50 pm: created from the review of 7bd8efb6d.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

- NULL is reported again wherever a columnReference names a column: the lists of INSERT, WITH, CREATE VIEW, keys and GRANT, the columns of CREATE and ALTER TABLE, SET, FOR UPDATE OF, triggers, LOB, UNPIVOT (COLUMNS_NAMED in pro_cobol.rs). As a value it is not.
- JOIN ... USING (NULL) too: its list is a columnList node.

### Review of T0833.patch (2026-12-27 14:58): RETURNED, for tests only

By reading only, on 7bd8efb6d; nothing was built or run. No wrong result found.

1. **11 of the 14 nodes of COLUMNS_NAMED have no test.** They are matched as strings, so a misspelt or renamed node would silently bring the gap back. Tested: insertColumns, tableElement, assignmentTargets. Missing, one row each in the same loop of `sqlcheck_semantics_of_pro_cobol`: columnList (PRIMARY KEY (NULL)), commonTableExpression, viewDefinition, updatability (FOR UPDATE OF NULL), columnModification, alterAction (DROP COLUMN, RENAME COLUMN), triggerEvent (UPDATE OF NULL), lobStorage, analyzeFor, privilege, unpivotInValue. Add a valid ALTER beside them: `ALTER TABLE T MODIFY (A NULL)` is not reported.
2. Small: `JOIN ... USING (NULL)` stays unreported. Say it in docs/using/input/sql.md, where the reserved words of PL/SQL are described (en, zh, ja), or give the USING list a node of its own. No other doc change is needed: the guide already states the rule which the patch now keeps.

In order:
- All 14 names exist in SQL.kg, and a columnReference directly under them only names a column. A value (VALUES, the right side of SET, DEFAULT, conditions) is under an expression, and the constraint NULL is a word of the grammar, so valid code is not reported.
- NULL is in the list of reserved words of every release (reserved.rs, 7.3 to 11.2 and later), so the report holds for each version. With SQLCHECK=NONE it stays off, and a name in double quotes is not reported.
- CREATE INDEX (NULL) is not reported, as an index key can be an expression.
- The tests only parse: no database, time or files, so the load of the machine and a second run do not matter.

### Review of T0833.patch, second round (2026-12-27 15:02): PASS, on condition of the runs

By reading only, on 2e8aa757f; nothing was built or run. Both points of 14:58 are closed: each of the 14 nodes has a row, with the valid ALTER and a valid USING list beside them, and USING (NULL) is reported, so no doc needs an exception.

**The USING list as `columnList` changes nothing for its readers:**
- `columnList` itself is read by COLUMNS_NAMED alone; no other code names it.
- Graph (`walk`, `scopes`), SEMANTICS (`below`) and `has_unread` go down through any node or up through the parents, so they find the same columns in the same query.
- What reads the direct children of `tableReferenceList` looks for `tableReference`, `joinToOne`, `applyOperator` or the word JOIN only (dataflow.rs `table_references` and `is_applied`, pro_cobol.rs `is_sql99_join` and `is_applied`, ir sql.rs:465). None took a column or a parenthesis from there.
- Lint reads columns from `selectList` only.
- What is not a plain list still goes to `unknown`, as before.

The runs which the log of 14:59 names, golden full among them, are the right ones for a change of SQL.kg.

## Notes for others
