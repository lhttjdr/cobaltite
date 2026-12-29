# SQL types and forms of the examples of OpenESQL

Cases: [cases/openesql-sql-types.tsv](cases/openesql-sql-types.tsv). What a user sees: [openesql.md](../docs/using/input/openesql.md#sql-types-of-text-dates-and-times).

## Purpose and limits

The data types `SQL [TYPE] [IS]` of OpenESQL for text, dates and times: which items they make, and how their host variables are sent and received. Besides these, three forms which the examples of OpenESQL have: the clause behind a prepared statement in `DECLARE CURSOR`, `INCLUDE sqlca` in lower case, and `CALL ... INTO`. `BINARY`, `VARBINARY` and `LONG-VARBINARY` have their own rules (`Host::binary`).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-grammars/kg/Cobol.kg`: `sqlType` | The declaration; without `TYPE` only the names of OpenESQL's own types | all |
| `crates/cobaltite-semantics/src/build.rs`: `sql_type`, `sql_picture` | The items | all |
| `crates/cobaltite-ir/src/sql.rs`: `sql_form` | `Host::form` of a host variable; the refusals of the forms | run, compiled, Java |
| `crates/cobaltite-runtime/src/sql.rs`: `SqlForm`, `SqlFormKind` | How a host variable is sent and received, if not as its picture says | run, compiled |
| `crates/cobaltite-description/src/sql/records.rs` | A record as text, and a text as a record | run, compiled |
| `crates/cobaltite-description/src/sql.rs`: `host_value`, `datetime_text`, `set_record` | Sending and receiving | run, compiled |
| `crates/cobaltite-description/src/sql/to_odbc.rs`: `param`, `receiving_of` | The same with a driver | run, compiled |
| `crates/cobaltite-java/src/CobolSql.java` | A second implementation, for the answers of a description | Java |
| `crates/cobaltite-cobol/src/copybooks.rs`: `named` | The SQLCA of a built-in folder in either case | all |

## Data and states

`SqlForm` is a kind and the byte order of `COMP-5`. A host variable without one goes by its picture; `CHAR` has none, as it is a `PIC X(n)` in all.

| Kind | Sent | Received |
| --- | --- | --- |
| `CharVarying` | without the spaces at the end; one space if all are spaces | as `PIC X` |
| `LongVarchar` | the text of the length item | the text and its length |
| `Datetime` | as ISO 8601 if the text is in the format of `DATE`, `TIME` or `TSTAMPSEP`, else as it is | as `PIC X` |
| the records | as ISO 8601 text of the items | from such a text |

## Steps

1. The parser takes the declaration, and `sql_type` makes the items: at level 03 below level 01, else at level 49.
2. `sql_form` gives the host variable its form. A record is one host variable, also in a group which is one for each of its items.
3. Sending: a record becomes a text (`records::sent`) before the statement is executed or its answer is looked for. A record which holds no date ends the program there.
4. Receiving: the value is checked whole (`records::received`) before a byte of the record changes: first its type and what a `TIME-RECORD` has no item for, then `USQ136`, then `USQ135`.
5. With a driver, a record is received as a text of at most 36 characters, and goes on as in step 4. NULL leaves the items as they are and sets the indicator.

## Decisions

- `TYPE` and `IS` are optional, as "SQL [TYPE] [IS]" of `dbdtyp.htm` (Server Express 5.1) has it. Without `TYPE` only the types of OpenESQL are taken, as `SQL` can be the name of a type of the user.
- `DETECTDATE` is not asked for `Datetime`: "Datetime processing of SQLTYPE host variables is now independent of DETECTDATE" (xcz1742952523748).
- `PICXBINDING` is not asked for `CharVarying`, which "is passed to OpenESQL as SQL_VARCHAR" (vae1742952543366).
- The fraction is sent with nine digits, as 678000000 is .678 (rkz1742952528124).
- The items are made for the dialect MF without a precompiler too, but as host variables they need OpenESQL: all are "OpenESQL only", but for `TIMESTAMP`, "OpenESQL and DB2 ECM only", which is a plain `PIC X(29)` without OpenESQL.
- Only the SQLCA of our own folders is found in either case. A file of the user is compared as the platform does, so an own `SQLCA.cpy` is not `sqlca` on UNIX.

## Refusals

- A record which holds no date or time, a fraction of more than nine digits, and an offset whose hours and minutes are of different sign: when it is sent.
- A value of another type for a record, and a fraction which is not 0 for a `TIME-RECORD`: when it is received.
- `USQ135`, a fraction which is not 0 for a record; `USQ136`, minutes of an offset before UTC: when they are received.
- These types as host variables without OpenESQL; `FOR READ ONLY` or `FOR UPDATE` behind a prepared statement without OpenESQL; `FOR UPDATE` of a `READ ONLY` cursor; `CALL ... INTO`, as `PROCOB` "Applies to .NET applications only" (iwp1742952484631): before the program runs.
- Through ODBC, a prepared text with another of the two clauses than its `DECLARE CURSOR`: at `OPEN`.

## Known limits

- With Pro\*COBOL, and in a dialect other than MF, the types make no items.
- Java has no database through ODBC.
