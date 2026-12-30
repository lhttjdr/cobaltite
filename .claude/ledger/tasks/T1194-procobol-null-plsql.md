---
id: T1194
title: "Pro*COBOL: a NULL host variable that a block only reads keeps its value"
short: "Pro*COBOL：块只读的 NULL 变量被填空格"
state: running
priority: high
size: S
estimate_h: 2
depends: []
claims: []
branch: t1194-sql
batch: 304
progress: 25
updated: 2026-12-30 19:16
---

## Brief

studies/found-2026-12-30.md section 2, No. 8. Prove it first with Oracle Database Free (G9).

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)
- 2026-12-30 18:32 → 2026-12-30 18:50 feasibility-checker (check and design; T1260, T1194 and T1250 in this time)
- 2026-12-30 18:56 → 2026-12-30 19:08 feasibility-checker (designs after the return; all three in this time)
- 2026-12-30 19:16 → (open) procobol-engineer (code; T1194 and T1260 in this time)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1194.md, 3 h in 2 slices. Database cases are done already (PHV-266, PHV-267); left: the interpreter (blanks) and SQLCODE -1405 for an empty text to a parameter IN. New finding: a prepared CALL with OUT gives nothing back (section 4). Open: web search, one program at Oracle Free, decisions 1 to 4.
- 2026-12-30 18:50 feasibility-checker: Study passed, design handed over: PCN-040 to 057 in design/procobol-calls-and-nulls.md. Est. 3 h stays (code, Java, docs). Open: one run at Oracle Free (assumption 1), web search.
- 2026-12-30 19:08 feasibility-checker: Design again (d8a1c1d5a), P19 to P21. The database is right already for an empty text (T0662); only the interpreter is left. No second compilation: it would take the answers which the block needs. Est. 2 h.
- 2026-12-30 19:16 procobol-engineer: code started, both tasks in one go, worktree koopa-rs-t1194-sql at 24a158179.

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
