# When a function or a string statement is refused (Micro Focus)

What to change when a program of Micro Focus stops or is refused at `NUMVAL-F`.

Related: [semantic rules](../execution/semantic-rules.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

## NUMVAL-F of a number whose exponent has no sign

**The run stops at the statement; what it showed and wrote before stays.** Write the exponent with its sign: `1.5E+3`, not `1.5E3`.

- Affected: programs of Micro Focus which give `NUMVAL-F` a text such as `1.5E3`. A text without an exponent is not affected, nor are the other dialects.
- The old result was 1500; now there is none. The page of `NUMVAL-F` has the sign of the exponent as required (GUID-5166B535), and an argument of another form gives an undefined result (HRLHLHPDF790).
- The same holds for a number with an exponent and more than 16 digits before it, such as `12345678901234567E+0`: the page allows 16. The old result had all the digits. Write such a number without an exponent.
- `TEST-NUMVAL-F` tells it before: 0 if the text is a number, else the first place which is wrong, here 5.

This program stops:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMOUNT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT-X PIC X(8) VALUE "1.5E3".
       01 AMOUNT-N PIC 9(5)V99.
       PROCEDURE DIVISION.
           COMPUTE AMOUNT-N = FUNCTION NUMVAL-F(AMOUNT-X)
           DISPLAY AMOUNT-N
           GOBACK.
```

`run` gives the message:

```text
NUMVAL-F cannot get a number from "1.5E3   "
```

With `VALUE "1.5E+3"` it shows `0150000`.
