# Host variables of Pro\*COBOL and copybooks

## Purpose and limits

Pro\*COBOL runs before the compiler and does not read `COPY`. This area is about the entries of data items which it therefore does not see, or sees only in part, and what follows for `:P`.

- Users read [EXEC SQL and COPY](../docs/using/input/procobol-options.md#procobol-exec-sql-in-copy).
- Cases: [cases/procobol-copybooks.tsv](cases/procobol-copybooks.tsv); OLC-067 to OLC-073 of [cases/mf-oldcopy.tsv](cases/mf-oldcopy.tsv), with and without [`OLDCOPY`](mf-oldcopy.md).
- Blocks of `EXEC SQL` in a copybook: [the lines which Pro\*COBOL reads](procobol-lines.md).
- Only with `--sql oracle` and COBSQL. OpenESQL, Db2 and HiRDB are not concerned.

## Pages

| Version | Page |
| --- | --- |
| 9.0 to 26 | "Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables" (26, 2.2.8, GUID-0499C071; 10.2, 2-10) |
| 8.1.5, 8.1.6 | "Copy statements are not supported by Pro\*COBOL" (8.1.6, 2-14) |
| 8.0.5 | "only INCLUDEd files are precompiled" (2-12) |
| README of 1.8 to 8.0.5, 10.1, 11.1; release notes of 12.1, 12.2 | `COPY` in a declaration, `01 myvar COPY somefile.cpy`, in `OCCURS` and with `REPLACING` is no error of the precompiler (bugs 447329, 456419, 616243, 9128157). None tells of a host variable declared so ([evidence](../docs/evidence/sql.md#procobol-entry-partly-in-copy)) |

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-semantics/src/pro_cobol.rs`, `CopyStatements` | The one answer to "what does Pro\*COBOL not read". Made once for a source and kept in `Model::copies` |
| `refuse_host_variables_in_copybooks`, there | Refuses `:P` |
| `host_candidates`, `generated_qualifiers` of `resolve.rs` | Which of several entries of a name is meant |

The refusal is of the program (`Program::refused`), found before anything is lowered. `run`, `compile` and `java` give it as an error, `check` and `lint` as `uncertain`, with the same words. The graph has the data flow as the compiler sees it, copybooks included, and does not tell the refusal, as with a host variable wholly in a copybook.

## Data

A token is not read by Pro\*COBOL if one of these holds:

- its `replaced()` has a `copybook()`: it is of a copybook of `COPY`, `-INC` or `++INCLUDE`, not of a member of `EXEC SQL INCLUDE`;
- its place in the file is within a `copyStatement` which was done: it is of `REPLACING`. Such a token has no `replaced()` of its own.

`CopyStatements` has the places of these statements by file. A statement in a copybook has its place there too, but its words are caught by the first line already.

## Steps

1. **An entry begins in COPY** (`begin`) if its first token is not read. Pro\*COBOL knows nothing of it: it is no candidate for a host name and no qualifier in the code it generates.
2. **An entry is partly in COPY** (`first_in`) if it begins there, has a token of a copybook, or has a `copyStatement` below it which was done. The parser puts a statement between two entries beside them, not below one. The place told is the first word of a copybook in the entry, that of the inner one for a `COPY` in a copybook, else the start of the statement.
3. `:P` is refused if this holds for the entry of P, of a group which holds it or of an item in it. A level 66 or 88 below P is none of these (PHC-036). All places of SQL which name an item are references below `execSQLStatement`, so no statement has a rule of its own.

## Decisions

- **Any part in the copybook refuses, also where the `PICTURE` stands in the program** (PHC-003, PHC-004, PHC-018). The page keeps definitions of host variables out of copybooks and does not divide a definition. That the precompiler takes the entry without an error does not say what it knows of the item.
- **An entry which only begins in the program still counts as one of the name** (PHC-020). By bug 616243 Pro\*COBOL takes `01 myvar COPY somefile.cpy` as a data description. That it would not know `myvar` then is told nowhere, so a second entry does not take its place in silence. With `OLDCOPY` alike.
- **An entry of `REPLACING` does not count** (PHC-022), as the whole statement is not parsed.
- **One message** for whole and partial entries. It names the place, so the reader finds the `COPY`.
- **No level of the policy accepts it**: the page forbids the form.

## Refusals

`not supported: the host variable <name>, declared in a copybook of COPY (<file>: line <n>), which Pro*COBOL does not read: …; write the whole of it, with the groups which hold it and the items in it, in the program or in a member of EXEC SQL INCLUDE`

## What changes for existing programs

| Program | Ran and | Now |
| --- | --- | --- |
| `:P` with an entry partly in a copybook or of `REPLACING` | gave the result of the whole entry | refused; the guide has the way out |
| the same with a second entry of the name, where the first begins with words of `REPLACING` | was refused as ambiguous | runs with the second (PHC-022) |
| `:P`, a group whole in the program, with a level 66 from a copybook | was refused | runs (PHC-036) |

## Known limits

- COMP5=YES makes a binary item COMP-5 whose `USAGE` is of `REPLACING`, though Pro\*COBOL does not read it: a defect, PHC-040. `native_binaries` asks for the copybook alone.
- An entry whose words `REPLACE` writes, `01 P XX X(5)` with `REPLACE ==XX== BY ==PIC==`, runs: not yet settled what Pro\*COBOL makes of it. For text in `EXEC SQL` that is `USR013`.
- A block of `EXEC SQL` in the text of `REPLACING` runs: not refused yet, as the check of the blocks goes by lines of copybooks.
- COBSQL refuses pointers, level 88 and the like "outside a copybook" by the file in which the entry begins (`cobsql.rs`), so also one whose clause is in a copybook: refused, not run wrongly.
