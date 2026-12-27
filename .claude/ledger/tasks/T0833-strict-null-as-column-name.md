---
id: T0833
title: Pro*COBOL strict mode - NULL where a column is named (INSERT INTO T (NULL), CREATE TABLE T (NULL NUMBER)) is not reported
state: review
priority: medium
owner: procobol-engineer
size: XS
estimate_h: 0.2
actual_min: 2
progress: 85
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0818]
claims: [is_null in pro_cobol.rs]
commits: []
---

## Brief

`is_null` (pro_cobol.rs, about line 1021) skips every unqualified columnReference NULL. Skip it only in an expression, not under insertColumns, columnList or a column definition; tests for both statements. Only invalid SQL is affected.

## Time

- 2026-12-27 13:50 → 13:51 procobol-engineer
- 2026-12-27 14:59 → 14:59 procobol-engineer (after the review)

## Log

- 2026-12-27 14:59 procobol-engineer: blocked, needs EC2. Points of the review written, not compiled: a row for each node of COLUMNS_NAMED, valid ALTER TABLE ... MODIFY (A NULL), and the list of JOIN ... USING is a columnList in SQL.kg, so NULL there is reported too. Worktree on main 2e8aa757f, uncommitted; C:/Users/lhttjdr/.cobaltite/patches/T0833.patch is against it. To run, as SQL.kg changed: -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-interp, cobaltite-java --test sql, cobaltite-cli --test graph, golden full, workspace check. Decisive: sqlcheck_semantics_of_pro_cobol.

- 2026-12-27 13:51 procobol-engineer: blocked, needs EC2. Written, not compiled, uncommitted in the worktree on 7bd8efb6d: C:/Users/lhttjdr/.cobaltite/patches/T0833.patch. To run: -p cobaltite-parser --test dialects (sqlcheck_semantics_of_pro_cobol), -p cobaltite-grammars, workspace check.

- 2026-12-27 13:50 pm: created from the review of 7bd8efb6d.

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

## Notes for others
