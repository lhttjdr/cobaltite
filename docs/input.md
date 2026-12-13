# Describing the input of a program

`cobaltite run --input case.toml PROG.cbl` executes a program with what a file
describes: what `ACCEPT` gets, where files are, what the program is called with, the
date and time, and what programs do which are not there.

**What the file does not tell is an error as soon as the program needs it.** Nothing is
made up. If something else should happen, the file has to say so, as below.

```toml
format = 1                            # has to be there
name = "a customer with one order"    # for reports; else the path of this file

accept = ["4711", "Y"]                # one for each ACCEPT
now = 2024-12-31T08:30:00+01:00       # stays the same while the program runs

[files]                               # by the name after ASSIGN, from the folder of this file
CUSTIN = "data/customers.dat"
REPORT = "out/report.txt"

[[parameters]]                        # in the order of PROCEDURE DIVISION USING
name = "LK-REQUEST"
rest = "initialized"
[parameters.values]
LK-FUNCTION = "READ"
"LK-KEY OF LK-CUSTOMER" = 4711
"LK-PRICE(2)" = -12.50

[[calls]]                             # of a program which is not there
program = "GETRATE"
return-code = 0
[calls.sets]
WS-RATE = 1.0825
```

The key `format` is the version of the format, as in [rule files](semantic-rules.md). Any key
which is not known is an error. After the program, what was in the file but not needed is
reported, as it can be a mistake.

| Key | Without it | What can be there |
| --- | --- | --- |
| `accept` | an `ACCEPT` is an error | a list of texts, or `"standard-input"` |
| `now` | asking for the date or time is an error | a date and time with the difference to Greenwich, or `"computer"` |
| `files` | opening a file which is not in it is an error | the paths |
| `other-files` | | `"environment"`: files which are not in `files` are found as without a description |
| `parm` | | the text of `PARM` in the job control. The program gets its length in two bytes, and then the text |
| `parameters` | using a parameter is an error | see below; not together with `parm` |
| `calls` | calling a program which is not there is an error, also with `ON EXCEPTION` | see below |

Files which the program writes are written. `DISPLAY` is not changed by the description.

## Values

Items are named as in COBOL: `A`, `"A OF B"`, `"A(1, 2)"`. TOML needs the quotes if there is
more than one word. A number needs a number, and all others need a text. A text gets spaces
after it as with `MOVE`. An edited item gets its characters as they are.

A value has to fit: it is an error if characters or digits would be lost. `{ hex = "000C" }`
gives the bytes as they are for any item, and needs exactly as many as that has.

## Parameters

Each has the name of a parameter, and either `value` for all of it, or `values` for the items
in it. If these are not all of it, `rest` tells what is in the rest: `"spaces"`,
`"low-values"`, or `"initialized"` for zeros in numbers and spaces in all others. Without
that it is an error. Parameters at the end can be left out; then the program is called
without them.

A `COMMAREA` is described in the same way, if the program has it after `USING`.
`EXEC CICS` is not executed yet, so there is no way to give it without that.

## Calls

Programs which are among the given sources are executed. Each entry for another one is for one
call of it, in the order of the file. With `repeat = true` it is for all calls from then on.

`sets` has items of the program which calls, or `GLOBAL` ones of those around it. They have to
be in what it passes `BY REFERENCE`. What is not in `sets` keeps its value.
`return-code` goes into `RETURN-CODE`; it is 0 if it is not there, as for a program which does
not set it. With `missing = true` the program cannot be called, as for `ON EXCEPTION`.
