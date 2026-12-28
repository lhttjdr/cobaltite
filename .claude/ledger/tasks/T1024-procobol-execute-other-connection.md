---
id: T1024
title: Pro*COBOL: EXECUTE of a prepared INSERT, UPDATE or DELETE at another connection than its PREPARE
short: Pro*COBOL：换连接执行已准备语句
state: blocked
priority: high
size: S
estimate_h: 3
owner: docs-writer
worktree: ../koopa-rs-t1024-execute-other-connection
branch: t1024-execute-other-connection
depends: [T0933]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 25
actual_min: 9
batch: 294
---

## Brief

It runs at the other connection today, without a word; no page supports it, and one web report has SQL-02122. Decision of the PM: a registered point, refused by default, at unguaranteed it runs there with a warning; the same for OPEN of a query prepared elsewhere, if T0933 does not have it. Rows with AT :host-variable changed between, DECLARE STATEMENT AT, contexts; run, compiled and Java; Affected with a tested example.

## Cases

G = Pro*COBOL Programmer's Guide 10.2. All rows: run, compiled and Java alike, with a database and with answers. Ids are provisional (T0933 ends at PST-220). Search: docs/evidence/README.md in the worktree, two sections, not committed.

**A. Another connection than the PREPARE: new point USQ124**, unknown, ORACLE, levels refuse (default) and unguaranteed `there` (runs at the connection of the EXECUTE, with the warning). T0933 has only data definition statements (refused at each level: stays) and SQL-02122 of a cursor which is open elsewhere (stays, and is asked first).

- A01 AT :DB of DECLARE STATEMENT; PREPARE of an INSERT, :DB changed, EXECUTE | refused where it runs, nothing is executed at either connection; at unguaranteed the row is at the second one (G 3-6, 9-21: AT tells where the statement is executed; silent on a change)
- A02 the same with UPDATE, DELETE, MERGE, a block with USING, CALL | as A01
- A03 OPEN of a cursor for a prepared query, never opened or closed | as A01; at unguaranteed the rows of the second. SQL-02122 is only of a cursor "currently open" (Error Messages 19, 154-3)
- A04 the same cursor open at the first connection | SQL-02122 (PST-122), MODE=ANSI refused (PST-192): no change
- A05 OPEN of a cursor for a prepared INSERT (T0933: it executes) | as A01
- A06 DESCRIBE (SELECT LIST, BIND VARIABLES, ANSI, SQLDA) after the change | as A01
- A07 PREPARE S without AT, then EXEC SQL AT DB1 EXECUTE S; AT DB1 PREPARE, AT DB2 EXECUTE | as A01. G 3-6: these statements "never use the AT clause", main accepts it: whether to refuse the AT itself is no part of this
- A08 a cursor declared AT DB1 for a statement without DECLARE STATEMENT, PREPARE good at the default connection, OPEN | as A01 (PST-214 has it where the PREPARE fails). Runs on main today
- A09 :DB changed and changed back before EXECUTE; "db1" and "DB1"; trailing spaces | runs, no point
- A10 PREPARE again at the second connection, then EXECUTE | runs there, no point
- A11 the default connection and a named one to the same database and user | another connection: as A01
- A12 the PREPARE ended with an error, then the change | ORA-01003 (PST-185): asked first
- A13 no CONNECT at the second connection, or RELEASE there | refused by USQ124 first; at unguaranteed what the connection gives (ORA-01012, USQ067)
- A14 RELEASE at the first connection, EXECUTE at the second | USQ067/freed as today: asked first
- A15 PREPARE in one runtime context, EXECUTE in another | no change: each context has its own statements (PST-209)
- A16 EXECUTE in a contained program, :DB changed there | as A01
- A17 WHENEVER SQLERROR CONTINUE or GO TO at A01 | the run stops all the same: a refusal is no SQLCODE
- A18 a data definition statement | refused at each level (PST-202, PST-203): no change, not USQ124
- A19 OpenESQL (USQ065), Db2, HiRDB | do not reach it
- A20 check, lint, graph, `cobaltite sql` | does not apply: the value of the host variable is known only in the run

**B. After COMMIT or ROLLBACK with MODE=ANSI: new point USQ125**, unknown, ORACLE. The guide implies a new PREPARE (G 9-10) and tells no error. Levels refuse (default) and `measured`: executes, if the database keeps a parsed statement over a COMMIT (B20). Without that measurement `unguaranteed`.

- B01 PREPARE of an INSERT, EXECUTE, COMMIT, EXECUTE | the second EXECUTE is refused where it runs; what was committed stays; at measured both rows are there (G 9-10)
- B02 the same with ROLLBACK, COMMIT WORK, UPDATE, DELETE, a block, CALL | as B01
- B03 PREPARE, COMMIT, first EXECUTE | as B01
- B04 PREPARE again after each COMMIT, in a loop | runs, no point: the remedy of the message and the example of the guide
- B05 EXECUTE IMMEDIATE and static statements in the same loop | run: not prepared by the program
- B06 MODE=ORACLE (default), ANSI13, ANSI14, ISO13, ISO14 | run, no point: the page names only MODE=ANSI. To decide: T0933 asks USQ122 with ANSI14 too
- B07 MODE=ISO | as B01 (the same as ANSI, G 14-22)
- B08 MODE=ANSI with CLOSE_ON_COMMIT=NO | as B01: the sentence is of MODE
- B09 OPEN of a cursor for a prepared query after COMMIT, without PREPARE | runs, no point: the sentence is of Method 2 only; G E-55 "prepared only once, but can be executed any number of times", C-6. To decide: the brief of the PM has queries in it
- B10 OPEN of a cursor for a prepared INSERT after COMMIT, DESCRIBE after COMMIT | run, as B09
- B11 ROLLBACK TO SAVEPOINT, COMMIT FORCE, a COMMIT with an error | end no transaction: run
- B12 COMMIT AT another connection than that of the statement | run
- B13 a data definition statement between, static, EXECUTE IMMEDIATE or by PREPARE | as B01: "issues an implicit COMMIT statement before and after" (G E-57)
- B14 COMMIT in a block of PL/SQL between | runs: ours, the page names the statements COMMIT and ROLLBACK. To decide
- B15 COMMIT in a called program, of MODE=ORACLE | as B01: the MODE of the program with the EXECUTE counts
- B16 COMMIT RELEASE, CONNECT, EXECUTE | no change: freed at every MODE
- B17 a prepared data definition statement | USQ122, no change (PST-210)
- B18 a release before 8.1.5 (`oracle.release` 8.0) | runs, no point: 8.0.3, 8.0.5 and 8.1.5 have the sentence without MODE. 8.1.5 and 8.1.6 are one number (801) here: as B01
- B19 both points at one EXECUTE | USQ124 is asked first, one message
- B20 to measure on Oracle Database Free, by OCI and DBMS_SQL: PREPARE, EXECUTE, COMMIT, EXECUTE of the parsed statement; INSERT, UPDATE, block
- B21 RELEASE_CURSOR=YES, two EXECUTE after one PREPARE | "has to be prepared again before each execution" (G 9-4), and no error told either. Runs today: the option is checked and not used. Not in the brief; proposal: a task of its own, as the option changes inline between statements

**Told in the guide** (en, zh, ja): docs/using/input/databases.md, "PREPARE", table "Programs this changes": two rows (A01, B01) with the message, the remedy and an example of tests/oracle-statements each; procobol-options.md at MODE. Affected: programs of B01 stop at the first EXECUTE after a COMMIT, common in loops; those of A01, A05 to A08 stop, rare.

## Log
- 2026-12-29 Search done and written into docs/evidence/README.md of the worktree (unstaged, over T0933's staged patch). Pages found online: ~/.cobaltite/patches/batch294/t1024/pages, for `reference/` with the code. Case table written; waits for its review.

## Time
- 2026-12-29 08:08 → 08:16, docs-writer (with the correction of T0939 and T1028 between)

## Result

## Notes for others

### Added (PM, 2026-12-29)

MODE=ANSI: page 9-10 implies that every prepared statement needs a new PREPARE after COMMIT. A prepared INSERT, UPDATE, DELETE or query still runs then, without a word. Search the guides of all versions (RELEASE_CURSOR, HOLD_CURSOR, CLOSE_ON_COMMIT, the sample programs) first; what stays open gets a point of its own, not USQ122, since such programs run in loops with COMMIT.
