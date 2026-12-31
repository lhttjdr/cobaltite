# EXEC SQL and host variables of Pro\*COBOL, and copybooks and REPLACE

## Purpose and limits

Pro\*COBOL runs before the compiler and does not read `COPY`. This area is about the blocks of `EXEC SQL` and the entries of data items which it therefore does not see, or sees only in part, and what follows for the program, for `:P` and for COMP5=YES. Whether it carries out `REPLACE` is told nowhere, so text of the program which `REPLACE` changes belongs here too.

- Users read [EXEC SQL and COPY](../docs/using/input/procobol-options.md#procobol-exec-sql-in-copy) and [REPLACE in EXEC SQL](../docs/using/replace.md#replace-in-exec-sql).
- Cases: [cases/procobol-copybooks.tsv](cases/procobol-copybooks.tsv); OLC-067 to OLC-073 of [cases/mf-oldcopy.tsv](cases/mf-oldcopy.tsv), with and without [`OLDCOPY`](mf-oldcopy.md).
- Blocks of `EXEC SQL` which begin on a line of a copybook: [the lines which Pro\*COBOL reads](procobol-lines.md).
- Only with `--sql oracle` and COBSQL. OpenESQL, Db2 and HiRDB are not concerned, but for what `COPY` in a block is (steps 13 to 17, PHC-100 to 109).

## Pages

| Version | Page |
| --- | --- |
| 9.0 to 26 | "Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables" (26, 2.2.8, GUID-0499C071; 10.2, 2-10) |
| 8.1.5, 8.1.6 | "Copy statements are not supported by Pro\*COBOL" (8.1.6, 2-14) |
| 8.0.5 | "only INCLUDEd files are precompiled" (2-12) |
| README of 10.1 and 11.1 (Japanese), section 1.1 | From 8.1.6 on, code in a declaration which is an extension or has an error is told only if its variable is used as a host variable |
| README of 1.8 to 8.0.5, 10.1, 11.1; release notes of 12.1, 12.2 | `COPY` in a declaration, `01 myvar COPY somefile.cpy`, in `OCCURS` and with `REPLACING` is no error of the precompiler (bugs 447329, 456419, 616243, 9128157). None tells of a host variable declared so ([evidence](../docs/evidence/sql.md#procobol-entry-partly-in-copy)) |
| README of 10.1 and 11.1 (Japanese), 706521 and 903909; release notes of 12.1 and 12.2, 7288085 | Errors in reading the syntax of `REPLACE`: it reads the statement. Whether it carries it out, or looks for `EXEC SQL` in a pseudo-text, is told nowhere ([evidence](../docs/evidence/micro-focus.md#mf-replace-in-exec-sql)) |
| 10.2, 8-12, 8-13 (26, 8.3.8.7) | `WHENEVER … DO CALL <subprogram_name> [USING <param1> …]` "calls an action subprogram". The parameters are not called host variables |

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-rules/src/pro_cobol_text.rs`, `SourceStatements` | The one answer to "what does Pro\*COBOL not read, or perhaps read otherwise", for entries and blocks. The analysis keeps it in `Model::copies`; the parser makes its own, as it refuses blocks before the analysis |
| `blocks_not_read`, there | The blocks of which a word is not read, but those which a line of a copybook tells already |
| `CobolParser::parse` of `crates/cobaltite-parser/src/parser.rs` | Refuses the blocks, and asks the point USR013 for those which `REPLACE` changes |
| `Replacing::replaced_in_sql` of `crates/cobaltite-cobol/src/sources/replacing.rs` | Where a replacement changes, makes or takes away text of a block, and whether over or with text of a copybook. The one reader of what is not in the tree any more |
| `refuse_host_variables_in_copybooks` of `crates/cobaltite-semantics/src/pro_cobol.rs` | Refuses `:P`, or asks the points USQ140 and USR013 |
| `is_host_variable`, there | Whether a name in SQL is a host variable: all but the parameters of `WHENEVER … DO CALL`. Asked by the refusal, the check of Declare Sections, the bytes of the areas of SQLLIB (UDT053) and the resolver |
| `unread_of`, there | What is not read of all that describes an item: its entry, the groups above, the items below, and the entries of the decision below. Asked by the refusal and for the remedies |
| `native_binaries`, there | COMP5=YES leaves an item whose `USAGE` begins with a word that Pro\*COBOL does not read, and asks the point USQ141 where the `USAGE` is in the program and the entry with it, that of the item or a level 78 in its `PICTURE` is not read whole |
| `rewritten` and `rewritten_but_value` of `SourceStatements` | Whether `REPLACE` changes an entry of the program, with or without its `VALUE` clause |
| `unread_constants`, there | What is not read of the level 78 in a `PICTURE` (only between its parentheses, as `X` in `X(5)` is a symbol) and in `OCCURS`: of the program or `GLOBAL` of one around it, and on through the constants which its value names. One walk over all names of the question, in which each constant is looked at once. Of an item after `LENGTH OF`, `SIZE OF` or `START OF`, found with its qualifiers as for the value of the constant (`item_named`), only its own entry and those of the items in it are asked |
| `over_copybook` of `crates/cobaltite-parser/src/preprocessing/replacing.rs` | Puts the tag `OVER_COPYBOOK` on a word which a replacement writes over text of a copybook |
| `host_candidates`, `generated_qualifiers`, `partly_unread` of `resolve.rs` | Which of several entries of a name is meant, and what is told if that is not known |

The refusal is of the program (`Program::refused`), found before anything is lowered. `run`, `compile` and `java` give it as an error, `check` and `lint` as `uncertain`, the points USQ140 and USQ141 as errors, with the same words. The graph has the data flow as the compiler sees it, copybooks included, and does not tell the refusal of an entry; that of a block is among the warnings of the unit, as each warning of the parser.

## Data

A token is not read by Pro\*COBOL if one of these holds:

- its `replaced()` has a `copybook()`: it is of a copybook of `COPY`, `-INC` or `++INCLUDE`, not of a member of `EXEC SQL INCLUDE`;
- it has the tag `OVER_COPYBOOK`: a replacement wrote it over such text;
- its place in the file is within a `copyStatement` which was done: it is of `REPLACING`. Such a token has no `replaced()` of its own.

`SourceStatements` has the places of these statements by file. A statement in a copybook has its place there too, but its words are caught by the first line already.

**A change by `REPLACE` is asked of the text taken and of its place, not of the word behind it.** `Replacing` notes each at the tree of its `REPLACE` statement (`Tree::note_replaced`): the text, whether it was of a copybook, what stands there now, and the last word before it which was not replaced. `SourceStatements` finds from that before which word of the program it stood (`Change::at`). Text taken from a copybook is no change of the program. A word which a `REPLACE` statement of a copybook writes into the program is not of the copybook, though its place is there.

| `REPLACE` | In a block | In an entry | An entry of a group, or beside one | A binary item, COMP5=YES |
| --- | --- | --- | --- | --- |
| in the program writes or overwrites | USR013 (PHC-075) | USR013 (PHC-076a to d, i, j) | USR013 where the level-numbers written put the text into the item (PHC-076g, q), else nothing (PHC-083c, n) | USR013 (PHC-079a to d, h to j); to COMP-3, USR013 (079f); to COMP-5 alone or only the `VALUE`, nothing (081a, b, f) |
| in the program takes away | USR013 (PCS-014) | USR013 (PHC-076e, f, k, l) | of the item or of a group above, USR013 (PHC-076o to t); of an item beside it or behind it, nothing (PHC-083d, i to k, m, n) | a clause, USR013 (079e); the item, USR013 (079g); the `VALUE`, nothing (081e) |
| in a copybook writes, overwrites or takes away | refused (PHC-074e, g, h) | refused (PHC-074i, j) | refused (PHC-074k) | refused (PHC-079k, l) |
| over a copybook writes or overwrites | refused (PHC-074a to c, f) | refused (PHC-052) | refused as an entry of the copybook (PHC-052) | COMP, or USQ141 (PHC-040, 080m) |
| over a copybook takes away | refused, as the `COPY` stands in the block (PHC-072d, 074d) | USQ140, as an empty copybook (PHC-004) | nothing: `COPY` between two entries (PHC-083l) | nothing |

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

7. **A block is refused at every level** if one word from `EXEC` to `END-EXEC` is not read, or a `COPY` which was done stands in it. The blocks are the nodes `execSQLStatement`, and `execTextDataStatement` with ORACLE, TOOLS or IAF. The parser does it, so nothing is analysed or run. One text names the first block and how many more there are.
8. **Each block is told once.** One which begins on a line of a copybook is told by that line (`EXEC_IN_COPYBOOK`), also where a replacement changes it or takes it away. So the tree leaves out a block with a word on such a line, and, where there is such a line, one whose words `REPLACE` wrote over a copybook.
9. **Where `REPLACE` over a copybook, or one of a copybook, leaves no block in the tree**, as when it takes the `END-EXEC` away, `replaced_in_sql` tells it, and the program is refused with a text of its own (PHC-074d, h).
10. **`USR013` is asked** for the first place where `REPLACE` changes text of the program in a block, and for each host variable, and with COMP5=YES each binary item, whose entries it changes. A program with a refusal by the page and one by the point has both told.
11. **Which entries an item has** (`entries_changed`): from its entry to the next one which is not in it, or the end of its section, each entry which begins in the text taken counts if its level-number is higher than that of the item, up to the first one which is not. Above an item, between the entry of its group and its own, one counts with a lower level-number than its own. Level 77 is as 01; levels 66, 78 and 88 do not count. It is asked for the item, those in it, what a level 66 renames, types and the item after `LENGTH OF`; of the groups above only whether another one held the item.
12. **COMP5=YES asks of the text of the program too** (`binary_taken`): a change in the data division whose text has a binary `USAGE` and which gives none. With DECLARE_SECTION=YES only in a Declare Section.

13. **Which `COPY` in a block is a statement** (`Block::copy_in` of `crates/cobaltite-parser/src/preprocessing/statement.rs`, for `CopyInclude`): one whose text up to a period comes before `END-EXEC`. The period has a space, the end of the line or of the program text (column 72) behind it. Pseudo-text and literals are passed over whole. Every other one is a word of the block, and the scan goes on behind it, so a `COPY` statement after the block is done. A block is what stands from `EXEC` with SQL, CICS, DLI, ORACLE, TOOLS, IAF or HTML to `END-EXEC`; `Replace` leaves `REPLACE` in it alone by the same answer.
14. **`COPY` is looked for before the comments of SQL are marked**, as copybooks can have SQL. So `Block` keeps the tokens of the block and has `SqlComments` mark them where `COPY`, a period or `END-EXEC` counts. The scan of the lines (`exec_after` of `compiler_directives.rs`) passes over these comments itself.
15. **A comment-entry starts no block**: `Places` (`crates/cobaltite-cobol/src/sources/places.rs`) tells where one is to `Block`, `SqlComments` and `Replacing`, and `Entries` to the scan of the lines, which has no tokens.
16. **A `COPY` statement which is left in the text of a block** (`copy_left_in_block` of `crates/cobaltite-core/src/trees.rs`), as its copybook is missing or without `--preprocess`, stops the program: with Pro\*COBOL and Db2 with their page, as the statement may not be there at all (`blocks_not_read`, `copy_in_blocks_of_db2`), else as something which is missing (part of `is_left`), also in a block of CICS or DL/I. It is told by its form, `COPY`, a name, and a period at once or after a phrase of `COPY`. Text up to a period which is no such statement is told as not parsed and stays text of the block. What is missing or was not read is told at the line and column of `COPY`, not of `EXEC` (PHC-127); the refusals of Pro\*COBOL and Db2 name the line of the block, and say so.
17. **`-INC` in column 1 and `++INCLUDE` on a line of a block** are refused with Pro\*COBOL, which would take them, or what is left of `-INC` behind column 7, for SQL (`check_library_statement`). Not in a comment of SQL. In free format `-INC` in a block is text of SQL.

What each scan gives, by the place of the word:

| | `COPY` | `REPLACE` | `-INC`, `++INCLUDE` | `END-EXEC` |
| --- | --- | --- | --- | --- |
| `--` and `/* */` of SQL | a comment (PHC-101i to k, n, 104d to f, 109i to k) | a comment (101o) | a comment, also on a line of its own (106d) | a comment, the block goes on (101l, 104g, 109l, 106f, g) |
| comment-entry | starts no block (107) | the statement behind it is done (107a, b) | a directive as elsewhere (107c) | no block to end |
| debugging line which is a comment | a comment (101m, 104h, 109m) | a comment | a comment | a comment |
| columns 73 to 80 | the period in column 72 ends it (102c, 104n) | no word | no word | no word, told by the parser |
| fixed format | by the period (102, 104, 109) | text of SQL (106c) | refused with Pro\*COBOL (106a, b), else the statement of the compiler | ends the block |
| free format | by the period (104r, s) | text of SQL | `-INC` is SQL (106e) | ends the block |
| without `--preprocess` | a statement stops the program, a word is SQL (108) | text of SQL | refused | ends the block |

## Decisions

- **`FROM COPY T.` before `END-EXEC` is a `COPY` statement** (PHC-102a): SQL in a block has no period at its end, so the text has no other reading.
- **Db2 has no `COPY` statement in a block** (PHC-109; `copy_in_blocks_of_db2` of `pro_cobol_text.rs`, asked by the parser): "Use the 'EXEC SQL' and 'END-EXEC' keyword pair to include SQL statements only. COBOL statements, such as COPY or REPLACE, are not allowed" (SC27-8845-02, p. 289). The sentence makes no difference between the precompiler and the coprocessor. A block which the `REPLACING` of a `COPY` around it writes has no such statement in it and runs (PHC-087).
- **OpenESQL carries it out** (PHC-104): a `COPY` statement "can occur in the compilation group anywhere a character-string or a separator can occur" (HRLHLHCOMP02 of Enterprise Developer 2.1). No page of OpenESQL speaks of one in a block ([evidence](../docs/evidence/sql.md#copy-in-exec-sql)).
- **`COPY TAB` without a period is SQL** (PHC-103): it is the table COPY with the alias TAB. It is told, as a period may be missing. `FROM COPY WHERE` and `LOB COPY :AMT` are not.

- **Blocks: one rule with the entries.** For a block of `REPLACING` in the program the sentence on what files of `COPY` "should not contain" does not hold; "Copy statements are not parsed" does. That Pro\*COBOL might still find `EXEC SQL` in the pseudo-text and translate it there is told nowhere, and is not offered as a point: the whole statement is not parsed, as for an entry of `REPLACING` (PHC-001).
- **`REPLACE` over a copybook is no `USR013`** (PHC-074), as for an entry (PHC-052): whether `REPLACE` is done or not, Pro\*COBOL does not see the text it is done to.
- **`REPLACE` over the program is one point for blocks, `:P` and COMP5=YES**: the one question is whether it is done before Pro\*COBOL reads. `unguaranteed`: before.
- **For `:P` each word of the entry counts, `VALUE` too** (PHC-076c): the entry as written may be none, and what the precompiler then does is told nowhere.
- **For COMP5=YES the `VALUE` does not count** (PHC-081a): the entry is whole as written, with its `USAGE`, and is converted either way. The name counts: `:TAG:-N` as written is no name.
- **A level 78 whose only use is a `VALUE`, a level 66 or 88 below P, and text between two entries do not count** (PHC-083).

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
- **A word which REPLACE writes over a copybook is of the copybook** (PHC-052). Pro\*COBOL reads neither the text which is replaced nor, in the place of the entry, what comes instead. The word has the tag `OVER_COPYBOOK`. Its place and its `Replaced` are those of its first part ([copied text](copied-text.md)): of the operand in the REPLACE statement, or of the copybook for a word which `TRAILING` writes, as that begins with its text: messages, JSON and the graph go by that. The view of the desktop application (`convert.rs`) shows a word with the place of its operand as that operand, and knows by the tag that the word was there before.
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

For a block: `not supported: <block>, which Pro*COBOL does not read: …; write the whole block, from EXEC to END-EXEC, in the program or in a member of EXEC SQL INCLUDE`

| `How` | `<block>`, with `EXEC ORACLE` and the others alike |
| --- | --- |
| `Written` | `EXEC SQL written by the COPY at <statement> (<word>)` |
| `Partly`, `Goes` | `EXEC SQL at <line>, which is partly in the COPY at <statement> (<word>)` |
| `Copied` | `EXEC SQL in the text of a copybook of COPY (its text is replaced by REPLACE at <place>)` |
| none, the text is gone | `EXEC SQL, of which REPLACE changes text in a copybook of COPY at <place>` |
| `ByCopybook` | `EXEC SQL, changed at <line>, by a REPLACE statement of a copybook of COPY (<statement>)`; the text gone: `EXEC SQL, of which a REPLACE statement of a copybook of COPY changes text at <place>` |

Where the statement is in a copybook, the way out is `REPLACE OFF` in the program before the block or the entry, and its text as it is to be, for blocks, `:P` and COMP5=YES alike (PHC-085d, e, 081h).

For `USR013`: `REPLACE of text in EXEC SQL, at <place>`; `the host variable <name>, whose entry is changed by REPLACE, at <line>, and no page tells whether Pro*COBOL reads it before or after that; …`; and for COMP5=YES the text of USQ141 with `whose entry is changed by REPLACE, at <line>`, or `a binary item, whose USAGE is changed by REPLACE, at <line>`. For other entries of a group: `of which REPLACE changes the entries, at <line>`. `<line>` is that of the first word which stands in the program.

`check` and `lint` tell blocks as warnings of the parser, as `EXEC_IN_COPYBOOK`, and the entries as the points USQ140 and USQ141.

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
| A block of which a word is of `REPLACING`, or in which a `COPY` stands | ran | refused (PHC-070 to 073) |
| A block which `REPLACE` makes over a copybook, or a block or an entry which a `REPLACE` statement of a copybook changes, with `USR013=unguaranteed` | ran | refused (PHC-074) |
| COMP5=YES, a binary `USAGE` which `REPLACE` takes away | ran | refused; `USR013=unguaranteed` keeps it (PHC-079f, g) |
| `EXEC SQL` with COPY as a word, without a period, before a `COPY` statement | refused, as that one was taken with it | runs (PHC-100, 101) |
| A block with a `COPY` statement whose copybook is missing | ran, with the statement as text of SQL | refused (PHC-102b, 104c, 109b) |
| Db2, a block with a `COPY` statement | ran with the text of the copybook | refused (PHC-109) |
| The same without `--preprocess` | ran, with the statement as text of SQL | refused (PHC-108) |
| `EXEC ORACLE` changed by `REPLACE` | ran | refused; `USR013=unguaranteed` keeps it (PHC-075) |
| `:P`, and with COMP5=YES a binary item, with an entry or a group which `REPLACE` changes | ran | refused; `USR013=unguaranteed` keeps it (PHC-076 to 080) |

## Known limits

- **`VARYING` which `REPLACE` takes away from an item which no SQL uses** is not told: the precompiler makes the length of such an item without COMP5=YES too, and no page tells of that either.
- **`EJECT`, `SKIP1` and `TITLE` alone on a line of a block** are lines of the compiler with OpenESQL and Db2, so a column `EJECT` written so is lost and the statement is refused as not understood. With Pro\*COBOL they are text of the block (PHC-101g, h). No page was looked for.

- **What describes an item after `LENGTH OF` in a constant is not followed**: `78 L VALUE LENGTH OF A.` with A in the program counts as read whole, also if the `PICTURE` of A needs a constant of a copybook, A has a type of one, or, for `START OF A`, an item before A is in one. Such a program runs with `PIC X(L)`, as it did before. To follow it would lead back to the item asked about, as in `05 A PIC X(L)` in another group.
- `DO CALL "SUB" USING G.P` runs with P of G. No page shows such a parameter, and the guide does not name it.
- COBSQL refuses pointers, level 88 and the like "outside a copybook" by the file in which the entry begins (`cobsql.rs`), so also one whose clause is in a copybook: refused, not run wrongly.
