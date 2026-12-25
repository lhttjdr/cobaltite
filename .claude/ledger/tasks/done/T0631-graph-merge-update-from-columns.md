---
id: T0631
title: "Graph: columns of MERGE (aliases) and of OpenESQL UPDATE ... FROM are wrong or missing"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 9
commits: 329cd35fb
progress: 100
started: 2026-12-26 03:42
state: merged
worktree: ../koopa-rs-t0622-insert-alias
branch: t0622-insert-alias
depends: T0622
claims: crates/cobaltite-graph/src/sql.rs, apps/cobaltite-cli/tests/graph.rs, docs/ai/graph-export/README.md (shared with T0622, same agent, one after the other)
---

## Brief

Older defects found in the review of T0622; the indexer reads these edges. High: a wrong edge in Pro*COBOL (AI loop).

1. MERGE: the aliases are in mergeTargetCorr / mergeAlias, which the graph does not read: columns qualified by them get no edge.
2. MERGE, wrong edge: MERGE INTO T1 Q USING (SELECT Q.B FROM T2 Q) S ON (Q.K = S.K) ... gives READS column:T2.K; it must be T1.K, and S.K no wrong edge.
3. OpenESQL UPDATE ... FROM: the FROM is skipped text, so its tables and columns have no edge. If this needs a grammar change, do not do it here: say so in the docs and in the Result.

Done: each with a test case next to columns_by_the_name_of_the_table_of_update_and_delete (UPDATE SET, INSERT and DELETE WHERE branches of MERGE included), the docs of the graph export in en/zh/ja, no edge lost.

## Time
- 2026-12-26 03:44 → 2026-12-26 03:45 procobol-engineer (1 min)
- 2026-12-26 03:47 → 2026-12-26 03:48 procobol-engineer (1 min)
- 2026-12-26 04:19 → 2026-12-26 04:26 procobol-engineer (7 min)

## Log

- 2026-12-26 03:45 procobol-engineer: written, not compiled or run (no EC2), graph sql.rs: MERGE is a scope of names (mergeTargetCorr, mergeAlias; a query of USING hides its name); what UPDATE and MERGE set or insert is of the table changed, also unqualified beside other tables; a column both read and written has both edges (one was dropped, as K of ON and INSERT (K)), which also gives READS T1.A for RETURNING E.A in one case of T0622. Tests in cli graph.rs: columns_of_merge (5), columns_of_update_with_other_tables (2), one case more for UPDATE (SET E.A = E.A + 1).
- 2026-12-26 03:45 procobol-engineer: UPDATE ... FROM needs the grammar (the assignment in set skips FROM), so not done: its tables have no edge. A wrong edge there is gone: an unqualified column read was given to the table of UPDATE.
- 2026-12-26 03:45 procobol-engineer: progress 80: code, tests and docs written, the test runs are left.
- 2026-12-26 03:48 procobol-engineer: review fixed, not compiled or run: an unqualified written column has the table which the statement changes or none, never the only known one (INSERT ALL); a FROM right after DISTINCT is not the FROM of UPDATE. One case each, in columns_by_the_name_of_the_table_of_insert (12) and columns_of_update_with_other_tables (3). The grammar has no IS DISTINCT FROM: the condition is skipped text, so B in it has no edge; C has it.
- 2026-12-26 04:26 procobol-engineer: EC2: graph, backend, parser, grammars, ir, interp, semantics 1986 passed with manual_pages, 0 failed (106 test results); cli graph 52 and project 5 passed; golden full 0 differ (510 and 459 files of COBOL 85); check of the workspace and with feature oracle: 0 warnings. NIST left to the batch. Committed 329cd35fb (T0622 and T0631 in one commit, the graph changes are in the same functions).

## Result

Committed 329cd35fb, all related tests and golden full green. Points 1 and 2 are done; point 3 (UPDATE ... FROM) needs a grammar change and is documented as not covered in docs/ai/graph-export/README.md (en/zh/ja). NIST with Java is left to the batch.

## Notes for others
- 2026-12-26 03:42 pm: created from the last review of T0622; goes with batch 279 if it is ready.
- 2026-12-26 03:45 pm: written; review of the change since the last review dispatched.

## Review

- 2026-12-26 03:50 rules-reviewer: uncommitted change (read only, not built), with the last fix of T0622 (white space, (+)), which is right: MUST-FIX (2, small).
  1. graph sql.rs, resolve without a qualifier (changed_table, then `[one]`): INSERT ALL INTO T1 (A) VALUES (B) SELECT B FROM U gives WRITES column:U.A. insert_table and changed_table are None for a multitable INSERT, and sql_tables knows only U (dataflow.rs collect_tables has no multiInsertInto). Same at HEAD, but the docs now say that the columns which INSERT lists are of the table changed. Fix here: a written column never falls to `[one]` when its table is not known, or take the tableName of the multiInsertInto / plsqlMultiInsertInto around it; one test case. T1 itself has no table edge: a task of its own (dataflow.rs).
  2. graph sql.rs, has_skipped_from: any FROM outside parentheses counts, also that of IS DISTINCT FROM (Db2, SQL Server). UPDATE T1 SET A = 1 WHERE C = 1 AND B IS DISTINCT FROM 2 loses READS column:T1.C, which HEAD has. Fix: not a FROM after DISTINCT; one test case.
  Right: MERGE names in ON and every branch, no leak of the inner names; READS T1.A for RETURNING E.A (it gives back the value of the column, as RETURNING of another column already did); both edges for a column read and written. Pseudocolumns, SYSDATE, USER, ROWNUM, S.NEXTVAL and host variables are other nodes, not columnReference.
  Doubts: SYSTIMESTAMP, and PL/SQL variables in a block, are columnReference and become columns read of the only table, as at HEAD (SQL.kg 4654). The export does not mark what UPDATE ... FROM leaves out, only the docs say it: a reason in `unknown` of the statement belongs to T0633.
- 2026-12-26 03:47 pm: two small fixes sent back; no further review if the cases are green. Rest -> T0635.
- 2026-12-26 03:48 pm: both fixes and cases seen in the tree; ready for the EC2 round of batch 279.
- 2026-12-26 04:27 pm: 329cd35fb verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
