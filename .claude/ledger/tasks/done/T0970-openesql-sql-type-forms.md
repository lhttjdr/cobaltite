---
id: T0970
title: OpenESQL - SQL TYPE IS CHAR, CHAR-VARYING, LONG-VARCHAR, DATE, TIME, TIMESTAMP and the -RECORD forms are refused
short: OpenESQL 的 SQL TYPE 各形式
state: merged
priority: high
size: S
estimate_h: 4
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0970-openesql-forms
branch: t0970-openesql-forms
depends: []
claims: [sql_type in crates/cobaltite-sql or ir]
progress: 100
commits: [9e17b6ef0]
batch: 296
---

## Brief

NEW-SQLTYPE-OPENESQL: copybooks of MDCLGEN use these forms; we say "something is missing here". VC 12.0 gives each expansion (igx1742952527848: DATE is PIC X(10)). Since which release: research. One case for each type with its generated items, run, compiled, Java. Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Cases

Pages of Visual COBOL 12.0: szi1742952543271 CHAR, vae1742952543366 CHAR-VARYING, nlr1742952543465 LONG-VARCHAR, igx1742952527848 DATE, ick1742952543825 DATE-RECORD, wjt1742952527946 TIME, guj1742952543923 TIME-RECORD, ymh1742952528027 TIMESTAMP, rkz1742952528124 TIMESTAMP-RECORD, jvj1742952544020 TIMESTAMP-OFFSET, iht1742952544101 TIMESTAMP-OFFSET-RECORD. Before: dbdtyp of Server Express 2.2 SP1 to 5.1 WP2.

| # | Case | Result |
|---|---|---|
| 1 | Generated items of each type at level 01 | as "generates" of its page |
| 2 | The same under a level 03 or deeper | elementary types: the item itself; groups: parts at 49 |
| 3 | `SQL DATE`, `SQL TYPE DATE`, `SQL TYPE IS DATE` | the same (TYPE and IS optional, dbdtyp) |
| 4 | A typedef called SQL; the types with Pro*COBOL, `SQL TYPE IS DATE` with another precompiler | as before; a gap |
| 5 | CHAR-VARYING sent | trailing spaces off, one kept if all are spaces, whatever PICXBINDING |
| 6 | CHAR sent and received | as PIC X |
| 7 | LONG-VARCHAR sent, received | the text of its length; the length is set |
| 8 | DATE, TIME, TIMESTAMP sent in the format of DATE, TIME, TSTAMPSEP | as ISO, without DETECTDATE |
| 9 | DATE, TIME, TIMESTAMP received | as PIC X |
| 10 | -RECORD sent | text in ISO; the fraction left justified (678000000 is .678) |
| 11 | -RECORD sent with month 13 | stops, names the item |
| 12 | -RECORD received | its parts; a record in a group host variable is one host variable |
| 13 | A fraction which is not 0 received in a -RECORD | "right justified", of how many digits is not told: point USQ135 |
| 14 | TIMESTAMP-OFFSET sent, received | the text `yyyy-mm-dd hh:mm:ss[.f] +hh:mm` |
| 15 | TIMESTAMP-OFFSET-RECORD, the hour and minutes of different sign sent; a negative offset with minutes received | refused; the sign of -tz-min is not told |
| 16 | The same through ODBC | texts to the driver; -RECORD received by its parts |
| 17 | NULL received, indicator | the parts stay, the indicator is -1 |

## Log

- 2026-12-29 14:52: in 9e17b6ef0 (branch sql-tree-295, the joined SQL tree with main f8c6d4dc7), checked, tested and green: precheck, golden full, Oracle at AL32UTF8 and JA16SJIS, ODBC. Waits for the batch.
- 2026-12-29 12:03 Code, tests, docs and design written together with T0972, staged in the worktree, not committed. Not compiled and no test run, as there is no machine. precheck text and javac printed nothing.

- 2026-12-29 12:13 Review, two points and OST-025 done (staged, not compiled; precheck text and javac clean): TIMESTAMP without OpenESQL is a PIC X(29) host variable (OST-034); a time with a fraction of zeros goes into a TIME-RECORD, another is refused by a message which names it (OST-035, OST-036); USQ135 through ODBC (OST-025). Points after joining T0970 and T0971: 99, or 100 while USQ132 is still there.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:36 → 12:03 docs-writer

## Result
2026-12-29 12:24 On the joined SQL tree (koopa-rs-join-sql5-295, tree b9e9ec7e6, left as it is) with T0970, T0971, T0972: worktree ../koopa-rs-t0971-check at f954b0efc, all staged (tree 2434aee16), nothing compiled with cargo. Patches in ~/.cobaltite/patches/batch295/join-sql5-t0970-t0971/: 1-t0971-on-join-sql5.patch, 2-t0970-t0972-on-1.patch, or all-on-f954b0efc.patch for the whole tree. They replace the single patches of the task. 99 points, no USQ132; sql.toml, Unspecified.java, inventory and the tables in en, zh, ja agree; the tests of both sides are all there; javac and precheck text clean.

Patch: /home/demo/.cobaltite/patches/batch295/t0970/t0970-t0972-on-569d9b11d-3.patch (T0972 included; replaces -2). Blocked: needs a machine.

- The types of OpenESQL of text, dates and times make their items and are host variables with OpenESQL (run, compiled, Java; through ODBC run and compiled). Design: design/openesql-sql-types.md, rows OST-001 to OST-032.
- New points USQ135 (fraction of a record; unguaranteed: digits-of-the-value) and USQ136 (minutes of an offset before UTC; unguaranteed: sign-of-the-hour, after SQL_SS_TIMESTAMPOFFSET_STRUCT). The web search is in docs/evidence/sql.md.
- Affected: none, as these declarations were reported as not understood.

Tests, in this order (pool):

```
cargo check --locked --workspace --tests
cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified_sql --test design_cases --test manual_pages --test every_form
cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-parser -p cobaltite-semantics -p cobaltite-cobol -p cobaltite-copybooks -p cobaltite-description -p cobaltite-ir
cargo test --locked --no-fail-fast -p cobaltite-interp --test sql
cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified
cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test input --test compile
COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden --no-fail-fast
bash tools/odbc-test.sh --no-fail-fast
```

Without a test: an offset for a record through ODBC (OST-033).

## Notes for others

### Web search for USQ135 and USQ136 (manual-researcher, 2026-12-29)

Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. Both points stay.

**USQ135** (digits of the fraction in `-FRAC`): not settled, but one more page speaks for the value `digits-of-the-value`, read as the digits of the column, with its trailing zeros.
- New, in `reference/`: Net Express 6.0, `dbdtyp.htm`, TIMESTAMP and TIMESTAMP-RECORD, Comments: "OpenESQL automatically returns the timestamp value with zeros in the last 3 digits. For example, a fractional value of 123456 under Windows is returned by .NET as 123000." It is told of both types, for a DBMS with more than three digits, when porting to .NET.
- So a value of six digits is 123456, not 123456000, and zeros at the end are kept: 123000, not 123. The text of `why` should say so; .678 of a column with six digits is then 678000.
- It does not settle the point: one example, of six digits only; nothing on a column of 3, 7 or 9 digits. TIMESTAMP-RECORD of Visual COBOL 12.0 (rkz1742952528124) and TIMESTAMP of Enterprise Developer 8.0 (GUID-4BC11970) do not have the note.
- Against it, only by inference: `fraction` of the ODBC structure is "the number of billionths of a second" (Microsoft, ODBC API Reference, C Data Types, note b, https://learn.microsoft.com/en-us/sql/odbc/reference/appendixes/c-data-types). Then .678 would be 678000000, which is not "right justified". No Micro Focus page says that the record is this structure.

**USQ136** (sign of `-TZ-MIN`): no Micro Focus page tells it. There is now a basis for a value `sign-of-the-hour` at `unguaranteed`; the default stays refuse.
- Microsoft, "Type support, ODBC Date and Time", SQL_SS_TIMESTAMPOFFSET_STRUCT (https://learn.microsoft.com/en-us/sql/relational-databases/native-client-odbc-date-time/data-type-support-for-odbc-date-and-time-improvements): "If the timezone_hour is negative, the timezone_minute must be negative or zero. If the timezone_hour is positive, the timezone_minute must be positive or zero. If the timezone_hour is zero, the timezone_minute may have any value in the range -59 through +59."
- Only a basis: the items of the record have the order and types of this structure (both offset items signed, two bytes), but that it is this structure is an inference, and the page is of the SQL Server driver, not of OpenESQL. -02:30 is then -2 and -30, and -00:30 is 0 and -30.

Queries: OpenESQL with TIMESTAMP-RECORD, FRAC, datetime2, ".NET limits fractional seconds", TIMESTAMP-OFFSET-RECORD, tz-min, and the like in Japanese and Chinese. They listed Micro Focus pages, and IBM and Embarcadero pages on other products; no forum post. www.microfocus.com answers 403, so its pages were read in `reference/` only.

## Review 1 (RETURN)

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
