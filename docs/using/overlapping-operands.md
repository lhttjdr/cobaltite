# When two operands of a statement share storage (Micro Focus, IBM)

What to change or set when a program stops because two operands of a statement share storage, also on IBM `INSPECT TALLYING` when the inspected item shares a byte with a text after `BEFORE` or `AFTER`.

Related: [behaviour no manual settles](../unspecified-behaviour.md) · [semantic rules](../execution/semantic-rules.md) · [all docs](../README.md)

**The program stops before the statement changes anything: what it showed and wrote before stays.** Three cases differ, where the program stops in the middle of the statement: a receiver which an earlier receiver numbers, as in `MOVE X TO I T(I)` or `SET JX TI(JX) TO Q`, when the new I puts T(I) on X (I has its new value then); a later receiver of a `MOVE` to items of several kinds, such as a number and a group, as in `MOVE P TO M G`, when a `CALL` or an address puts G on P (M has its new value then; [more](move-subscripts.md#what-stops-now)); and `STRING` with the point URR068 (below), when the turn of that item comes. `run`, a compiled program and Java do the same. The best remedy is [an item of its own](#use-an-item-of-its-own) between the two.

## Which programs stop

A statement stops the program when it reads one operand and changes another one, and the two have a byte in common: by `REDEFINES`, by an `EXTERNAL` record which a contained program [describes again](other-results.md#two-names-of-one-storage), by `SAME RECORD AREA` or `SAME AREA`, as a group and an item in it, by a reference modification or a subscript, or by an address. An item given twice to a `CALL` or `INVOKE` is one storage for both names of the called program or method: twice after `USING`, or after `USING` and after `RETURNING`. Micro Focus warns of `INVOKE … USING X RETURNING X` (`opusob` of Server Express 4.0 SP2). Micro Focus and IBM call the result undefined. On IBM only, `INSPECT TALLYING` also stops when the inspected item shares a byte with a text after `BEFORE` or `AFTER` (identifier-4), though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387); Micro Focus has no such rule for `TALLYING`. The statements are:

- `MOVE`, `STRING`, `UNSTRING`, `INSPECT` and `INITIALIZE`;
- `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE` and `COMPUTE`;
- `READ` and `RETURN` with `INTO`, `WRITE`, `REWRITE` and `RELEASE` with `FROM`, where the item shares storage with the record;
- `SET` of index-names and index data items, pointers, procedure-pointers and object references ([below](#when-set-shares-storage)).

These go on:

| Statement | Micro Focus | IBM |
| --- | --- | --- |
| `MOVE` of an item to itself, `ADD A TO A` | goes on | goes on |
| `MOVE`, `STRING` or arithmetic between parts of one item, as `MOVE X(3:6) TO X(1:6)` | goes on; a `MOVE` to the right depends on `BYTE-MODE-MOVE` | stops |
| `MOVE` of characters to another item which starts at the same byte | stops | goes on, but not to a `JUSTIFIED` item |
| `MOVE` of a number to the characters which redefine it, as `MOVE WS-9 TO WS-X` | stops | stops |
| `ADD 1 TO A B`, where B redefines A | goes on, one after the other | stops |
| `SET P TO P`; `SET P TO ADDRESS OF X`, wherever X is | goes on | goes on |
| `SET P TO ADDRESS OF PROGRAM NM`, where NM redefines P | goes on | no such form |
| `MOVE` of characters to an item right behind the ones it is to be filled with, as `MOVE X TO X(2:7)` after `MOVE SPACE TO X(1:1)` | depends on `BYTE-MODE-MOVE` | goes on, and fills the item |
| the same with several characters, as a table which is filled by its first element: `MOVE TAB TO REST-OF-TAB` | depends on `BYTE-MODE-MOVE` | stops |

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME-FIELD PIC X(9) VALUE "KATOYUMI".
       01 NAME-PARTS REDEFINES NAME-FIELD.
          05 LAST-NAME PIC X(4).
          05 FIRST-NAME PIC X(5).
       PROCEDURE DIVISION.
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " LAST-NAME DELIMITED BY SIZE
                  INTO NAME-FIELD
           DISPLAY NAME-FIELD
           GOBACK.
```

with the message:

```text
not supported: STRING with FIRST-NAME and NAME-FIELD, which share storage, as the manual calls the result undefined
```

It is the point [URR061](../unspecified-behaviour.md#registered-points). `cobaltite check` reports such a statement as `check.storage.shared` where the descriptions of the items alone tell it.

## Use an item of its own

Let the statement change an item which shares no storage, and move that one. This shows `YUMI KATO`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NAME-FIELD PIC X(9) VALUE "KATOYUMI".
       01 NAME-PARTS REDEFINES NAME-FIELD.
          05 LAST-NAME PIC X(4).
          05 FIRST-NAME PIC X(5).
       01 NEW-NAME PIC X(9).
       PROCEDURE DIVISION.
           MOVE SPACE TO NEW-NAME
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " LAST-NAME DELIMITED BY SIZE
                  INTO NEW-NAME
           MOVE NEW-NAME TO NAME-FIELD
           DISPLAY NAME-FIELD
           GOBACK.
```

## Go on with the steps in order

To run the program as it is, accept the point. The statement then does its steps one after the other, each with what is in the storage at that time: `YUMI YUMI` here, as the first name is already in `LAST-NAME` when that is read. A warning tells it, and the compiler of the vendor is not guaranteed to do the same.

One statement is different: a `MOVE` to items of several kinds, such as a number and a group, one of which changes the sender. All of them get what the sender was before the statement ([more](move-subscripts.md)). So does a `SET` of several index-names, index data items or pointers.

```sh
cobaltite run --dialect MF --unspecified URR061=unguaranteed NAMES.cbl
```

In a project, `cobaltite.toml` has it, and `cobaltite run --project . NAMES.cbl` reads it:

```toml
[project]
sources = ["."]

[source]
dialect = "mf"

[unspecified]
rules = { URR061 = "unguaranteed" }
```

## A MOVE between two names of the same first byte (Micro Focus)

A `MOVE` between two items which start at the same byte stops too, as an item and its redefinition, or a group and its first item. Micro Focus excepts only operands of one data description entry (HRLHLHDPF60RU031), and these are two. IBM tells the result of this form, so there it goes on.

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-FIELD PIC X(8) VALUE "ABC-1234".
       01 CODE-PARTS REDEFINES CODE-FIELD.
          05 CODE-KIND PIC X(3).
          05 FILLER PIC X(5).
       PROCEDURE DIVISION.
           MOVE CODE-KIND TO CODE-FIELD
           DISPLAY "[" CODE-FIELD "]"
           GOBACK.
```

`cobaltite check` tells it before the run, as `uncertain`, since the statement may never be reached:

```text
MOVE with CODE-KIND and CODE-FIELD, which share storage: the manual calls the result undefined, and the run stops here by default (URR061)
```

Name the characters by a reference modification of the item itself. Both operands are then of one entry, and this shows `[ABC     ]`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CODES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-FIELD PIC X(8) VALUE "ABC-1234".
       01 CODE-PARTS REDEFINES CODE-FIELD.
          05 CODE-KIND PIC X(3).
          05 FILLER PIC X(5).
       PROCEDURE DIVISION.
           MOVE CODE-FIELD(1:3) TO CODE-FIELD
           DISPLAY "[" CODE-FIELD "]"
           GOBACK.
```

## Statements which give another result

These run without a message, and their result follows the order of the characters or items:

- **Micro Focus, `STRING` from an item into itself:** the characters go one at a time, so a character which was put is read again. `STRING X(1:4) DELIMITED BY SIZE INTO X(2:7)` makes `aaaaafgh` of `abcdefgh`. Where the characters cover a delimiter, as in `STRING X DELIMITED BY SPACE INTO X(2:7)`, the program stops with the point [URR068](../unspecified-behaviour.md#registered-points).
- **IBM, `MOVE` which fills an item:** `MOVE X TO X(2:7)` with a space in `X(1:1)` makes all of `X` spaces.
- **GnuCOBOL, `UNSTRING` into its own sender or delimiter:** both are read again for each item of `INTO`.

## An operand which is not there

Only operands which are there can share storage. One is not there if its record in the `LINKAGE SECTION` has no address, if the program was called without it or with fewer bytes, or if a subscript, a reference modification or the number of an `OCCURS DEPENDING ON` is out of range. Such an operand stops the program only if the statement comes to it, with the message for that item, such as `L is used, but it has no address`. If the statement has another error, the one it comes to first is told. Two operands which are both there stop the program at the start of the statement, also if it would not have come to one of them.

This program shows `NO PIECES` and `0007`, as the `DIVIDE` does not come to the `REMAINDER`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTAL PIC 9(4) VALUE 7.
       01 PIECES PIC 9 VALUE 0.
       01 WHERE-IT-IS USAGE POINTER.
       LINKAGE SECTION.
       01 LEFT-OVER PIC 9(4).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF TOTAL
           SET ADDRESS OF LEFT-OVER TO NULL
           DIVIDE TOTAL BY PIECES GIVING PIECES REMAINDER LEFT-OVER
             ON SIZE ERROR DISPLAY "NO PIECES"
           END-DIVIDE
           DISPLAY TOTAL
           GOBACK.
```

The same holds for [`STRING` and `UNSTRING`](string-subscripts.md#an-operand-which-is-not-there).

Not yet so in compiled programs for an item without an address in the value of a `COMPUTE`, behind a division by zero: the program stops with the message for what is missing. There, ask before the statement: `IF ADDRESS OF L NOT = NULL`.

## An own item which comes back as a parameter

A program can get its own item from the `WORKING-STORAGE SECTION` or `FILE SECTION` back under another name: as a parameter, when it calls itself or a program which calls it, or by an address which a program that got the item keeps. The two names are one storage then, and a statement between them stops the program. This holds after a `CALL`, a `PERFORM` of a section with a parameter `BY REFERENCE`, `EXEC SQL WHENEVER … DO CALL` of Pro\*COBOL, and for Micro Focus an `INVOKE`. Nothing stops where the parameter is another item, where the argument was given `BY CONTENT` or `BY VALUE`, or for an item of the `LOCAL-STORAGE SECTION`, which each call has anew. A program which `EXEC CICS LINK` or `XCTL` starts has a `WORKING-STORAGE SECTION` of its own, also if it is the same program, so it goes on; only an address which it gives back in the `COMMAREA` leads to the item.

This program stops at the `MOVE`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. START-IT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-ONE PIC X(8).
       PROCEDURE DIVISION.
           CALL "AGAIN" USING FIRST-ONE
           GOBACK.
       END PROGRAM START-IT.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KEPT PIC X(8) VALUE "ABCDEFGH".
       01 DEPTH PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 COPIED PIC X(8).
       LINKAGE SECTION.
       01 GIVEN PIC X(8).
       PROCEDURE DIVISION USING GIVEN.
           ADD 1 TO DEPTH
           IF DEPTH = 1
              CALL "AGAIN" USING KEPT
              DISPLAY KEPT
           ELSE
              MOVE GIVEN(3:6) TO KEPT(1:6)
           END-IF
           GOBACK.
       END PROGRAM AGAIN.
```

with the message:

```text
not supported: MOVE with GIVEN and KEPT, which share storage, as the manual calls the result undefined
```

Move the parameter to an item of its own first. This shows `CDEFGHGH`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. START-IT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIRST-ONE PIC X(8).
       PROCEDURE DIVISION.
           CALL "AGAIN" USING FIRST-ONE
           GOBACK.
       END PROGRAM START-IT.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 KEPT PIC X(8) VALUE "ABCDEFGH".
       01 DEPTH PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 COPIED PIC X(8).
       LINKAGE SECTION.
       01 GIVEN PIC X(8).
       PROCEDURE DIVISION USING GIVEN.
           ADD 1 TO DEPTH
           IF DEPTH = 1
              CALL "AGAIN" USING KEPT
              DISPLAY KEPT
           ELSE
              MOVE GIVEN TO COPIED
              MOVE COPIED(3:6) TO KEPT(1:6)
           END-IF
           GOBACK.
       END PROGRAM AGAIN.
```

## When INSPECT TALLYING shares storage

`INSPECT TALLYING` stops the program when a pattern or a text after `BEFORE` or `AFTER` of one phrase shares a byte with a counter of another phrase. Two counters are no pair. On IBM only, it also stops when the inspected item shares a byte with a text after `BEFORE` or `AFTER` (identifier-4), though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387); Micro Focus has no such rule for `TALLYING`.

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-IN PIC X(8) VALUE "12131441".
       01 COUNT-1 PIC 9 VALUE 0.
       01 COUNT-X REDEFINES COUNT-1 PIC X.
       01 COUNT-2 PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1"
                   COUNT-2 FOR ALL COUNT-X
           DISPLAY COUNT-1 COUNT-2
           GOBACK.
```

with the message:

```text
not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined
```

Give the pattern an item of its own; this shows `42`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TEXT-IN PIC X(8) VALUE "12131441".
       01 COUNT-1 PIC 9 VALUE 0.
       01 COUNT-X REDEFINES COUNT-1 PIC X.
       01 COUNT-2 PIC 9 VALUE 0.
       01 PATTERN-X PIC X VALUE "4".
       PROCEDURE DIVISION.
           INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1"
                   COUNT-2 FOR ALL PATTERN-X
           DISPLAY COUNT-1 COUNT-2
           GOBACK.
```

With `URR061=unguaranteed`, the program does the steps of the statement in order, each with what is in storage at that time: it reads all operands first, then compares the characters from the left with every phrase at each position in the order of the phrases, and gives the counters their numbers at the end. It warns and shows `40`, not `42`.

On IBM only, this program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. IBM-BEFORE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SS PIC X(8) VALUE "12131441".
       01 PP REDEFINES SS PIC X.
       01 CC PIC 9 VALUE 0.
       01 DD PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT SS TALLYING CC FOR ALL "1"
                   DD FOR CHARACTERS BEFORE PP
           DISPLAY CC DD
           GOBACK.
```

with the message:

```text
not supported: INSPECT with PP and SS, which share storage, as the manual calls the result undefined
```

Micro Focus has no such rule: there it shows `40` without a message. On IBM, `URR061=unguaranteed` warns and shows `40`.

## When SET shares storage

`SET` stops the program when what is sent shares a byte with a receiver (Enterprise COBOL 6.4 Language Reference, PDF p. 468; HRLHLHDPF60RU031). Affected are two pointers, index data items or object references of which one redefines the other, one item given twice to a `CALL`, and an item which an address leads to.

- Two receivers are no pair: `SET Q2 Q3 TO Q1`, where Q3 redefines Q2, goes on.
- A `MOVE` of Micro Focus from a pointer to a pointer does what `SET` does, and stops in the same cases: `MOVE with P1 and P2, which share storage`.
- `SET P TO ENTRY NM`, where NM redefines P, stops too, and so does `SET P UP BY N` or `DOWN BY N` of a pointer, where N redefines P. The pages do not name NM or N the sending item, so the result is not clear.
- With several receivers each is found by the page of its form ([more](move-subscripts.md#set)), and asked about there.

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWO-NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BUFFER-1 PIC X(8) VALUE "ABCDEFGH".
       01 WHERE-IT-IS USAGE POINTER.
       01 WHERE-TO-GO REDEFINES WHERE-IT-IS USAGE POINTER.
       LINKAGE SECTION.
       01 SEEN PIC X(8).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF BUFFER-1
           SET WHERE-TO-GO TO WHERE-IT-IS
           SET ADDRESS OF SEEN TO WHERE-TO-GO
           DISPLAY SEEN
           GOBACK.
```

with the message:

```text
not supported: SET with WHERE-IT-IS and WHERE-TO-GO, which share storage, as the manual calls the result undefined
```

Give the second pointer storage of its own. This shows `ABCDEFGH`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWO-NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BUFFER-1 PIC X(8) VALUE "ABCDEFGH".
       01 WHERE-IT-IS USAGE POINTER.
       01 WHERE-TO-GO USAGE POINTER.
       LINKAGE SECTION.
       01 SEEN PIC X(8).
       PROCEDURE DIVISION.
           SET WHERE-IT-IS TO ADDRESS OF BUFFER-1
           SET WHERE-TO-GO TO WHERE-IT-IS
           SET ADDRESS OF SEEN TO WHERE-TO-GO
           DISPLAY SEEN
           GOBACK.
```

With the point accepted the first program shows `ABCDEFGH` too, and a warning:

```sh
cobaltite run --dialect MF --unspecified URR061=unguaranteed TWO-NAMES.cbl
```

Not yet for IBM: where a `SET` has `ADDRESS OF NODE` and behind it a receiver in the record NODE, or one with a subscript in NODE, as `SET ADDRESS OF NODE QE(K OF NODE) TO Q`, the later one is found in the record which NODE is then, and whether it shares storage with what is sent is not asked. By the page (PDF p. 95) K is that of before the statement. Write a `SET` of its own for `ADDRESS OF NODE`: behind the other one for the K of before, or before it for the new K.
