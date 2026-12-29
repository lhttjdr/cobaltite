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
- **An item which is described in another way than its parameter** is refused, as `PIC 9(4)` for `PIC 9(5)` (HRLHLHPDF620S004). Give an expression, as `(X + 0)`, or `MOVE` it to an item described as the parameter.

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
not supported: the returning item R of the function PRICE is used, but nothing has given it a value in this activation (UCA081 …)
```

| Code | What | What to do |
| --- | --- | --- |
| `UCA081` | the result is used, and the function has not given it a value | give the returning item a value in each branch. `--unspecified UCA081=unguaranteed` takes zero for a number and spaces for others, with a warning |
| `UCA079` | `CALL` or `CANCEL` of the name of a function | refer to the function; no level accepts it |
| `UCA080` | a program and a function with one name | give one of them another name; no level accepts it |

How to set a level: [behaviour no manual settles](../unspecified-behaviour.md).

## Parts of a parameter

A function with a part such as `P (1:N)`, which can go beyond its parameter, is not taken yet. From 3.0 on, give `$SET SSRANGE"2"` in front of the function: the run then ends at a part which goes beyond its item (HRCDRHCDIR6Q).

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

Before 3.0, describe a table on the parameter, `01 V REDEFINES P. 05 C PIC X OCCURS n.`, and use `C (I)` (HRCDRHCDIR1H):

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

## What is not there yet

Each of these is refused before the run, with a message which begins with `not supported yet: the function` and names the way out:

- **Where the reference stands:** a reference is taken in `MOVE`, `COMPUTE`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `DISPLAY`, and `IF` with one simple condition; one in each statement. In other statements, in a subscript or an argument of a function, and with `ON SIZE ERROR`: `MOVE` the result to an item in a statement before, and use the item.
- **What stands beside it:** an item which the function can change by its argument, as in `X + ADDUP (X 1)`. The way out is the same.
- **What the function has:** files, `CALL`, `ACCEPT`, `SORT`, `EXEC SQL`, `EXEC CICS`, `RETURN-CODE`, `LOCAL-STORAGE`, `EXTERNAL` and `GLOBAL` items, pointers, a reference to itself, and the call convention 1024 of `DEFAULTCALLS`.
- **Parameters and results:** groups, edited and national items, `COMP-1`, `COMP-2`, `BY VALUE`, `OPTIONAL` and `OMITTED`. A result is a number in `DISPLAY` or `PIC X`.
- **Other sources:** prototypes, `AS`, and the external repository with the directive `REPOSITORY`. `COPY` the definition in front of the program.
- **`cobaltite test` and coverage.**
- **An empty bracket:** `SEVEN ()` for a function without parameters. Write the name alone, `SEVEN` or `FUNCTION SEVEN`.
- **Java:** `not supported yet: the user function ADDUP in Java`, at the line of `FUNCTION-ID`.

Two forms are not known to the parser, so their messages do not tell the cause:

- **A program contained in a function** ends with `Incomplete parse`. Write its statements as paragraphs of the function.
- **`FUNCTION SEVEN ()`**, with the word and an empty bracket, ends with `not understood` in `MOVE` and with `Incomplete parse` in `COMPUTE`. Write `FUNCTION SEVEN`.

**A number which a function gives back** "can only be used in an arithmetic expression" (HRLHLHCLANU045F004), as that of an intrinsic function. So this is no gap, and is refused with the same way out: `DISPLAY` of it, `MOVE` of it to an item which is neither numeric nor numeric-edited (HRLHLHPDFA02), its comparison with characters, as in `IF ADDUP (X 1) = "0006"`, and `IF ADDUP (X 1) NUMERIC`. `MOVE` it to a numeric item, and use the item; a number with decimals goes to characters by a numeric-edited item, as `PIC -9.99`. `IF ADDUP (X 1) = 6` runs.
