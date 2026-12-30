# Values of Micro Focus directives with a result of their own

`FP-ROUNDING`, `DE-EDIT"1"`, `ODOOSVS`, `NATIVE"EBCDIC"` without `CHARSET"EBCDIC"`, `IDENTIFIERLEN`, and `DBSPACE` by the product. Cases: [cases/mf-directive-values.tsv](cases/mf-directive-values.tsv). For users: [what is done with each directive](../docs/dialects/compatibility/option-effects.md) and [the points no manual settles](../docs/unspecified-behaviour.md). What was searched: [evidence](../docs/evidence/micro-focus.md#mf-directive-values-searched).

## Purpose and limits

What these directives do to a run, where their pages or the manuals they refer to tell it. `NATIVE"EBCDIC"` has [a page of its own](mf-native-ebcdic.md). What stays open keeps its point (`UAR001`, `UDI033`, `UDI014`) or gets a new one: `CALL` with the whole name of a program which `IDENTIFIERLEN` cuts (`UDI080`). How a directive is read and where `$SET` may have it is not here.

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/directives/MF.toml` | the forms: `ODOOSVS` and `DE-EDIT"1"` become settings, and no longer whole points | all commands |
| `floating_stores.rs` of cobaltite-ir | which stores into `COMP-1` and `COMP-2` are alike in any case | run, compiled programs, Java |
| `lower.rs`, `operands.rs`, `statements.rs` of cobaltite-ir | the counters of `ODOOSVS`, the refusals before a run | run, compiled programs, Java |
| cobaltite-runtime | de-editing without the picture (`Editing::with_digits_as_they_stand`), the two numbers of a constant (`Floating::stores_alike`), the refusals during a run | run, compiled programs |
| `Cobol.java` | the same rules | Java |
| `long_words.rs` and `reserved.rs` of cobaltite-grammars | `IDENTIFIERLEN`: the words of the source are cut | all commands |
| `calls.rs`, `lower.rs` of cobaltite-ir | what is refused with `IDENTIFIERLEN` | run, compiled programs, Java |
| `dbspace_at_first`, `dbspace_by` in `options/mf.rs` of cobaltite-rules | `DBSPACE` before any directive, and what a directive does to it, by the level of the product. Asked by the settings (statements) and by `dialects.rs` of cobaltite-grammars (characters of the source) | all commands |

## Data and states

- **Counter of `ODOOSVS`:** for each object of `DEPENDING ON` a hidden number beside it, with the states *unknown* (never computed, or changed by something no page counts) and *computed, with this number*. The length of a group, the place of what follows a table, and the length of a record written take the counter, not the object.
- **Word of `IDENTIFIERLEN`:** its first part is the program text: 62 or 128 bytes of the encoding of its file; 30 or 31 characters, but bytes in a UTF-8 source. The rest stays among the tokens with the tag `CUT_OFF`, as what the continuation of a line skips, so that a node still has the word as it is written (`whole_word_of` of cobaltite-semantics).

## Steps

### ODOOSVS

1. At the start every counter is *unknown*, also if the object has a `VALUE`; that of an object in the linkage section is so at every entry.
2. A statement which changes the object uses the counter from before for its own operands. The counter takes the number of the object after it.
3. What counts as a change: a `MOVE` or an arithmetic statement to the object, a `MOVE` of the object to itself, a `MOVE` to a group which has it, `MOVE CORRESPONDING` and `INITIALIZE`, which are such `MOVE`s, and a `READ` or `RETURN` of a file whose record has it. `READ` does so for every level 01 of the file, and for tables of other sections which depend on that object.
4. The counter keeps its number if the new contents are not numeric by the class test. A size error leaves both as they are.
5. A change by anything else makes the counter *unknown* until the next change that counts: `ACCEPT`, `STRING`, `UNSTRING`, `INSPECT`, `SET`, `PERFORM` and `SEARCH VARYING`, a `CALL` with the object `BY REFERENCE`, any `CALL` for an `EXTERNAL` object, `EXEC SQL` and `EXEC CICS`, and a change through `REDEFINES`, `RENAMES` or another level 01 of the file.
6. A use of an *unknown* counter stops the run there with `UDI014`. A number above the maximum or below the minimum stops it at the use too.

### The others

1. `FP-ROUNDING`: whether a receiver is rounded is chosen by the table in the evidence, before the point `UAR001` is asked for floating-point items. A floating-point receiver is then looked at before the run, see [Stores into COMP-1 and COMP-2](#stores-into-comp-1-and-comp-2).
2. `DE-EDIT"1"`: the bytes of the sending item are looked at when the `MOVE` runs. All digits: they are the number, an unsigned integer, which is moved to any numeric or edited receiver by the normal rules (HRLHLHPDFA02, VC 11.0 ja). Anything else: `UDI033`. A picture which always has a character that is no digit is refused before the run. A receiver that is not numeric or numeric edited gets the characters.
3. `IDENTIFIERLEN`: the words are cut in the source after `COPY` and `REPLACE`, which compare whole words. So everything after that has one name: two definitions which are the same follow the rules for a name defined twice, and program names, names of files and tags are the cut ones. Each word which is cut has a warning with both. Not cut: literals, numbers, `PICTURE` strings, comment entries and the text of `NOTE`, the names of `COPY` which is not carried out, and in `EXEC SQL` all but host variables and the paragraphs of `WHENEVER`.

### Stores into COMP-1 and COMP-2

No page tells whether a result of an arithmetic statement is stored as the nearest number of the format or as the cut one (the next towards zero). A store runs where that makes no difference, which is decided before the run, in this order:

1. **The value is a constant of fixed-point literals.** Both numbers are computed. Same bytes: it runs, whatever is done with the item later; as a sender of an arithmetic statement the item is still `UAR001`. Other bytes: `UAR001`. The example of HRCDRHCDIR8R is such a constant: 8.7 is 8.69999980926513671875 in a `COMP-1` both ways.
2. **The value is an integer by its pictures**, from `+`, `-` and `*`, with at most 7 digits for `COMP-1` and 15 for `COMP-2`. It is held exactly, so it runs.
3. **The value has decimals**, from `+`, `-` and `*` of fixed-point items, with at most 6 digits for `COMP-1` and 15 for `COMP-2`, and every other use of the item in the program is a receiver (of `MOVE`, `INITIALIZE` or an arithmetic statement which replaces it) or a `MOVE` to a fixed-point item without decimals. The names are looked for in the whole program, so a second item of the same name makes it refuse. It runs. An item in a group that is used as a whole, with `REDEFINES`, `EXTERNAL` or `GLOBAL`, or in the linkage section or a file does not count here.
4. **The value is one `COMP-1` or `COMP-2` item alone**, in a `COMPUTE`. It is a copy and no operation, so it runs ([mf-move-floating.md](mf-move-floating.md), MFL-033).
5. Anything else: `UAR001`.

The digits of a value are the most its pictures allow. Rules 2 and 3 are for the IEEE formats only; with the hexadecimal ones only rule 1 holds. What runs by these rules gives no warning.

## What sets DBCS and DBSPACE

Every directive whose page tells that it sets one of the two, "immediately", by the product which is given it. All pages of directives in `reference/` were searched for the two names. The code has this as one table, `SETS_DBCS` in `options/mf.rs`; the settings and the reader of the source ask it.

| Directive | up to 7 | 8 | 9 | 10, 11 | from 12 on |
| --- | --- | --- | --- | --- | --- |
| `DBCS"2"` | DBSPACE | DBSPACE | DBSPACE | DBSPACE | DBSPACE |
| `SAA`; from 8 on also with a value | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE |
| `VSC2"2"` | 1, DBSPACE | 1, DBSPACE | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE |
| `VSC2"3"`, no value; from 8 on also `"4"` | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE | 2, DBSPACE |
| `COBOL370`, `"1"`; from 10 on also `"2"` | as 9 | as 9 | 3, DBSPACE | 3, DBSPACE | 3, DBSPACE |
| `ENTCOBOL`, `OS390`, `MVS` | refused | refused | refused | refused | 3, DBSPACE |
| `NCHAR`, `JAPANESE`, `"2"` | as 9 | DBSPACE | DBSPACE | DBSPACE | DBSPACE |
| `XOPEN`, `"4"` | as 9 | 3 | 3 | 3 | 3 |
| `MF"7"` | as 9 | as 9 | 2 | 2; NODBSPACE is the default | as 10 |
| `MF"n"` above 7 | – | as 9 | 3 | 3, DBSPACE | 3, DBSPACE |

A number is the level of `DBCS`. "as 9": the book of level 9 is taken. At level 8 the pages of `COBOL370` and `MF` are there and do not tell what they set. At level 7 the page of `MF` does not either, and the pages of the others were not read.

A directive or a value which the book of the product does not have is refused, with what to write in its place (`has` and `since` in `directives/MF.toml`): `ENTCOBOL`, `OS390` and `MVS` before level 12, `COBOL370"2"` before 10 ("Must be 1"), `CONVSPACE` before 9, `VSC2"4"` and `SAA` with a value before 8. Not so `DBCS"3"` up to level 7, whose page has "Either 1 or 2": it is taken, as the message for `PIC N` and `PIC G` at these levels tells to write it. Net Express 3.0 and 3.1 are of level 11 too; no book of their directives was found, so for them this is taken from Object COBOL and Server Express of that level.

- Up to 7: `DBCS`, `SAA` and `VSC2` of the help of Microsoft COBOL 4.5 (level 7); levels 1 to 6 have no page and are taken like it, but `VSC2"2"` as later. 8: the topics DBCS, DBSPACE, JAPANESE, NCHAR, SAA, VSC2 and XOPEN of the help of Microsoft COBOL 5.0.
- 9: system-reference-2-33 (`COBOL370`), 2-34, 2-35, 2-37 (`JAPANESE`), 2-38 (`MF`), 2-39 (`NCHAR`), 2-42 (`SAA`), 2-44 (`VSC2`) and 2-45 (`XOPEN`) of B2433-90046.
- 10 and 11: cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1. 12: cyadir of Server Express 4.0 SP2.
- From 16 on: HRCDRHCDIR2I, 2J, 4E, 4J, 76, 7E, 8L, 8V, 8Y, 91, 97 and 9D of each release from 2.1 to 11.0, and the English pages of 12.0: the same in all.
- Not in it: `DIALECT`, whose list has its own `DBCS` and `DBSPACE` ([directive-sets/MF.toml](../crates/cobaltite-rules/directive-sets/MF.toml)); the forms with `NO`, of which no page tells that they set something.
- `CONVSPACE` is there from level 9 on. Up to level 8 it is refused, and the source keeps its double-byte spaces.

## Decisions

- **The OS/VS COBOL guide of IBM (SC28-6483-2) is evidence for `ODOOSVS`**, as HRCDRHCDIR8Z (VC 11.0 ja) gives the directive as the processing compatible with that compiler. Both are cited.
- **`ADD` to the object counts as a change:** the guide uses it so in an example (p. 172), though its rule names only a move (p. 169).
- **Counters, not lengths:** one object can be for tables in several records, and the place of what follows a table needs the number too.
- **Refused at the use, not before the run:** a program whose length is not used, or which does `MOVE N TO N` first, as the guide shows (SC28-1939-02 p. 167), has a settled result.
- **All arithmetic statements count, not only `ADD`:** the page of the directive speaks of the time when the item is modified.
- **`RETURN` computes as `READ` does:** the program of figure 152 (SC28-6483-2 pp. 375-376) uses the record right after it.
- **An example of a page runs.** So `UAR001` is not asked for every floating-point receiver, only where the two ways to store can be told apart.
- **Fewer decimals are not enough for rule 3.** 1.10 stored in a `COMP-1` is 1.10000002384 or 1.09999990463, and a `PIC 9V9` gets 1.1 or 1.0. Only without decimals is every value safe: a value which is no integer is at least one unit of its last decimal away from one, and the error is smaller; an integer is held exactly.
- **The words are cut, not the lookups:** COBCH1006 has the word treated "as a name consisting of the first nn characters", without an exception for a kind of name. So no place which compares names can be forgotten.
- **`DBSPACE`: the product decides, not the number in `MF"n"`.** `MF"8"` given to a product of level 10 or later is the setting of that product (cyadir); a product of level 8 or 9 has a page of its own, whose `DBSPACE` does not depend on `MF`. So `MF` without a level changes nothing of it there, and `UDI070` is not asked for `NODBSPACE` before it.
- **The source is not converted up to level 8**: the list of directives of level 8 has no `CONVSPACE`, and the first book which has it is that of level 9. A list of level 7 was not read; a directive which level 8 does not have yet is taken as not there before either. `$SET CONVSPACE` and `NOCONVSPACE` are refused there, as the product would not know them.
- **One table for `DBCS` and `DBSPACE`.** A page tells both at once, so one line has both. The first line which fits counts, so the lines for single products stand before those for all.
- **Level 9 starts with `DBSPACE`** although its book of 1994 (B2433-90046) has `NODBSPACE`: the notes on release 3.1 in `changes.1` of COBOL 3.2 are later and tell of this very change ([evidence](../docs/evidence/micro-focus.md#dbspace-default-by-level)).
- **An item in `CALL` is refused by its length**, not by what it has when the program runs: nothing runs before a refusal, and such a program is rare.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| a floating-point item as a sender of an arithmetic statement, but for a `COMPUTE` of it alone, or in a comparison; as a receiver where none of the rules 1 to 4 holds | before the run | `UAR001` |
| `DE-EDIT"1"` with a sender whose picture has `.`, `,`, `/`, `B`, a sign, `CR`, `DB` or a currency symbol | before the run | `UDI033` |
| `DE-EDIT"1"` with an edited item of more than 38 characters, or one after `GIVING` of `GOBACK`, `EXIT PROGRAM` or `STOP RUN`, which is moved where it is used | before the run | `UDI033` |
| `DE-EDIT"1"` with `ACCEPT` of an edited item of the `SCREEN SECTION` into a number or an edited number: what will be typed is not known | before the run | `UDI033` |
| `DE-EDIT"1"` with other contents which are not all digits, as a leading space or `*` | at the `MOVE` | `UDI033` |
| a length with `ODOOSVS` whose counter is *unknown*, or whose number is below the minimum | at its use | `UDI014` |
| a length with `ODOOSVS` for a number above the maximum (SC28-6483-2 p. 172) | at its use | none |
| with `ODOOSVS`: `SORT` with `USING` or `GIVING` and `RETURN INTO` for a record with `DEPENDING ON` (pp. 374, 376), an object which is not in the fixed part of every level 01 of its file (p. 172), `INITIALIZE` of an item with `DEPENDING ON` in it (HRLHLHPDF90B, VC 11.0 ja) | before the run | none: the page forbids it |
| `CALL`, `CANCEL` or `SET ... TO ENTRY` with the whole name of a program whose word `IDENTIFIERLEN` cuts, or with an item long enough for it, also where that program is in another source (`check_classes`) | before the run | `UDI080` |
| two `EXTERNAL` records of one program which `IDENTIFIERLEN` makes the same (HRLHLHPDF409) | before the run | none: the page forbids it |
| a word whose last byte that counts is within a character, or of which only digits and hyphens are left | before the run | none |

## Known limits

- Not done yet: `ODOOSVS` and names longer than `IDENTIFIERLEN` are refused as a whole before the run. The rows with the state `defect` are what the pages settle.
- `MOVE` to and from a floating-point item is not covered by `UAR001`: it stores the nearest number, and gives a fixed-point receiver the cut digits of the exact binary value ([mf-move-floating.md](mf-move-floating.md)). So 8.7 moved to a `COMP-1` and on to a `PIC 9V9` is 8.6.
- Of this only `IDENTIFIERLEN` is done: `ODOOSVS`, `DE-EDIT"1"` and, by `UAR001`, floating-point items are refused as a whole before the run. The rows with the state `defect` are what the pages settle.
- A paragraph name of digits alone which is longer than `IDENTIFIERLEN` is not cut, as it cannot be told from a number where the words are read.
- Versions before 2.1 have no `IDENTIFIERLEN`: a name longer than 128 bytes is refused there.
