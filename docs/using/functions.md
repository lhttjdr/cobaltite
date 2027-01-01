# Functions of the user of Micro Focus

A function which the source defines with `FUNCTION-ID` runs with `run` and as a compiled program, if it stands in the same source as the program which refers to it, and in front of it. Java refuses such a source.

Related: [strings and functions](strings-functions.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00042
```

- **Definition:** the header has `RETURNING`, with an item of `LINKAGE` (HRLHLHDPF602). `GOBACK`, `EXIT FUNCTION` and the last statement end the function; the program gets the value of the returning item (HRLHLHPDF907).
- **Arguments:** an item described as the parameter is given by reference: what the function changes is changed in the program. A literal, an expression or a constant is given as a copy, which it gets as by `COMPUTE` or `MOVE` (HRLHLHPDF620S005).
- **State:** `WORKING-STORAGE` keeps its values from one reference to the next (HRLHLHCPRO01U052).

## The name has to stand in REPOSITORY

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = ADDUP (X 30).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
ADDUP is a function of this source, but REPOSITORY does not name it, which it has to (HRLHLHCLANU013): write CONFIGURATION SECTION. REPOSITORY. FUNCTION ADDUP. in the environment division
```

- **What to do:** write the paragraph `REPOSITORY. FUNCTION ADDUP.` of the first example into each program which refers to the function. A program contained in it needs none of its own.
- **With `DIALECT"ENTCOBOL"`** a reference with the word, `FUNCTION ADDUP (X 30)`, needs no paragraph (`qve1742953075164` of Visual COBOL 12.0). A function with the name of an intrinsic function needs it there too.
- **A definition behind the program** is refused: move it in front (HRLHLHPDF206).
- **An item which is described in another way than its parameter** is refused, as `PIC 9(4)` for `PIC 9(5)` (HRLHLHPDF620S004). Give an expression, as `(X + 0)`, if both are numbers; else `MOVE` it to an item described as the parameter. `BINARY-LONG` and `PIC S9(9) COMP-5` are two descriptions; `BINARY-LONG` and `BINARY-LONG SIGNED` are one.

## Points no page settles

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    IF KIND = "A" MOVE 100 TO R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0100
not supported: the returning item R of the function PRICE is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 …)
```

| Code | What | What to do |
| --- | --- | --- |
| `UCA081` | the result is used, and the function has not given it a value | give the returning item a value in each branch. `--unspecified UCA081=unguaranteed` takes zero for a number and spaces for others, with a warning |
| `UCA079` | `CALL` or `CANCEL` of the name of a function | refer to the function; no level accepts it |
| `UCA080` | a program and a function with one name | give one of them another name; no level accepts it |
| `UCA067` | two parameters, or a parameter and the returning item, with one storage | [give each argument its own storage](#a-reference-with-two-storages), or accept the point |

How to set a level: [behaviour no manual settles](../unspecified-behaviour.md).

### A reference with two storages

A function whose `USING` names an item and the item which it `REDEFINES`, or a parameter which redefines the returning item, is taken (HRLHLHDPF602). Where the reference gives the two names two storages, the point `UCA067` is asked, as for a `CALL` ([calls](calls.md#a-parameter-with-two-arguments)): the reference is refused before the run; with `--unspecified UCA067=unguaranteed` each name has its own argument, with a warning, and a compiled program refuses the level before it is written. One item for both, or the last parameter left out, has one storage and runs.

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. DIFF.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC X(4).
01 B REDEFINES A PIC X(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING R.
    MOVE 1 TO R.
    GOBACK.
END FUNCTION DIFF.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION DIFF.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(4) VALUE "abcd".
01 Y PIC X(4) VALUE "efgh".
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE DIFF (X Y) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported: A and B, which have the same storage, are both after USING of DIFF, and the reference to DIFF gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602) (UCA067 …
```

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. DIFF.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC X(4).
01 B REDEFINES A PIC X(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING R.
    MOVE 1 TO R.
    GOBACK.
END FUNCTION DIFF.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION DIFF.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(4) VALUE "abcd".
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE DIFF (X X) TO Z.
    DISPLAY Z X.
    MOVE DIFF (X) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0001abcd
0001
```

## Parts of a parameter

A part of a parameter or of the returning item, as `P (1:N)` or `R (1:4)`, is taken, and so are a redefinition of a parameter which is longer and a table in the storage of a parameter whose subscript is not checked. A function which can leave a parameter reaches the whole level 01 record of the argument; a neighbour of the argument in that record is refused before the run (HRLHLHEXAM04): `the function F can change the operand B beside it`, with `MOVE` of the result to an item in a statement before as the way out. `SSRANGE"2"` in the function still ends the run at a part which goes beyond its item (HRCDRHCDIR6Q).

```cobol
$SET SSRANGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE ALL "*" TO P (1:N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
**c
P(1:4) is not within its 3 characters
```

Without `SSRANGE"2"` the part is taken, and the bytes behind the parameter are those of the record around the argument. The neighbour beside the reference is refused before the run:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PUT9.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X.
01 N PIC 9.
01 R PIC 9(4).
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "z9" TO P (1:N).
    MOVE 1 TO R.
    GOBACK.
END FUNCTION PUT9.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PUT9.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X VALUE "a".
   05 B PIC 9 VALUE 2.
01 N PIC 9 VALUE 2.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = B + PUT9 (A N).
    DISPLAY Z A B.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function PUT9 can change the operand B beside it; MOVE its result to an item in a statement before, and use the item
```

`MOVE` the result to an item in a statement before, and the reference runs:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PUT9.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X.
01 N PIC 9.
01 R PIC 9(4).
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "z9" TO P (1:N).
    MOVE 1 TO R.
    GOBACK.
END FUNCTION PUT9.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PUT9.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X VALUE "a".
   05 B PIC 9 VALUE 2.
01 N PIC 9 VALUE 2.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PUT9 (A N) TO Z.
    DISPLAY Z A B.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0001z9
```

Before 3.0 the way to the characters behind a parameter was a table on it, `01 V REDEFINES P. 05 C PIC X OCCURS n.`, with `C (I)` (HRCDRHCDIR1H). It is taken, and its subscript is checked at the run as any table; it is no longer a way around a neighbour which is refused:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. STARS.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(3).
01 V REDEFINES P.
   05 C PIC X OCCURS 3.
01 N PIC 9.
01 R PIC 9.
PROCEDURE DIVISION USING P N RETURNING R.
    MOVE "*" TO C (N).
    MOVE N TO R.
    GOBACK.
END FUNCTION STARS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION STARS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE "abc".
01 M PIC 9 VALUE 2.
01 Z PIC 9.
PROCEDURE DIVISION.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    MOVE 4 TO M.
    MOVE STARS (X M) TO Z.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
a*c
a subscript of C is 4, and has to be from 1 to 3
```

Nothing that ran before stops: these forms and a header whose parameters share one storage were refused before the run. In `check`, `lint` and the graph, a function which can leave a parameter shows `can_leave` in its summary and `linkage-memory` on its own statements; the caller's remarks are as they were.

## A function which calls a program

`CALL` in a function works as in a program, in each of its forms (HRLHLHPDF804). The program called gets the storage of what is passed by reference: an item of the function, a parameter, or the returning item, which has to have a value first.

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R PIC 9(4).
PROCEDURE DIVISION USING KIND RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING KIND R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE PRICE ("A") TO Z.
    DISPLAY Z.
    MOVE PRICE ("B") TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING KIND AMOUNT.
    EVALUATE KIND
        WHEN "A" MOVE 100 TO AMOUNT
        WHEN "B" MOVE 250 TO AMOUNT
    END-EVALUATE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
0100
0250
```

Five kinds of programs stop, each with its message:

| Who is affected | Message | What to write |
| --- | --- | --- |
| An item or a register stands beside the reference, and the program called could change it ([which ones](#what-the-program-called-could-change)) | `the function F can change the operand E beside it`, `can change the receiver E, which is an operand too`, `can change E, which tells where the receiver T (E) is`; before the run | `MOVE` the result to an item in a statement before |
| `RETURN-CODE` of the program is looked at behind the reference, and [the function has another one](#return-code-behind-the-function) from its `CALL` | `RETURN-CODE is used after the function F, …`; at the look | `CALL … GIVING` an item in the function |
| The program called refers to the function again, before it came back | `not supported yet: the function F is activated again by S before it came back; write it as a loop`; at the second reference | A loop |
| The returning item is passed before it has a value | `the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 …)`; at the `CALL` | `MOVE 0 TO R` or `MOVE SPACES TO R` before the `CALL` |
| `ADDRESS OF P` or `RETURN-CODE` | the function `has ADDRESS OF`, `uses RETURN-CODE`; before the run | An item of `WORKING-STORAGE` in its place |

### What the program called could change

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 FEE PIC 9(4).
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING FEE.
    COMPUTE Z = FEE + PRICE (QTY).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

```text
not supported yet: the function PRICE can change the operand FEE beside it; MOVE its result to an item in a statement before, and use the item
```

No page tells whether a statement takes `FEE` before the function or after it. `TARIFF` got `FEE` earlier and could have kept its address. In two statements it is clear:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 AMOUNT PIC 9(4).
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    CALL "TARIFF" USING AMOUNT.
    COMPUTE R = QTY * AMOUNT.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 FEE PIC 9(4).
01 Z PIC 9(6).
PROCEDURE DIVISION.
    CALL "TARIFF" USING FEE.
    MOVE PRICE (QTY) TO Z.
    COMPUTE Z = FEE + Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 AMOUNT PIC 9(4).
PROCEDURE DIVISION USING AMOUNT.
    MOVE 100 TO AMOUNT.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000400
```

Beside a function which calls a program, these are refused:

- an `EXTERNAL` item, a record of an `EXTERNAL` file, and the index of an `EXTERNAL` table with the directive `EXTINDEX`, which there is up to level 12;
- the items in the level 01 of the argument, if the function passes its parameter on;
- an item in a level 01 which this source gives away, also in a program around this one or contained in it: by reference in a `CALL`, behind `RETURNING` or `GIVING`, by `ADDRESS OF`, or to a function which passes it on. The same ways count for the index of a table and for a register, such as `RETURN-CODE`, and for all of these also `PERFORM` of a section with a parameter by reference and `INVOKE`;
- every item but those of `LOCAL-STORAGE`, every index but those of tables in `LOCAL-STORAGE` and `LINKAGE`, and every register, if the program is `RECURSIVE` or has a `LOCAL-STORAGE SECTION`, or one around it, as it can be called again.

All others run, as `QTY * PRICE (ITEM)` with both in one record where the function does not pass `ITEM` on. A receiver which only gets the result, as in `COMPUTE FEE = PRICE (QTY)`, runs too.

### RETURN-CODE behind the function

A `CALL` without `GIVING` puts the code of the program called into the `RETURN-CODE` of the function. No page tells whether the program which refers to the function has it then too. So a look at `RETURN-CODE` stops the run if the two numbers differ. The end of the run is a look, as the number goes to the system:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF PIC S9(9) COMP-5.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING QTY R.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    MOVE PRICE (QTY) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 AMOUNT PIC 9(6).
PROCEDURE DIVISION USING QTY AMOUNT.
    COMPUTE AMOUNT = QTY * 100.
    MOVE 4 TO RETURN-CODE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000300
not supported yet: RETURN-CODE is used after the function PRICE, which has the RETURN-CODE 4 of a program which it called, while MAIN has 0; give the CALL in PRICE the phrase GIVING with an item, which takes the number
```

With `GIVING` the number goes to an item of the function, and the `RETURN-CODE` of the program stays as it is. The item is `PIC S9(9) COMP-5`, or `PIC S9(18) COMP-5` where `RETURN-CODE` has 8 bytes, as with `P64`:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF PIC S9(9) COMP-5.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 R PIC 9(6).
PROCEDURE DIVISION USING QTY RETURNING R.
    MOVE 0 TO R.
    CALL "TARIFF" USING QTY R GIVING CODE-OF.
    GOBACK.
END FUNCTION PRICE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION PRICE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 QTY PIC 9(4) VALUE 3.
01 Z PIC 9(6).
PROCEDURE DIVISION.
    MOVE PRICE (QTY) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. TARIFF.
DATA DIVISION.
LINKAGE SECTION.
01 QTY PIC 9(4).
01 AMOUNT PIC 9(6).
PROCEDURE DIVISION USING QTY AMOUNT.
    COMPUTE AMOUNT = QTY * 100.
    MOVE 4 TO RETURN-CODE.
    GOBACK.
END PROGRAM TARIFF.
```

```text
000300
```

- **A value for `RETURN-CODE`** behind the reference and before the look, as `MOVE 0 TO RETURN-CODE`, does it too.
- **A routine of the library** which gives a status, such as `CBL_TOUPPER`, counts as a program. It gives 0, so nothing stops while the program has 0.

## A group as result

The returning item can be a group, whatever items are in it, but for [six kinds which are refused](#what-is-not-there-yet). A `MOVE` of the result takes its bytes as they are, as from any group (HRLHLHPDFA02):

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. COLOURS.
DATA DIVISION.
LINKAGE SECTION.
01 KIND PIC X.
01 R.
   05 HOW-MANY PIC 9.
   05 FILLER PIC X.
   05 NAME-OF PIC X(5) OCCURS 1 TO 5 DEPENDING ON HOW-MANY.
PROCEDURE DIVISION USING KIND RETURNING R.
    MOVE SPACES TO R.
    MOVE 2 TO HOW-MANY.
    MOVE "red" TO NAME-OF (1).
    MOVE "blue" TO NAME-OF (2).
    GOBACK.
END FUNCTION COLOURS.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION COLOURS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 HOW-MANY PIC 9.
   05 FILLER PIC X.
   05 NAME-OF PIC X(5) OCCURS 1 TO 5 DEPENDING ON HOW-MANY.
PROCEDURE DIVISION.
    MOVE COLOURS ("A") TO G.
    DISPLAY HOW-MANY " " NAME-OF (1) NAME-OF (2).
    STOP RUN.
END PROGRAM MAIN.
```

```text
2 red  blue
```

**Each byte of the group needs a value**, as the `MOVE` takes them all. Else the run stops with `UCA081`, at the `MOVE`, or at a `CALL` in the function which passes the group:

| Bytes without a value | What to write first in the function |
| --- | --- |
| The elements which `OCCURS DEPENDING ON` leaves out: the greatest length counts (HRLHLHPDF620S007) | `INITIALIZE R` or `MOVE SPACES TO R`, before the count and the elements get their values |
| `FILLER` | `INITIALIZE R WITH FILLER` or `MOVE SPACES TO R`. `INITIALIZE R` alone leaves `FILLER` as it was (HRLHLHPDF90B) |
| The bytes in front of a `SYNCHRONIZED` item with `IBMCOMP` (without it, `SYNCHRONIZED` is documentary) | `MOVE LOW-VALUES TO R` |

**A `PIC X` result compared with an item of class DBCS, or of class NCHAR with `NCHAR"2"`**, is refused, as the same comparison of a `PIC X` item: "Each operand must be either a group item or of class DBCS" (HRLHLHDBCS0ZU902). `MOVE` the result to a group, and compare that. A group result is taken. With `NCHAR"2"` it has the length of the item it is compared with, as any group (HRLHLHEDBC0T).

## Operands and other functions beside a reference

**A function which only computes its result can stand beside any item and any number of other functions,** in an expression, beside a receiver and in a condition. No page tells the order in which the operands and functions of one expression are evaluated, and here none can be seen:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Y PIC 9(4) VALUE 30.
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = X + ADDUP (X Y).
    DISPLAY Z.
    COMPUTE Z = ADDUP (1 2) + ADDUP (3 4).
    DISPLAY Z.
    ADD ADDUP (X Y) TO X.
    DISPLAY X.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00054
00010
0054
```

**A function only computes** if all of this holds:

- it stores into its `RETURNING` item, or items below it, and into nothing else;
- its statements are `MOVE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE`, `INITIALIZE`, `IF`, `EVALUATE`, `CONTINUE`, `GOBACK`, `EXIT FUNCTION` and `PERFORM` without `VARYING`;
- it uses no name whose value changes by itself, such as `CURRENT-DATE` or `RANDOM`, and refers only to functions which only compute.

**Every other function does more.** A counter or a temporary in `WORKING-STORAGE`, `PERFORM VARYING`, `STRING` into the result, `DISPLAY` or a `CALL` is enough. One such function can stand among those which only compute, as in `ONE (Y) + SHOW (X)`, but not two, and not beside an item which it could change:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC 9(4).
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE P TO W.
    COMPUTE R = W + 1.
    GOBACK.
END FUNCTION NARROW.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 N PIC 9(4).
01 Z PIC 9(5).
PROCEDURE DIVISION.
    COMPUTE Z = X + NARROW (X).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function NARROW can change the operand X beside it; MOVE its result to an item in a statement before, and use the item
```

With the `MOVE` which the message names it runs:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC 9(4).
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE P TO W.
    COMPUTE R = W + 1.
    GOBACK.
END FUNCTION NARROW.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NARROW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 N PIC 9(4).
01 Z PIC 9(5).
PROCEDURE DIVISION.
    MOVE NARROW (X) TO N.
    COMPUTE Z = X + N.
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
00025
```

**With `STICKY-LINKAGE"2"` a reference which leaves an argument out has more limits:** see [below](#sticky-linkage2-and-an-argument-which-is-left-out).

**If a function ends with an error,** as a division by zero, no page tells which message comes when two functions have one, nor whether the line which another function shows is there before. Cobaltite activates them from left to right: `SHOW (X) + OVER (0)` shows the line of `SHOW`, and ends in `OVER`.

## STICKY-LINKAGE"2" and an argument which is left out

With `STICKY-LINKAGE"2"` a parameter which a reference leaves out is still the argument of the reference before (HRCDRHCDIR6S). Which item that is, nothing in the statement tells, so what stands beside such a reference is limited:

| The reference | What can stand beside it |
| --- | --- |
| gives every argument, and its function calls no program and refers only to functions in the same way | what [the section above](#operands-and-other-functions-beside-a-reference) says |
| leaves an argument out, itself or in a function to which its function refers, and its function only computes | literals, constants and items, but no other function |
| the same, and its function does more than compute; or its function calls a program, whatever that does | literals and constants only |

"Beside" is within one statement, one simple condition, or a subject and an object of `EVALUATE` which are compared. A subject which an abbreviated condition leaves out counts: `PUREF (X) = 1 OR CHANGE (Y)` is refused, and `PUREF (X) = 1 OR CHANGE (Y) = 7` runs. What is refused is refused before the run, also where the item beside it is given to no function:

```cobol
$SET STICKY-LINKAGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-ONE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 COUNTER PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P COUNTER RETURNING R.
    ADD 1 TO COUNTER.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION NEXT-ONE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-ONE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 K PIC 9(4) VALUE 10.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = NEXT-ONE (X K).
    COMPUTE Z = K + NEXT-ONE (X).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
not supported yet: the function NEXT-ONE beside K, as the argument for COUNTER of NEXT-ONE is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item
```

The ways out are the argument, or the `MOVE` of the result. With `NEXT-ONE (X K)` the function can stand beside every item but `X` and `K`, which it could change:

```cobol
$SET STICKY-LINKAGE"2"
IDENTIFICATION DIVISION.
FUNCTION-ID. NEXT-ONE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 COUNTER PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P COUNTER RETURNING R.
    ADD 1 TO COUNTER.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION NEXT-ONE.
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION NEXT-ONE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 K PIC 9(4) VALUE 10.
01 Y PIC 9(4) VALUE 1.
01 Z PIC 9(4).
PROCEDURE DIVISION.
    COMPUTE Z = NEXT-ONE (X K).
    MOVE NEXT-ONE (X) TO Z.
    COMPUTE Z = K + Z.
    DISPLAY Z.
    COMPUTE Z = Y + NEXT-ONE (X K).
    DISPLAY Z.
    STOP RUN.
END PROGRAM MAIN.
```

```text
0018
0007
```

**The refusal names the function which reads the argument of before,** what stands beside it, and why. After `PUREF (X K)`, `IF PUREF (X) = 1 OR PUREF (Y K2)` gives `not supported yet: the function PUREF beside PUREF (Y K2), as the argument for Q of PUREF is left out there and is that of a reference before with STICKY-LINKAGE"2"; give the argument, or MOVE its result to an item in a statement before, and use the item`. For a function which calls a program, as `Y + CALLER (X)`, it is `the function CALLER beside Y, as it calls a program, which can use the argument of a reference before with STICKY-LINKAGE"2"`. If another message comes after the `MOVE`, follow that one too: in `PUREF (X) = 1 OR CALLER (Y)` both results have to be moved.

**Where some reference of the source leaves an argument out, two references which give it cannot stand beside each other,** as in `PUREF (X K) + PUREF (Y K2)`: the later one would have `K` or `K2`. The message is `not supported yet: the functions PUREF and PUREF in one statement`. For the same reason the run stops with `not supported yet: the function PUREF in EVALUATE` where a `WHEN` matches before one with `PUREF (Y K2)`. `MOVE` the results to items in statements before.

## Conditions and `EVALUATE`

A condition is evaluated from left to right and stops once its value is known, so a function after a part which decides is not activated. A function in an `IF`, `PERFORM UNTIL`, `SEARCH WHEN` or `EVALUATE` condition is activated where it stands; a `WHEN` behind one which matched is not evaluated.

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. SHOW.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    DISPLAY "ACTIVATED " P.
    MOVE P TO R.
    GOBACK.
END FUNCTION SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC 9 VALUE 1.
01 X PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    IF A = 0 AND SHOW (X) = 5 DISPLAY "NO" END-IF.
    IF A = 1 OR SHOW (X) = 5 DISPLAY "YES" END-IF.
    IF A = 1 AND SHOW (X) = 5 DISPLAY "YES" END-IF.
    EVALUATE TRUE
        WHEN A = 1 DISPLAY "ONE"
        WHEN SHOW (X) = 5 DISPLAY "NO"
    END-EVALUATE.
    STOP RUN.
END PROGRAM M.
```

```text
YES
ACTIVATED 0005
YES
ONE
```

The subject of `EVALUATE` is evaluated once, before the first `WHEN` (unless every object compared with it is a partial expression, as `WHEN = 1`: then each such condition activates its function again), and a function in an object is activated only when its `WHEN` is reached and the objects before it matched.

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. ADDUP.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 R PIC 9(5).
PROCEDURE DIVISION USING A B RETURNING R.
    COMPUTE R = A + B.
    GOBACK.
END FUNCTION ADDUP.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION ADDUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Y PIC 9(4) VALUE 30.
01 Z PIC 9(5) VALUE 0.
PROCEDURE DIVISION.
    EVALUATE ADDUP (X Y)
        WHEN 41 DISPLAY "NO"
        WHEN 42 DISPLAY "YES"
    END-EVALUATE.
    EVALUATE 42
        WHEN 41 DISPLAY "NO"
        WHEN ADDUP (X Y) DISPLAY "YES"
    END-EVALUATE.
    COMPUTE Z = ADDUP (X Y).
    DISPLAY Z.
    STOP RUN.
END PROGRAM M.
```

```text
YES
YES
00042
```

**An abbreviated condition activates the function of the subject which it leaves out again,** as the subject is inserted there. `SHOW (X) = 1 OR 5` is `SHOW (X) = 1 OR SHOW (X) = 5`:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. SHOW.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    DISPLAY "ACTIVATED " P.
    MOVE P TO R.
    GOBACK.
END FUNCTION SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
PROCEDURE DIVISION.
    IF SHOW (X) = 1 OR 5
        DISPLAY "YES"
    END-IF.
    STOP RUN.
END PROGRAM M.
```

```text
ACTIVATED 0005
ACTIVATED 0005
YES
```

**A function which can change what the subject of `EVALUATE` reads is refused before the run,** as in `EVALUATE X WHEN CHANGE (X)`: `not supported yet: the function CHANGE can change the operand X beside it; MOVE its result to an item in a statement before, and use the item`. With the `MOVE`, the subject is `X` as the function changed it; to compare `X` as it was before, move `X` to another item first:

```cobol
IDENTIFICATION DIVISION.
FUNCTION-ID. CHANGE.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    MOVE 3 TO P.
    MOVE 7 TO R.
    GOBACK.
END FUNCTION CHANGE.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION CHANGE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 OLD-X PIC 9(4).
01 Z PIC 9(4).
PROCEDURE DIVISION.
    MOVE X TO OLD-X.
    MOVE CHANGE (X) TO Z.
    EVALUATE X
        WHEN Z DISPLAY "RESULT"
        WHEN 3 DISPLAY "X AS CHANGED"
    END-EVALUATE.
    EVALUATE OLD-X
        WHEN 5 DISPLAY "X AS BEFORE"
    END-EVALUATE.
    STOP RUN.
END PROGRAM M.
```

```text
X AS CHANGED
X AS BEFORE
```

**An error inside a function which only computes is not met where the function is left out,** as in a value object behind a matching `WHEN` or behind an object which does not match: the function is not activated there.

These are refused before the run, with `MOVE` of the result to an item in a statement before as the way out:

- **A reference in `SEARCH ALL`:** `not supported yet: the function COUNT in SEARCH ALL, as the number of its tests is not told; MOVE its result to an item in a statement before, and use the item`.
- **A function which can change an operand beside it,** also in the inserted subject of an abbreviated condition, as `X = 1 OR CHANGE (X)`, and two functions which do more than compute in one inserted relation, as `SHOW (X) = 1 OR SHOW (Y)`: `MOVE` a result to an item in a statement before.
- **Two functions which both do more than compute, in one simple condition or selection object:** `not supported yet: the functions F and F in one statement; MOVE the result of the first to an item in a statement before, and use the item`.
- **The receivers:** a function in the subscript or reference modification of a receiver, as `MOVE 1 TO T (NEXT (I))`, gives `not supported yet: the function NEXT in the subscript of a receiver`, or `in the reference modification of a receiver`.

**Where the pages of `EVALUATE` differ, the run stops at the point where they differ,** with `not supported yet: the function COUNT in EVALUATE; MOVE its result to an item in a statement before, and use the item`:

- a function in the subject, when the second `WHEN` is reached;
- a function in a value which is compared behind a matching `WHEN` or behind an object which does not match, if it does more than compute: it shows a line, changes something, stores into another item, or uses a volatile name or register.

A function which writes only its `RETURNING` item, or items below it, and uses no volatile name runs, and is not activated behind a matching `WHEN`. An item of `WORKING-STORAGE` counts as another item, also a temporary which the function sets before it reads it, and the control item of a `PERFORM VARYING`: not yet told apart.

**Two cases of `EVALUATE` are refused before the run,** as the source shows them:

- A subject compared both ways, a partial expression in the first `WHEN` and a value or `ANY` in another, as `EVALUATE SHOW (X) WHEN = 1 ... WHEN 5`: `not supported yet: the function SHOW in EVALUATE; MOVE its result to an item in a statement before, and use the item`.
- A subject and an object of the first `WHEN` which both do more than compute, as `EVALUATE COUNT WHEN COUNT - 1`: `not supported yet: the functions COUNT and COUNT in one statement; MOVE the result of the first to an item in a statement before, and use the item`.

## What is not there yet

Each of these is refused before the run, with a message which begins with `not supported yet: the function` and names the way out; the cases of `EVALUATE` above which stop at the run are the exception:

- **Where the reference stands:** a reference is taken in `MOVE`, `COMPUTE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `DISPLAY`, in `IF` with any condition, in `PERFORM UNTIL` and `PERFORM VARYING ... UNTIL`, in the `WHEN` of `SEARCH`, and in the subject, `WHEN` condition and selection object of `EVALUATE`. In other statements, in a subscript or an argument of a function, and with `ON SIZE ERROR`: `MOVE` the result to an item in a statement before, and use the item.
- **What stands beside it:** an item which the function can change by its argument, as in `X + CHANGE (X)`, and [a second function which does more than compute](#operands-and-other-functions-beside-a-reference). The way out is the same.
- **An argument which is not in `WORKING-STORAGE` of the program,** such as an item of `LINKAGE`: `not supported yet: the function F with X as argument, which is not in WORKING-STORAGE but in LINKAGE`. `MOVE` it to an item of `WORKING-STORAGE`, and give that. If the function changes its parameter, `MOVE` the item back behind the statement.
- **A subscript which is not checked,** with [`NOBOUND` and `NOBOUNDOPT`](table-bounds.md) in effect: `T (I)` as argument or beside the reference, `the function F beside T (I), whose subscript is not checked with NOBOUNDOPT`. Give `BOUND`. A literal subscript, as `T (1)`, is taken. In the function a table on a parameter is taken, and reaches the level 01 of the argument.
- **What the function has:** files, `ACCEPT`, `SORT`, `EXEC SQL`, `EXEC CICS`, `RETURN-CODE`, `LOCAL-STORAGE`, `EXTERNAL` and `GLOBAL` items, pointers, a reference to itself, and the call convention 1024 of `DEFAULTCALLS`.
- **Parameters and results:** a group as parameter, edited and national items, `COMP-1`, `COMP-2`, `BY VALUE`, `OPTIONAL` and `OMITTED`. A parameter or a result with the clause `SIGN`, as `the function F gives back R, which has SIGN`: describe it without the clause. As result a group with a level 88, with `BIT`, with `OCCURS UNBOUNDED`, of `GROUP-USAGE NATIONAL`, with a pointer or an object reference, or which another record redefines. Taken are `PIC X` and every other number: `DISPLAY`, `COMP`, `COMP-3`, `COMP-5`, `COMP-X` and `COMP-6`, also `PIC X(n)` with `COMP-5` or `COMP-X`, and `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` and `BINARY-DOUBLE`.
- **Other sources:** prototypes, `AS`, and the external repository with the directive `REPOSITORY`. `COPY` the definition in front of the program.
- **`cobaltite test` and coverage:** also coverage of a condition or an `EVALUATE` with a reference.
- **An empty bracket:** `SEVEN ()` for a function without parameters. Write the name alone, `SEVEN` or `FUNCTION SEVEN`.
- **Java:** `not supported yet: the user function ADDUP in Java`, at the line of `FUNCTION-ID`.

Two forms are not known to the parser, so their messages do not tell the cause:

- **A program contained in a function** ends with `Incomplete parse`. Write its statements as paragraphs of the function.
- **`FUNCTION SEVEN ()`**, with the word and an empty bracket, ends with `not understood` in `MOVE` and with `Incomplete parse` in `COMPUTE`. Write `FUNCTION SEVEN`.

**A number which a function gives back** "can only be used in an arithmetic expression" (HRLHLHCLANU045F004), as that of an intrinsic function. So this is no gap, and is refused with the same way out: `DISPLAY` of it, `MOVE` of it to an item which is neither numeric nor numeric-edited (HRLHLHPDFA02), its comparison with characters, as in `IF ADDUP (X 1) = "0006"`, and `IF ADDUP (X 1) NUMERIC`. `MOVE` it to a numeric item, and use the item; a number with decimals goes to characters by a numeric-edited item, as `PIC -9.99`. `IF ADDUP (X 1) = 6` runs.
