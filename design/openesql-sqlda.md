# The order of the bytes behind an SQLDA

## Purpose and limits

In which order of bytes `FETCH`, `OPEN` and `EXECUTE` with an SQLDA of Db2 or OpenESQL take the integers at SQLDATA, the length item of level 49 there, and the indicator at SQLIND. With answers and through ODBC. Not here: the SQLDA of Method 4 and ANSI descriptors of Pro\*COBOL, and the SQLTYPEs which are refused (dates, TINYINT, REAL, unsigned, wide characters).

- Cases: [cases/openesql-sqlda.tsv](cases/openesql-sqlda.tsv).
- Users read [openesql.md](../docs/using/input/openesql.md).

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-runtime/src/sql.rs` | `Descriptor`: new `order: SqldaOrder` and `binaries: Vec<SqldaBinary<P>>` |
| `crates/cobaltite-ir/src/sql.rs`: `descriptor` | Sets both, from the rules and the precompiler. It is the only maker of `Descriptor`; `Descriptor::map` carries both on |
| `crates/cobaltite-description/src/sql.rs`: `in_sqlda` | The only reader, for answers and ODBC, run and compiled |
| `crates/cobaltite-description/src/sql.rs`: `Memory::distance`, new | Where one place is from another; in `cobaltite-interp/src/sql.rs` and `cobaltite-native/src/sql.rs` |
| `crates/cobaltite-java/src/CobolSql.java`: `inSqlda` | The same rules for answers; Java refuses ODBC |
| `crates/cobaltite-rules/unspecified/sql.toml` | USQ142 and USQ143 |

`check`, `lint` and the graph take the SQLDA as a whole: SQLTYPE is a value of the run.

## Data

`SqldaOrder` is decided once, when the program is lowered:

| Value | When | An integer without a flag |
| --- | --- | --- |
| `Big` | The rules are big-endian (`run.byte-order`), any precompiler | big-endian; COMP and COMP-5 are one |
| `OpenEsql` | Little-endian rules and OpenESQL | COMP-5 |
| `Open` | Little-endian rules and Db2, HiRDB or no precompiler told | not told: USQ142 |

`SqldaBinary` is an item which may be at SQLDATA or SQLIND: its name, its place with all subscripts 1, the distance and number of the elements of each OCCURS around it, and whether it is little-endian. It is made only for `OpenEsql`, for each name in an `ADDRESS OF` of the program (`with_address`): the item, or the first elementary item of a group, if that is a binary number of 2, 4 or 8 bytes. An item behind an OCCURS DEPENDING ON in its record is left out, as its place moves.

## Steps

For each entry, before anything is sent or fetched:

1. **The flags.** 8192 and 4096 are taken from SQLTYPE where the page has them: 8192 with 500, 496 and 492 (even or odd), and with 448 and 456, where it is USQ143; 4096 with an odd SQLTYPE. For any other SQLTYPE, and for `Open`, the number is not known: `not supported: SQLTYPE`, as before. For `Big` with OpenESQL they are taken and change nothing; with Db2 they are refused as before.
2. **The integer.** `OpenEsql`: without 8192 the kind of a COMP-5 item of that size which holds whatever fits its bytes; with 8192, and for `Big`, `WholeBinary`. The ODBC type follows from the kind (`whole_of`): BIGINT for a COMP-5 of 8 bytes, numeric for a COMP.
3. **The indicator.** The same by 4096.
4. **The length of level 49** and all of `Open`: the points below.
5. **The warning**, if the item is known. The place of the entry is compared with each `SqldaBinary`: the distance has to be a whole number of elements of each OCCURS. It is told if an item of the size of the integer and of the other order is there, and none of the order of the SQLTYPE (a REDEFINES).

SQLNAME stays big-endian: its flag and number are of Db2 for z/OS.

## Points

| Point | What | At `unguaranteed` |
| --- | --- | --- |
| `USQ142`, `unspecified.sql.sqlda-order-of-bytes` | `Open`: an integer or a length of level 49 | big-endian, as a program for z/OS has COMP |
| `USQ143`, `unspecified.sql.openesql-sqlda-length` | `OpenEsql`: the length of 448 and 456, with 8192 or without | COMP-5; with 8192 COMP |

Both are refused by default. A `FETCH` is refused before a row is taken. For `OPEN` and `EXECUTE` the point is only met where the bytes give another number in the other order: 0 and -1 run. Neither has a value `measured`: IBM and Micro Focus are not measured.

Words: `not supported: the order of the bytes of SQLVAR(1), SQLTYPE 500, in an SQLDA of Db2 on a little-endian machine, which no page held here tells: describe a COMP-3 item, SQLTYPE 484, or name the precompiler if it is OpenESQL`; and `not supported: the length item of SQLVAR(1), SQLTYPE 448, which can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and no page tells which one the SQLTYPE means: describe a PIC X item, SQLTYPE 452`.

## Decisions

| Decision | Reason |
| --- | --- |
| The flags hold for `FETCH` too | One SQLDA serves all three; the page of FETCH (zbg1742952470400 of Visual COBOL 12.0) lets the program overwrite SQLTYPE, and what DESCRIBE writes is COMP-5 in general (BKDBDBDATAS022 of Visual COBOL 11.0) |
| They hold for all releases | Older books name only the fields to fill, and nothing which says otherwise |
| A COMP item with a plain SQLTYPE is a warning, not a refusal | The page tells the result: the bytes are taken as COMP-5. A refusal would stop a program whose result is certain |
| The warning comes whatever the value is | A message which depends on the data is met too late |
| Only items named in an ADDRESS OF | Only those can be at SQLDATA, but for a pointer which is computed or comes from another program; asking for all items would give each an address in Java |
| No warning for a COMP indicator without 4096, but where a length above 0 is put into it | 0 and -1 are right in both orders, and most programs have only these |

Warning, by `tell` of `unspecified.rs`, in Java `Cobol.noted`: `SQLVAR(1) is at X, which is COMP, but its SQLTYPE 500 is for a COMP-5 item, so the bytes of the number are taken in the other order: add 8192 to SQLTYPE, or declare X COMP-5 (cck1742952470485 of Visual COBOL 12.0)`. With 8192 at a COMP-5 item: `take 8192 away`. For the indicator: `add 4096`.

## Who is affected

For the guide, in three languages, in openesql.md, with an example which a test runs: an SQLDA with a COMP item, the warning, and the line `ADD 8192 TO SQLTYPE(1)`.

| A program with little-endian rules which | Old | New | What to do |
| --- | --- | --- | --- |
| has OpenESQL and a COMP, COMP-4 or BINARY item at SQLDATA with SQLTYPE 500, 496 or 492 | the right number | the bytes swapped, 1792 for 7, with a warning where the item is named in an ADDRESS OF of the program | Add 8192 to SQLTYPE, or declare the item COMP-5 |
| does so by an address which another program gave, or which was computed | the right number | the bytes swapped, **without a warning** | The same; look for each SQLDA |
| has OpenESQL and a COMP-5 item there | the bytes swapped, without a word | the right number | None |
| has OpenESQL and a COMP indicator, and gets a cut text | the length | the bytes swapped, with a warning | Add 4096 to SQLTYPE |
| has OpenESQL and SQLTYPE 448 or 456 | right with a COMP length, wrong or refused with COMP-5 | refused, `USQ143` | SQLTYPE 452 with a PIC X item, or `--unspecified USQ143=unguaranteed`, with 8192 for a COMP length |
| has Db2, HiRDB or no precompiler told, and SQLTYPE 500, 496, 492, 448 or 456 | right with COMP, wrong with COMP-5 | refused, `USQ142` | Name OpenESQL if it is that; SQLTYPE 484 with COMP-3; or `--unspecified USQ142=unguaranteed` for COMP items |

## Known limits

- DESCRIBE writes 502 for a TINYINT, which `FETCH` refuses.
- With OpenESQL the flag of a table in SQLNAME is read, though its page says that SQLNAME is not used for FETCH, OPEN and EXECUTE.
