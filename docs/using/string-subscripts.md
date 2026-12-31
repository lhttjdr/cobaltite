# When `STRING`, `UNSTRING` or `INSPECT` changes its own subscripts

What to know when a program with the dialect IBM, ISO 1985 or Micro Focus gives another result after `STRING`, `UNSTRING` or `INSPECT TALLYING` than with an older version of Cobaltite.

Related: [the rule](../execution/semantic-rules.md) · [your own rule files](rule-files.md) · [all docs](../README.md)

**The subscripts, the reference modification, the lengths and the functions of all operands are evaluated once, before the statement changes anything.** Older versions of Cobaltite evaluated those of some operands in the course of the statement.

## Who is affected

Only a statement which changes, by itself, an item on which one of its operands depends:

- `UNSTRING ... INTO N PART(N)`, also with `DELIMITER IN`, `COUNT IN`, `POINTER` or `TALLYING` of an item whose subscript is `N`.
- `STRING ... INTO R`, where the subscript or the length of an item which is sent, of a delimiter or of the pointer is a part of `R`.

| Dialect | What holds | Source |
| --- | --- | --- |
| `IBM` | once, at the beginning | Enterprise COBOL 6.4 Language Reference, pp. 487, 498 and 499 |
| `ISO:1985` | once, at the beginning | X3.23-1985, XVII-68 and XVII-69 |
| `MF` | once, at the beginning | HRLHLHPDFC0B, rule 22, for `UNSTRING`; for `STRING` it follows from the directive `OLDSTRSUB`, whose default is `NOOLDSTRSUB` |
| `GC` | each operand when its turn comes; the pointer once, and `DELIMITER IN` and `COUNT IN` before the piece is moved | measured with GnuCOBOL 3.2 |
| `RM` | refused if it matters, as its manual does not tell | RM/COBOL Language Reference 8.0, chapter 6 |

## Example

The first piece is the number of the column for the second one:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(5) VALUE "3,ABC".
       01  N PIC 9 VALUE 1.
       01  POS PIC 99 VALUE 1.
       01  ALL-PARTS VALUE "---------".
           05  PART PIC X(3) OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           UNSTRING TEXT-IN DELIMITED BY "," INTO N PART(N)
           DISPLAY N " " ALL-PARTS
           STOP RUN.
```

With `IBM`, `ISO:1985` and `MF` it shows `3 ABC------`, as `N` was 1 when the statement began. With `GC` it shows `3 ------ABC`.

**A program whose subscript has no valid value before the statement stops.** If `N` is 0 in this program instead of 1, it shows nothing with `IBM`, `ISO:1985` and `MF`, and ends with `a subscript of PART is 0, and has to be from 1 to 3`. An older version showed `3 ------ABC`, as `GC` does. Use two statements, as below.

## What to write

Use two statements with a pointer, so that the second one begins with the new `N`. In place of the `UNSTRING` above, this shows `3 ------ABC` with every dialect:

```cobol
           UNSTRING TEXT-IN DELIMITED BY "," INTO N
               WITH POINTER POS
           UNSTRING TEXT-IN DELIMITED BY "," INTO PART(N)
               WITH POINTER POS
```

For `STRING`, move the subscript to an item of its own before the statement, or use two statements in the same way.

To get what GnuCOBOL does without a change of the program, set `string-subscripts = "in-turn"` under `[run]` in [your own rule file](rule-files.md). It is then no longer what the manual says.

## `INSPECT TALLYING`

**The same holds for `INSPECT ... TALLYING` with several counters, one of which is a subscript in a later phrase, or in the `REPLACING` phrase of the same statement.** RM/COBOL has the rule for it too.

| Dialect | What holds | Source |
| --- | --- | --- |
| `IBM` | once, at the beginning | Enterprise COBOL 6.4 Language Reference, p. 360 |
| `ISO:1985` | once, at the beginning | X3.23-1985, VI-96, rule 4; for the `REPLACING` phrase VI-99, rule 15 |
| `MF` | once, at the beginning | HRLHLHPDF90C |
| `RM` | once, at the beginning | RM/COBOL Language Reference 8.0, p. 6-100, rule 4 |
| `GC` | one phrase after the other | measured with GnuCOBOL 3.2 |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(4) VALUE "AABB".
       01  I PIC 9 VALUE 1.
       01  ALL-N VALUE "000".
           05  N PIC 9 OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT TEXT-IN TALLYING I FOR ALL "A" N(I) FOR ALL "B"
           DISPLAY I " " ALL-N
           STOP RUN.
```

With `IBM`, `ISO:1985`, `MF` and `RM` it shows `3 200`, as `I` was 1 when the statement began. With `GC` it shows `3 002`. For the result of GnuCOBOL with every dialect, write one `INSPECT` for each counter, and one more for `REPLACING`.

With `REPLACING` in the same statement:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LETTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(4) VALUE "AAxB".
       01  I PIC 9 VALUE 1.
       01  ALL-LETTERS VALUE "PQR".
           05  LETTER PIC X OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT TEXT-IN TALLYING I FOR ALL "A"
               REPLACING ALL "x" BY LETTER(I)
           DISPLAY I " " TEXT-IN
           STOP RUN.
```

With `IBM`, `ISO:1985`, `MF` and `RM` it shows `3 AAPB`, with `GC` `3 AARB`. For `IBM` and `MF` this is a conclusion: their pages say "only once" for the whole `INSPECT`, and also that the two phrases work as two statements.

## What is refused

**These programs ran with older versions, and are now refused before they start: nothing is shown or written.** Their result was not always that of the dialect. Write two statements, or move the value to an item of its own before the statement.

| Dialect | What | Message |
| --- | --- | --- |
| `GC` | `INSPECT TALLYING` where the text to look for, or the one after `BEFORE` or `AFTER`, depends on a counter of an earlier phrase | `INSPECT TALLYING with P in a phrase after one whose counter changes it` |
| `GC` | `STRING` with several items before one `DELIMITED BY` whose place the statement can change | `STRING with several items before DELIMITED BY A, whose place this STRING can change` |
| `GC` | the same with a function after `DELIMITED BY` whose value the statement can change | `STRING with several items before DELIMITED BY a function, whose value this STRING can change` |
| `RM` | `STRING` or `UNSTRING` which changes what the place of one of its operands depends on | `there is no rule for run.string-subscripts` |
| `IBM`, `ISO:1985`, `MF`, `RM` | `INSPECT` with `TALLYING` and `REPLACING` where a function after `REPLACING` depends on a counter | `INSPECT with TALLYING and REPLACING, with a function after REPLACING which depends on a counter` |

Only the translation to Java refuses these; `run` and compiled programs execute them:

- With `GC`, a `STRING` or `UNSTRING` whose operands move in its course.
- With `IBM`, `ISO:1985` and `MF`, a subscript, a position or a length which the statement changes, if its item has `P` in its `PICTURE` or more than 18 digits.

**Two parameters are taken for two items.** If a `CALL` gives the same item for both, the refusals above for `GC` and `RM` do not see it, and the result can differ from that of the compiler. Give each parameter an item of its own.

## An operand which is not there

**`STRING` and `UNSTRING` stop for an operand which is not there only when they come to it.** This holds for a subscript, a part or a number of occurrences which is out of range, and for an item of the `LINKAGE SECTION` without an address. The statement does not come to:

- a sender or delimiter of `STRING` behind the overflow, and each one if the `POINTER` is not in the target;
- a receiver of `UNSTRING` for which there is no piece, with its `DELIMITER IN` and `COUNT IN`;
- the delimiters, the receivers and the item of `TALLYING IN` of `UNSTRING`, if the `POINTER` is not in the text.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NO-ROOM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TEXT-IN PIC X(6) VALUE "abcdef".
       01  K PIC 9 VALUE 0.
       01  ALL-PARTS VALUE "pqr".
           05  PART PIC X OCCURS 3 TIMES.
       01  R PIC X(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           STRING TEXT-IN PART(K) DELIMITED BY SIZE INTO R
               ON OVERFLOW DISPLAY "NO ROOM " R
           END-STRING
           UNSTRING TEXT-IN DELIMITED BY "," INTO R PART(K)
           DISPLAY R " " ALL-PARTS
           STOP RUN.
```

It shows `NO ROOM abc` and `abc pqr` with `IBM`, `ISO:1985`, `MF` and `GC`: there is no room for `PART(K)`, and no piece for it. If `R` has seven characters, the statement comes to `PART(K)`, and the run stops with `a subscript of PART is 0, and has to be from 1 to 3`.

- **Who is affected:** programs of these four dialects translated with an earlier `cobaltite java`. They stopped at such a statement, with the message above or with `a record is used, but it has no address`. Translate them again: they go on, as with `run` and as compiled programs do, but for the last "not yet" below. A test such as `IF K > 0` before the statement is not needed for this.
- **A function is evaluated at the beginning** with `IBM`, `ISO:1985` and `MF`, also behind an overflow: `STRING TEXT-IN FUNCTION UPPER-CASE(PART(K)) DELIMITED BY SIZE INTO R` stops, unless a `POINTER` is not in the target. With `GC` it is evaluated when its turn comes.
- **Not yet with `GC`** where some bytes are not known, as with `rest = "unknown"` in the [description of the input](input/README.md): `run` and compiled programs stop, as they look at all operands before the statement.
- **Not yet in Java, for `STRING` only**, where the characters of an item are not known, such as `B` after a `MOVE` from new memory of `CBL_ALLOC_MEM`: Java can still stop where it checks those characters eagerly, and the message names the item or the result of the function. `STRING FUNCTION TRIM(B) DELIMITED BY SIZE INTO R POINTER P` with 0 in `P`, or `B DELIMITED BY ","` behind an overflow, stops with `B is used, but what is in it is not known`; with `FUNCTION UPPER-CASE(B) DELIMITED BY ","` behind an overflow the message is `the result of the function is used, but what is in it is not known`. In other cases, as `STRING W DELIMITED BY SIZE B DELIMITED BY SIZE INTO A`, Java goes on as `run` does; `UNSTRING` has no such stop, as `UNSTRING W DELIMITED BY "," INTO A T` with T unknown goes on as `run` does. Give `B` a value before, or write `IF P > 0` around the statement.
- **The target of `STRING` and the sender of `UNSTRING` have to be there in any case**, also if the `POINTER` is not in the text.
