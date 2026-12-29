# The binds of a block of PL/SQL

## Purpose and limits

How large the bind variable of each host variable of a block or CALL is, and what happens to a value which does not fit. It is for Pro\*COBOL, with a block run by the database (`plsql = "database"`) and by the interpreter (`plsql = "interpreter"`), which must give the same.

- Cases: [cases/plsql-binds.tsv](cases/plsql-binds.tsv).
- Users read [the guide](../docs/using/input/interpreters.md); measurements and searches are in [the evidence](../docs/evidence/sql.md#plsql-bytes-of-a-bind).
- Binds of statements of SQL outside a block are not here: they give no value back.

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/sql/sizes.rs` | The numbers which both paths share: `given_bytes` (a text), `table_size` (the elements of a host table), `plsql_bytes` (what PL/SQL has for a bind) |
| `crates/cobaltite-description/src/sql/oracle.rs` | The database path: binds with those sizes, `cut_given` and `cut_given_elements` after the block |
| `crates/cobaltite-description/src/sql/interpreted.rs` | The interpreter: `bind_sizes` and `grown` before the block, `text_given_unsized`, `text_given_cut` after it |
| `crates/cobaltite-plsql/src/run.rs` | `Options::bind_sizes`, the types of the binds; the sizes of the binds of a block of `EXECUTE IMMEDIATE` |
| `crates/cobaltite-java/src/CobolDatabase.java` | The database path of Java: `sendable`, `tableSizes`, local variables of the same sizes in a block around the program's (`wrapped`) |

The block which Java puts around that of the program gets its PRAGMA AUTONOMOUS_TRANSACTION, as a nested block may not have one (`ownAutonomousPragma`, PST-318 and PST-343 of [procobol-statements.tsv](cases/procobol-statements.tsv)).

`run` and compiled programs share the code. Java has no interpreter of PL/SQL.

## Data and states

A text has three sizes, in this order:

1. **Client**: 8191 characters of NLS_LANG times the bytes of its widest character; 32767 bytes if the value or the declared length of the host variable needs more; and for a longer value a LONG of as many characters as it needs.
2. **PL/SQL**: the bytes of the client where NLS_LANG is the set of the database. Else three times them at AL32UTF8 and two times at JA16SJIS, at most 32767.
3. **Host variable**: the bytes of the item.

An element of a host table begins at 8000 characters (VARCHAR2) or 2000 (CHAR) instead of 8191, and has at most 32767 bytes. A CHARF has the bytes of its item, a RAW 32767 bytes.

## Steps

1. Before the block: refuse a value which the interpreter cannot hold, or a database set without known sizes. Nothing has run then.
2. In the block: a value longer than the size of PL/SQL is ORA-06502.
3. After the block: a value longer than the size of the client is cut to it if the sets differ (`USQ056`).
4. A text longer than its host variable is cut, and the indicator gets its whole length. A RAW is refused.

## Decisions

| Decision | Reason |
| --- | --- |
| A bind is larger than its item | "Pro\*COBOL no longer returns ORA-6502 with PL/SQL bind" (Release Notes 12.1, 9905110), and a longer value is cut with no exception (Programmer's Guide 26, 6.1.3.2). A bind of the size of the item raises ORA-06502 |
| The size follows the value and the declared length | The program declares the size of a bind (OCI Programmer's Guide 19c, GUID-2A4C92CD), and a block may fill the item (Programmer's Guide 10.2, 4-7, 4-8) |
| No more than 32767 bytes for a declared length | The database takes a longer bind as a LONG, into which a number or a DATE does not go. Only a longer value needs it |
| The size of a bind counts bytes (`bind_varchar2_bytes` of `vendor/oracle`, `sizeIsBytes` of ODPI-C) | In characters, 32767 bytes are not reached: 8191 of four bytes are 32764, and the last bytes of a `PIC X(32767)` would be ORA-06502. OCI counts bytes too |
| The interpreter measures a value in both sets | A value within 32767 bytes of NLS_LANG can have more in the set of the database, as half-width katakana from JA16SJIS to AL32UTF8 |
| A bind of a block of `EXECUTE IMMEDIATE` has the length of its variable | It is a variable of PL/SQL, not one of the client (measured) |
| A host table of STRING, VARCHAR or LONG VARCHAR is a table of VARCHAR2 whatever PICX is | Table 6-1 (Programmer's Guide 10.2, 6-11) |
| Such a table for a parameter TABLE OF CHAR is the ORA-06550 of the database; no second try as a table of CHAR | A second try would hide an error, could lose that of the program, and could run a block twice |

## Refusals

| What | Where |
| --- | --- |
| An element of a table of CHAR whose LENGTH may come short in another set, on the database path | `short_char`, before the block |
| Java: a host table of texts as a whole, NLS_LANG and the database in JA16SJIS | `wrapped`, before the block |
| A text, CHARF or RAW which goes with more than 32767 bytes, by the interpreter | `long_bind`, before the block |
| A text of more than 32767 bytes in the set of the database, by the interpreter | `grown`, before the block |
| An element of more than 32767 bytes, on both paths | `long_element`, before the block |
| A text or an element which the block may fill, at a database neither in AL32UTF8 nor in JA16SJIS, by the interpreter | `text_given_unsized`, before the block |
| A text cut to the bind of the client | `USQ056`, after the block |
| Java: an element of 32767 bytes which goes in | `sendable`, before the block |
| Java: an element of 32767 bytes which the block gives | `givenOverDriver`, by an error at the end of the wrapped block, so that what it did since its last COMMIT is undone |

## Known limits

- The interpreter has no LONG: not yet. `plsql = "database"` runs such a block.
- Java refuses a text of a block of more than 32767 bytes: its block has the text in a local VARCHAR2.
- Java: the JDBC driver binds at most 32766 bytes for an element. A table which goes whole to a routine is not in a local table, so that an element of 32767 bytes which the routine gives is an error of the driver, not our refusal.
