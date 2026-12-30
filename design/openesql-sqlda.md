# The order of the bytes behind an SQLDA

## Purpose and limits

In which order of bytes `FETCH`, `OPEN` and `EXECUTE` with an SQLDA of Db2 or OpenESQL take the integers at SQLDATA, the length item of level 49 there, and the indicator at SQLIND. With answers and through ODBC. Not here: the SQLDA of Method 4 and ANSI descriptors of Pro\*COBOL, and the SQLTYPEs which are refused (dates, TINYINT, REAL, unsigned, wide characters).

- Cases: [cases/openesql-sqlda.tsv](cases/openesql-sqlda.tsv).
- Users read [openesql.md](../docs/using/input/openesql.md).

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-runtime/src/sql.rs` | `Descriptor`: new `order: SqldaOrder` and `settled_length: bool`; `Descriptor::map` carries them on |
| `crates/cobaltite-ir/src/sql.rs`: `through_descriptor`, `descriptor` | The first asks for the rule of the order, the second sets them, from the rules and the precompiler. It is the only maker of `Descriptor` |
| `crates/cobaltite-ir`: `Program::numbers_of_records`, made in `address_of` (`src/pointers.rs`) | The binary items of each record of which the program takes an address |
| `crates/cobaltite-runtime/src/pointer.rs`: `Addresses` | `note_numbers` and `numbers_at`: which records are at which address, for the whole run. `cobaltite-interp/src/pointers.rs`, and `cbl_note_numbers` of `cobaltite-native/src/pointers.rs` by the code of `cobaltite-llvm`, fill it where they take an address |
| `crates/cobaltite-description/src/sql.rs`: `in_sqlda`, `orders_of_sqlda` | The only readers, for answers and ODBC, run and compiled: the first gives each entry its kind, the second refuses and warns once the number of rows is known. `Memory::number_at` asks `Addresses` |
| `crates/cobaltite-java/src/CobolSql.java`: `inSqlda`, `ordersOfSqlda`, `Descriptor.settledLength` from the IR; `Cobol.Addresses.withNumbers`, `numbersAt`; `cobaltite-java/src/pointers.rs` | The same rules for answers; Java refuses ODBC |
| `crates/cobaltite-rules/unspecified/sql.toml` | USQ142 and USQ143 |

`check`, `lint` and the graph take the SQLDA as a whole: SQLTYPE is a value of the run.

## Data

`SqldaOrder` is decided once, when the program is lowered. The precompiler decides, not the dialect: GnuCOBOL's rules are little-endian too. Where the SQLDA is for `FETCH`, `OPEN` or `EXECUTE`, `descriptor` asks `needs("run.byte-order")` first, so that rules which do not know it (GC+GCOS, GC+COBOL85) refuse the program before it runs.

| Value | When | An integer without a flag |
| --- | --- | --- |
| `Big` | The rules are big-endian, any precompiler | big-endian; COMP and COMP-5 are one |
| `OpenEsql` | Little-endian rules and OpenESQL | COMP-5 |
| `Db2` | Little-endian rules and Db2 | COMP-5; there are no flags |
| `HiRdb` | Little-endian rules and the precompiler of HiRDB | USQ142: HiRDB has data codes of its own (UAP Development Guide, 8.2.11 and Appendix B.1), and its SQLDA is not executed yet |
| `Open` | Little-endian rules and no precompiler told | not told: USQ142 |

That the SQL is for Db2 comes from `--sql db2` or the project file, by `Options::db2` and `Model::db2` of cobaltite-semantics, beside `hirdb`, `pro_cobol` and `open_esql`. What is said of `Open` below holds for `HiRdb` too; only the words of the message differ.

**The items at an address.** A program which has little-endian rules and describes an SQLDA (an item SQLDATA which is a pointer), with `EXEC SQL` or not, has in `numbers_of_records`, for each storage which an item named in an `ADDRESS OF` belongs to, and for each record of the LINKAGE SECTION which is where a pointer says, all binary items of 2, 4 and 8 bytes: name, usage as the program writes it (COMP, COMP-4, BINARY, COMP-X, COMP-5), distance from the start of the record, size, order of the bytes, and the distance and number of the elements of each OCCURS around it. Items behind an OCCURS DEPENDING ON are left out, as their place moves. All records which begin at one place are in one list: those with REDEFINES at level 01 and the records of one file.

- Where `ADDRESS OF` is executed, the address of the start of the record gets this list in `Addresses`, once for each pair of address and list. So the list is there for every program of the run, also after the program which took the address has ended, and for a pointer which is moved within the record.
- Whenever an address is taken, or a record gets one by SET ADDRESS OF, the lists of the records which are where a pointer says are noted at their addresses of that moment. So two records of the LINKAGE SECTION at one address are both known.
- An entry goes with its storage: CANCEL, FREE, the end of a program with LOCAL-STORAGE.
- `number_at(pointer, size)` gives the items of that size which begin there, of all lists of that storage.

## Steps

For each entry, before anything is sent or fetched:

1. **The flags.** 8192 and 4096 are taken from SQLTYPE where the page has them: 8192 with 500, 496 and 492 (even or odd), and with 448 and 456, where it is USQ143; 4096 with an odd SQLTYPE. For any other SQLTYPE, and for `Db2` and `Open`, the number is not known: `not supported: SQLTYPE`, as before. For `Big` with OpenESQL they are taken and change nothing; with Db2 they are refused as before.
2. **The integer.** `Db2`, and `OpenEsql` without 8192: the kind of a COMP-5 item of that size which holds whatever fits its bytes. `OpenEsql` with 8192, and `Big`: `WholeBinary`. The ODBC type follows from the kind (`whole_of`): BIGINT for a COMP-5 of 8 bytes, numeric for a COMP.
3. **The indicator.** COMP-5 for `Db2` and `OpenEsql`, by 4096 big-endian. `FETCH` puts only 0 and -1 there, which are one in both orders: a cut text with an indicator is refused (`USQ081`, and with answers as too long). `OPEN` and `EXECUTE` read its sign, and a value such as 200 has another sign in the other order: `Open` is USQ142 then, whatever the SQLTYPE is.
4. **The length of level 49**: COMP-5 for `Db2`, and for `OpenEsql` without 8192 where the release settles it ([below](#the-length-of-448-by-release)); for `OpenEsql` otherwise, and all of `Open`, the points below.
5. **The warning.** `number_at` is asked for the integer, and for a length item which is taken as COMP-5 or, with 8192, as COMP: that of `Db2`, that of `OpenEsql` in a release which settles it, and where USQ143 is accepted. It is told if an item of the other order than that of the entry is there, and none of the same order (a REDEFINES, or two programs which describe the storage in two ways). In an SQLDA with tables the first element is asked. For an indicator which is sent it is told where, besides, the sign of a value differs between the two orders, of each element of a table which is used: then NULL goes for a value, or a value for NULL. An item which is not known gets no warning, as 200 in a COMP-5 item is right.

SQLNAME stays big-endian: its flag and number are of Db2 for z/OS.

## The length of 448 by release

`Descriptor` has beside `order` whether a length of level 49 is settled as COMP-5 (`settled_length`): `Db2` always; `OpenEsql` where the rules are Micro Focus (`is_micro_focus`) and the release's place in the order of `releases/MF.toml` (`versions()`, after `meant`) is that of `SX-2.0` or later: every release from `SX-2.0` to `VC-12.0`, and `MF` alone is `VC-12.0`. The releases before `SX-2.0` in `versions()` are `LEVEL-1` to `LEVEL-9`, `COBOL-3.2` (level 10), `OC-4.1`, `NE-3.0` and `NE-3.1`; `LEVEL-10` stands for `OC-4.1`. Rules without a release of Micro Focus, as `GC`, are not settled: `release_of_micro_focus` gives them the latest release (`VC-12.0`), so `is_micro_focus` is asked first. `descriptor` of cobaltite-ir takes `settled_length` from the release of the rules; Java reads it from the IR. 448, 449, 456 and 457 go together.

| Release | What its pages say | A plain 448 or 456, and the remedy code |
| --- | --- | --- |
| Micro Focus COBOL 3.2, the levels before Object COBOL 4.1, and Object COBOL 4.1 | fhsqld.htm of Object COBOL 4.1: VARCHAR is a level-49 group whose first item is a small integer (examples COMP-5 and COMP), and the embedded SQL support specifies USAGE COMP-5 for integers, with USAGE COMP, COMP-4 and BINARY by its extension; no table of SQLTYPE | USQ143; the remedy 452 is ours, by Table 33 of the Db2 7 Application Development Guide (db2a0180.htm) |
| Net Express 3.0 and 3.1 | "a 2-byte field declared with usage COMP or COMP-5" for the length of a VARCHAR (dbdtyp.htm); no table of SQLTYPE | USQ143; the remedy 452 is ours, by Table 33 of the Db2 7 Application Development Guide |
| Server Express 2.0 and 2.0.11 SP1 | dbdata.htm: 448/449 with a length `S9(4) COMP-5`, and 452/453 for fixed-length character; "If you are using OpenESQL, the length field must be defined as COMP-5" (dbdtyp.htm) | COMP-5, remedy 452 |
| Server Express 2.2 (SP1) | dbdata.htm: 448/449 with a length `S9(4) COMP-5`, and 454/455 for fixed-length character; no 452; the sentence of dbdtyp.htm | COMP-5, remedy 454 |
| Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0 | The sentence of dbdtyp.htm (Net Express 4.0, 5.0, 5.0 WS3, Server Express 4.0 SP2 and 5.0); the table of `classic/dbdata.htm` of Server Express 4.0 SP2 (Japanese): 448/449 with a length COMP-5, and 454/455 for fixed-length character; no 452 | COMP-5, remedy 454 |
| Net Express 5.1, Server Express 5.1 | The table of `rhesql18.htm` of Server Express 5.1: 448/449 with a length COMP-5, 452/453 for fixed-length character, 492/493 for bigint. dbdtyp.htm has the sentence no more | COMP-5, remedy 452 |
| Enterprise Developer 2.1, 2.2, 2.2 Update 1 | The table of `HRDBRHESQL18`: 448/449 with a length COMP-5, 452/453 for fixed-length character, 484/485, 492/493, 496/497, 500/501, and the sentence (BKDBDBDTYP) | COMP-5, remedy 452 |
| 2.2 Update 2 to 2.3 Update 2 | The table of `HRDBRHESQL18` (448/449, 452/453, 484/485, 492/493, 496/497, 500/501), without the sentence | COMP-5, remedy 452 |
| 3.0 and later | The SQLDA table is gone: `HRDBRHESQL18` of 3.0 to 5.0 and `fnw1742952544182` of 11.0 and 12.0 list names and values only; a length is COMP or COMP-5 (BKDBDBDTYPU015, xmk1742952487196); ESQL-CHAR is 452 | COMP-5: the SQLDA pages are silent, and the older books count; remedy 452 |

- From 3.0 on the SQLDA pages do not say which usage the length has. The older books count where the later are silent (`evidence.md`): the table of SQLTYPE of Server Express 2.2 to Enterprise Developer 2.3 (HRDBRHESQL18 of 2.3 the last) and the sentence of dbdtyp.htm from Server Express 2.0 to Net Express 5.0 say COMP-5. So every release from Server Express 2.0 on settles the length as COMP-5, and USQ143 is left for the releases before Server Express 2.0 (`LEVEL-1` to `LEVEL-9`, `COBOL-3.2`, Object COBOL 4.1, Net Express 3.0 and 3.1; `LEVEL-10` is Object COBOL 4.1), for rules without a release of Micro Focus (`GC`), and for 8192 with 448 or 456 in every release.
- The table is of SQLTYPE itself, so it settles more than the sentence, which is of host variables. It has these items per group: Server Express 2.0 and 2.0.11 SP1: 448/449, 452/453, 484/485, 496/497, 500/501; Server Express 2.2 SP1 and the table of `classic/dbdata.htm` of Server Express 4.0 SP2: 448/449, 454/455, 484/485, 496/497, 500/501, with no 452 and no 492 (bigint is 484); Server Express 5.1 (`rhesql18.htm`) and Enterprise Developer 2.1 to 2.3 (`HRDBRHESQL18`): 448/449, 452/453, 484/485, 492/493 (bigint), 496/497, 500/501. None of them says which usage an indicator has.
- The remedy of USQ143 which sets another SQLTYPE for a `PIC X` item takes the fixed-length character code of the release's group: 454 (455 with an indicator) in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0 (the table of Server Express 4.0 SP2); 452 (453 with an indicator) in the other settled releases from Server Express 2.0 on (Server Express 2.0, 2.0.11 SP1 and 5.1; Net Express 5.1; Enterprise Developer 2.1 to 2.3; 3.0 and later; the levels between, `LEVEL-13` to `LEVEL-15`). For the releases before Server Express 2.0 and for rules without a release of Micro Focus no page gives a table: the remedy 452 there is ours, by Table 33 of the Db2 7 Application Development Guide (db2a0180.htm).
- 456 is in no list of SQLTYPE of OpenESQL, which has 408 with a length of 4 bytes for LONG VARCHAR. It is taken as 448, whose item it has here.
- The flags 8192 and 4096 are in the books from 3.0 on (BKDBDBDATAS021). 8192 with 448 or 456 is told for no release, so it is USQ143 in all.

## Points

| Point | What | At `unguaranteed` |
| --- | --- | --- |
| `USQ142`, `unspecified.sql.sqlda-order-of-bytes` | `Open`: an integer, a length of level 49, or an indicator which is sent | COMP-5, as with OpenESQL and Db2 |
| `USQ143`, `unspecified.sql.openesql-sqlda-length` | `OpenEsql`: the length of 448 and 456 without a flag where the release does not settle it (before Server Express 2.0, or no release of Micro Focus), and with 8192 in every release | COMP-5; with 8192 COMP |

Both are refused by default. A `FETCH` is refused before a row is taken, also with the SQLTYPE which DESCRIBE wrote. For `OPEN` and `EXECUTE` the point is only met where the bytes give another number in the other order: 0 and -1 run; for an indicator only its sign counts, so 1 runs too, and 200 does not. NULL runs with any value, as no number is sent then. A parameter of a prepared call of OpenESQL which comes back (`OUT`, `INOUT`) is as a `FETCH`. Neither has a value `measured`: IBM, Micro Focus and Hitachi are not measured.

Words: `not supported: the order of the bytes of SQLVAR(1), SQLTYPE 500, in an SQLDA on a little-endian machine, which depends on the precompiler: name it (OpenESQL or Db2), or describe a COMP-3 item, SQLTYPE 484`; for HiRDB, in each of the three messages (of an integer, of a length and of an indicator), `as HiRDB has data codes of its own (UAP Development Guide, 8.2.11 and Appendix B.1), and its SQLDA is not executed yet: name the host variables in USING or INTO instead of the SQLDA` replaces the whole tail from `which depends on the precompiler` to the end, so a HiRDB message has neither 484 nor 452 nor `MOVE 0`; for a length `name it (Db2; with OpenESQL it depends on the release, USQ143 before Server Express 2.0 and with 8192), or describe a PIC X item, SQLTYPE 452`, where 452 is Table 33 of the Db2 7 Application Development Guide (db2a0180.htm), CHAR or CHAR NULL; for the indicator `the order of the bytes of the indicator of SQLVAR(1), which is NULL in one order and not in the other: … or MOVE 0 to it for a value and -1 for NULL`; and `not supported: the length item of SQLVAR(1), SQLTYPE 448, which can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and the pages of this release do not tell which one the SQLTYPE means (those from Server Express 2.0 on have COMP-5, HRDBRHESQL18 of Enterprise Developer 2.3): set SQLTYPE to 452 and describe a PIC X item` where the release does not settle it; where it settles it, the point is only with 8192: `not supported: the length item of SQLVAR(1), SQLTYPE 448, with 8192, as no page has 8192 for a length: take 8192 away and declare the length COMP-5 (HRDBRHESQL18 of Enterprise Developer 2.3), or set SQLTYPE to 452 and describe a PIC X item`, with 454 in place of 452 in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0; where the release does not settle it and 8192 is there: `not supported: the length item of SQLVAR(1), SQLTYPE 448, which can be COMP or COMP-5 (xmk1742952487196 of Visual COBOL 12.0), and the pages of this release do not tell which one the SQLTYPE means (those from Server Express 2.0 on have COMP-5, HRDBRHESQL18 of Enterprise Developer 2.3), and no page has 8192 for a length: set SQLTYPE to 452 and describe a PIC X item`, without `take 8192 away and declare the length COMP-5`, which is still refused there.

To write with the code: `what` of USQ143 is the length of 448 and 456 with little-endian rules and OpenESQL, in a release before Server Express 2.0 or without a release of Micro Focus, or with 8192 in every release. The releases before Server Express 2.0 are `LEVEL-1` to `LEVEL-9`, `COBOL-3.2`, `OC-4.1`, `NE-3.0` and `NE-3.1` (`LEVEL-10` stands for `OC-4.1`); a level which stands for another release is that release. `what` and `searched` are the same in `crates/cobaltite-rules/unspecified/sql.toml` and `crates/cobaltite-java/src/Unspecified.java`. `searched` of USQ143 names dbdtyp.htm and dbdata.htm of Server Express 2.0 and 2.0.11 SP1, dbdtyp.htm and dbdata.htm of Server Express 2.2 SP1 (454/455 for fixed-length character), dbdtyp.htm of Net Express 4.0, 5.0 and 5.0 WS3 and of Server Express 4.0 SP2 and 5.0, classic/dbdata.htm of Server Express 4.0 SP2 (454/455 for fixed-length character), rhesql18.htm of Server Express 5.1, HRDBRHESQL18 of Enterprise Developer 2.1 to 2.3 (448/449 with a length COMP-5; 452/453; 492/493) and of 3.0 to 5.0 (no items), fnw1742952544182 of 11.0 and 12.0 (names and values only, ESQL-CHAR 452), BKDBDBDTYP of 2.1 to 2.2 Update 1 and BKDBDBDTYPU015, fhsqld.htm of Object COBOL 4.1 and dbdtyp.htm of Net Express 3.0 and 3.1 (no SQLTYPE table); it says that the point is for the releases before Server Express 2.0 and for 8192 in every release, that from 3.0 on the SQLDA pages are silent and the older books count (evidence.md), so the releases from Server Express 2.0 on settle the length as COMP-5, and that the fixed-length character code of the table differs: 454/455 in Server Express 2.2 and in the table of Server Express 4.0 SP2 (also for Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0), 452/453 in the other settled releases, and no table before Server Express 2.0; the web in English, Japanese and Chinese on 2026-12-30 (docs/evidence/sql.md). docs/evidence/sql.md no longer calls dbdtyp.htm not read, nor the length "not told" for all releases, and has the table above with the older books counting from 3.0 on and the fixed-length codes 452/454 by release group. `docs/unspecified-behaviour.md`, the guide and the compatibility tables say the same, in three languages: the guide's row on USQ142 no longer says "for 448 and 456 only db2", as with `openesql` the length is COMP-5 from Server Express 2.0 on (USQ143 stays for the releases before and for 8192); the USQ143 message with 8192 and the rows of Who is affected name 454 in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0, and 452 in the other settled releases; the HiRDB row and the words of USQ142 for HiRDB name only the host variables in `USING` or `INTO` (no 484, 452 or `MOVE 0`); and the compatibility tables say the length for 448 and 456 is COMP-5 from Server Express 2.0 on, with USQ143 before it and with 8192.

## Decisions

| Decision | Reason |
| --- | --- |
| The flags hold for `FETCH` too | One SQLDA serves all three; the page of FETCH (zbg1742952470400 of Visual COBOL 12.0) lets the program overwrite SQLTYPE, and what DESCRIBE writes is COMP-5 in general (BKDBDBDATAS022 of Visual COBOL 11.0) |
| A length of 448 goes by the release | The SQLDA of Server Express 2.0 to Enterprise Developer 2.3 has COMP-5 for it; from 3.0 on the SQLDA pages are silent, and the older books count (evidence.md). The releases before Server Express 2.0 say only COMP or COMP-5, and no release has 8192 for a length. The remedy with a `PIC X` item takes the fixed-length character code of the release group: 454 in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0 (the table of Server Express 4.0 SP2); 452 in the others from Server Express 2.0 on (and by Table 33 of the Db2 guide before it) |
| The flags hold for all releases | Older books name only the fields to fill, and nothing which says otherwise |
| A COMP item with a plain SQLTYPE is a warning, not a refusal | The page tells the result: the bytes are taken as COMP-5. A refusal would stop a program whose result is certain |
| The warning comes whatever the value is | A message which depends on the data is met too late |
| Db2 goes by the table of IBM for Linux, UNIX and Windows, also for its level-49 length | It is of the SQLDA, and dbedb2.htm says the same of integers. A program for z/OS has COMP, which is right there; with little-endian rules it is warned |
| The items are found by the address and for the whole run | The SQLDA is often filled in another program than the one which has the EXEC SQL, and pointers are moved within a record |
| Only a program which describes an SQLDA notes its records | Others pay nothing for it. An address which such another program took and passed on is not known |
| A COMP indicator without 4096 is warned only where a sent value has another sign in the other order | 0, -1 and all others whose sign is one do the same in both orders, and most programs have only these |

For a length in a release which settles it (from Server Express 2.0 on): `the length of SQLVAR(1) is at X-L, which is COMP, but its SQLTYPE 448 is for a COMP-5 length, so its bytes are taken in the other order: declare X-L COMP-5 (HRDBRHESQL18 of Enterprise Developer 2.3)`, with no word of 8192. With 8192 at `unguaranteed`, where the length is COMP: `the length of SQLVAR(1) is at X-L, which is COMP-5, but its SQLTYPE 448 with 8192 is for a COMP length, so its bytes are taken in the other order: take 8192 away from SQLTYPE, or declare X-L COMP`.

Warning, by `tell` of `unspecified.rs`, in Java `Cobol.noted`: `SQLVAR(1) is at X, which is BINARY, but its SQLTYPE 500 is for a COMP-5 item, so the bytes of the number are taken in the other order: add 8192 to SQLTYPE, or declare X COMP-5 (cck1742952470485 of Visual COBOL 12.0)`. Its ID is `run.sql.sqlda-order`. With 8192 at a COMP-5 item: `take 8192 away from SQLTYPE, or declare X COMP`. With Db2: `declare X COMP-5`, and no word of 8192, which Db2 does not have (db2a0180.htm of the Db2 7 Application Development Guide). The usage is that of the item. For the indicator: `the indicator of SQLVAR(1) is at I, which is COMP, but its SQLTYPE is for a COMP-5 indicator, so NULL is sent for a value which is below 0 in the other order of its bytes, such as 200, and a value for NULL, such as -2767: add 4096 to SQLTYPE, or declare I COMP-5`; with 4096 at a COMP-5 item `take 4096 away from SQLTYPE, or declare I COMP`; with Db2 only `declare I COMP-5`. Each once for an item at an SQLVAR, with how often: the text has no value, and SQLTYPE without what it says of the indicator.

## Who is affected

For the guide, in three languages, in openesql.md, with an example which a test runs: an SQLDA with a COMP item, the warning, and the line `ADD 8192 TO SQLTYPE(1)`.

| A program with little-endian rules which | Old | New | What to do |
| --- | --- | --- | --- |
| has OpenESQL and a COMP, COMP-4 or BINARY item at SQLDATA with SQLTYPE 500, 496 or 492 | the right number | the bytes swapped, 1792 for 7, with a warning | Add 8192 to SQLTYPE, or declare the item COMP-5 |
| has Db2 and such an item, or a COMP length with 448 or 456 | the right number or text | the bytes swapped, with a warning; a length too long is refused | Declare the item, or the length, COMP-5 |
| does so, or sends such a COMP indicator, by an address which a program without an SQLDA took, or for an item behind an OCCURS DEPENDING ON | the right number, or the value | the bytes swapped, and NULL for an indicator such as 200, **without a warning** | The same; look for each SQLDA |
| has OpenESQL or Db2 and a COMP-5 item there | the bytes swapped, without a word | the right number | None |
| has OpenESQL or Db2 and sends a COMP indicator whose value has another sign in the other order, such as 200 | the value | NULL, with a warning | OpenESQL: add 4096 to SQLTYPE, or declare the indicator COMP-5; Db2: declare it COMP-5; or have only 0 and -1 in it |
| does so with a COMP-5 indicator | NULL was sent, without a word | the value | None |
| does so with no precompiler told | the value with COMP, NULL with COMP-5 | refused, `USQ142` | Name the precompiler, or `MOVE 0` to the indicator |
| does so with HiRDB | the value with COMP, NULL with COMP-5 | refused, `USQ142` | Name the host variables in `USING` or `INTO` instead of the SQLDA |
| has OpenESQL of Server Express 2.0 or later (to 12.0, `MF` alone), and SQLTYPE 448 or 456, also from DESCRIBE | right with a COMP length, wrong or refused with COMP-5 | right with COMP-5; with COMP the bytes swapped, with a warning, and a length too long is refused | Declare the length COMP-5 |
| has OpenESQL of a release before Server Express 2.0 (Micro Focus COBOL 3.2, the levels before Object COBOL 4.1, Object COBOL 4.1, Net Express 3.0 and 3.1), or rules without a release of Micro Focus as `--dialect GC`, and SQLTYPE 448 or 456, also from DESCRIBE | right with a COMP length, wrong or refused with COMP-5 | refused, `USQ143` | SQLTYPE 452 with a PIC X item (ours there, by Table 33 of the Db2 7 Application Development Guide), or `--unspecified USQ143=unguaranteed`, with 8192 for a COMP length |
| has OpenESQL from Server Express 2.0 on and 8192 with SQLTYPE 448 or 456 | refused, `not supported: SQLTYPE` | refused, `USQ143` | Take 8192 away and declare the length COMP-5, or set SQLTYPE to 452 and describe a PIC X item, 454 in Server Express 2.2 and in Net Express 4.0 and 5.0, Server Express 4.0 SP1 and SP2 and 5.0 |
| has no precompiler told, and SQLTYPE 500, 496, 492, 448 or 456 | right with COMP, wrong with COMP-5 | refused, `USQ142` | Name the precompiler; SQLTYPE 484 with COMP-3, or 452 with a PIC X item for a length; or `--unspecified USQ142=unguaranteed` for COMP-5 items |
| has HiRDB, and SQLTYPE 500, 496, 492, 448 or 456 | right with COMP, wrong with COMP-5 | refused, `USQ142` | Name the host variables in `USING` or `INTO` instead of the SQLDA |
| has a rule file which does not know the order of the bytes | big-endian | refused before the run | Set `byte-order` in the rule file |

## Known limits

- 448 takes an SQLLEN up to 255, as with Db2 for z/OS; the pages of OpenESQL have no such limit.
- SQLTYPE 480 with SQLLEN 4 is a COMP-1, as with Db2; OpenESQL has 482 for it, which is refused.
- A parameter which its program describes in the other order than the program which passes the argument is warned of by its own description: the list of the other program is known only where that takes an address too. `check` warns of such an argument.
- DESCRIBE writes 502 for a TINYINT, which `FETCH` refuses.
- With OpenESQL the flag of a table in SQLNAME is read, though its page says that SQLNAME is not used for FETCH, OPEN and EXECUTE.
