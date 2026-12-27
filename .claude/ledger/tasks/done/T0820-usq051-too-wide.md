---
id: T0820
title: Pro*COBOL - USQ051 refuses too much: USING ( and ANY_VALUE( count as calls that may give a host variable a value
state: merged
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.3
actual_min: 15
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0767]
claims: [USQ051]
commits: [7bd8efb6d]
---

## Brief

When NLS_LANG differs from the database, USQ051 asks for calls which may write to a host variable. Words of the SQL syntax before a parenthesis (USING, ANY_VALUE and others) are no such calls. Correct the list at its source; run and Java.

## Time

- 2026-12-27 11:56 → 11:58 procobol-engineer
- 2026-12-27 13:04 → 13:08 procobol-engineer (second review)
- 2026-12-27 13:10 → 13:11 procobol-engineer (addition after the review)
- 2026-12-27 13:20 → 13:48 procobol-engineer (runs on the box, shared by four tasks, a quarter booked on each)

## Log

- 2026-12-27 13:48 procobol-engineer: committed as 7bd8efb6d, the merge of main 91fe02e7a with T0812, T0818, T0820 and T0826. Measured (~/logs/t0820-measure.log, Oracle Database Free): INSERT ... VALUES (ARR(F(:A))) compiles and F gives :A its value, F(:A) alone is ORA-06572; USING(:A) after OPEN C FOR and EXECUTE IMMEDIATE is a call. So the rule stays and cannot be relaxed for ARR(F(:A)). New test an_index_in_a_statement_of_sql_of_a_block_is_of_plsql (both sets, run and Java); docs say it is measured. Runs (~/logs/t0820-*.log): parser, grammars, graph, semantics, lint, description, runtime, interp 2700 passed and 2 failed (dialects.rs), after the corrections parser, grammars, lint, description 603/0; golden full 0 differ; java sql and manual_pages 355/0; cli graph 69/0 with manual_pages; workspace check 0 warnings; diagram overview unchanged; Oracle, AL32UTF8 and JA16SJIS: with_host_variables_with_the_database 2/2, usq051 6/6, blank_padded (T0767) 1/1, an_index_... 1/1. Not run: whole Oracle suite, NIST, full suite; graph, semantics, interp and golden not again after the last corrections (strict mode only).

- 2026-12-27 13:11 procobol-engineer: ESCAPE, FOR, IMMEDIATE, LIMIT and REVERSE added to the words after which USING ( is a call, Rust and Java, with a test in both (same tests as before); two cases added to T0820-measure.sql. T0820.patch and the merged patch refreshed. Not compiled; still blocked, needs EC2.

- 2026-12-27 13:08 procobol-engineer: blocked, needs EC2. Points of the second review written, not compiled. WITH begins no SQL; DELETE FROM and MERGE INTO only at the start of the block or after ; BEGIN THEN ELSE LOOP; a call in the parentheses of another name in SQL, ARR(F(:A)), counts as a possible write until it is measured; DISTINCT, HAVING and TABLE before a parenthesis are no calls (Table D-1). Rust and Java, tests binds_a_block_may_give_values_guid_edb24807 and ..._in_java_...; docs/unspecified-behaviour.md en, zh, ja. T0767 test corrected: C:/Users/lhttjdr/.cobaltite/patches/T0820-merge-T0767-test.patch (on the merge). Patches rebuilt on 53c050ca5 in the order T0812, T0818, T0826, T0820 (checked with git apply). main 91fe02e7a is merged into the worktree, uncommitted, without conflicts: MERGE_HEAD is set, all staged; the change against main is that of the patches plus the correction of the T0767 test. The whole against main: C:/Users/lhttjdr/.cobaltite/patches/T0805-branch-merged-on-91fe02e7a.patch. Runs left, one for all four tasks, on the merged worktree: workspace check (0 warnings); -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-description -p cobaltite-runtime -p cobaltite-interp; cobaltite-java --test sql; cobaltite-cli --test graph; cobaltite-rules --test manual_pages; golden full (SQL.kg); overview of the syntax diagrams (COBALTITE_WRITE_OVERVIEW=1, after the merge). Oracle AL32UTF8: conditions_of_expressions_with_host_variables_with_the_database, tables_of_from_...; both character sets: *_usq051 and a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded; the measurement C:/Users/lhttjdr/.cobaltite/patches/T0820-measure.sql.

- 2026-12-27 11:58 procobol-engineer: blocked, needs EC2. written, not compiled. C:/Users/lhttjdr/.cobaltite/patches/T0820.patch. Uncommitted in the worktree on 53c050ca5; the patches stack in the order T0812, T0818, T0826, T0820 (each is the difference to the one before; checked with git apply). Decisive tests: binds_a_block_may_give_values_guid_edb24807 and host_tables_which_a_block_only_gives_values_6_10 (description), binds_a_block_may_give_values_in_java_guid_edb24807 (java sql), charf_host_variables_by_the_interpreter_guid_c6e97cc3 (cases.rs). At Oracle, after the merge with main: the *_usq051 tests and the test of T0767 (see Notes). Tests to run (one run for all four, scratchpad run5.sh and ora5.sh have the commands): cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-description -p cobaltite-interp; -p cobaltite-java --test sql; -p cobaltite-cli --test graph --test lint; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full --release -p cobaltite-cli --test golden.

- 2026-12-27 10:03 pm: created from the report of T0767/T0795.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

- Not a write: a call directly in SQL. A possible write: one in the parentheses of another name there, F(G(:A)), as the name can be a collection of PL/SQL, whose index gives a value (measured).
- A call within a statement of SQL in a block gives no bind variable a value (ORA-06572, Database Error Messages 19), so ANY_VALUE(, USING ( of MERGE and JOIN and functions of the user are no cause of USQ051 there. USING ( of EXECUTE IMMEDIATE and OPEN, and BETWEEN, BY, DEFAULT, LIKE before a parenthesis are no calls. Run and Java the same.
- Still taken for a call, on the safe side: DELETE T WHERE K = F(:A) without FROM, as DELETE is no reserved word.
- docs/unspecified-behaviour.md, en, zh, ja.

## Notes for others

- main (4ea287cda, T0767) has a test in apps/cobaltite-cli/tests/oracle.rs which expects USQ051 for MERGE, JOIN-USING and ANY-VALUE with NLS_LANG in another set ("these three are refused before that"). With this change they reach the refusal of T0767 as the others do: take the client != set branch out when merging.

### Review

- 2026-12-27 13:02 reviewer, the uncommitted patch on 53c050ca5, by reading only; nothing compiled or run: **RETURNED**: a real write can be missed. The rule itself holds: ORA-06572 (Database Error Messages 19) allows no OUT parameter in a function which SQL calls.
- To fix, `begins_sql` (to_database.rs) and `beginsSql` (CobolDatabase.java): WITH counts as the begin of a query wherever it stands, but it is also in a data type and in a condition, and the "SQL" then lasts to the next semicolon:
  - DECLARE T TIMESTAMP WITH TIME ZONE := F(:A); BEGIN ... : :A is taken as only read;
  - FUNCTION G RETURN TIMESTAMP WITH TIME ZONE IS BEGIN P(:B); ... : :B too, WITH LOCAL TIME ZONE the same;
  - IF X IS JSON WITH UNIQUE KEYS THEN P(:B); (if PL/SQL takes that condition).
  Before the patch these were calls which may give a value. Leave WITH out of the list: the SELECT in the parentheses of WITH Q AS (SELECT ...) and the one after it begin the query themselves. Tests of the first two, in Rust and Java.
- Small, same place: MERGE INTO after EXECUTE IMMEDIATE is a variable named MERGE; take MERGE only where a statement can begin.
- Doubt, to measure at Oracle: the index of a collection of PL/SQL in a statement of SQL, INSERT INTO T VALUES (ARR(F(:A))). If PL/SQL works it out before it calls SQL, ORA-06572 does not cover F. No page was looked up for it. Until it is measured, count it as a call that may give a value, or say so in the comment.
- In order: the end of the SQL at the semicolon and at its closing parenthesis, RETURNING ... INTO, USING as a clause and as a name, DELETE and MERGE as names; Rust and Java are the same.
- 2026-12-27 13:10 reviewer, second look, rebuilt patch and the T0767 test, by reading only; nothing compiled or run: **PASS**; the three returned points are closed, Rust and Java are the same, the T0767 test is right.
- Can a write be missed by the begin of SQL: none found. DELETE FROM and MERGE INTO count only at the start or after ; BEGIN THEN ELSE LOOP; SELECT, INSERT and UPDATE are reserved words.
- Counted as a possible write though SQL (safe, and the same as on main): DELETE FROM and MERGE INTO after FORALL ... IN 1..N or SAVE EXCEPTIONS and after a label <<L>>; MAX(F(:A)), F inside another name.
- Small, does not block: a function named USING directly after IMMEDIATE, FOR, LIMIT, ESCAPE or REVERSE, as in OPEN C FOR USING(:A) or EXECUTE IMMEDIATE USING(:A), is taken for the clause, so :A counts as only read; on main it was a call. Whether Oracle takes such a name there was not looked up. Adding these words to PLSQL_BEFORE_OPERAND and BEFORE_OPERAND, with a test, closes it on the safe side.
- 2026-12-27 13:50 reviewer, 7bd8efb6d, only what differs from the passed patch, by reading only: **PASS**. The five words before USING are in, Rust and Java, with tests; the Oracle test shows that ARR(F(:A)) gives a value and that a direct call is ORA-06572; docs en, zh and ja say the same.
