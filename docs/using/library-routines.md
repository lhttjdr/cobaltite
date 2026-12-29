# When a program calls a routine of the compiler's library

What to do when a program calls a routine which comes with the compiler, as `CBL_GET_OS_INFO`, `PC_PRINT_FILE`, `X"91"`, `C$SLEEP` or `CEEDAYS`, and Cobaltite does not have it.

Related: [the design](../../design/library-routines.md) · [when a CALL is refused](calls.md) · [answers for calls](input/README.md#calls) · [all docs](../README.md)

**Each such `CALL` is named in a warning before the first statement, and the run ends at the one which is reached, also with `ON EXCEPTION`.** Cobaltite does not know whether the system of the program has the routine, so it does not choose the branch for you. This holds for `cobaltite run`, compiled programs and Java, for Micro Focus, GnuCOBOL and IBM.

```cobol
identification division.
program-id. PRINTIT.
procedure division.
display "start"
call "PC_PRINT_FILE" on exception display "no printer" end-call
display "end"
stop run.
```

```
PRINTIT.cbl:5:1: warning: CALL "PC_PRINT_FILE": a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. The run ends there if it is reached, also with ON EXCEPTION
start
PRINTIT.cbl:5:1: not supported: CALL "PC_PRINT_FILE", a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. A given program of that name takes its place, or [[calls]] with program = 'PC_PRINT_FILE' in the description of the input (--input) answers it, with missing = true so that ON EXCEPTION is taken
```

## What to do

| Way | `run`, compiled | Java |
| --- | --- | --- |
| [Give a program of that name](#a-program-in-place-of-the-routine) | yes; not for GnuCOBOL, not for a number | yes; not for GnuCOBOL, not for a number |
| [Answer the call](#an-answer-for-the-call) with `[[calls]]` | yes | no |
| [Take `ON EXCEPTION`](#take-on-exception) with `missing = true` | yes | no |

In Java nothing takes the place of a number, or of a routine of GnuCOBOL.

### A program in place of the routine

Write a small program with the name of the routine and give it with the others, as `cobaltite run --format FREE --dialect MF PRINTIT.cbl PC_PRINT_FILE.cbl`:

```cobol
identification division.
program-id. PC_PRINT_FILE.
procedure division.
display "printed"
goback.
```

- For GnuCOBOL this does not help: cobc 3.2 calls its own routine also when a program has its name, so the run ends there too.
- In place of `CBL_EXIT_PROC` or `CBL_ERROR_PROC` such a program registers nothing: the exit or error procedure never runs.

### An answer for the call

A description of the input tells what the `CALL` does, as `cobaltite run --format FREE --dialect MF --input in.toml PRINTIT.cbl`; a compiled program takes it from `COBALTITE_INPUT`:

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
return-code = 0
repeat = true
```

A number is written as in the source, with capital digits:

```toml
format = 1

[[calls]]
program = 'X"91"'
return-code = 0
repeat = true
```

**With a description, everything the program needs from outside has to be in it:** the date, its files and other programs which are missing. A program which ran without one can stop at `ACCEPT ... FROM DATE` until the description has `now`.

### Take ON EXCEPTION

If the system of the program does not have the routine, as `PC_FIND_DRIVES` on UNIX, `ON EXCEPTION` is the right branch:

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
missing = true
repeat = true
```

## Find them before a run

- `check` tells each one as a remark, `lint` as a warning: the rule `CAL003`, `lint.call.library-routine` ([lint](lint.md)).
- `check --for run` gives it the severity of that rule, and the exit code 1 for a warning or an error. `rules = { CAL003 = "info" }` in `[lint]`, or a comment `cobaltite-lint: allow CAL003`, changes that.
- The graph of `analyze` has a `Routine` with the page of the routine.
- A name in an item is told only where its values are known. Else the run ends at the `CALL` without a warning before.

## Routines which Cobaltite has

These of Micro Focus are executed by `run`, compiled programs and Java, so `ON EXCEPTION` is not taken:

| Routine | Page | What it does |
| --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | HRCLRHCALL53, HRCLRHCALL52 | changes the case of the first bytes of an item, as many as the length says |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP`, `CBL_NOT` | HRCLRHCALL0E | combine the bits of two items, or invert those of one; `RETURN-CODE` stays as it was |
| `X"F4"`, `X"F5"` | HRCLRHCALL74, HRCLRHCALL75 | pack eight bytes into the bits of one, and back |

```cobol
identification division.
program-id. TEXTS.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
call "CBL_TOUPPER" using s by value 3 on exception display "no routine" end-call
display s
stop run.
```

```
ABCdef
```

- **A program of that name, or an answer of `[[calls]]`, still comes first.** With `missing = true` `ON EXCEPTION` is taken.
- **Refused before the run, also if the `CALL` is never reached**, and told by `check`: too few or too many arguments, `OMITTED`, the length `BY REFERENCE` or in an item which is no binary integer of 4 bytes (8 with `P64`), and the text routines with `CHARSET"EBCDIC"` (HRCLRHCALL13). Give them as the page has them, as `using s by value length of s`. A program with such a `CALL` is [below](#results-of-earlier-builds-and-now).
- **Refused at the `CALL`**: a length which goes over the end of the record, or a negative one.
- **The text routines change only the letters `a` to `z` and `A` to `Z`.** A byte above 127, as in "é", stays. The length is not checked against the item: a longer one also changes the bytes behind it, up to the end of the record (BKPPPPLIBRS092). Give `length of s` if only the item is meant.
- **No page settles** what the text routines do with a character of two bytes whose second byte is a letter, as "ア", X"8341" in Shift_JIS ([UCA042](../unspecified-behaviour.md#registered-points)), and what two arguments give which overlap (`UCA044`). These stop the run; `--unspecified UCA042=unguaranteed` leaves such characters as they are, with a warning. Give `--encoding Shift_JIS` if the data is in Shift_JIS, or that of the data, also for a source with only ASCII: without it, or with UTF-8, a letter which would change behind any byte above 127 stops the run unless the bytes are UTF-8.
- **In Java** the name has to be a literal. With a name in an item the run ends at the `CALL`.

## Results of earlier builds and now

The same holds for compiled programs and for Java, unless the row says otherwise.

| Program | Earlier | Now |
| --- | --- | --- |
| `CALL` of one of the routines which Cobaltite [has](#routines-which-cobaltite-has), with `ON EXCEPTION` | took the branch without a word, exit code 0, the items unchanged | the routine is executed and the branch is not taken. To keep the branch, answer the call with `missing = true` |
| the same without `ON EXCEPTION` | `there is no program "CBL_TOUPPER"` | the routine is executed |
| a `CALL` of one of them which its page does not allow, as without the length, with `ON EXCEPTION` | took the branch, or ran if the `CALL` was not reached | refused before anything runs: write the `CALL` as the page has it, or answer it with `missing = true`; in Java only the first |
| a `CALL` of one of them with a character such as "ア" in Shift_JIS, whose second byte is a letter, or with two arguments which overlap, with `ON EXCEPTION` | took the branch | the run ends at the `CALL`: `--unspecified UCA042=unguaranteed` (`UCA044`) accepts it, or `missing = true` takes the branch; in Java only the first |
| the same with a length over the end of the record | took the branch | the run ends at the `CALL`: give the length of the item, or `missing = true`, which Java does not take |
| `CALL` of a routine which Cobaltite does not have, with `ON EXCEPTION`, by a literal or an item | took the branch without a word, exit code 0 | the run ends at the `CALL` |
| the same without `ON EXCEPTION` | `there is no program "PC_PRINT_FILE"` | ends there too, and names the routine and its page |
| the `CALL` is in a branch or a paragraph which is not reached | ran | runs, with the warning |
| `SET ... TO ENTRY` of a routine | Micro Focus: `there is no program`, in Java refused by the translation; GnuCOBOL: a null address | the run ends there and names the routine |
| `CALL X"91"` and other numbers | a text on characters of UTF-8, or `ON EXCEPTION` with a source in Shift_JIS for `X"A7"` and `X"B0"` | the run ends there and names the number and its page |
| `CANCEL X"91"` | ended the run | does nothing, as for every program which was not called |
| GnuCOBOL: a given program with the name of a routine | was called | the run ends at the `CALL`: give the program another name, or answer the call |
| a test case of `cobaltite test` which reaches such a `CALL` of a routine which Cobaltite does not have | passed with `ON EXCEPTION`; without it only that test case was in error | the whole run of the tests ends there with exit code 42, and names the test case, as for all that is not supported: give a program of the name with the suite |
| `check --for`, `lint` for a program with such a `CALL` | nothing told | a warning, exit code 1 |

The message for a program with a wrong `CALL`, here without the length:

```cobol
identification division.
program-id. FAULTY.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
display "start"
if s = spaces
    call "CBL_TOUPPER" using s on exception display "no routine" end-call
end-if
stop run.
```

```
FAULTY.cbl:9:5: not supported: CALL "CBL_TOUPPER" with 1 of the 2 parameters of its page: string, BY VALUE length (HRCLRHCALL53)
```

`X"41"` is the name `A`, not a number: a missing program, as before.
