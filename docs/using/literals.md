# When `O"52"` stops a program (Micro Focus)

What to change when a Micro Focus program in which a data item `O` stands right before a literal is refused, and ran with an older build of Cobaltite.

Related: [literals of Micro Focus](../dialects/compatibility/README.md#control-literals-of-micro-focus) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**With `--dialect MF`, the letter `O` with a quote right behind it is read as an octal literal, which is refused.** The pages on managed COBOL write one so (Nskd_n6eAYpo1iRdMHiGag of Visual COBOL 12.0), and no page tells whether native COBOL has it. Other dialects are as before.

## Who is affected

| The program has | Older builds | Now |
| --- | --- | --- |
| a data item `O` and `DISPLAY O"52"`, without a space | showed the item and the literal: `252` | `not supported: the octal literal O"52"` with the code `UDT064`, and nothing runs |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOGETHER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O PIC X VALUE "2".
       PROCEDURE DIVISION.
           DISPLAY O"52"
           STOP RUN.
```

## What to do

- If the item is meant, put a space between: the program shows `252`.

```cobol
           DISPLAY O "52"
```

- If the octal number is meant, write it in hexadecimal: `h"2a"` is the number of `o"52"`.
