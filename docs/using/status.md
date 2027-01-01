# When the status of a run is refused (Micro Focus)

What to change or set when Cobaltite refuses the item after `GIVING` or `RETURNING` of `STOP RUN` or `GOBACK`. Also: [a run-time error of Micro Focus ends with 255](#a-run-time-error-ends-with-255), and no longer with 3.

Related: [what can follow GIVING, with the evidence](../dialects/compatibility/execution.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**The status of the run needs a `COMP-5` item, normally `PIC S9(9) COMP-5`; from Visual COBOL 3.0 on it has the size of `RETURN-CODE`.** The manual asks for "the type and usage that is expected by the operating system" (HRLHLHPDFC06) and does not tell what the system gets of any other item.

Who is affected:

- `STOP RUN GIVING` in every program.
- `GOBACK GIVING` in the program which runs first, and `EXIT PROGRAM GIVING` there with `EXITPROGRAM"GOBACK"`.
- Not affected: `GOBACK GIVING` and `EXIT PROGRAM GIVING` in a program which another one called, an integer, `RETURN-CODE` in every size, the statements without `GIVING`, and what a test case of [`cobaltite test`](../execution/mfunit.md) gives back, as the test runner calls it.
- With `run` and compiled, an item whose contents are not known, as after a NULL which came without an indicator variable ([OpenESQL](input/openesql.md#null-without-an-indicator), [Pro\*COBOL with UNSAFE_NULL=YES](input/sqlca.md#programs-whose-numbers-and-texts-change)), is no status: the run ends with a message and the status 3 where it is given back.

Nothing runs: the message comes before the first statement, from `run`, `compile` and the translated Java program. That is so for a `GOBACK GIVING` which the run would never reach too: it stops the program which runs first. Only a length which is computed, as in `X(1:N)`, is compared when the statement is reached.

The exit code is 1 where no run can start with the source (`STOP RUN`, and always from `compile`), and 3 where only the program which runs first is refused, by `run` and in Java.

## From the message to the remedy

| The message has | Why | What to do |
| --- | --- | --- |
| `… after GIVING as the status of the run, as it is not COMP-5` (`UCA041`) | The item is `COMP`, `COMP-3`, `DISPLAY`, a group, text or a part of an item | [Use a COMP-5 item, or RETURN-CODE](#the-item-is-not-comp-5), or [accept `UCA041`](#accept-the-point) |
| `… as it is not an integer` (`UCA041`) | The `COMP-5` item has decimals or `P` in its `PICTURE` | Use a whole number, as for the first row |
| `… as it is not COMP-5 and cannot be moved to a number` | The item is a pointer or an address | Give a number |
| `… and a program which called this one can only get … bytes` (`UCA041`) | The item is not `COMP-5`, and has the size of the status but not that of an address | As for the first row. Accepted, it is the status, and a program which called this one still cannot get it |
| `… has to have the … bytes of the status of the run` | The item is longer or shorter than the status | [Change the PICTURE or the directive](#the-item-has-another-size) |
| `… does not fit in the … bytes of the status of the run` | The integer is too large | Give a smaller one |
| `… has to have the … bytes of the system area` | The item is longer or shorter than an address, and does not fit as the status either | [Change the PICTURE](#the-item-has-another-size) |

## The item is not COMP-5

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
not supported: RC after GIVING as the status of the run, as it is not COMP-5 (UCA041 …)
```

- **Remedy 1:** describe the item as `01 RC PIC S9(9) COMP-5 VALUE 4.`
- **Remedy 2:** leave the item as it is and put the number into `RETURN-CODE`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           MOVE RC TO RETURN-CODE
           GOBACK.
       END PROGRAM JOB.
```

## The item has another size

**The size depends on the release (`--dialect MF:VC-2.3`).** `MF` alone is the latest one.

| Release | Size of the item |
| --- | --- |
| Visual COBOL 3.0 and later | that of `RETURN-CODE`, which the directive `RTNCODE-SIZE` gives: 2, 4 (the default with `NOP64`) or 8 bytes. The dialects of IBM set 2, and `P64` sets 8 |
| before 3.0, Server Express, Net Express | 4 bytes, whatever `RTNCODE-SIZE` says; with addresses of 8 bytes (`P64`) also 8 |

**On 64-bit UNIX `P64` is the default of Micro Focus, so the size there is 8 bytes** ([evidence](../evidence/micro-focus.md#mf-p64-default)). For such programs set `platform = "unix"` in a [rule file](copybooks.md#set-the-platform) ([what changes](directives.md#the-size-of-pointers-and-return-code)). On the same platform `CASE` is the default for program names from level 16 and with `MF` alone ([program names](program-names.md#the-default-on-unix)).

```cobol
      $SET RTNCODE-SIZE"2"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. JOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP-5 VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "done"
           GOBACK GIVING RC.
       END PROGRAM JOB.
```

```
RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)
```

- **Remedy:** `PIC S9(4) COMP-5` for 2 bytes, `PIC S9(9) COMP-5` for 4 and `PIC S9(18) COMP-5` for 8, or another `RTNCODE-SIZE`.
- A program which another one called gives back an item with the size of an address, 4 or 8 bytes, whatever `RTNCODE-SIZE` is. If a program is used in both ways and the two sizes differ, use `RETURN-CODE`.

## In a test suite

**`cobaltite test` calls the suite, so an item after `GOBACK GIVING` or `EXIT PROGRAM GIVING` need not be `COMP-5` there.** The return code of the test case is what a `MOVE` of the item to a number gives.

Two things still refuse the whole suite:

- an item which has not the size of an address, 4 or 8 bytes, whatever `RTNCODE-SIZE` is;
- `STOP RUN GIVING` of an item which is not `COMP-5` (`UCA041`).

A suite can come to another result than with an earlier Cobaltite:

| In a test case | Earlier | Now |
| --- | --- | --- |
| `EXIT PROGRAM` | went on with the next statement, but not with `--compiled` and `--java` | ends the test case |
| `GOBACK GIVING` of an item with decimals, 5.99 in `PIC S9(7)V99 COMP-5` | the bytes, 599 | the integer, 5 |
| `GOBACK GIVING` of an item which is not `COMP-5` | the bytes as a `COMP-5` number | its number |

```cobol
       PROGRAM-ID. SUITE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RC PIC S9(9) COMP VALUE 4.
       PROCEDURE DIVISION.
           GOBACK.
       ENTRY "MFUT_CODE".
           EXIT PROGRAM GIVING RC.
           DISPLAY "not reached".
       END PROGRAM SUITE.
```

```
MFUT_CODE: failed
  RETURN-CODE 4
```

## The exit status of a translated Java program

**A translated program ends with the same status as `cobaltite run`, in every dialect.** Who is affected: a Java program in which a called program ends the run with `STOP RUN` and a `RETURN-CODE` which is not 0.

| In the called program | Java of an earlier Cobaltite | Now |
| --- | --- | --- |
| `MOVE 4 TO RETURN-CODE` and `STOP RUN` | the status could be 0 | 4 |

Translate the program again, and look at the scripts which start it: a step which took 0 for success gets the code now. How it works: [java.md](../translation/java.md).

## A translated Java program with a record without storage, or EXTERNAL numbers

**A Java program does the same as `cobaltite run` in two cases where it did not.** Translate the program again. IBM and Micro Focus:

| In the program | Java of an earlier Cobaltite | Now, as `run` | What to do |
| --- | --- | --- | --- |
| A `CALL` passes a record of the `LINKAGE SECTION` after `SET ADDRESS OF` it `TO NULL`, and the called program does not use the parameter | the `CALL` was done | the run ends at the `CALL`: `L is used, but it has no address` | give the record an address before the `CALL`, or leave the argument out |
| `DISPLAY`, `ACCEPT` or `INSPECT` of a number of an `EXTERNAL` record which nothing has set | the run ended | the characters are used as they are | nothing |

## EXTERNAL records and record areas of Micro Focus without a value

**An `EXTERNAL` record of the `WORKING-STORAGE SECTION` which nothing has set starts with spaces, not with `LOW-VALUES`, and so does the record area of a file, also of an `EXTERNAL` file and of a sort file (`SD`).** It has the byte of `DEFAULTBYTE`, as other data without a `VALUE`, in `cobaltite run`, in compiled programs and in Java. Who is affected: Micro Focus programs which use such a record before they set it, or write a record of which they set only a part. Compile and translate them again.

Object references in these records are null, as before. Pointers have the byte of `DEFAULTBYTE`, as those of other records, so they are not `NULL` with the default.

| In the program | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| `05 P POINTER` in such a record, and `IF P = NULL` before anything sets it | true | false | `SET P TO NULL` in the program which runs first |
| `01 STATE EXTERNAL PIC X(4)` and `IF STATE = LOW-VALUES` as the test for the first call | true | false | test `STATE = SPACES`, or set `DEFAULTBYTE"0"` |
| `01 COUNTS EXTERNAL` with `05 C1 PIC 9(4) COMP-5`, and `DISPLAY C1` | 00000 | 08224 | `MOVE 0 TO C1` in the program which runs first, or set `DEFAULTBYTE"0"` |
| `MOVE "ABCD" TO NAME-OF` and `WRITE R`, where `R` has another item `REST` which nothing sets | `REST` is `X"00"` in the file | `REST` is spaces in the file | `MOVE LOW-VALUES TO REST` if a reader of the file needs that, or set `DEFAULTBYTE"0"` |
| The same with `ORGANIZATION LINE SEQUENTIAL` | `X"0000"` in the file for each byte of `REST` | nothing if `REST` is at the end of the record, as spaces there are not written; spaces if another item follows | the same |
| `IF R = LOW-VALUES` after `READ` with `AT END` on an empty file, where `R` is its record | true | false | test the file status or use a switch set in `AT END`: after the end of the file the record has nothing to rely on |

`$SET DEFAULTBYTE"0"` before the program gives the old values, also to its other data without a `VALUE`. A dialect or directive which sets `DEFAULTBYTE"0"`, such as `CHARSET"EBCDIC"`, is not affected.

## A record which redefines a shorter EXTERNAL record

**For Micro Focus the longer record is storage of the `EXTERNAL` record, and every program which has that record needs a redefinition of the same length** (HRLHLHPDF409). The others do not allow it: X3.23-1985 (VI-38), Enterprise COBOL 6.4 (Language Reference, p. 226) and GnuCOBOL (measured with cobc 3.2). In the examples `01 E PIC X(3) EXTERNAL` is redefined by a record `G` of 7 bytes.

| Program | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| `MF`, `G` is in every program | could crash, or change other data | runs | nothing |
| `MF`, the called program `S` has no `G` | the `CALL` was done | the run ends at the `CALL`: `the EXTERNAL record E has 3 bytes in S, but 7 bytes in the program before` | give `S` the same `G`, or make `E` as long as `G` in each program |
| all others | as for `MF` | refused before the run: `G has 7 bytes, and cannot have more than the EXTERNAL record E, which it redefines and which has 3` | make `E` as long as `G` in each program |

<a id="a-run-time-error-ends-with-255"></a>
## A run-time error of Micro Focus ends with 255

**A Micro Focus program which a run-time error ends has the exit status 255, on Windows 32, as with Micro Focus (emrunt, 4.2.6, Server Express 2.0).** The number for Windows is that of Server Express; the later books do not tell one, and Cobaltite takes the same for them. `cobaltite run`, compiled programs and Java do the same. Who is affected: scripts which look for 3 behind such a program. Compile and translate the programs again: one which was made before still gives 3.

| How the run ends | Earlier | Now |
| --- | --- | --- |
| A run-time error: error 163, a missing program, a parameter which nobody gives, a program called again before it came back, a division by zero (`CHECKDIV"OSVS"` and the like), a subscript or part out of its item, a file error without `FILE STATUS`, PERFORMs or calls without end, output which cannot be written (Java: not yet, it is lost there without a word), input which cannot be read | 3 | 255; 32 on Windows, or with `platform = "windows"` in the rules |
| Everything else which ends the run: `not supported`, `not yet:`, what is not known, a subscript with `NOBOUND` (255 only where it leaves the storage which a `CALL` or `SET ADDRESS` gave), what the description of the input lacks, and, not yet, a CALL of a pointer which is NULL, a wrong argument of a function, the errors of the class library and of `INVOKE` | 3 | 3 |
| Nothing was executed: a description, a message control system or a setting is missing or wrong | 3 | 3 |
| A program of another dialect was started | 3 | 3 |

A script which has to know both:

```sh
cobaltite run --dialect mf pay.cbl
case $? in
  0) echo "done" ;;
  255) echo "run-time error" ;;
  3) echo "stopped by Cobaltite, or before the run" ;;
  *) echo "the program gave a return code" ;;
esac
```

- A script which asks only for "not 0" needs no change.
- **255 can be something else.** `MOVE -1 TO RETURN-CODE` gives 255 too, and `STOP RUN GIVING 3` gives 3. `end` of [`run --json`](json.md) tells which it is: `returned` or `error`.
- **`ssh` ends with 255** when the connection fails, and gives the status of the program else. Write the status on the other machine into a file or to the output if the two must be told apart.
- **`xargs` stops at 255** and starts no further program, where it went on after 3. Put `sh -c '… || exit 1'` around the program to go on.

## The exit status on Windows

**Windows takes the whole return code; Linux and macOS keep its low 8 bits.** `cobaltite run`, compiled programs and Java do the same. Who is affected: scripts on Windows which start `cobaltite run` or a compiled program (`cobaltite compile`), or read `exit` of `run --json`, with a program whose return code is negative or above 255.

| In the program | Linux, macOS | Windows | `run` and compiled programs of an earlier Cobaltite on Windows |
| --- | --- | --- | --- |
| `MOVE 300 TO RETURN-CODE` | 44 | 300 | 44 |
| `MOVE 256 TO RETURN-CODE` | 0 | 256 | 0 |
| `MOVE -1 TO RETURN-CODE` | 255 | -1 | 255 |

Compile the programs again to have the whole number, and look at the scripts which compare the status with such a number. A return code from 0 to 255 is the same on all systems, so it is the one to use.

## Accept the point

**With the level `unguaranteed` the status is what a `MOVE` of the item to a `COMP-5` item gives, with a warning.** Nothing promises that a Micro Focus compiler does the same. For one command:

```
cobaltite run --dialect MF --unspecified UCA041=unguaranteed JOB.cbl
```

For a whole project, in `cobaltite.toml`:

```toml
[unspecified]
rules = { UCA041 = "unguaranteed" }
```

`measured` does not accept it, as there is no source for Micro Focus which may be measured. All of it: [Configuration](../unspecified-behaviour.md#configuration).
