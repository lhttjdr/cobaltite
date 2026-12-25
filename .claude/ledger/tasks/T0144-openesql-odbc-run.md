---
id: T0144
title: "OpenESQL: run EXEC SQL through ODBC (CONNECT forms, SQLSTATE to SQLCODE, binding, kind)"
owner: procobol-engineer
priority: high
size: L
estimate_h: 3
actual_min: 55
progress: 80
state: running
started: 2026-12-22 02:53
worktree: ../koopa-rs-t0144-openesql-odbc-run
branch: t0144-openesql-odbc-run
depends: [T0131]
claims: [OpenESQL runtime (ODBC connection, CONNECT, SQLCODE mapping, host binding), [database] kind for OpenESQL, docs/{,zh/,ja/}input.md OpenESQL running, compatibility.md OpenESQL rows]
evidence: [docs/input.md "#### A database through ODBC" and evidence.md#openesql-odbc (T0063, in main), T0131 eb75cf640 (WITH PROMPT, NO PROMPT, [NOPLAN], INIT=S/X); test list in tasks/done/T0063-openesql-odbc.md Result]
commits: [d927d45c6, 1627aabb3]
updated: 2026-12-25 11:45
---
## Brief

Implement running Micro Focus OpenESQL EXEC SQL against a real database through ODBC, as concluded by T0063 and T0131 (read the docs sections and the T0063 Result test list; each test names its page). Real database first: on EC2 install unixODBC + PostgreSQL + psqlODBC on the running box (no setup-script change without the PM); tests skip without a data source. Also: [NOPLAN] refusal should follow kind = "postgresql" as well as TARGETDB (T0131 review point d); INIT=S and INIT=X refused (pev1742952501134, ibk1742952485065). Java: second pure-Java implementation over JDBC-ODBC is not available; list the new interpreter tests as not yet for Java with the reason, unless JDBC to the same database is straightforward.

L task: first report a split if it does not fit one session (e.g. connection+CONNECT+SQLCODE first, binding second). Branch from eb75cf640. Done: tests naming pages, docs en/zh/ja, compatibility rows, 0 new warnings, Cargo.lock with any dependency, committed, not red.

## Time
- 2026-12-22 02:53 → 03:39 procobol-engineer (46 min)
- 2026-12-22 03:48 → 03:57 procobol-engineer (9 min)
- 2026-12-25 11:45 → (open) procobol-engineer

## Log
- 2026-12-22 02:53 procobol-engineer: started; reading T0063/T0131 docs and test list

- 2026-12-22 03:16 procobol-engineer: EC2: installed unixodbc, unixodbc-dev, postgresql 16, odbc-postgresql; role/db cobaltite, isql connects. Wrote description [database] ODBC kinds (Server enum), sql/odbc.rs (trait, SQLSTATE->SQLCODE, CONNECT forms), odbc/driver.rs (odbc-sys FFI), to_odbc.rs (CONNECT/RESET, COMMIT/ROLLBACK, SELECT INTO, DML/DDL, static cursors). Size: L is more than 3 h; remaining estimate ~4 h for part 1 (connection+CONNECT+SQLCODE+basic statements); part 2 (binding table, INIT, [NOPLAN], dynamic SQL, Java) to split. progress 35 (code written, not compiled)
- 2026-12-22 03:39 procobol-engineer: commit d927d45c6; tests green (see Result); docs en/zh/ja; state review. progress 100 of part 1 (brief's first part: connection+CONNECT+SQLCODE; binding/INIT/prefixes/Java split to part 2)
- 2026-12-22 03:46 reviewer: d927d45c6 changes requested: (1) PICXBINDING non-default taken but ignored with ODBC: always trims and binds VARCHAR (options.rs:1866-1867, driver.rs:126); (2) CLOSE gives SQLCODE 0 for a cursor not open or closed by COMMIT, a guess (to_odbc.rs:215-220); (3) COMP-1/COMP-2 bound as SQL_DECIMAL of exponent text, scale > precision (driver.rs:118-124); (4) SQLGetData SUCCESS_WITH_INFO other than 01004 takes 8191 bytes (driver.rs:315); (5) UID/PWD not brace-quoted (odbc.rs:324); minor: SELECT INTO drops fetch warnings, ANSI92ENTRY re-OPEN executes before refusal, RESET-current-leaves-none unsourced; no NULL/indicator/truncation/COMMIT-cursor DB tests. Rules OK (Cargo.lock, en/zh/ja, Java NOT_YET, no vendor comparison).
- 2026-12-22 03:48 procobol-engineer: review round 1 started (5 fixes, minors, doubts, a-c)
- 2026-12-22 03:57 procobol-engineer: commit 1627aabb3 (wrap-up): bugs 1-5 fixed (PICXBINDING non-default and COMP-1/2 refused with ODBC, docs drop the SQL_VARCHAR claim; CLOSE of a cursor not open refused; SQLGetData uses the indicator when it fits; UID/PWD brace-quoted, test user_and_password_in_braces_bcj1764777205979); (a) tsql line; (b) input.md check list: SQL Server/MySQL/Db2 not checked; (c) odbc-test.sh prints Skipped: and exits 0. EC2: odbc-test.sh 5/5 + 4/4, interp sql 116/116, java sql 117/117, workspace check 0 warnings, cli --features odbc clean. EC2 target removed. progress 80 (5 bugs + a-c of 5+4 minors/doubts done; minors and doubts left). Handed back on PM wrap-up.
- 2026-12-25 11:45 procobol-engineer: round 2 started: merge origin/main 62c1b2e6a, then minors and doubts from the Log
## Result

Part 1 done (connection + CONNECT + SQLCODE + basic statements), commit d927d45c6 on branch t0144-openesql-odbc-run (from eb75cf640).

- Code: crates/cobaltite-description/src/sql/odbc.rs (trait Odbc, sqlcode_of, with_markers, connect_form), sql/odbc/driver.rs (odbc-sys FFI, feature `odbc`), sql/to_odbc.rs (from_odbc); lib.rs `Server` enum + ODBC kinds in [database]; to_database.rs dispatch + "Oracle through ODBC out of scope"; options.rs OpenEsqlOptions.init (INIT=PROT/P) and INIT=S/X refusal (pev1742952501134). Features: description/interp/cli `odbc`. Cargo.lock: odbc-sys 0.31.3.
- Runs: CONNECT forms 1,2,5,6 (+AS/AT, WITH NO PROMPT, RETURNING), RESET CURRENT/DEFAULT/ALL; -19701/-19702/-19707 (SQLSTATE read after them refused); COMMIT/ROLLBACK [WORK]; SELECT INTO (CHECKSINGLETON rules); INSERT/UPDATE/DELETE/DDL with SQLERRD(3), no rows -> 100/02000; forward cursors; SQLSTATE 01 -> 1, others -> -10000, IM refused; dates/times into Datetime.
- Refused: failed CONNECT (-10000 vs -19703 unstated), unsigned COMP-3 (uie1742952528511), ALLOWNULLCHAR+postgresql (HRDBRHSQLO04), INIT=PROT/P with database, names CURRENT/DEFAULT/ALL, SQL Server AS name, OS auth for postgresql/mysql; not yet: dynamic SQL, CALL/EXECSP, host tables, scroll cursors, CURRENT OF, AT, GET NEXT RESULT SET, SET CONNECTION etc., prefixes ([NOPLAN] not parsed at all yet), binary columns.
- Tests (EC2): tools/odbc-test.sh -> description lib odbc 4/4, interp sql odbc 4/4 (PostgreSQL 16 + psqlODBC); without DB: interp --test sql 116/116, java --test sql 117/117 (4 new in NOT_YET), description 25/25, rules + manual_pages 2/2; cargo check --workspace --tests 0 warnings; cli --features odbc check clean.
- Docs: input.md "##### What runs through ODBC" + intro/INIT/kind edits (en/zh/ja), compatibility.md OpenESQL row ◐ ODBC + note 19 (en/zh/ja), todo.md item narrowed.
- Split for the PM (part 2+): INIT/INIT=PROT autoconnect (-1), dynamic SQL, stored procedures, host tables, scroll cursors/CURRENT OF (WHERECURRENT), SET CONNECTION, statement prefixes in the grammar ([NOPLAN] vs kind=postgresql, review d), binary columns and full binding table, SQL Server/MySQL/Db2 containers, Java JDBC path, tools/odbc-test.sh into the merge test.
Review round 1 (1627aabb3): bugs 1-5, (a), (b) in input.md, (c) done. Left: minors (SELECT INTO drops fetch warnings; ANSI92ENTRY re-OPEN runs the query before the refusal; a 01 first diagnostic followed by an error; CONNECT RESET of another connection leaves its cursors live), doubts (-19701 after RESET of the current one needs a page or a refusal; timestamp fraction digits; `x::type` and bound()), PICXBINDING=DEFAULT still sends PIC X without trailing spaces as an own choice (documented, no page), compatibility.md note 19 still says "the checking of the other kinds ... not yet" (should say not checked, by decision; en/zh/ja), no DB tests for NULL/indicator/truncation/COMMIT-closed cursors.

## Notes for others
- PM: options.rs touched only in the OpenESQL SQL-option part (OpenEsqlOptions.init, SqlOption::Init, INIT=S/X), not T0128's ARITHMETIC part; expect a trivial merge.
- PM: EC2 box now has unixodbc, postgresql 16, odbc-postgresql and role/db cobaltite (lost when the Spot box is replaced; tools/odbc-test.sh reinstalls). Consider adding `bash tools/odbc-test.sh` to the merge test.
- 2026-12-22 PM: d927d45c6 verified (Cargo.lock adds odbc-sys); review dispatched. Part 2 (INIT auto-connect, dynamic SQL, procedures, host tables, scrollable cursors/WHERE CURRENT OF, SET CONNECTION, [NOPLAN] grammar, binary binding, SQL Server/MySQL/Db2, JDBC) to be split into new tasks after review. Merge tests of batches with T0144 should run tools/odbc-test.sh.

- From T0068 (tasks/T0068-tsql.md): the T-SQL interpreter key is `tsql` (`[database] tsql = "database" | "interpreter" | "mock"`); update the input.md line "The name of this key is still to be chosen" in the review fix round.
- 2026-12-22 PM: part 2 split must leave out SQL Server/MySQL/Db2 real-database checks (user questioned SQL Server); PostgreSQL via ODBC stays the real-database test.
- 2026-12-22 PM: review 5 bugs + minors sent back; odbc-test.sh joins the merge test (Skipped when no PostgreSQL); no SQL Server/MySQL/Db2 checks.
- 2026-12-22 PM: fix round 1627aabb3: bugs 1-5 and (a)-(c) green on EC2. Left for next round: minors (SELECT INTO warnings, ANSI92ENTRY re-OPEN order, 01-then-error diagnostics, RESET of another connection leaves cursors), doubts (-19701 after RESET page or refuse, timestamp fraction, x::type in bound()), compatibility note 19 wording (not checked, en/zh/ja), DB tests for NULL/indicators/truncation/cursor after COMMIT; then re-review. Part 2 still to split. Agent ran box.sh down at 04:0x while T0164 had just started (not yet registered).
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
