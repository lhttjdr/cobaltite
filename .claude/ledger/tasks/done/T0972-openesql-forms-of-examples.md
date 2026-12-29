---
id: T0972
title: OpenESQL - forms which the examples show and we refuse: FOR READ ONLY of a prepared cursor, INCLUDE sqlca in lower case, CALL f INTO
short: OpenESQL 示例写法被拒绝
state: merged
priority: high
size: S
estimate_h: 3
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0970-openesql-forms
branch: t0970-openesql-forms
depends: []
claims: [OpenESQL grammar and INCLUDE]
progress: 100
commits: [9e17b6ef0]
batch: 296
---

## Brief

NEW-PREPARED-CURSOR-READ-ONLY (dbdyna.htm, vrs1742952484075), NEW-INCLUDE-SQLCA-LOWER (GUID-0BEAA445, no platform set), NEW-CALL-INTO-OPENESQL (from VC 12.0, iaq1742951816041). Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Cases

| # | Case | Result |
|---|---|---|
| 1 | `DECLARE c1 SCROLL CURSOR FOR dsql2 FOR READ ONLY` (dbdyna) | opens and fetches as without |
| 2 | `... FOR UPDATE [OF columns]` (vrs1742952484075) | updatable cursor |
| 3 | 1 and 2 with another precompiler | refused, of OpenESQL |
| 4 | `INCLUDE sqlca` with no platform, unix, windows (GUID-0BEAA445, rfw1742951802437) | the built-in SQLCA |
| 5 | An own `sqlca.cpy` in a folder before | that one |
| 6 | `CALL f (:X) INTO :Y` (iaq1742951816041) | stays refused: PROCOB (iwp1742952484631 of 12.0) "Supports the Pro*COBOL syntax for calling database functions", needs DBMAN=ADO, .NET only; the message says so |

## Log

- 2026-12-29 14:52: in 9e17b6ef0 (branch sql-tree-295, the joined SQL tree with main f8c6d4dc7), checked, tested and green: precheck, golden full, Oracle at AL32UTF8 and JA16SJIS, ODBC. Waits for the batch.
- 2026-12-29 12:03 Written together with T0970 (same worktree, one patch); not compiled, no test run. Test commands: T0970, Result.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:36 → 12:03 docs-writer

## Result
Patch and test commands: T0970, Result. Blocked: needs a machine.

- `FOR READ ONLY` and `FOR UPDATE [OF ...]` behind a prepared statement; `INCLUDE sqlca` in either case on every platform.
- `CALL f INTO` stays refused with OpenESQL: it is for the directive PROCOB, "Applies to .NET applications only" (iwp1742952484631, iaq1742951816041 of Visual COBOL 12.0). The message says so.
- Affected: none, as these forms were refused.

## Notes for others

## Review 1 (PASS)

**T0970: RETURN (two small points). T0972: PASS. T0971: PASS, all four points are answered.**
By reading only; none of the three was compiled or run. I ran main's older binary on small programs to see what is refused today.

T0970: RETURN

1. **TIMESTAMP with DB2 ECM is refused, and the reason given is false.**
   - Program: `--dialect MF --sql db2`, `01 TS SQL TYPE IS TIMESTAMP.`, `EXEC SQL SELECT A INTO :TS FROM T END-EXEC`.
   - Page: ymh1742952528027 says "OpenESQL **and DB2 ECM** only". goy1742952541121 lists `timestamp2 SQL TYPE IS TIMESTAMP` under "OpenESQL and DB2 ECM", beside `PIC X(29)`.
   - Place: `value` in `expanded`, `crates/cobaltite-ir/src/sql.rs` (~2912). It refuses every type of `sql_form_kind` when `open_esql` is none, with "that is a type of OpenESQL".
   - `docs/using/input/openesql.md` (section "SQL types of text, dates and times") and its zh and ja copies (line 121) say that all of them are "OpenESQL only". The design page itself quotes the page correctly.
   - The test `sql_types_of_open_esql_without_it_…` and OST-006 fix this refusal for TIMESTAMP, but only with no precompiler given.
   - Needed: with DB2, TIMESTAMP is a plain `PIC X(29)` host variable. Add a test and a row, and correct the sentence in three languages. Nothing is lost against today: main refuses it too ("the length of R is not known").

2. **TIME-RECORD from a `TIME` column of SQL Server is refused with a false reason.**
   - Program: `kind = "sqlserver"`, column `T TIME` (default scale 7), `SELECT T INTO :RT`, `RT SQL TYPE IS TIME-RECORD`.
   - `ColumnKind::of_sql_type` (`sql/odbc.rs` ~983) has no -154 (SQL_SS_TIME2), so the column is `Text`, and the driver gives `13:05:09.0000000`.
   - `records::received` returns `None` for any `.` in a time. The message is then "no page says what a record gets for a value which is not of its type", though it is a time.
   - The Java copy (`recordReceived`) has the same rule. It is not reached there yet, as Java has no ODBC.
   - Needed: take a fraction of zeros in both. Keep refusing one which is not 0, but with a message that names the fraction. A unit test in `records.rs` is enough.
   - The path in our code is read; the driver's text is from my knowledge of ODBC, not measured.

**Your questions**
- **Layouts:** all 11 types equal their pages (picture, sign, COMP-5, order, level 03). Level 49 under a deeper item is ours, and the comments say so for the types that had it before.
- **Dialect:** the short form `SQL DATE` is `%only(MF)`. Pro*COBOL and Db2 for z/OS programs keep the gap, with a test. A typedef called SQL stays one, with a test.
- **Versions:** there is no gate by release. The -OFFSET types are taken for older MF versions too (note only).
- **Run, compiled, Java:** Rust and Java are equal line by line. The compiled way is tested for DATE, TIMESTAMP-RECORD and DATE-RECORD only; the other rows honestly say `read`.
- **USQ135:** right as a point. It is tested at its place at the default and at `unguaranteed`, and in the registry at `measured`.
- **USQ136:** right without a value. It is tested at the default and at `unguaranteed`.
- **OST-025:** does not hold it up. The refusals sit in `set_record`, which the answers reach with a test. But PostgreSQL can test the fraction with one more SELECT in `sql_types_through_odbc_…`, before its UPDATE sets the fraction to 0. I would add it now. The offset through ODBC then stays `no-test`.
- **"Affected: none":** right. The older binary refuses such declarations, and also `include sqlca` with an own `SQLCA.cpy`.

**Notes**
- The evidence for USQ135 and USQ136 says that the web was not searched at all. The rule asks for that before a point is registered, so this is the same PM decision as for USQ134.
- No case has a record or CHAR-VARYING with OCCURS (a host table). By reading, `occurrence` keeps the form.

T0972: PASS
- `FOR READ ONLY` and `FOR UPDATE [OF …]` after a prepared statement follow vrs1742952484075. They are refused with another precompiler, with a test. The older binary already refuses that form in every dialect, so nothing is lost.
- A conflict between DECLARE and the prepared text is refused at OPEN through ODBC, with a test. With the answers of a description it is not noticed (note only).
- `INCLUDE sqlca` in either case applies to our own folders only, and an own `sqlca.cpy` comes first.

T0971: PASS (only the four points)
1. **`EXECUTE IMMEDIATE BEGIN …` / `DECLARE …`:** taken for Pro*COBOL and refused for the others. It has interp and dataflow tests and PST-370, and the guide is corrected in three languages. An item named `BEGIN-T` stays a host variable, with a test.
2. **The last `;`:** the expected text ends in `END`, and the design page says that the `;` is added for the database.
3. **USQ134:** the message, guide and unspecified-behaviour rest on E-30. The evidence and `sql.toml` name both readings of 9-11. The evidence says that no real browser was connected, which stays your decision.
4. **Block with a table beside a single item:** now run at `unguaranteed`, once, with `AA` and `5`.

To run and to merge
- **T0970/T0972:** parser `openesql`, semantics `model`, cobol `built_in_copybooks`, rules `unspecified_sql`, interp `sql`, Java `sql`, `compile.rs`, the ODBC tests with PostgreSQL, then golden full (`Cobol.kg` and `SQL.kg` changed).
- **T0971:** interp `sql`, semantics `dataflow`, PST-362 to PST-370 at Oracle, then golden full.
- **Merging both:** `unspecified_sql.rs` conflicts. The number of points is 89 in one and 98 in the other, and the lists of codes differ. Count them again after the merge.

**Proposed line for `cases.md`:** "A family of types or options with one 'only for X' note: read the note of each member. One may name a second product (TIMESTAMP: OpenESQL and DB2 ECM)."
