---
id: T1260
title: "Pro*COBOL: a prepared CALL P(:A) with OUT gives nothing back, SQLCODE 0"
short: "Pro*COBOL：预编译的 CALL 取不回 OUT 参数"
state: running
priority: high
size: M
estimate_h: 4
depends: []
claims: []
branch: t1194-sql
batch: 304
progress: 25
updated: 2026-12-30 19:16
---

## Brief

Found by the study of T1194: tried with the interpreter; database and Java by reading. EXECUTE USING, OPEN USING, DESCRIBE BIND, methods 2 to 4.

## Time

- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:12 → 2026-12-30 19:14 feasibility-checker (second return; T1260 and T1250 in this time)
- 2026-12-30 19:16 → (open) procobol-engineer (code; T1194 and T1260 in this time)

## Log
- 2026-12-30 18:50 feasibility-checker: Study written and handed to its check (studies/T1260.md): without connect the CALL is not executed at all. Design PCN-001 to 026 is written (9c0e8bb87), but gate.py takes it only after another agent passes the study. Est. 3 h. Code before T1194, same functions.
- 2026-12-30 19:08 feasibility-checker: Design again after the return (d8a1c1d5a), points P13 to P17: Java asks the mode of a parameter before a CALL; CHARF for OUT in Java is not yet. Est. 4 h, Java included.
- 2026-12-30 19:14 feasibility-checker: Design after the second return, 24a158179: a failed question is told apart from a failed CALL (user without DBMS_SQL): PCN-060 to 065.
- 2026-12-30 19:20 review, binding for the code: ask the probe `BEGIN NULL; END;` once for each connection, not for each bind. PCN-060 to 064 need a user without EXECUTE on DBMS_SQL; without one in the pool a stand-in `Database` which gives ORA-06550 to every question, and the rows say so.
- 2026-12-30 19:16 procobol-engineer: code started, both tasks in one go, worktree koopa-rs-t1194-sql at 24a158179.
- 2026-12-30 19:19 procobol-engineer: DESIGN POINT, not decided by me: PCN-012 expects USQ125 for 'CALL P_N(:A,:B)' USING :N, :N with A IN and B OUT. PST-271 (ok, Oracle), one_value (to_database.rs:2040) and "Only read" of the same page give the value of B: a place-holder which is only read gives none. USQ125 is right only for two which are written (PST-272). The row stays open without a test; the code follows PST-271, as is_taken is not changed.

## Run after midnight (T1194 and T1260 together)

Worktree /home/demo/Workspaces/koopa-rs-t1194-sql, code uncommitted. `R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; W=/home/demo/Workspaces/koopa-rs-t1194-sql`

Without a database, in this order:

1. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-plsql -p cobaltite-description'`
2. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql'` (rows: `a_prepared_call`, `a_host_variable_which_a_block_only_reads`, `the_guide_of_a_prepared_call`)
3. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'` (the same rows with answers, `the_parameters_of_a_call_in_java`, `binds_a_block_may_give_values_in_java`)
4. `$R any $W 'COBALTITE_CASES=sql-oracle-prepared-call cargo test --locked --no-fail-fast -p cobaltite-cli --test compile -- --exact compiled_programs_do_what_run_does'`
5. `$R any $W 'COBALTITE_CASES=sql-oracle-prepared-call cargo test --locked --no-fail-fast -p cobaltite-cli --test format -- --exact the_programs_of_the_compile_tests_run_the_same'`
6. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_sqlerrd --test flow_trace --test procobol_statements'`
7. `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-rules'`

With both Oracle databases, once 1 to 7 are green. Each command begins with `until [ -e /run/oracle-ready ]; do sleep 2; done;`:

8. `$R any $W 'until [ -e /run/oracle-ready ]; do sleep 2; done; COBALTITE_ORACLE_SUITES=oracle tools/oracle-test.sh a_prepared_call_with_the_database_6_16_9_22'`
9. The user without the right to DBMS_SQL: `… COBALTITE_ORACLE_SUITES=oracle tools/oracle-test.sh parameters_of_a_call_which_the_database_does_not_tell_9_23`. It is CBL_PLAIN of tools/oracle-pdb.sh; the programs make a package DBMS_SQL in its schema after PREPARE, which hides that of SYS, so no other user is needed. PCN-031 and PCN-064 make one whose PARSE fails.
10. `… tools/oracle-test.sh prepare_in_java_needs_dbms_sql_9_14` (shares the package, now behind one lock)
11. `… tools/oracle-test.sh with_the_database_and_with_the_answers` and `… in_java_with_the_database` (precall, call, stored, hostnull-in; whole, as raw_reads and CALL of Java changed)
12. `… tools/oracle-test.sh a_raw_in_a_block_or_call_t0526`, `an_empty_text_which_a_block_only_reads_t0662`, `usq051`, `statements_of_pro_cobol`, `samples_of_the_guide`
13. The interpreter against Oracle: `… COBALTITE_ORACLE_SUITES=plsql tools/oracle-test.sh`

Then commit, `tools/dev/precheck.sh 24a158179` in the pool, logs to selfcheck/T####-logs.

What to look at first when red:

- call.jdbc.out and stored.jdbc.out are worked out from the form of the other .jdbc.out files, not measured: Java refused both programs before.
- pcn-023 of the database: Oracle and the JDBC driver with a comment before CALL and behind it.
- PCN-052 in Java, and pcn-037 (DATE and VARRAW of a CALL in Java).
- PIC N against the literal N"new".
