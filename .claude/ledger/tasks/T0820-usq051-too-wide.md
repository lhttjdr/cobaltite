---
id: T0820
title: Pro*COBOL - USQ051 refuses too much: USING ( and ANY_VALUE( count as calls that may give a host variable a value
state: running
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.3
actual_min: 2
progress: 85
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0767]
claims: [USQ051]
commits: []
---

## Brief

When NLS_LANG differs from the database, USQ051 asks for calls which may write to a host variable. Words of the SQL syntax before a parenthesis (USING, ANY_VALUE and others) are no such calls. Correct the list at its source; run and Java.

## Time

- 2026-12-27 11:56 → 11:58 procobol-engineer
- 2026-12-27 13:04 → (open) procobol-engineer (second review)

## Log

- 2026-12-27 11:58 procobol-engineer: blocked, needs EC2. written, not compiled. C:/Users/lhttjdr/.cobaltite/patches/T0820.patch. Uncommitted in the worktree on 53c050ca5; the patches stack in the order T0812, T0818, T0826, T0820 (each is the difference to the one before; checked with git apply). Decisive tests: binds_a_block_may_give_values_guid_edb24807 and host_tables_which_a_block_only_gives_values_6_10 (description), binds_a_block_may_give_values_in_java_guid_edb24807 (java sql), charf_host_variables_by_the_interpreter_guid_c6e97cc3 (cases.rs). At Oracle, after the merge with main: the *_usq051 tests and the test of T0767 (see Notes). Tests to run (one run for all four, scratchpad run5.sh and ora5.sh have the commands): cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-description -p cobaltite-interp; -p cobaltite-java --test sql; -p cobaltite-cli --test graph --test lint; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full --release -p cobaltite-cli --test golden.

- 2026-12-27 10:03 pm: created from the report of T0767/T0795.

## Result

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
