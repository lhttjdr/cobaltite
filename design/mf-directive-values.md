# Values of Micro Focus directives with a result of their own

`FP-ROUNDING`, `DE-EDIT"1"`, `ODOOSVS`, `NATIVE"EBCDIC"` without `CHARSET"EBCDIC"`, and `IDENTIFIERLEN`. Cases: [cases/mf-directive-values.tsv](cases/mf-directive-values.tsv). For users: [what is done with each directive](../docs/dialects/compatibility/option-effects.md) and [the points no manual settles](../docs/unspecified-behaviour.md). What was searched: [evidence](../docs/evidence/micro-focus.md#mf-directive-values-searched).

## Purpose and limits

What these directives do to a run, where their pages or the manuals they refer to tell it. What stays open keeps its point (`UAR001`, `UDI033`, `UDI014`) or gets a new one: the place of a character in the order of `NATIVE"EBCDIC"`, and the names which leave the program with `IDENTIFIERLEN`. How a directive is read and where `$SET` may have it is not here.

## Parts

| Part | What it does | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/directives/MF.toml` | the forms: `ODOOSVS` and `DE-EDIT"1"` become settings, and no longer whole points | all commands |
| `floating_stores.rs` of cobaltite-ir | which stores into `COMP-1` and `COMP-2` are alike in any case | run, compiled programs, Java |
| `lower.rs`, `operands.rs`, `statements.rs` of cobaltite-ir | the counters of `ODOOSVS`, the order of `NATIVE`, the refusals before a run | run, compiled programs, Java |
| cobaltite-runtime | de-editing without the picture (`Editing::with_digits_as_they_stand`), the two numbers of a constant (`Floating::stores_alike`), the order of characters, the refusals during a run | run, compiled programs |
| `Cobol.java` | the same rules | Java |
| the names of cobaltite-semantics | `IDENTIFIERLEN` | all commands |

## Data and states

- **Counter of `ODOOSVS`:** for each object of `DEPENDING ON` a hidden number beside it, with the states *unknown* (never computed, or changed by something no page counts) and *computed, with this number*. The length of a group, the place of what follows a table, and the length of a record written take the counter, not the object.
- **Order of `NATIVE"EBCDIC"`:** a table of the places in EBCDIC of the ASCII characters by HRLHLHACHA01 (VC 11.0 ja), with `{` and `}` by HRLHLHCLANU933 (ED 2.1 ja). `[`, `]` and `^` have no place there, as the bytes outside ASCII. The data stay ASCII.
- **Name of `IDENTIFIERLEN`:** the written name for messages, and its first part for all comparisons of names: 62 or 128 bytes; 30 or 31 characters, but bytes in a UTF-8 source.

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
3. `NATIVE"EBCDIC"`: the order is used where a program has no `PROGRAM COLLATING SEQUENCE`, and for the keys of `SORT` and `MERGE` without `COLLATING SEQUENCE`. `ALPHABET ... IS NATIVE` is this order too, and so are conditions with `THRU`, `SEARCH ALL`, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, `ORD` and `CHAR`. `HIGH-VALUE` is above and `LOW-VALUE` below every character in a comparison.
4. `IDENTIFIERLEN`: names are cut when they are looked up, so that two definitions which are the same after the cut follow the rules for a name defined twice. `COPY REPLACING` and `REPLACE` compare whole words before that.

### Stores into COMP-1 and COMP-2

No page tells whether a result of an arithmetic statement is stored as the nearest number of the format or as the cut one (the next towards zero). A store runs where that makes no difference, which is decided before the run, in this order:

1. **The value is a constant of fixed-point literals.** Both numbers are computed. Same bytes: it runs, whatever is done with the item later; as a sender of an arithmetic statement the item is still `UAR001`. Other bytes: `UAR001`. The example of HRCDRHCDIR8R is such a constant: 8.7 is 8.69999980926513671875 in a `COMP-1` both ways.
2. **The value is an integer by its pictures**, from `+`, `-` and `*`, with at most 7 digits for `COMP-1` and 15 for `COMP-2`. It is held exactly, so it runs.
3. **The value has decimals**, from `+`, `-` and `*` of fixed-point items, with at most 6 digits for `COMP-1` and 15 for `COMP-2`, and every other use of the item in the program is a receiver (of `MOVE`, `INITIALIZE` or an arithmetic statement which replaces it) or a `MOVE` to a fixed-point item without decimals. The names are looked for in the whole program, so a second item of the same name makes it refuse. It runs. An item in a group that is used as a whole, with `REDEFINES`, `EXTERNAL` or `GLOBAL`, or in the linkage section or a file does not count here.
4. **The value is one `COMP-1` or `COMP-2` item alone**, in a `COMPUTE`. It is a copy and no operation, so it runs ([mf-move-floating.md](mf-move-floating.md), MFL-033).
5. Anything else: `UAR001`.

The digits of a value are the most its pictures allow. Rules 2 and 3 are for the IEEE formats only; with the hexadecimal ones only rule 1 holds. What runs by these rules gives no warning.

## Decisions

- **The OS/VS COBOL guide of IBM (SC28-6483-2) is evidence for `ODOOSVS`**, as HRCDRHCDIR8Z (VC 11.0 ja) gives the directive as the processing compatible with that compiler. Both are cited.
- **`ADD` to the object counts as a change:** the guide uses it so in an example (p. 172), though its rule names only a move (p. 169).
- **Counters, not lengths:** one object can be for tables in several records, and the place of what follows a table needs the number too.
- **Refused at the use, not before the run:** a program whose length is not used, or which does `MOVE N TO N` first, as the guide shows (SC28-1939-02 p. 167), has a settled result.
- **All arithmetic statements count, not only `ADD`:** the page of the directive speaks of the time when the item is modified.
- **`RETURN` computes as `READ` does:** the program of figure 152 (SC28-6483-2 pp. 375-376) uses the record right after it.
- **An example of a page runs.** So `UAR001` is not asked for every floating-point receiver, only where the two ways to store can be told apart.
- **Fewer decimals are not enough for rule 3.** 1.10 stored in a `COMP-1` is 1.10000002384 or 1.09999990463, and a `PIC 9V9` gets 1.1 or 1.0. Only without decimals is every value safe: a value which is no integer is at least one unit of its last decimal away from one, and the error is smaller; an integer is held exactly.
- **Characters outside ASCII have no place in the order**, as no page tells it, nor have `[`, `]` and `^`. An equality is decided without the order, so only a comparison or a key where such a byte decides is refused.
- **Keys of indexed files stay in the order of ASCII** (HRCDRHCDIR4I, VC 11.0 ja).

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
| a character without a place which decides an order with `NATIVE"EBCDIC"`; `CHAR` of a place whose character is not in ASCII | at the comparison, the sort or the function | a new point |
| `MOVE` of `HIGH-VALUES` with `NATIVE"EBCDIC"` | before the run | the same point |
| with `IDENTIFIERLEN`, a longer name in `PROGRAM-ID`, `CALL`, `CANCEL`, `ENTRY`, `EXTERNAL` or `ASSIGN` | before the run | a new point |
| a name whose last byte that counts is within a character; `XML GENERATE` and `JSON GENERATE` of an item with a longer name | before the run | none, not yet |

## Known limits

- Not done yet: `ODOOSVS`, `NATIVE"EBCDIC"` alone and names longer than `IDENTIFIERLEN` are refused as a whole before the run. The rows with the state `defect` are what the pages settle.
- `MOVE` to and from a floating-point item is not covered by `UAR001`: it stores the nearest number, and gives a fixed-point receiver the cut digits of the exact binary value ([mf-move-floating.md](mf-move-floating.md)). So 8.7 moved to a `COMP-1` and on to a `PIC 9V9` is 8.6.
