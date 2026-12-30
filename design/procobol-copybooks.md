# Host variables of Pro\*COBOL and copybooks

## Purpose and limits

Pro\*COBOL runs before the compiler and does not read `COPY`. This area is about the entries of data items which it therefore does not see, or sees only in part, and what follows for `:P` and for COMP5=YES.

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
| README of 10.1 and 11.1 (Japanese), section 1.1 | From 8.1.6 on, code in a declaration which is an extension or has an error is told only if its variable is used as a host variable |
| README of 1.8 to 8.0.5, 10.1, 11.1; release notes of 12.1, 12.2 | `COPY` in a declaration, `01 myvar COPY somefile.cpy`, in `OCCURS` and with `REPLACING` is no error of the precompiler (bugs 447329, 456419, 616243, 9128157). None tells of a host variable declared so ([evidence](../docs/evidence/sql.md#procobol-entry-partly-in-copy)) |
| 10.2, 8-12, 8-13 (26, 8.3.8.7) | `WHENEVER … DO CALL <subprogram_name> [USING <param1> …]` "calls an action subprogram". The parameters are not called host variables |

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-semantics/src/pro_cobol.rs`, `CopyStatements` | The one answer to "what does Pro\*COBOL not read". Made once for a source and kept in `Model::copies` |
| `refuse_host_variables_in_copybooks`, there | Refuses `:P`, or asks the point USQ140 |
| `is_host_variable`, there | Whether a name in SQL is a host variable: all but the parameters of `WHENEVER … DO CALL`. Asked by the refusal, the check of Declare Sections, the bytes of the areas of SQLLIB (UDT053) and the resolver |
| `unread_of`, there | What is not read of all that describes an item: its entry, the groups above, the items below, and the entries of the decision below. Asked by the refusal and for the remedies |
| `native_binaries`, there | COMP5=YES leaves an item whose `USAGE` begins with a word that Pro\*COBOL does not read, and asks the point USQ141 where the `USAGE` is in the program and the entry with it, that of the item or a level 78 in its `PICTURE` is not read whole |
| `unread_constants`, there | What is not read of the level 78 in a `PICTURE` (only between its parentheses, as `X` in `X(5)` is a symbol) and in `OCCURS`: of the program or `GLOBAL` of one around it, and on through the constants which its value names. One walk over all names of the question, in which each constant is looked at once. Of an item after `LENGTH OF`, `SIZE OF` or `START OF`, found with its qualifiers as for the value of the constant (`item_named`), only its own entry and those of the items in it are asked |
| `over_copybook` of `crates/cobaltite-parser/src/preprocessing/replacing.rs` | Puts the tag `OVER_COPYBOOK` on a word which a replacement writes over text of a copybook |
| `host_candidates`, `generated_qualifiers`, `partly_unread` of `resolve.rs` | Which of several entries of a name is meant, and what is told if that is not known |

The refusal is of the program (`Program::refused`), found before anything is lowered. `run`, `compile` and `java` give it as an error, `check` and `lint` as `uncertain`, the points USQ140 and USQ141 as errors, with the same words. The graph has the data flow as the compiler sees it, copybooks included, and does not tell the refusal, as with a host variable wholly in a copybook.

## Data

A token is not read by Pro\*COBOL if one of these holds:

- its `replaced()` has a `copybook()`: it is of a copybook of `COPY`, `-INC` or `++INCLUDE`, not of a member of `EXEC SQL INCLUDE`;
- it has the tag `OVER_COPYBOOK`: a replacement wrote it over such text;
- its place in the file is within a `copyStatement` which was done: it is of `REPLACING`. Such a token has no `replaced()` of its own.

`CopyStatements` has the places of these statements by file. A statement in a copybook has its place there too, but its words are caught by the first line already.

## Steps

1. **An entry begins in COPY** (`begin`) if its first token is not read. Pro\*COBOL knows nothing of it: it is no candidate for a host name and no qualifier in the code it generates.
2. **What is not read of an entry** (`unread`) is one of these. A statement between two entries stands beside them in the tree, not below one, and is part of neither.

   | `How` | When |
   | --- | --- |
   | `Copied` | the first word is of a copybook, or REPLACE wrote it over one |
   | `Written` | the first word is of `REPLACING` |
   | `Goes` | it begins in the program, and all words which are not read are of its `VALUE` clause or its period; or none is, and a `COPY` which was done stands in it |
   | `Partly` | it begins in the program, and another word is not read: of `PICTURE`, `USAGE`, `OCCURS`, `VARYING`, `SIGN` and every other clause |

3. **`:P` is refused** if there is one of them for the entry of P, of a group which holds it, of an item in it or of what else describes one of these (`unread_of`). `Goes` is the point USQ140, and counts only where none of the others is there. A level 66 or 88 below P is none of these entries (PHC-036).
4. **The place told**: the `COPY` statement in the program or in the member, and in brackets the first word of the entry which is of a copybook, that of the inner one for a `COPY` in a copybook. For `Copied` only the word. Where REPLACE wrote the whole entry, its place there stands for it.
5. **Of several entries named P** those which begin in COPY do not count. If two are left and one is `Partly` or `Goes`, `:P` is refused with a text of its own. It names what is taken then: the entry which is whole, by its group or with another name; if none is whole, an entry to be written in a group of its own.
6. **A parameter of `DO CALL`** is resolved as a name of COBOL: it can be in a copybook and outside a Declare Section, and a second entry of the name makes it ambiguous. The way out told is a name of its own: no page shows a parameter with a group before it.

## Decisions

- **A definition in the copybook refuses at every level.** The page keeps definitions of host variables out of copybooks. By the README of 11.1 such a declaration is told when its variable is used as a host variable.
- **Without a definition in the copybook it is a point** (USQ140; PHC-003, 004, 007, 018, 043). The sentence on definitions does not meet it, and no page tells what the precompiler does with the rest of the entry. It cannot see what else the copybook has, so `01 P COPY REC.` with `OLDCOPY` and `05 H` behind it is the same for `:H` (OLC-069). `unguaranteed` takes the whole entry.
- **Only `VALUE` and the period are no definition.** `SIGN`, `SYNCHRONIZED`, `JUSTIFIED`, `REDEFINES` and the like change what is stored or where, so they are treated as `PICTURE`.
- **An entry which only begins in the program still counts as one of the name** (PHC-020). Pro\*COBOL takes `01 myvar COPY somefile.cpy` without an error (bug 616243). That it would not know `myvar` then is told nowhere. So another entry does not take its place in silence. With `OLDCOPY` alike. It is no point: a level 01 is generated without qualifiers, so where the precompiler knows this entry, `P` is ambiguous for the compiler too, and `:G.P` names the other entry, or another name where it is in no group.
- **An entry of `REPLACING` does not count** (PHC-022), as the whole statement is not parsed.
- **COMP5=YES asks another question than `:P`** (ours; USQ141; PHC-048, 050, 051). For `:P` it is which item is meant and where it lies, so the groups above and all else that describes it count. For COMP5=YES the precompiler changes the text of an entry, so it is whether it reads that entry whole, and for an elementary item its `PICTURE`. The pages say which items are changed, and disagree: "All COMP data items (if they are potential host variables)" (A96113-04, 2-2) against "all COMP, BINARY or COMP-4 data items" (wsr1742952511382). Neither tells of an entry of which a part is in a `COPY`.

   | In the program | With COMP5=YES |
   | --- | --- |
   | `05 N PIC S9(4) COMP.` below `COPY HEAD.` (`01 G.`) or `01 G COPY DOT.` | COMP-5: the entry is read whole. That `:N` is refused is the other question |
   | `01 G COMP.` with whole items of a copybook below it | COMP-5: the entry with the `USAGE` is read whole, and the items take it from the group |
   | `01 N COMP COPY P9.`, `01 N PIC S9(4) COMP COPY V1.`, `VARYING` with a `COPY` | USQ141: the entry with the `USAGE` is not read whole |
   | `01 G COMP.` with `05 N COPY P9.` | USQ141: the entry of N is not read whole |
   | `01 N PIC S9(ML) COMP.` and `01 V PIC X(ML) VARYING.` with `78 ML` in a copybook | USQ141: the `PICTURE` cannot be read |

   The refusal is at the item or the group, one for each.
- **A word which REPLACE writes over a copybook is of the copybook** (PHC-052). Pro\*COBOL reads neither the text which is replaced nor, in the place of the entry, what comes instead. The word has the tag `OVER_COPYBOOK`, and no `Replaced`, as its place is in the REPLACE statement: messages, JSON and the graph go by that. The view of the desktop application (`convert.rs`) shows such a word as that of its operand, found by its place, and knows by it that the word was there before.
- **What describes an item from outside of its entry counts** (PHC-053, 054): the items a level 66 renames, the item or type of `SAME AS`, `TYPE` and `USAGE`, a level 78 in `PICTURE` or `OCCURS`, also through other constants and `LENGTH OF` (PHC-058 to 060). Without it Pro\*COBOL does not have the size. An item which `REDEFINES` one in a copybook has its whole description itself (PHC-033), and a level 78 in `VALUE` says nothing of it (PHC-055).

## Refusals

`not supported: the host variable <name>, <how>, which Pro*COBOL does not read: …; write the whole of it, with the groups which hold it, the items in it and what else describes it, in the program or in a member of EXEC SQL INCLUDE`

| `How` | `<how>` |
| --- | --- |
| `Copied` | `declared in a copybook of COPY (<word>)`, or `(its text is replaced by REPLACE at <place>)`; for another entry `as the entry of <F> is in a copybook of COPY (<word>)` |
| `Written` | `whose entry is written by the COPY at <statement> (<word>)` |
| `Partly` | `whose entry is partly in the COPY at <statement> (<word>)` |
| `Goes` | `whose entry has its definition in the program and goes on in the COPY at <statement> (<word>)`; behind "does not read": `, and no page tells whether it then takes <name>`; at the end the text of USQ140 |

For USQ141: `not supported: <item>, a binary item` (or `an item with VARYING, which has a binary length, and`) `whose entry is partly in the COPY at <statement> (<word>)`, or `whose PICTURE needs <constant>, which is in the COPY at …`, and `, with COMP5=YES of Pro*COBOL, …`.

For the entry of a group, of an item in it or of what else describes it, `as the entry of <F> is …` stands for `whose entry is …`.

## What changes for existing programs

| Program | Ran and | Now |
| --- | --- | --- |
| `:P` with an entry partly in a copybook or of `REPLACING` | gave the result of the whole entry | refused; the guide has the way out |
| the same with only `VALUE`, the period or a comment in the copybook | gave the result of the whole entry | refused; `USQ140=unguaranteed` keeps it |
| the same with a second entry of the name, where the first begins with words of `REPLACING` | was refused as ambiguous | runs with the second (PHC-022) |
| `WHENEVER … DO CALL "SUB" USING P`, P wholly in a copybook, or outside a Declare Section with DECLARE_SECTION=YES | was refused | runs (PHC-045) |
| the same with a second entry of the name, wholly in a copybook | took the one in the program | refused as ambiguous for COBOL, and the text says to give the item a name of its own (PHC-045) |
| COMP5=YES, `DO CALL "SUB" USING SQLCA` | ran | refused as `CALL`, UDT053 (PHC-046) |
| COMP5=YES, a binary item whose `USAGE` is of `REPLACING`, or written by REPLACE over a copybook | COMP-5 | COMP (PHC-040) |
| COMP5=YES, a binary or `VARYING` item with a `COPY` in its entry or in that with the `USAGE`, or whose `PICTURE` needs a level 78 of a copybook | COMP-5 | refused; `USQ141=unguaranteed` keeps it (PHC-048, 050, 051) |
| `:P`, P written by REPLACE over a whole entry of a copybook | ran | refused (PHC-052) |
| `:P`, P a level 66, or with `SAME AS`, a type or a level 78 in `PICTURE` or `OCCURS`, where what it names is in a copybook | ran | refused (PHC-053, 054) |
| `:P`, a group whole in the program, with a level 66 from a copybook | was refused | runs (PHC-036) |

## Known limits

- **What describes an item after `LENGTH OF` in a constant is not followed**: `78 L VALUE LENGTH OF A.` with A in the program counts as read whole, also if the `PICTURE` of A needs a constant of a copybook, A has a type of one, or, for `START OF A`, an item before A is in one. Such a program runs with `PIC X(L)`, as it did before. To follow it would lead back to the item asked about, as in `05 A PIC X(L)` in another group.
- `DO CALL "SUB" USING G.P` runs with P of G. No page shows such a parameter, and the guide does not name it.
- An entry of the program whose words `REPLACE` writes, `01 P XX X(5)` with `REPLACE ==XX== BY ==PIC==`, runs: not yet settled what Pro\*COBOL makes of it. For text in `EXEC SQL` that is `USR013`.
- A block of `EXEC SQL` in the text of `REPLACING` runs: not refused yet, as the check of the blocks goes by lines of copybooks.
- COBSQL refuses pointers, level 88 and the like "outside a copybook" by the file in which the entry begins (`cobsql.rs`), so also one whose clause is in a copybook: refused, not run wrongly.
