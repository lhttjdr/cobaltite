---
id: T1051
title: OpenESQL with the answers of a description: cursors stay open after DISCONNECT, CONNECT RESET and COMMIT RELEASE, FETCH gives rows with SQLCODE 0
short: OpenESQL：断开连接后游标仍可取数
state: running
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1051-openesql-cursors
branch: t1051-openesql-cursors
depends: []
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 80
batch: 294
---

## Brief

Defects 1 and 4 of the audit T0901 (tasks/T0901-*.md, design/cases/opentp1-openesql.tsv): also RESET CONNECTION, SYNCPOINT, AT DB1 COMMIT with DB1 current, a false -19516; other-sql gives 0 to EXECUTE after DISCONNECT ALL, to too few host variables, to PREPARE of SELECT INTO. Run, compiled and Java; Affected in the guide.

## Cases

In the worktree, design/cases/opentp1-openesql.tsv: OES-001 to OES-012, OES-034, OES-035 (from the audit, now ok or refused), and new OES-044 to OES-048.

## Log

- 2026-12-29 08:56 Code (Rust, Java), tests, compiled case, tables, design page and guide written; nothing compiled or run (no machine). Patch: ~/.cobaltite/patches/batch294/t1051.patch on 6392beb6e.

## Time

- 2026-12-29 08:44-08:56

## Result

Not compiled, not run. Left: cargo check, `-p cobaltite-interp --test sql`, `-p cobaltite-java`, compile case `sql-connections-mf`, `-p cobaltite-rules`, precheck; then commit.

- New `crates/cobaltite-description/src/sql/connections.rs` (`Connections`, `connections_after`, `without_an_answer`); the same in CobolSql.java.
- The audit's -19313 and -19199 are the existing point USQ064 instead, as no page says when they come: refused by default, now with `other-sql` too.
- `closes_cursors` compares connections for ODBC as well (shared code); the ODBC tests need a run.
- On koopa-rs-join-sql-294 three places conflict: sql.rs (new Session field), sql/variables.rs (`Open {`), CobolSql.java (`Open` fields). All are added lines: keep both sides.
- Affected: docs/using/input/openesql.md, "Connections, cursors and other-sql" (en, zh, ja).
- Open: OES-048, a statement prepared before DISCONNECT is still executed after a new CONNECT (ODBC refuses it). Not looked at: the same cursor defect with CONNECT RESET and RELEASE of Db2, and DISCONNECT of HiRDB.

## Notes for others

- For a task: OES-048. With the answers of a description a statement prepared before DISCONNECT is still executed after a new CONNECT; through ODBC it is refused as not prepared. PREPARE jmt1742952515913 and DISCONNECT iij1742952484981 (ED 12.0) are to be searched for what holds.
- For a task: Db2 with the answers of a description. CONNECT RESET and RELEASE end a connection; whether the cursors of it stay open in the run was not looked at (`connections_after` is for OpenESQL only).
- For a task: HiRDB with the answers of a description. DISCONNECT, the same question, not looked at.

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
