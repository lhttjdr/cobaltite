# When VALUE with two numbers is refused

What to change when a program with `VALUE 10 -1` or `VALUE 1 1` is refused, and ran with an older build of Cobaltite.

Related: [the rules, with their pages](../dialects/compatibility/README.md#perform-abbreviated-conditions-and-set-to-true-of-micro-focus) · [when PERFORM, NOT or SET TO TRUE does something unexpected](control-flow.md) · [all docs](../README.md)

**An operator has a space before and after it, so `10 -1` is two numbers, 10 and -1.** Only a condition-name (level 88) can have two values. `run`, `compile` and `java` refuse the others, and nothing runs.

## Who is affected

| The program has | `--dialect` | Older builds | Now |
| --- | --- | --- | --- |
| `78 K VALUE 10 -1` | MF | `K` was 9 | `10 -1 in the VALUE of K is two numbers: an operator has a space after it (HRLHLPDF603S001), as in 10 - 1` |
| `01 N PIC 9 VALUE 1 1` | MF, IBM, ISO 1985, RM | `N` had no value, without a message | `the VALUE of N has more than the one literal which that of a data item can have` |
| the same, or a table with `VALUES ARE 1 2 3` | GnuCOBOL and others | the same | `not supported: the VALUE of N with several literals, FROM or REPEATED` |
| `88 A VALUE 1 -1` | all | refused | runs: `A` is true for 1 and for -1 |

With `--dialect GC`, `78 K VALUE 10 -1` is 9 as before, as cobc 3.2 does.

## What to do

- In a level 78, write the space: `78 K VALUE 10 - 1` is 9.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUES1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 K VALUE 10 -1.
       PROCEDURE DIVISION.
           DISPLAY K
           STOP RUN.
```

- For a data item, keep the one value which it is to have: `VALUE 1`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALUES2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1 1.
       PROCEDURE DIVISION.
           DISPLAY N
           STOP RUN.
```

- For a table, give each element its value with `MOVE`, or describe the values in a group and redefine it.
