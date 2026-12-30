# The order of the bytes behind an SQLDA

## Purpose and limits

In which order of bytes `FETCH`, `OPEN` and `EXECUTE` with an SQLDA of Db2 or OpenESQL take the integers at SQLDATA, the length item of level 49 there, and the indicator at SQLIND. With answers and through ODBC. Not here: the SQLDA of Method 4 and ANSI descriptors of Pro\*COBOL, and the SQLTYPEs which are refused (dates, TINYINT, REAL, unsigned, wide characters).

- Cases: [cases/openesql-sqlda.tsv](cases/openesql-sqlda.tsv).
- Users read [openesql.md](../docs/using/input/openesql.md).

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-runtime/src/sql.rs` | `Descriptor`: new `order: SqldaOrder`; `Descriptor::map` carries it on |
| `crates/cobaltite-ir/src/sql.rs`: `descriptor` | Sets it, from the rules and the precompiler. It is the only maker of `Descriptor` |
| `crates/cobaltite-ir`: `Program::numbers_of_records`, new | The binary items of each record of which the program takes an address |
| `crates/cobaltite-runtime/src/pointer.rs`: `Addresses` | New: which records are at which address, for the whole run. `cobaltite-interp/src/pointers.rs` and `cobaltite-native/src/pointers.rs` fill it where they take an address |
| `crates/cobaltite-description/src/sql.rs`: `in_sqlda` | The only reader, for answers and ODBC, run and compiled. `Memory::number_at`, new, asks `Addresses` |
| `crates/cobaltite-java/src/CobolSql.java`: `inSqlda`; `Cobol.Addresses`; `cobaltite-java/src/pointers.rs` | The same rules for answers; Java refuses ODBC |
| `crates/cobaltite-rules/unspecified/sql.toml` | USQ142 and USQ143 |

`check`, `lint` and the graph take the SQLDA as a whole: SQLTYPE is a value of the run.

## Data

`SqldaOrder` is decided once, when the program is lowered. The precompiler decides, not the dialect: GnuCOBOL's rules are little-endian too. Where the SQLDA is for `FETCH`, `OPEN` or `EXECUTE`, `descriptor` asks `needs("run.byte-order")` first, so that rules which do not know it (GC+GCOS, GC+COBOL85) refuse the program before it runs.

| Value | When | An integer without a flag |
| --- | --- | --- |
| `Big` | The rules are big-endian, any precompiler | big-endian; COMP and COMP-5 are one |
| `OpenEsql` | Little-endian rules and OpenESQL | COMP-5 |
| `Db2` | Little-endian rules and Db2 | COMP-5; there are no flags |
| `Open` | Little-endian rules and HiRDB or no precompiler told | not told: USQ142 |

**The items at an address.** A program which has little-endian rules and describes an SQLDA (an item SQLDATA which is a pointer), with `EXEC SQL` or not, has in `numbers_of_records`, for each record which an item named in an `ADDRESS OF` belongs to, all its binary items of 2, 4 and 8 bytes: name, usage as the program writes it (COMP, COMP-4, BINARY, COMP-X, COMP-5), distance from the start of the record, size, order of the bytes, and the distance and number of the elements of each OCCURS around it. Items behind an OCCURS DEPENDING ON are left out, as their place moves.

- Where `ADDRESS OF` is executed, the address of the start of the record gets this list in `Addresses`, once for each pair of address and list. So the list is there for every program of the run, also after the program which took the address has ended, and for a pointer which is moved within the record.
- An entry goes with its storage: CANCEL, FREE, the end of a program with LOCAL-STORAGE.
- `number_at(address, size)` gives the items of that size which begin there, of all lists of that storage.

## Steps

For each entry, before anything is sent or fetched:

1. **The flags.** 8192 and 4096 are taken from SQLTYPE where the page has them: 8192 with 500, 496 and 492 (even or odd), and with 448 and 456, where it is USQ143; 4096 with an odd SQLTYPE. For any other SQLTYPE, and for `Db2` and `Open`, the number is not known: `not supported: SQLTYPE`, as before. For `Big` with OpenESQL they are taken and change nothing; with Db2 they are refused as before.
2. **The integer.** `Db2`, and `OpenEsql` without 8192: the kind of a COMP-5 item of that size which holds whatever fits its bytes. `OpenEsql` with 8192, and `Big`: `WholeBinary`. The ODBC type follows from the kind (`whole_of`): BIGINT for a COMP-5 of 8 bytes, numeric for a COMP.
3. **The indicator.** COMP-5 for `Db2` and `OpenEsql`, by 4096 big-endian. `FETCH` puts only 0 and -1 there, which are one in both orders: a cut text with an indicator is refused (`USQ081`, and with answers as too long). `OPEN` and `EXECUTE` read its sign, and a value such as 200 has another sign in the other order: `Open` is USQ142 then, whatever the SQLTYPE is.
4. **The length of level 49**: COMP-5 for `Db2`; for `OpenEsql`, and all of `Open`, the points below.
5. **The warning.** `number_at` is asked for the integer, and for the length item of `Db2`. It is told if an item of the other order than that of the entry is there, and none of the same order (a REDEFINES, or two programs which describe the storage in two ways). In an SQLDA with tables the first element is asked. For an indicator which is sent it is told where, besides, the sign of a value differs between the two orders, of each element of a table which is used: then NULL goes for a value, or a value for NULL. An item which is not known gets no warning, as 200 in a COMP-5 item is right.

SQLNAME stays big-endian: its flag and number are of Db2 for z/OS.

## Points

| Point | What | At `unguaranteed` |
| --- | --- | --- |
| `USQ142`, `unspecified.sql.sqlda-order-of-bytes` | `Open`: an integer, a length of level 49, or an indicator which is sent | COMP-5, as with OpenESQL and Db2 |
| `USQ143`, `unspecified.sql.openesql-sqlda-length` | `OpenEsql`: the length of 448 and 456, with 8192 or without | COMP-5; with 8192 COMP |

Both are refused by default. A `FETCH` is refused before a row is taken, also with the SQLTYPE which DESCRIBE wrote. For `OPEN` and `EXECUTE` the point is only met where the bytes give another number in the other order: 0 and -1 run; for an indicator only its sign counts, so 1 runs too, and 200 does not. Neither has a value `measured`: IBM, Micro Focus and Hitachi are not measured.

Words: `not supported: the order of the bytes of SQLVAR(1), SQLTYPE 500, in an SQLDA on a little-endian machine, which depends on the precompiler: name it (OpenESQL or Db2), or describe a COMP-3 item, SQLTYPE 484`, for HiRDB `no manual of HiRDB is at hand` in place of the precompiler; for the indicator `the order of the bytes of the indicator of SQLVAR(1), which is NULL in one order and not in the other: … or MOVE 0 to it for a value and -1 for NULL`; and `not supported: the length item of SQLVAR(1), SQLTYPE 448, which can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and no page tells which one the SQLTYPE means: set SQLTYPE to 452 and describe a PIC X item`.

## Decisions

| Decision | Reason |
| --- | --- |
| The flags hold for `FETCH` too | One SQLDA serves all three; the page of FETCH (zbg1742952470400 of Visual COBOL 12.0) lets the program overwrite SQLTYPE, and what DESCRIBE writes is COMP-5 in general (BKDBDBDATAS022 of Visual COBOL 11.0) |
| They hold for all releases | Older books name only the fields to fill, and nothing which says otherwise |
| A COMP item with a plain SQLTYPE is a warning, not a refusal | The page tells the result: the bytes are taken as COMP-5. A refusal would stop a program whose result is certain |
| The warning comes whatever the value is | A message which depends on the data is met too late |
| Db2 goes by the table of IBM for Linux, UNIX and Windows, also for its level-49 length | It is of the SQLDA, and dbedb2.htm says the same of integers. A program for z/OS has COMP, which is right there; with little-endian rules it is warned |
| The items are found by the address and for the whole run | The SQLDA is often filled in another program than the one which has the EXEC SQL, and pointers are moved within a record |
| Only a program which describes an SQLDA notes its records | Others pay nothing for it. An address which such another program took and passed on is not known |
| A COMP indicator without 4096 is warned only where a sent value has another sign in the other order | 0, -1 and all others whose sign is one do the same in both orders, and most programs have only these |

Warning, by `tell` of `unspecified.rs`, in Java `Cobol.noted`: `SQLVAR(1) is at X, which is BINARY, but its SQLTYPE 500 is for a COMP-5 item, so the bytes of the number are taken in the other order: add 8192 to SQLTYPE, or declare X COMP-5 (cck1742952470485 of Visual COBOL 12.0)`. With 8192 at a COMP-5 item: `take 8192 away`. With Db2: `declare X COMP-5`, and no word of 8192, which Db2 does not have (db2a0180.htm of the Db2 7 Application Development Guide). The usage is that of the item. For the indicator: `the indicator of SQLVAR(1) is at I, which is COMP, but its SQLTYPE 501 is for a COMP-5 indicator, so 200 is taken as a number below 0, and NULL is sent: add 4096 to SQLTYPE, or declare I COMP-5`; with 4096 at a COMP-5 item `take 4096 away`; with Db2 only `declare I COMP-5`. Each once for the run, with how often.

## Who is affected

For the guide, in three languages, in openesql.md, with an example which a test runs: an SQLDA with a COMP item, the warning, and the line `ADD 8192 TO SQLTYPE(1)`.

| A program with little-endian rules which | Old | New | What to do |
| --- | --- | --- | --- |
| has OpenESQL and a COMP, COMP-4 or BINARY item at SQLDATA with SQLTYPE 500, 496 or 492 | the right number | the bytes swapped, 1792 for 7, with a warning | Add 8192 to SQLTYPE, or declare the item COMP-5 |
| has Db2 and such an item, or a COMP length with 448 or 456 | the right number or text | the bytes swapped, with a warning; a length too long is refused | Declare the item, or the length, COMP-5 |
| does so by an address which a program without an SQLDA took, or for an item behind an OCCURS DEPENDING ON | the right number | the bytes swapped, **without a warning** | The same; look for each SQLDA |
| has OpenESQL or Db2 and a COMP-5 item there | the bytes swapped, without a word | the right number | None |
| has OpenESQL or Db2 and sends a COMP indicator whose value has another sign in the other order, such as 200 | the value | NULL, with a warning | OpenESQL: add 4096 to SQLTYPE, or declare the indicator COMP-5; Db2: declare it COMP-5; or have only 0 and -1 in it |
| does so with a COMP-5 indicator | NULL was sent, without a word | the value | None |
| does so with HiRDB or no precompiler told | the value with COMP, NULL with COMP-5 | refused, `USQ142` | Name the precompiler, or `MOVE 0` to the indicator |
| has OpenESQL and SQLTYPE 448 or 456, also from DESCRIBE | right with a COMP length, wrong or refused with COMP-5 | refused, `USQ143` | SQLTYPE 452 with a PIC X item, or `--unspecified USQ143=unguaranteed`, with 8192 for a COMP length |
| has HiRDB or no precompiler told, and SQLTYPE 500, 496, 492, 448 or 456 | right with COMP, wrong with COMP-5 | refused, `USQ142` | Name the precompiler; SQLTYPE 484 with COMP-3; or `--unspecified USQ142=unguaranteed` for COMP-5 items |
| has a rule file which does not know the order of the bytes | big-endian | refused before the run | Set `byte-order` in the rule file |

## Known limits

- DESCRIBE writes 502 for a TINYINT, which `FETCH` refuses.
- With OpenESQL the flag of a table in SQLNAME is read, though its page says that SQLNAME is not used for FETCH, OPEN and EXECUTE.
