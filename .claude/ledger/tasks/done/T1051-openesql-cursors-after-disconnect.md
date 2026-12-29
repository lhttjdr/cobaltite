---
id: T1051
title: OpenESQL with the answers of a description: cursors stay open after DISCONNECT, CONNECT RESET and COMMIT RELEASE, FETCH gives rows with SQLCODE 0
short: OpenESQL：断开连接后游标仍可取数
state: merged
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-openesql-layers
branch: t0907-t1051-on-join (1221a18fc, with T1053)
depends: []
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 100
batch: 296
---

## Brief

Defects 1 and 4 of the audit T0901 (tasks/T0901-*.md, design/cases/opentp1-openesql.tsv): also RESET CONNECTION, SYNCPOINT, AT DB1 COMMIT with DB1 current, a false -19516; other-sql gives 0 to EXECUTE after DISCONNECT ALL, to too few host variables, to PREPARE of SELECT INTO. Run, compiled and Java; Affected in the guide.

## Cases

In the worktree, design/cases/opentp1-openesql.tsv: OES-001 to OES-012, OES-034, OES-035 (from the audit, now ok or refused), and new OES-044 to OES-048.

## Log

- 2026-12-29 08:56 Code (Rust, Java), tests, compiled case, tables, design page and guide written; nothing compiled or run (no machine). Patch: ~/.cobaltite/patches/batch294/t1051.patch on 6392beb6e.
- 2026-12-29 11:10 Review 1 answered, compiled and run without ODBC; time in T0907.
- 2026-12-29 11:42 The commands for the ODBC run are in T0907, "Commands for the Oracle run", 5.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 08:44-08:56

## Result

Blocked: the ODBC tests need unixODBC. Commit 1221a18fc, together with T1053 (the two change the same lines); patch `~/.cobaltite/patches/batch294/join-sql/17-t1051-t1053.patch`, on 16-t0907.

Review 1:
1. SET CONNECTION never makes an ended connection live again: point USQ072.
2. A statement or cursor AT a missing name: USQ072. DISCONNECT and CONNECT RESET of one: -19702.
3. No current connection after DISCONNECT of it: point USQ130 (pages and web silent).
4. CLOSE of a cursor which ended with its connection or at SYNCPOINT: refused.
5. A statement prepared before its connection ended: point USQ131.
6. Web search in the record of USQ064.

Tested: interp sql 387 of 388 and java sql 420 of 421, with the failing tests run again after a correction (the one left in each is `returning_into_descriptor_10_17_10_18` of the base); rules; cli compile. T0907 changed after it, these files did not, but for a sentence of the guide.

Not run, need `tools/odbc-test.sh`: `connect_through_odbc_bcj1764777205979`, `set_connection_through_odbc_yfj1742952516683`, `open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a`, `null_without_an_indicator_in_fetch_through_odbc_wyi1742952484157`, `nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13`, and the others with `through_odbc` in cases.rs. Without a driver they pass by skipping.

With T0912 (t0912-on-join) ten files conflict in added lines (guide_sqlerrd.rs, sql.rs, variables.rs, CobolSql.java, Unspecified.java, unspecified_sql.rs, inventory, unspecified-behaviour in three languages) and SHA256SUMS; the count of points is 97 there. Write Unspecified.java again after it.

Affected: docs/using/input/openesql.md, "Connections, cursors and other-sql" (en, zh, ja).

## Notes for others

- For T1102: "Brief for T1102" below.
- Known limit: CLOSE of a cursor which COMMIT or ROLLBACK may have closed still gets `other-sql` (design/opentp1-openesql.md).

## Brief for T1102

title: SQL with the answers of a description - cursors, statements and the current connection after CONNECT RESET and RELEASE of Db2 and DISCONNECT of HiRDB
short: Db2/HiRDB 断开后的游标 · priority: high if a wrong result shows, else medium · size: S · estimate_h: 2 · depends: T1051
claims: crates/cobaltite-description/src/sql.rs, crates/cobaltite-description/src/sql/connections.rs, crates/cobaltite-java/src/CobolSql.java

T1051 did this for OpenESQL only (`connections_after`). Not looked at for Db2 and HiRDB, so whether there is a defect is not known. First run each case, then read the pages, then correct.

- Cases, Db2: CONNECT RESET; RELEASE of a name, CURRENT and ALL, which ends the connection only at the next COMMIT; DISCONNECT of a name, CURRENT and ALL. HiRDB: DISCONNECT, and COMMIT or ROLLBACK with RELEASE.
- After each: FETCH and CLOSE of a cursor which was open; OPEN again; EXECUTE of a statement prepared before; INSERT without a connection; SET CONNECTION to the ended one; a second connection whose cursors stay open.
- Defect: a row or SQLCODE 0 from `other-sql` where the page has an error. An error whose number no page tells is a point.
- Pages: Db2 for LUW SQL Reference and Db2 for z/OS SQL Reference, CONNECT, RELEASE, DISCONNECT, SET CONNECTION; HiRDB SQL Reference, DISCONNECT, COMMIT, ROLLBACK, and the UAP Development Guide.
- Ways: run, compiled, Java. Rows in design/cases, Affected in the guide of each product (en, zh, ja).

## Review 1 (RETURN)

Verdicts: **T0907 RETURN. T1051 RETURN. T1053 PASS BY READING, with points. T1021 (6d62cb777) PASS.**
Everything is by reading; I ran nothing. T0907, T1051 and T1053 have no compiled commit in what I read, so they still need one with its test counts.

T0907: RETURN
1. **Bug, wrong century without a word** (rest of old point 6). `clock_columns` (`crates/cobaltite-plsql/src/run.rs:1109`) stops at the first FROM. In `SELECT SYSTIMESTAMP FROM DUAL UNION ALL SELECT TS FROM T` the column counts as the clock, so a TS of 1924 passes in the default two-digit format. Return false when a set operator follows; add a row beside PID-041.
2. Old point 1 is open: the five red Oracle tests have no cause yet. Old points 2 to 5 and 7 to 9 are answered.
3. Doubt: without `connect`, territory formats are measured values ("No manual lists the values") used with no warning and no registered point. Needs your decision.
4. Doubt, minor: `tells_all` accepts `YYYY`, so a BC year in a column with a time zone loses its era.

T1051: RETURN (0 given where the pages have an error)
1. **Bug.** After `DISCONNECT ALL`, `SET CONNECTION A` takes 0 from `other-sql`, and `connections_after` makes A live again, so later statements get 0 and not -19701. yfj1742952516683: the name "must match the connection name specified in a previous CONNECT statement". ODBC refuses it (`to_odbc.rs:1505`). The guide's "until the next CONNECT or SET CONNECTION" is wrong too.
2. **Bug.** While another connection is left, a statement or OPEN `AT A` after `DISCONNECT A`, and DISCONNECT of an unknown name, get 0: only `Connections.none` is asked.
3. **Unsupported expected result.** `CONNECT A, CONNECT B, DISCONNECT B, DELETE` expects 0 in `statements_after_the_last_connection_ended...`. No page says which connection is current then; ODBC refuses it.
4. **Code against design.** CLOSE of a cursor ended by SYNCPOINT or DISCONNECT gets 0. The design page says FETCH and CLOSE are both refused; only FETCH is.
5. OES-048 (`unsettled`): a statement prepared before DISCONNECT still runs after a new CONNECT. It is neither refused nor registered; ODBC refuses it.
6. Evidence: USQ064 now also covers `other-sql`, but its record in `docs/evidence/sql.md` has manual pages only, no web search.

Right: cursors of other connections stay untouched, with and without AT; Rust and Java have the same rules. The commit of autocommit mode still marks cursors of every connection; that only refuses more.

T1053: PASS BY READING
NULL without an indicator agrees with wyi1742952484157: 0 without ANSI92ENTRY, -19425 with it, 22002 and SQLWARN2 in both; Rust and Java equal. No wrong result found. To correct:
1. The guide says an answer of its own decides, but with ANSI92ENTRY an explicit `sqlcode = 0` with a NULL still becomes -19425: `null_fetched` looks at `code == 0`, `rows_discarded` at `tells_code`. Correct one and test it.
2. Evidence: USQ084 now covers a NULL together with a cut, but its `searched` text lacks wyi1742952484157, and the new section of `sql.md` has no web search.
3. Your decision: -19519 is inferred from the Db2 mapping (rbd1742951809525); the SQLCODE page hqm1742952528237 does not list it. The docs say so, the run gives no warning.
4. Missing cases: FETCH into tables with a NULL in a middle row under ANSI92ENTRY; ANSI92ENTRY without a connection (-19701 or -19519).

T1021: PASS
All nine points of review 3 are answered, with case programs behind the MLT rows; the 203 of MLT-071 agrees with HRCLRHCALL74.
- `stands_in_for`: right. It is set only without a storage dialect (`main.rs:937`), and a named `--rules` replaces it. Tested both ways for ACU and ISO:2002. Projects have no ACU dialect.
- LIB-060: row and guide (en, zh, ja) agree on exit code 42. LIB-145: its case program has the Java refusal.
- Doubt, missed before: UCA042 to UCA044 rest on a web search "in English … no browser" (`docs/evidence/micro-focus.md`, `mf-library-text-logic`). The rule asks for a real browser in English, Japanese and Chinese. The `searched` text of UCA044 also omits HRCLRHCALL74 and 75. No wrong result: the default refuses.

**Not verified:** T0907 `stored.rs`, `oracle.rs`, `functions.rs` and `packages.rs` for the most part; zh and ja sentence by sentence; T1021's test counts, which I took from its task file.

## Review 2 (PASS)

Verdicts: T0907 (aaa3f319a) RETURN, one small point plus an open test state. T1051 PASS and T1053 PASS (1221a18fc), once their ODBC tests have run. All by reading; I compiled and ran nothing and changed no project file. Counts below are from the task files.

**T0907: RETURN**
1. **Valid nested code is refused, and the message is false there.** crates/cobaltite-plsql/src/run.rs:5196 refuses every bind in USING IN OUT, at any depth. In a block of EXECUTE IMMEDIATE the bind is not a host variable but the USING argument of the outer block.
   - Program: `DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE 'BEGIN EXECUTE IMMEDIATE ''BEGIN :B := :B || ''''!''''; END;'' USING IN OUT :A; END;' USING IN OUT V; :1 := V; END;`
   - It gets "a host variable in USING IN OUT … leaves the old one in the program", though V is a variable of the block, which is the remedy the message gives.
   - docs/evidence/plsql.md measured only a bind of the program. Measure the nested form on Oracle Free, then refuse only what was measured (or word it for the nested case). Add a row beside PID-051 and a test.
2. **Not ready by its tests** (from its Result):
   - The last change (FM with YY and RR) was never compiled.
   - `a_block_which_fails_leaves_nothing_as_in_the_database` and `conversions_by_the_formats_of_the_session_as_in_the_database` have never passed. 26 or so of the PID rows marked "ok" or "refused" rest on those two.
   - The interp, java and guide tests have not run since USING IN OUT was refused, and precheck.sh has not run.

Review 2 of T0907:
- Point 1 (UNION after SYSTIMESTAMP) is answered: PID-045.
- Point 2 (five red tests): four have a cause. `a_host_table_which_a_block_only_gives_values_t0656` passes unchanged and its cause is a guess. Watch it in the full run.
- Point 3 (territory formats) is answered by UPL004, refused by default, tested at its place and at `measured`.
- Point 4 (era) is answered: SYYYY is required, PID-046 and 047.

Notes on T0907:
- **For your decision:** the manual says a host variable in USING IN OUT gets the new value, and programs relied on that before. Refusing it because Oracle Free differs is the careful choice, and the guide tells old, new and remedy. It is not a registered point, so nobody can choose the manual's behaviour.
- An element of a host table, `USING IN OUT :1(2)`, still gets the new value (sessions.rs:759). I found no measurement for that form; measure it with point 1.
- `SET TRANSACTION` as the first statement of a block gets a savepoint before it (interpreted.rs, `Control::of`). Whether Oracle accepts that is shown only by the case "set transaction in a block", in one of the two tests not yet green.
- Savepoints, failed COMMIT, DDL in a block, ALTER SESSION (no commit) and private temporary tables read right.

**T1051: PASS.** All six points of review 1 are answered, in Rust and Java with the same rules:
- SET CONNECTION never revives an ended connection, and a missing name is USQ072, or -19702 for DISCONNECT and CONNECT RESET.
- After the current connection ends: USQ130. A statement prepared before the end: USQ131. Both are tested at the default, `measured` and `unguaranteed`.
- CLOSE of a cursor closed with its connection is refused, with a test. The compiled program is tested for five of these refusals.
- The web search is recorded, and says which engines did not answer. The guide tells old, new and remedy in English; zh and ja have the same points (I compared only the point numbers, not the sentences).
- Note: a statement which succeeds before the first CONNECT counts as another connection. After DISCONNECT of the only named one, the program then stops with USQ130 instead of getting -19701. This is documented (OES-046).

**T1053: PASS.** The points of its review are answered:
- An answer with `sqlcode = 0` keeps 0 with a NULL under ANSI92ENTRY.
- The cases of a NULL in a middle row and of no connection are there, and USQ084 names wyi1742952484157 and the web.
- -19519 stays inferred from the Db2 mapping. The guide says so.

**To run before the merge**
- T1051 and T1053: `tools/odbc-test.sh`. Without a driver the `through_odbc` tests skip and still pass, so grep for "Skipped".
- T0907: the commands in its Result, with both Oracle character sets.
- `returning_into_descriptor_10_17_10_18` was the one failure left in interp and in java. Its Result says the join tree corrects it; confirm it there.

Proposed line for cases.md: "A rule for a host variable in a PL/SQL block: does it also catch the binds of a nested EXECUTE IMMEDIATE, which are variables of the outer block?"
