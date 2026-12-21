---
id: T0144
title: "OpenESQL: run EXEC SQL through ODBC (CONNECT forms, SQLSTATE to SQLCODE, binding, kind)"
owner: procobol-engineer
priority: 2
size: L
estimate_h: 3
actual_min: 0
progress: 35
state: running
started: 2026-12-22 02:53
worktree: ../koopa-rs-t0144-openesql-odbc-run
branch: t0144-openesql-odbc-run
depends: [T0131]
claims: [OpenESQL runtime (ODBC connection, CONNECT, SQLCODE mapping, host binding), [database] kind for OpenESQL, docs/{,zh/,ja/}input.md OpenESQL running, compatibility.md OpenESQL rows]
evidence: [docs/input.md "#### A database through ODBC" and evidence.md#openesql-odbc (T0063, in main), T0131 eb75cf640 (WITH PROMPT, NO PROMPT, [NOPLAN], INIT=S/X); test list in tasks/done/T0063-openesql-odbc.md Result]
commits: []
updated: 2026-12-22 03:16
---
## Brief

Implement running Micro Focus OpenESQL EXEC SQL against a real database through ODBC, as concluded by T0063 and T0131 (read the docs sections and the T0063 Result test list; each test names its page). Real database first: on EC2 install unixODBC + PostgreSQL + psqlODBC on the running box (no setup-script change without the PM); tests skip without a data source. Also: [NOPLAN] refusal should follow kind = "postgresql" as well as TARGETDB (T0131 review point d); INIT=S and INIT=X refused (pev1742952501134, ibk1742952485065). Java: second pure-Java implementation over JDBC-ODBC is not available; list the new interpreter tests as not yet for Java with the reason, unless JDBC to the same database is straightforward.

L task: first report a split if it does not fit one session (e.g. connection+CONNECT+SQLCODE first, binding second). Branch from eb75cf640. Done: tests naming pages, docs en/zh/ja, compatibility rows, 0 new warnings, Cargo.lock with any dependency, committed, not red.

## Time
- 2026-12-22 02:53 → (open) procobol-engineer

## Log
- 2026-12-22 02:53 procobol-engineer: started; reading T0063/T0131 docs and test list

- 2026-12-22 03:16 procobol-engineer: EC2: installed unixodbc, unixodbc-dev, postgresql 16, odbc-postgresql; role/db cobaltite, isql connects. Wrote description [database] ODBC kinds (Server enum), sql/odbc.rs (trait, SQLSTATE->SQLCODE, CONNECT forms), odbc/driver.rs (odbc-sys FFI), to_odbc.rs (CONNECT/RESET, COMMIT/ROLLBACK, SELECT INTO, DML/DDL, static cursors). Size: L is more than 3 h; remaining estimate ~4 h for part 1 (connection+CONNECT+SQLCODE+basic statements); part 2 (binding table, INIT, [NOPLAN], dynamic SQL, Java) to split. progress 35 (code written, not compiled)
## Result

## Notes for others
