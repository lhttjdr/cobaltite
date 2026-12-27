---
id: T0812
title: Pro*COBOL - SQLCHECK=SEMANTICS looks up a qualifier in the whole statement, not by scope (false report); lint.sql.host-length asks the schema for the owner of SCOTT.EMP
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
actual_min: 21
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0810]
claims: [objections in pro_cobol/semantics.rs, lint.sql.host-length]
commits: [9ea9b2154, 7bd8efb6d]
---

## Brief

Three defects. `tables_of` in cobaltite-lint/src/rules/sql.rs needs the `OWN_COLUMNS` rule (a measure or PIVOT column named like a table column gives a wrong warning). Two seen by reading in T0810 (its Notes). An alias used again in a subquery can give a false "no column" report: look up by query scope. `SCOTT.EMP`: use the table, with the owner if the schema file has owners. A test for each. Start after T0805/T0807/T0810 are confirmed on the box.

## Time

- 2026-12-27 10:50 → 10:59 procobol-engineer
- 2026-12-27 11:41 → 11:46 procobol-engineer (after the review)
- 2026-12-27 13:20 → 13:48 procobol-engineer (runs on the box, shared by four tasks, a quarter booked on each)

## Log

- 2026-12-27 13:48 procobol-engineer: committed as 7bd8efb6d, the merge of main 91fe02e7a with T0812, T0818, T0820 and T0826.  Runs (~/logs/t0820-*.log): parser, grammars, graph, semantics, lint, description, runtime, interp 2700 passed and 2 failed (dialects.rs), after the corrections parser, grammars, lint, description 603/0; golden full 0 differ; java sql and manual_pages 355/0; cli graph 69/0 with manual_pages; workspace check 0 warnings; diagram overview unchanged; Oracle, AL32UTF8 and JA16SJIS: with_host_variables_with_the_database 2/2, usq051 6/6, blank_padded (T0767) 1/1, an_index_... 1/1. Not run: whole Oracle suite, NIST, full suite; graph, semantics, interp and golden not again after the last corrections (strict mode only).

- 2026-12-27 11:58 procobol-engineer: blocked, needs EC2. fixes of the review written, not compiled. C:/Users/lhttjdr/.cobaltite/patches/T0812.patch. Uncommitted in the worktree on 53c050ca5; the patches stack in the order T0812, T0818, T0826, T0820 (each is the difference to the one before; checked with git apply). Decisive test: sqlcheck_semantics_of_pro_cobol (dialects). Tests to run (one run for all four, scratchpad run5.sh and ora5.sh have the commands): cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-description -p cobaltite-interp; -p cobaltite-java --test sql; -p cobaltite-cli --test graph --test lint; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full --release -p cobaltite-cli --test golden.

- 2026-12-27 08:45 pm: created from the report of T0810.

- 2026-12-27 10:59 procobol-engineer: committed as 9ea9b2154 on d98490e96. On the box (~/logs/t0812-*.log): workspace check 0 warnings; parser dialects 182/0, cobaltite-lint and cli lint green, manual_pages 3/0; Oracle host_length_with_the_database green. Golden, NIST, whole Oracle suite, full suite: not run (no grammar change).

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

- After the review: a remote table without an alias counts by the name before the @; the query of an INSERT does not see the table which the INSERT changes; NULL is no column. The guide says so (its lines are in T0818.patch).

- SQLCHECK=SEMANTICS (`objections`): the name before a column is looked for from the column outwards, in the nearest query or statement whose FROM or target has it; queries, names of WITH and remote tables with that name count and hide the outer ones. Tests in `sqlcheck_semantics_of_pro_cobol`.
- lint.sql.host-length: `Schema::columns(owner, table)`; SCOTT.EMP is asked for with OWNER = 'SCOTT', else OWNER = USER. Not asked for: tables with `@`, and those with PIVOT, UNPIVOT, MATCH_RECOGNIZE, HIERARCHIES or a list of names. Found on the way: an alias hides the name of its table; the tables of a subquery in ON are not those of the query; tables of a join in parentheses are now read. Test `host_length_and_the_table_of_a_column`, and with the database `host_length_with_the_database`.
- Guide en, zh, ja: lint.md, input/sql.md.

## Notes for others

### Review

- 2026-12-27 11:41 reviewer, 9ea9b2154, by reading only; nothing compiled or run: **RETURNED**, for two false reports which are left. The search by query, lint.sql.host-length and the guide (en, zh, ja) are right.
- To fix 1, semantics.rs, `objections`: a remote table counts in `others` only with an alias (`others.extend(alias.map(...))`), against the comment and the Result. INSERT INTO EMP (ENAME) SELECT EMP.OLDNAME FROM EMP@FAR: the query does not know EMP, so the search goes on to the target of the INSERT and reports OLDNAME as no column of EMP. The same in EXISTS (SELECT 1 FROM EMP@FAR WHERE EMP.X = 1) in a query of EMP. It was reported before the commit too. Take the name before the @ where there is no alias; the target of an INSERT is not seen from its query at all. A test of each.
- To fix 2: NULL is read as a columnReference (no comparand has it) and is not in NOT_COLUMNS, so without a qualifier it is "no column of the DECLARE TABLE": WHERE ENAME IN ('A', NULL). Older than this commit; T0818 adds places, as CASE ... ELSE NULL END IS NULL. Add it, with a test.

- 2026-12-27 13:02 reviewer, the uncommitted patch on 53c050ca5, by reading only; nothing compiled or run: **PASS**. Both points are closed: a remote table without an alias counts by the name before the @, the query of an INSERT does not see its target, and NULL is no column; each has a test.
