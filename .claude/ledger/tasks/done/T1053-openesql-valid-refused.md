---
id: T1053
title: OpenESQL: forms whose result the page gives are refused: second OPEN, FETCH of an unopened cursor, NULL without an indicator, EXECUTE IMMEDIATE returning rows
short: OpenESQL：有结果却被拒绝的写法
state: merged
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-openesql-layers
branch: t0907-t1051-on-join (1221a18fc, with T1051)
depends: [T1051]
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 100
batch: 296
---

## Brief

Defect 5 of the audit T0901. The guide (three languages) and tests say that the page is silent on the second OPEN: wrong. Decision of the PM: a wrong column count and too long a text stay checks of the description, as they are mistakes in the answers the user wrote.

## Cases

design/cases/opentp1-openesql.tsv: OES-014, 015, 017, 024 to 027, 033, 049.

## Log

- SQLCODE of a FETCH of a cursor which is not open: not on pih1742952490398, but rbd1742951809525 has -19519 for -501 of Db2 (docs/evidence/sql.md).
- ODBCV3 (07005) is refused as an option already, so it needs nothing.
- Worktree is detached at a scratch commit of T1051's diff; the patch is the diff to it.
- 2026-12-29 11:10 Points of the review corrected, compiled and run without ODBC; time in T0907.
- 2026-12-29 11:42 Run on 1221a18fc: see the log of T0907, 11:20. ODBC is still to run: commands in T0907, 5.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 09:22-09:34

## Result

Blocked with T1051 (same commit 1221a18fc and patch, same tests run and not run: see its Result).

- With ANSI92ENTRY: second OPEN -19516/07005, FETCH of a cursor not open -19519/24000. FETCH of a NULL without an indicator 0 or -19425, 22002, SQLWARN2. EXECUTE IMMEDIATE with rows +1.
- Corrected after the review: an answer which tells `sqlcode = 0` keeps it with a NULL under ANSI92ENTRY; cases of a NULL in a middle row and without a connection; USQ084 `searched` with wyi1742952484157 and the web search.
- Compiled programs refuse the FETCH of such a NULL: they cannot mark the host variable.
- Affected: docs/using/input/openesql.md, "Errors of cursors, NULL and EXECUTE IMMEDIATE" (en, zh, ja).
- Open: FETCH and CLOSE of a cursor not open without ANSI92ENTRY stay refused (no page); SELECT INTO of a NULL without an indicator too.

## Notes for others

## Review 1 (PASS)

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
