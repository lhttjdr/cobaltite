---
id: T0810
title: Pro*COBOL - "?" in a PATTERN of dynamic SQL is counted as a bind variable; lint.sql.host-length checks the wrong query of a cursor FOR WITH
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.5
actual_min: 5
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0807]
claims: [placeholders of dynamic SQL, lint.sql.host-length]
commits: [d98490e96]
---

## Brief

Two defects from the Notes of T0807. Correct both at the source, run and Java, a test for each; check also "?" in text literals, q-quotes and comments. Patch T0810.patch on top of T0807.patch.

## Time

- 2026-12-27 08:36 → 08:40, 08:44 → 08:45 procobol-engineer, code first

## Log

- 2026-12-27 08:36 pm: created from the report of T0807 and dispatched, code first.

- 2026-12-27 08:45 procobol-engineer: written, patches/T0810.patch on top of T0805.patch and T0807.patch; the three together give the worktree. Not compiled, no test run.

- 2026-12-27 10:25 procobol-engineer: on the box (~/logs/t0805-*.log), the three together: workspace check 0 warnings; parser, grammars, graph, semantics, lint, description 876/0; golden full 0 differ; cli graph and manual_pages 68/0. Red: tables_of_from_with_host_variables (run and Java, the only one): GRAPH_TABLE with a host variable in its WHERE is not refused. Next: read the parentheses of GRAPH_TABLE as one balanced unknown text (SQL.kg), rerun, then the Oracle test. Corrected on the box and in the patches: SQL.kg did not load (toOneTable), COLUMNS of GRAPH_TABLE was taken as an alias.

- 2026-12-27 10:50 procobol-engineer: committed as d98490e96 on 43e69bb4b, no change since the review. Tip of the three (d98490e96): workspace check 0 warnings; parser, grammars, graph, semantics, lint, description, interp 2443/0; java sql 344/0; cli graph and manual_pages 68/0; golden full 0 differ; Oracle (AL32UTF8) tables_of_from_with_host_variables_with_the_database green in run and Java, 15 queries. The last change after these runs is one sentence of the guide (en, zh, ja). Whole Oracle suite, NIST, full suite: not run. Time on the box 09:31 to 10:50 is shared with T0782/T0775, mostly waiting, so not added to actual_min.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Not compiled, no test run.

- Dynamic SQL: `database::row_patterns` (Rust) and `CobolDatabase.rowPatterns` (Java, now also used by `forDriver`) find each PATTERN (...) of a MATCH_RECOGNIZE; a ? in it is no placeholder in `binds` / `bindsOf` (ANSI dynamic SQL, USING) and `oracle_binds` / `oracleBinds` (Method 4). A ? elsewhere stays one.
- ? in text literals, q-quotes, quoted names and comments was skipped already, by reading; now tested.
- lint.sql.host-length: a cursor FOR WITH is checked by its own query (`own_select`); a name of WITH is not asked for in the schema, also in SELECT ... INTO.
- Guide en, zh, ja: one line on ? in dynamic SQL.
- On EC2: check; -p cobaltite-description --lib question_marks_which_are_no_placeholders; -p cobaltite-interp --test sql and -p cobaltite-java --test sql question_marks_of_dynamic_sql_which_are_no_placeholders; -p cobaltite-java --test sql the_pattern_of_match_recognize_in_java; -p cobaltite-lint --test sql.

### Review

2026-12-27 08:46 cobaltite-reviewer, the patch of 08:45 on T0805.patch and T0807.patch, by reading; nothing compiled or run. **PASS**, on condition of the runs on EC2 in Result.

- `?` in a PATTERN: left out in `binds` and `oracle_binds`, and in `bindsOf` and `oracleBinds` of Java, by the same rule on both sides; the tests of cases.rs run in Java too.
- `?` in DEFINE, in MEASURES and after the MATCH_RECOGNIZE still counts, with tests.
- A column or function PATTERN outside MATCH_RECOGNIZE, or deeper in its parentheses, is no pattern. Only a call PATTERN (...) directly in MEASURES would be taken as one; the list on page 107 has no functions of the user there.
- lint.sql.host-length: the cursor's own query, and names of WITH are not asked for in the schema; tests both ways round. Cursors with a query in parentheses go through `own_select` as well.
- The guide has the line in en, zh and ja.

Not blocking, of T0807 and not of this patch: `tables_of` in the lint rule gives the alias after MATCH_RECOGNIZE to the table, as after PIVOT. A measure with the name of a column of EMP (`MEASURES ... AS CODE`, then M.CODE) is compared with the length of EMP.CODE: a wrong warning. `OWN_COLUMNS` has the same rule for strict mode.

### Review of the commit

2026-12-27 10:50 cobaltite-reviewer, d98490e96, by reading: `git diff` shows the commit equal to the three patches of 10:49, and the log has no change since the review. **PASS**.

## Notes for others

- lint.sql.host-length: `name_of` takes the first identifier, so for SCOTT.EMP it asks the schema for SCOTT. Seen by reading, not changed.
