---
id: T0570
title: "PL/SQL interpreter text_bind does not follow the T0551 bind sizes: values of 24573-32767 bytes differ from the database path"
short: PL/SQL 绑定长度
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 89
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0570-plsql-bind-sizes
branch: t0570-plsql-bind-sizes
depends: T0551 T0571
claims: crates/cobaltite-description/src/sql/interpreted.rs (text_bind)
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result "Open"). Make interpreted.rs text_bind use the same sizes as the database path (T0551), or refuse where they would differ; add a case between 24573 and 32767 bytes. Tests naming the manual page; Oracle runs with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run or refusing "not yet" before running; docs en/zh/ja.

## Time
- 2026-12-29 00:11 → 2026-12-29 01:50 procobol-engineer (T0659 and T0570 in one session of 99 min: 59 here)
- 2026-12-29 01:53 → 2026-12-29 02:34 procobol-engineer (the return, partly beside T0906: 30 here)

## Log

- 2026-12-25 pm: created from the T0551 report.
- 2026-12-29 00:32 procobol-engineer: case table in T0659 (## Cases). The sizes of the database path hold for the interpreter too, measured in both sets; a LONG (over 32767 bytes) differs, to be refused. Host tables are included (interpreters.md names T0570 for them).
- 2026-12-29 01:50 procobol-engineer: to review. precheck of efce98b1c (the same tree as f4a2f1632) ok; Oracle: 16/16 of oracle.rs, 4/4 of oracle_sjis.rs, by_oracle in both sets, the T0570 tests.
- 2026-12-29 01:53 rules-reviewer: RETURN (first review, a762258d7): a text over 32767 bytes in the database set runs where Oracle gives ORA-01460; host tables at an unmeasured database are not refused; the USQ056 cut of a host table has no program test; guide, design page and three case rows.
- 2026-12-29 02:34 procobol-engineer: the return answered beside the points of Review 1, commit e5514dcee; precheck ok; Oracle: description 11/11, cli 14/14.

## Result

The interpreter sizes texts and elements of host tables as the database path (sql/sizes.rs, shared), at NLS_LANG in 6 sets and both databases. Binds of a block of EXECUTE IMMEDIATE have the length of their variables. A value which goes with more than 32767 bytes is refused before the block. Commits a762258d7, 589ab591d; tip e5514dcee. Cases: design/cases/plsql-binds.tsv.

## Notes for others

- Open, not of this task: elements of a host table bound as CHAR (EXEC SQL VAR ... STRING or CHARZ, no CHARF) with more than 2000 characters, or as long a declared length, where NLS_LANG and the database differ. With `plsql = "database"` Oracle Free gives other lengths and no error (NLS_LANG AL32UTF8 at JA16SJIS: LENGTH 2976 for 3000 characters). The interpreter keeps the right length.
- Programs which stop now, interpreter only: a text from 32765 bytes (AL32UTF8), 32767 (JA16SJIS, UTF8, EUC), 32768 (US7ASCII) or a RAW from 32768 in a block or CALL; an element of a host table longer than the largest bind. In the guide, with `plsql = "database"`.
- Interpreter against Oracle, not of this task: a host variable which is NULL, in `USING IN OUT :1` of a block of EXECUTE IMMEDIATE, stays NULL in Oracle whatever the block gives it; the interpreter gives the value.
- Interpreter beside the database with NLS_LANG US7ASCII refuses `:1 := SYSDATE`; Oracle gives 9 bytes.
- National binds have a fixed NVARCHAR2(8191) in the interpreter, the database path sizes them to the value.
- The Oracle size tests take about 4 minutes under load.

## Review 1 (RETURN, a762258d7; T0659 only for 6 and 7)

`interpreted.rs`, `sizes.rs`: crates/cobaltite-description/src/sql/; `run.rs`: crates/cobaltite-plsql/src/.

1. interpreted.rs:765-795 `bind_sizes`: only the bytes of the client are checked. NLS_LANG JA16SJIS, database AL32UTF8, PICX=VARCHAR2, `H PIC X(10923) VALUE ALL X"B1"`, `BEGIN :N := LENGTH(:H); END;` (32769 bytes in the database): the database path gives ORA-01460 (pinned in oracle.rs `gave`, "BLK", "B1", 10923), Java refuses (`convertedOver`), the interpreter gives 10923. Refuse before the block; row and test; measure elements of host tables too.
   - Answer: `grown()` in `bind_sizes` refuses a text, CHARF or element before the block (ORA-01460 at the database); PLB-023, tests `a_text_which_grows_over_32767_bytes_by_the_interpreter_guid_2a4c92cd` and `a_text_which_grows_over_32767_bytes_in_the_set_of_the_database_t0570`.
2. interpreted.rs:1181 `texts` for `text_given_unsized`: looks only at `Bound::One`. JA16EUC both, `BT PIC X(9000) OCCURS 2`, `:BT(1) := RPAD('a', 8001);`: ORA-06502, the database path binds 24000. The README says such a block is refused.
   - Answer: `texts` counts host tables of VARCHAR2 and CHAR; refused before the block; PLB-025.
3. interpreted.rs:822 `text_given_cut` for elements: a new place of USQ056 that no program reaches: test at the default and with `measured` (US7ASCII, `BT PIC X(8000) OCCURS 2`, RPAD 8001). docs/unspecified-behaviour.md:1017 tells only the database path for tables.
   - Answer: `a_text_bind_cut_in_a_host_table_usq056`, at the default and measured; unspecified-behaviour.md tells the interpreter as well.
4. interpreters.md:294-306 (zh, ja): too long host-table elements stop now also when only read (AL32UTF8, `BT PIC X(40000) OCCURS 2`); say so, and that `plsql = "database"` refuses them too: shorter elements.
   - Answer: interpreters.md (en, zh, ja) has a list of the refusals, that `plsql = "database"` refuses the long element too, and what to do.
5. run.rs:10752 `target_type`: `R.F` has its type for every INTO now (`SELECT SYSDATE INTO R.D`): tests and a row, also for a field which is a record.
   - Answer: cases in crates/cobaltite-plsql/tests/cases/rowtype.toml, PLB-026 and PLB-027. INTO a field which is a record was refused at compile (PLS-00201), which was wrong before this task too: corrected in run.rs (`is_part`).
6. plsql-binds.tsv: PLB022 INSERT results not in the test nor in docs/evidence/sql.md; PLB015 `java` yes but its test is in NOT_YET (`an_element_of_a_host_table_sized_to_it_t0569` runs Java); PLB014, 015 `compiled` yes, but the tests run no compiled program.
   - Answer: the table has the format of T0873, ids PLB-001 to PLB-028. PLB-022: the INSERT is in the test and the evidence (ORA-12899). `compiled` is `read` where no test runs a compiled program; PLB-015 `java` is by the test which runs Java.
7. `design/<area>.md` missing: the page plsql-interpreter.md comes with T0873; add the section there or a page of its own.
   - Answer: own page design/plsql-binds.md.
Doubts: run.rs:10391 USING OUT of a RAW(20) variable has 32767 bytes inside: measure or name as open. docs/evidence/sql.md quotes 10.2, 4-6 as "Oracle assumes"; the page has "Oracle9i assumes".
- Answer: measured. USING OUT of a RAW variable has the bytes of the variable, and a parameter OUT of RAW the length of its argument; both now so (PLB-019, PLB-028). The quote is corrected to "Oracle9i assumes".

## Review 2 (PASS)

T0570 PASS, T0659 PASS (second review, tip e5514dcee, correction 589ab591d)

**Before the merge:** nothing in the code. The task files give no test counts for 589ab591d or e5514dcee; the last logged precheck is of efce98b1c. Get the author's precheck block for the tip, or let the merge test cover it.

**Review 1:** points 1 to 7 are met, each with a test at its place. Both doubts are answered: RAW of USING is measured, and the "Oracle9i" quote is corrected. en, zh and ja changed together.

**Tests I ran on e5514dcee, 0 failed:**
- cobaltite-plsql: all 76.
- cobaltite-interp `sql`: filters `usq056` 3, `by_the_interpreter` 11.
- cobaltite-description with both Oracle databases: 9, including `cases_of_plsql_by_oracle` and the T0570 tests.
- Not run by me: precheck, cobaltite-java, and `oracle.rs` / `oracle_sjis.rs` of the CLI.

**Probe:** 29 more blocks on Oracle Free (AL32UTF8) beside the interpreter, comparing result or error code, not message text. They cover fields of INTO (BULK COLLECT, constant, NOT NULL, loop record, labelled, nested) and RAW in USING and parameters. 26 gave the same; in the other 3 the interpreter refuses (point 4).

**May follow:**
1. `crates/cobaltite-description/src/sql/interpreted.rs:767`: `grown` runs before the LONG check, so one length gets a wrong message (confirmed).
   - Program: NLS_LANG JA16SJIS, database AL32UTF8, PICX=VARCHAR2, `H PIC X(32767) VALUE ALL X"B1"`, `BEGIN IF LENGTH(:H) > 1 THEN :N := 3; END IF; END;`.
   - Oracle runs it (N = 3), because the bind is a LONG. The interpreter says "Oracle refuses the bind (ORA-01460)" and does not name `plsql = "database"`, which would run it.
   - Refusing is right, only the text is wrong. 32766 bytes is correct (ORA-01460). Fix: do the LONG check first, and add a test at 32767.
2. `crates/cobaltite-plsql/src/run.rs:4929`, `:5933`, `:6654`: BULK COLLECT INTO a field that is a collection now runs, but no test or row of `design/cases/plsql-binds.tsv` has it.
   - Example: `SELECT ID BULK COLLECT INTO V.l`, also with FETCH and RETURNING. All three equal Oracle in my probe.
   - A constant record (`INTO C.a`, ORA-06550) and a NOT NULL field (ORA-06502) also have no test; both equal Oracle.
   - Add these to PLB-026 / PLB-027.
3. `design/cases/plsql-binds.tsv`: `read` is not a value in this branch's `design/README.md`; it comes with T0873. By T0873's rule a `refused` row needs one `yes`, and PLB-016 has none (`no`, `no`, `n/a`).
4. Refusals where Oracle answers; I did not check whether main does the same:
   - `USING IN OUT V(1)`, an element of a PL/SQL table of RAW.
   - `BULK COLLECT INTO V.a` with a scalar field, where Oracle gives ORA-06550.

**Proposed line for `cases.md`:** "Two size checks one after the other (client set, database set): a value that is over both limits gets the message of the right one."

**Machine i-066288a22ad88002b:** I once sourced `tools/oracle-db.sh` there by mistake. It ended with 125, and both Oracle containers were still up afterwards. My own folders there and here are deleted; the worktree is unchanged.

Needs: none
