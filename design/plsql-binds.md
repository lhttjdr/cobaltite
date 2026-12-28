# The binds of a block of PL/SQL

## Purpose and limits

How large the bind variable of each host variable of a block or CALL is, and what happens to a value which does not fit. It is for Pro\*COBOL, with a block run by the database (`plsql = "database"`) and by the interpreter (`plsql = "interpreter"`), which must give the same.

- Cases: [cases/plsql-binds.tsv](cases/plsql-binds.tsv).
- Users read [the guide](../docs/using/input/interpreters.md); measurements and searches are in [the evidence](../docs/evidence/sql.md#plsql-bytes-of-a-bind).
- Binds of statements of SQL outside a block are not here: they give no value back.

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/sql/sizes.rs` | The numbers which both paths share: `given_chars` (a text), `table_size` (the elements of a host table), `plsql_bytes` (what PL/SQL has for a bind) |
| `crates/cobaltite-description/src/sql/oracle.rs` | The database path: binds with those sizes, `cut_given` and `cut_given_elements` after the block |
| `crates/cobaltite-description/src/sql/interpreted.rs` | The interpreter: `bind_sizes` and `grown` before the block, `text_given_unsized`, `text_given_cut` after it |
| `crates/cobaltite-plsql/src/run.rs` | `Options::bind_sizes`, the types of the binds; the sizes of the binds of a block of `EXECUTE IMMEDIATE` |
| `crates/cobaltite-java/src/CobolDatabase.java` | The database path of Java: `sendable`, `tableSizes`, local variables of the same sizes in a block around the program's (`wrapped`) |

`run` and compiled programs share the code. Java has no interpreter of PL/SQL.

## Data and states

A text has three sizes, in this order:

1. **Client**: characters of NLS_LANG times the bytes of its widest character. At least 8191 characters; more if the value or the declared length of the host variable needs them; at most 32767 bytes, unless the value itself is longer.
2. **PL/SQL**: the bytes of the client where NLS_LANG is the set of the database. Else three times them at AL32UTF8 and two times at JA16SJIS, at most 32767.
3. **Host variable**: the bytes of the item.

An element of a host table begins at 8000 characters (VARCHAR2) or 2000 (CHAR) instead of 8191. A CHARF has the bytes of its item, a RAW 32767 bytes.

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
| The interpreter measures a value in both sets | A value within 32767 bytes of NLS_LANG can have more in the set of the database, as half-width katakana from JA16SJIS to AL32UTF8 |
| A bind of a block of `EXECUTE IMMEDIATE` has the length of its variable | It is a variable of PL/SQL, not one of the client (measured) |

## Refusals

| What | Where |
| --- | --- |
| A text, CHARF or RAW which goes with more than 32767 bytes, by the interpreter | `long_bind`, before the block |
| A text of more than 32767 bytes in the set of the database, by the interpreter | `grown`, before the block |
| An element of more than 32767 bytes, on both paths | `long_element`, before the block |
| A text or an element which the block may fill, at a database neither in AL32UTF8 nor in JA16SJIS, by the interpreter | `text_given_unsized`, before the block |
| A text cut to the bind of the client | `USQ056`, after the block |

## Known limits

- The interpreter has no LONG: not yet. `plsql = "database"` runs such a block.
- National binds have 8191 characters in the interpreter, whatever their value: not yet sized as the database path does.
- Java refuses a text of a block of more than 32767 bytes: its block has the text in a local VARCHAR2.
