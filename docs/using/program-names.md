# Which program a CALL finds

What to change when a `CALL` finds no program or another one than with an earlier Cobaltite, or when `AS` in a `PROGRAM-ID` or a `CANCEL` is refused.

Related: [CALL refused because of a prototype](calls.md) · [your own rule files](rule-files.md) · [the rules](../execution/semantic-rules.md) · [all docs](../README.md)

**A source is affected only if it has `AS` in a `PROGRAM-ID`, a contained program that calls its own name, a `SET … TO ENTRY` of a missing program or of a routine of the run-time system such as `MQCONN`, or, in Java, a `CANCEL` of a program that has not come back, an `INITIAL` program that an `entryCallback` calls or two programs with the same name, or, for Micro Focus, the directive `CASE` or `FOLD-CALL-NAME"LOWER"`, or a `CALL` or `CANCEL` whose name is that of a source file, or several files whose programs have one `PROGRAM-ID`, or the default `CASE` on UNIX from level 16 and with `MF` alone.** An earlier Cobaltite ignored `AS`. What else `AS` changes, as a name which the directive `MAPNAME` would change, is in [A program with a name after AS](calls.md#a-program-with-a-name-after-as).

| Your source has | Dialect | Earlier result | Result | What to do |
| --- | --- | --- | --- | --- |
| `S2 AS "EXTY"` and `CALL "S2"` | all | the program was called | `there is no program "S2"` | [Call `"EXTY"`](calls.md#a-program-with-a-name-after-as) |
| `S2 AS "EXTY"` and `CALL "EXTY"` | all | no program was found, so `ON EXCEPTION` was executed | the program is called | Nothing, unless the `CALL` was for another program |
| `AS` in a contained program | all but GnuCOBOL | `AS` was ignored | refused: `AS "…" in the PROGRAM-ID of …, which is in another program and cannot have it` | [Remove `AS`](#as-in-a-contained-program) |
| `S2 AS "EXTY"` beside a program `EXTY`, and a statement with the name `"EXTY"` | all | `EXTY` was called | refused: `there are several programs EXTY` | [Change one of the names](#as-with-the-name-of-another-program) |
| Two copies of a program with the same `AS`, and a statement with the name after `AS` | all | no program was found, so `ON EXCEPTION` was executed | the run stops there: `there are several programs EXTY` | [Give only one copy to the command](#without-as) |
| Two programs or two `ENTRY` statements with the same name | all, in Java | the translation was refused | as with `cobaltite run`, the run stops at a statement which names them, and only there | [Give one of them another name](#without-as) |
| A contained program which calls its own name | all | see [the section](#a-contained-program-which-calls-its-own-name) | | |
| `SET … TO ENTRY` of a missing program | Micro Focus | the run stopped at the `SET` | the run goes on and stops at the `CALL` of the address | [Add the program](#set-to-entry-of-a-missing-program) |
| `SET … TO ENTRY` of a routine of the run-time system, such as `MQCONN`, and a `CALL` of the pointer | Micro Focus | the `CALL` stopped the run with `there was no program "MQCONN"` | a warning before the run; the `CALL` stops the run and names the routine | [What to write instead](#set-to-entry-of-a-routine) |
| `CANCEL` of a program that has not come back | all, in Java | the `CANCEL` did nothing | as with `cobaltite run`, the run stops there: `MAIN is cancelled before it came back`. For IBM a program which no `CALL` found dynamically, such as the main program, is left as it is | Remove the `CANCEL` |
| An `INITIAL` program that an `entryCallback` calls | Micro Focus, in Java | each call found the values of the call before | as with `cobaltite run`, each call starts with the first values (HRLHLHPDFX02) | Nothing. To keep the values, remove `INITIAL` |
| `CASE`, `PROGRAM-ID. sub.` without quotation marks, and `CALL "sub"`, `CANCEL "sub"`, `SET … TO ENTRY "sub"` or `ADDRESS OF PROGRAM "sub"` | Micro Focus | the run stopped at the statement, with `UCA082` | the program is found | Nothing |
| `CASE`, `PROGRAM-ID. sub.` without quotation marks, and `CALL "SUB"` with `ON EXCEPTION`, `CANCEL "SUB"`, `SET … TO ENTRY "SUB"` or `ADDRESS OF PROGRAM "SUB"` | Micro Focus | the run stopped at the statement, with `UCA082` | not found: `ON EXCEPTION` runs, `CANCEL` does nothing, `SET` gives the error-procedure address and its `CALL` says `there was no program "SUB" when SET gave it the address`, `ADDRESS OF PROGRAM` gives `NULL` with a warning | [Write the same letters or `NOCASE`](#small-letters-with-case) |
| `CASE`, `PROGRAM-ID. sub.` without quotation marks, and `CALL "sub"` or `CALL "SUB"` without `ON EXCEPTION` | Micro Focus | `CALL "sub"` stopped, `CALL "SUB"` called the program | `CALL "sub"` calls it; `CALL "SUB"` ends the run: `there is no program "SUB"` | [Write the same letters or `NOCASE`](#small-letters-with-case) |
| `CASE` or the default on UNIX, `PROGRAM-ID. sub.` without quotation marks, and `CHAIN "SUB"` by a literal or an item | Micro Focus | the program was chained | not found: `ON EXCEPTION` runs; without it the run ends: `there is no program SUB` | [Write the same letters or `NOCASE`](#the-default-on-unix) |
| `CASE`, `PROGRAM-ID. sub.` beside `PROGRAM-ID "SUB"` or unquoted `PROGRAM-ID SUB`, and `CALL "SUB"` | Micro Focus | `UCA082`, or the other program | the names are distinct by their letters: `SUB` is called, or none | Nothing, or another name |
| `CASE`, a call prototype `f` without quotation marks, and `CALL "f"` or `CALL "F"` | Micro Focus | `UCA082` for `"f"` beside a program `"f"`, or for `CALL "F"` | the prototype has the single name `f`: it counts only for `CALL "f"` | [The same letters, or quotation marks in the prototype](#small-letters-with-case) |
| `FOLD-CALL-NAME"LOWER"`, `"UPPER"`, `NOCASE` or `CASE` with it, and a separate call prototype or program prototype | Micro Focus | the prototype name differed from the program name | both names follow the rules of their files, and they match | Nothing |
| `CASE`, `MAPNAME`, `PROGRAM-ID. sub-1.` and `CALL "SUB-1"` | Micro Focus | the program was called | `there is no program "SUB01"`: `MAPNAME` gives `sub01`, and `CALL "SUB-1"` names `SUB01` | `CALL "sub-1"` |
| A `CALL` without `ON EXCEPTION` in a file with `NOCASE`, of `PROGRAM-ID. sub.` in a file with `CASE` | Micro Focus | the program was called | not found: the `NOCASE` file asks for `SUB`, the program is `sub` | Write `PROGRAM-ID. "SUB".`, or set the same directive in both files |
| A `CALL` with `ON EXCEPTION` in a file with `NOCASE`, of `PROGRAM-ID. sub.` in a file with `CASE` | Micro Focus | `ON EXCEPTION` was executed | `ON EXCEPTION` is executed: the `NOCASE` file asks for `SUB`, the program is `sub` | Write `PROGRAM-ID. "SUB".`, or set the same directive in both files |
| `CASE`, and a program without `PROGRAM-ID` in a file with small letters in its name, as `sub.cbl` | Micro Focus | its name was `SUB` | its name is `sub`, as the file is written (HRLHLHPDFX01, HRCDRHCDIR1R) | `CALL "sub"`, or `NOCASE` |
| `CASE`, and a contained program named in other letters | Micro Focus | not found, or a separate program was called | the contained program is called (HRLHLHPDFX02) | Give the separate program another name |
| `CASE`, and a call prototype `"f"` with `CALL "F"` | Micro Focus | the prototype counted | it does not count | Write the same letters |
| `CASE` and `NOCASE` in different files, and a `CALL` of an `ENTRY` | Micro Focus | found by the letters of the file with the `ENTRY` | found by those of the file with the `CALL` | Set the same directive in both files |
| `FOLD-CALL-NAME"LOWER"` without `CASE`, and a capital letter in the name of a `SET … TO ENTRY` | Micro Focus | the program was found | refused at the statement, with `UCA082`: the directive does not affect this name (HRCDRHCDIR3F) | Write the name in small letters |
| `CASE`, `PROGRAM-ID. "sub".` in quotation marks, and `CALL "SUB"` | Micro Focus, `check` and `lint` | the arguments were compared with those of `sub`, which could make the command fail | nothing is told of the arguments, as the run calls no program | [Nothing](#arguments-with-case) |
| `CASE`, and two programs whose names differ only in their letters, `"sub"` and `"SUB"` | Micro Focus, `check` and `lint` | nothing was told of the arguments | they are compared with those of the program which the run calls, which can be an error | [Correct the arguments](#arguments-with-case) |
| `CASE`, and a `CALL` of an item which has the name in other letters than the program | Micro Focus, `check`, `lint` and the graph | the arguments were compared, which could make the command fail | nothing is told, and the graph has `not-found` | [Nothing](#arguments-with-case) |
| `CASE` and an item with `"sub"` and `"SUB"`, or a name in small letters in a table which redefines its values | `check`, `lint` and the graph; the table in every dialect | nothing was told of the arguments | they are compared with those of each program, which can be an error | [Correct the arguments](#arguments-with-case). Nothing for GnuCOBOL if the name in the table has other letters than the `PROGRAM-ID`: the run calls no program there, and `check` does not know that yet |
| `CASE`, and a `CALL` of a program or an `ENTRY` in other letters | Micro Focus, the graph of `analyze` | an edge `CALLS` to it, or to both of `"sub"` and `"SUB"`, `ambiguous` | an edge only to what the run calls; if that is nothing, `not-found` | [Make an index of the graph anew](#arguments-with-case) |
| `CASE` with `FOLD-CALL-NAME` | Micro Focus | refused with `UDI005` | the names are folded (HRCDRHCDIR3F) | Nothing |
| `CALL "FOO"` with `ON EXCEPTION`, and the first program of `FOO.cbl` has another `PROGRAM-ID` | Micro Focus | `ON EXCEPTION` was executed | the program is called | [Nothing, or give the file another name](#a-program-called-by-the-name-of-its-file) |
| The same without `ON EXCEPTION` | Micro Focus | the run stopped: `there is no program "FOO"` | the program is called | Nothing |
| Files whose programs have one `PROGRAM-ID`, as `RATES.cbl` and its copy `RATES-OLD.cbl`, and `CALL`, `CANCEL` or `CHAIN` of `"RATES"` | Micro Focus | the run stopped: `there are several programs RATES` | the program of `RATES.cbl` is taken; while the copy is there, the run stops | [Nothing, or give each a `PROGRAM-ID` of its own](#a-copy-of-a-program) |
| The same files, and a `CALL "RATES"` which the run never reaches | Micro Focus | the run went on to its end | everything that is refused before the run, or by the translation to Java, for a program which is found counts for this `CALL` too: for example another call convention (`UCA019`), or in Java an argument shorter than its parameter | [Correct the `CALL`, or leave out `RATES.cbl`](#a-copy-of-a-program) |
| The same files, and a `CALL` of an item with `"RATES-OLD"` | Micro Focus, in Java | the run stopped: `RATES-OLD cannot be called here` | the copy is called | Nothing |
| One program which a run enters by its `PROGRAM-ID`, by a pointer or as the main program, and by the name of its file | Micro Focus | the name of the file found nothing | the run stops: `UCA083` | [Use one name](#a-program-called-by-the-name-of-its-file) |
| `CANCEL` by the name of the file of a program which was entered by its `PROGRAM-ID` or a pointer | Micro Focus | it did nothing | the run stops: `UCA083` | [Write the `PROGRAM-ID`, or remove the `CANCEL`](#a-program-called-by-the-name-of-its-file) |
| Two files `FOO.cbl` in different folders, and `CALL "FOO"` | Micro Focus | `ON EXCEPTION` was executed | the run stops: `there are several programs FOO` | [Give only one to the command](#a-program-called-by-the-name-of-its-file) |
| UNIX, `CASE`, `bar.cbl` with `PROGRAM-ID. BAR.`, and `CALL "BAR"` and `CALL "bar"` | Micro Focus | `ON EXCEPTION` was executed for `"bar"` | the run stops at the second one: `UCA083` | [Write the same letters](#a-program-called-by-the-name-of-its-file) |
| `CALL "FOO"` of `FOO.cbl` whose first program has a record of the `LINKAGE SECTION` which is not a parameter and gets an address, in Java | Micro Focus, in Java | `ON EXCEPTION` was executed, or the run stopped: `there is no program "FOO"` | the translation is refused: `not supported in Java: records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE` | Use `cobaltite run` or compiled programs |
| Arguments of a `CALL` by the name of a file | Micro Focus, `check` and `lint` | nothing was told | they are compared, which can be an error | Correct the arguments |
| A rule file without `extends` and without `finding-programs` | all | the programs were executed | a source with a contained program is refused | [Add the rule](#a-rule-file-without-the-rule) |

<a id="as-in-a-contained-program"></a>
## AS in a contained program

**Only a program which is not in another one can have `AS`** (Micro Focus: HRLHLHPDFX02). It is then found by the literal. For GnuCOBOL a contained program can have `AS` too. `INNER.cbl` is refused, and nothing is executed:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "INNER"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER AS "EXTI".
       PROCEDURE DIVISION.
           DISPLAY "found"
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF INNER.cbl
```

```
AS "EXTI" in the PROGRAM-ID of INNER, which is in another program and cannot have it
```

- **Remedy:** remove `AS "EXTI"`. The `CALL "INNER"` stays as it is.

<a id="as-with-the-name-of-another-program"></a>
## AS with the name of another program

**If one program has the name after `AS` of another one, a statement which names it is refused before the run.** Two programs of a run which are not in others cannot have the same name (HRLHLHCLANU008), and no page tells which of these two is meant. If the name is in an item, the run stops when it gets there. `TWO.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           DISPLAY "start"
           CALL "EXTY"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S2 AS "EXTY".
       PROCEDURE DIVISION.
           DISPLAY "S2"
           GOBACK.
       END PROGRAM S2.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTY.
       PROCEDURE DIVISION.
           DISPLAY "EXTY"
           GOBACK.
       END PROGRAM EXTY.
```

```sh
cobaltite run --dialect MF TWO.cbl
```

```
there are several programs EXTY
```

- **Remedy:** remove `AS "EXTY"` to call the program `EXTY`, or give one of the two another name.
- Without a statement which names `EXTY` the two programs are not refused.
- The translation to Java refuses the same statements as `cobaltite run`, and nothing else.

<a id="without-as"></a>
**Without `AS`, two programs with the same name stop the run only where a statement names them**, in Java too: two files can each bring their own copy of a program. Two copies with the same `AS` count as such programs. For Micro Focus a `CALL`, `CANCEL` or `CHAIN` takes the one whose file has the name, if there is one: [a copy of a program](#a-copy-of-a-program). Before the run, `check` tells of each such statement:

```sh
cobaltite check --json --for run,compile --dialect MF TWO.cbl
```

With `PROGRAM-ID. EXTY.` in place of `PROGRAM-ID. S2 AS "EXTY".` in `TWO.cbl`, the run shows `start` and stops at the `CALL`, and `check` has a warning with the ID `run.program.shared-name`:

```
there are several programs EXTY, so a run which gets to this statement ends there: two programs of a run which are not in others cannot have the same name (HRLHLHCLANU008)
```

- **Remedy:** give only one of the files with the program to the command, or give one of the programs another name.
- For two programs contained in others the warning has another reason: they cannot have the same name in one compilation unit (HRLHLHPDFX02).
- Two programs with an `ENTRY` of the same name stop the run in the same way, in Java too: `there are several entry points …`.

<a id="a-contained-program-which-calls-its-own-name"></a>
## A contained program which calls its own name

**Whether `CALL "T"` in a contained program `T` finds `T` itself depends on whether it is recursive** (HRLHLHCLANU008). If it does not, the `CALL` finds a separate program of that name, or none.

| The contained program is | Dialect | Earlier result | Result | What to do |
| --- | --- | --- | --- | --- |
| recursive, not `COMMON` | all but GnuCOBOL | the separate `T` was called, or none was found | it calls itself | To call the separate program, give it another name |
| `COMMON`, not recursive | all but GnuCOBOL | the run stopped: `T is called again before it came back, but it is not RECURSIVE` | the separate `T` is called; without one, `there is no program "T"` | If it should call itself, make it recursive |
| neither | GnuCOBOL | the separate `T` was called, or none was found | it calls itself, and the run stops: `T is called again before it came back, but it is not RECURSIVE` | Give the separate program another name. cobc 3.2 also calls the contained one |

For Micro Focus a program is recursive if it has a `LOCAL-STORAGE SECTION`, or is in a recursive program. `SCOPE.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "T"
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 L PIC X.
       PROCEDURE DIVISION.
           ADD 1 TO N
           DISPLAY "inner " N
           IF N < 2 CALL "T" END-IF
           GOBACK.
       END PROGRAM T.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       PROCEDURE DIVISION.
           DISPLAY "separate"
           GOBACK.
       END PROGRAM T.
```

```sh
cobaltite run --dialect MF SCOPE.cbl
```

```
inner 1
inner 2
```

An earlier Cobaltite showed `inner 1` and `separate`. To have that result, call the separate program by another name, such as `T2`, in its `PROGRAM-ID` and in the `CALL` inside `T`.

<a id="set-to-entry-of-a-missing-program"></a>
## SET TO ENTRY of a missing program

**For Micro Focus `SET … TO ENTRY` of a missing program gives the address of an error procedure** (HRLHLHPDFC03). The statements after the `SET` are executed, and the `CALL` of the address stops the run. The address is not `NULL`. `ENTRY.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       PROCEDURE DIVISION.
           SET P TO ENTRY "NOPE"
           DISPLAY "after SET"
           CALL P
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF ENTRY.cbl
```

```
after SET
P is called, but there was no program "NOPE" when SET gave it the address (HRLHLHPDFC03)
```

An earlier Cobaltite stopped at the `SET`, with `there is no program "NOPE"`, and did not show `after SET`.

- **Remedy:** give the program which has the name to the command, or correct the name.

<a id="set-to-entry-of-a-routine"></a>
## SET TO ENTRY of a routine of the run-time system

**For Micro Focus a pointer cannot call a routine of the run-time system**, such as `MQCONN`, `CBLTDLI`, `SQLADR`, `CBLDCRPC` or `MFU_ASSERT_FAIL`. The `SET` gives an address which is not `NULL`, and the statements after it are executed. The `CALL` of the pointer stops the run, also with `ON EXCEPTION`. `ROUTINE.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       01 LEN PIC S9(9) COMP VALUE 1794.
       01 PRE PIC S9(9) COMP VALUE 0.
       01 SCA PIC S9(9) COMP VALUE 0.
       PROCEDURE DIVISION.
           SET P TO ENTRY "SQLPRC"
           DISPLAY "address set"
           CALL P USING LEN PRE SCA
           DISPLAY PRE
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF --sql oracle ROUTINE.cbl
```

```
address set
P is called, but it has the address that SET ... TO ENTRY gave for "SQLPRC", a routine of the run-time system, which no pointer can call in Cobaltite
```

A name in a literal is told before the first statement, by `run`, `test`, `compile`, `java` and `check --json` with `--for run` or `compile`. With `--json` the ID is `run.program.routine-address`. A name in an item is told only by the `CALL`.

```
warning: SET ... TO ENTRY "SQLPRC", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run
```

- **Remedy:** write the name in the `CALL`, here `CALL "SQLPRC" USING LEN PRE SCA`, which shows `+000000007`. What such a `CALL` needs, and where it runs, is in the table below.
- Or give the command a program with that name: the pointer gets its address.
- Or, for `run` and compiled programs, answer the name with [`[[calls]]`](input/README.md#calls) in the description of the input; not for the routines `MFU…`. In a Pro\*COBOL program a routine of SQLLIB is then executed itself, and the answer is not used. `compile` warns all the same, as it does not know that description.
- A program which only sets or compares the pointer runs to its end.

| Routine | What a `CALL` of its name needs | `run` | Compiled | Java |
| --- | --- | --- | --- | --- |
| `SQLADR`, `SQLPRC` and the others of SQLLIB | a Pro\*COBOL program: `--sql oracle` | yes | yes | yes |
| `CBLTDLI`, `AIBTDLI` | [`ims`](input/README.md#ims) in the description of the input | yes | yes | no |
| `MQCONN` and the others of the MQI | [`[mq]`](../execution/communication.md#ibm-mq-the-mode-ibm-mq) in the description of the input, and a queue manager | yes | yes | no |
| `CBLDCRPC` and the others of OpenTP1 | [`[opentp1]`](input/README.md#opentp1) in the description of the input (compiled programs: the single-process base only) | yes | yes | no |
| `MFU_ASSERT_FAIL` and the others for unit tests | a test case of [`cobaltite test`](../execution/mfunit.md) | `test` | `test --compiled` | `test --java` |

Some routines are refused for a `CALL` of their name too, such as `MQSUB`, `CBLDCADT` and `MFU_GET_FILE`. For them only the other remedies help.

<a id="address-of-program"></a>
## ADDRESS OF PROGRAM

**For Micro Focus `ADDRESS OF PROGRAM` gives the address of the separate program with that name, or `NULL` if there is none** (HRLHLHCLANU045F012), from level 12 on (Net Express 4.0, Server Express 4.0). It is a value for `SET`, for conditions with `=` and `NOT =`, for `EVALUATE`, as subject or after `WHEN`, and after `BY` of `INITIALIZE … REPLACING PROGRAM-POINTER`. `ADDRESS.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PROCEDURE-POINTER.
       01 N PIC X(8) VALUE "RATE".
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF PROGRAM N
           IF P = NULL
               DISPLAY "no RATE"
           ELSE
               CALL P
           END-IF
           STOP RUN.
       END PROGRAM MAIN.
```

```sh
cobaltite run --dialect MF ADDRESS.cbl
```

```
no RATE
```

```
warning: ADDRESS OF PROGRAM N: no separate program "RATE" was given, so its value is NULL (HRLHLHCLANU045F012) (reached 1 times)
```

- **The warning** tells that `NULL` came from a program which was not given to the command. For a name in a literal it comes before the first statement, for one in an item after the run. Its ID is `run.program.not-given`.
- **What is found:** only programs which are not in others. The name of a contained program or of an `ENTRY` gives `NULL`; `SET … TO ENTRY` finds an `ENTRY`.
- **After `CANCEL`** of the program a `CALL` of the pointer stops the run (HRLHLHPDF804). Set the pointer again.
- **The letters of the name** count as in `SET … TO ENTRY`: with `CASE` the name is as it is written ([small letters](#small-letters-with-case)), and with `FOLD-CALL-NAME"LOWER"` write the name in small letters. With `NOCASE` and `FOLD-CALL-NAME"LOWER"` a capital letter is the point `UCA082`.
- **A routine** of the library or of the run-time system, such as `MQCONN`, stops the run there: in Cobaltite no pointer can call it.
- **Not yet, and refused before the run:** as an argument of `CALL` or `INVOKE`, after `GIVING`, with a program prototype, and with a national literal or item, as `N"S"` with `NSYMBOL"NATIONAL"`. In Java also a name in an item within a condition; put the address into a pointer with `SET` first.

<a id="small-letters-with-case"></a>
## Small letters with CASE

**With `CASE`, a `PROGRAM-ID` or prototype without quotation marks is as it is written.** `HRCDRHCDIR1R` leaves external names as they are, and the example of the User Guide of COBOL for UNIX on HP MPE/iX 5.0 (`user-guide-24`) calls `program-id. mainprog.` as `CALL "mainprog"` and not as `CALL "MAINPROG"`. So `CALL "sub"` finds `PROGRAM-ID. sub.`, and `CALL "SUB"` finds nothing. `SMALL.cbl`:

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "sub" ON EXCEPTION DISPLAY "none" END-CALL
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --dialect MF SMALL.cbl
```

```
sub
none
```

`CALL "SUB"` without `ON EXCEPTION` ends the run. `CAPITALS.cbl`:

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "SUB"
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --dialect MF CAPITALS.cbl
```

```
there is no program "SUB"
```

```sh
cobaltite check --json --for run,compile --dialect MF SMALL.cbl
```

- **Remedy:** write the same letters, or set `NOCASE` for all files, if no two names differ only in their letters. `SMALL.cbl` with `CALL "sub"` shows `sub` and `none`, and with `$SET NOCASE` it shows `sub` and `sub`.
- `PROGRAM-ID. "sub".` and `END PROGRAM "sub".` keep the name `sub` as written; the quotation marks make the name certain in every dialect.
- With `FOLD-CALL-NAME"UPPER"` or `"LOWER"` and `CASE`, names in `CALL`, `CANCEL`, `ENTRY` and `PROGRAM-ID` are folded, and the name in `SET … TO ENTRY` is as it is written. A name in capitals in that `SET` is the point `UCA082` only without `CASE` (see [the next rows](#arguments-with-case)).
- A contained program is found in any letters (`HRLHLHPDFX02`).
- `cobaltite check --json --for run,compile` gives no `run.program.letters` warning for a `CALL`, `CANCEL` or `SET` with `CASE`; it warns only for a name with a capital letter in `SET … TO ENTRY` or `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"`.
- No level of `UCA082` changes a statement with `CASE`: the name is always as it is written.

<a id="arguments-with-case"></a>
### Arguments in check, lint and the graph

**`check` and `lint` compare the arguments of a `CALL` with the program that the run calls, by the letters of its name.** `LETTERS.cbl` shows `none` when it runs, so nothing is told of `A`:

```cobol
      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           CALL "SUB" USING A ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L
           GOBACK.
       END PROGRAM "sub".
```

```sh
cobaltite check --dialect MF LETTERS.cbl
```

With `CALL "sub"` the program is called, and the command fails with:

```
SUB uses 5 bytes of L, but A has only 2 bytes
```

- Of two programs `"sub"` and `"SUB"` the one with the letters of the `CALL` counts.
- A program without quotation marks, `PROGRAM-ID. sub.`, counts only for `CALL "sub"`: `CALL "SUB"` finds no program, and `check` tells nothing of the arguments.
- Between a file of Micro Focus and one of another dialect each name goes by the rules of its own file: with `CASE`, `CALL "sub"` does not find `PROGRAM-ID. SUB.` of an IBM file.
- A program counts before an `ENTRY` of the same name in another program, as in the run, also with `NOCASE`: the arguments are now compared with the program, where nothing was told before.
- The graph of `cobaltite analyze` joins by the same rule: `LETTERS.cbl` has no edge `CALLS`, its `CALL` has `unknown` with `not-found`, and the missing program is `missing:SUB`. With `CALL "sub"` the edge goes to `program:SUB`: ids are in capitals. Nothing is to be changed in the source; an index made from an older graph has to be made anew, and an older base layer is refused: write a new one with `analyze -o`.
- Not yet: the letters of names between files of GnuCOBOL and of IBM with `PGMNAME(LONGMIXED)`. `check`, `lint` and the graph take a program in any letters there, so they can tell of arguments which no program gets.
- A name in an item counts by its letters too, by whatever it comes there: a `VALUE`, a `MOVE`, a constant or a table. With `01 PGM PIC X(8).` these statements in `LETTERS.cbl` give the same message, and with `MOVE "SUB"` none:

```cobol
           MOVE "sub" TO PGM
           CALL PGM USING A ON EXCEPTION DISPLAY "none" END-CALL
```

- An item which gets `"sub"` and `"SUB"` names both programs, and the arguments are compared with each. `CAL001` tells the names in their letters: `it can name sub`.

### The default on UNIX in check, lint and the graph

**With the default `CASE` on UNIX (`platform = "unix"`), `check` and `lint` compare the arguments of a `CALL` with the program which the run calls, and the graph has the same edges.** `cobaltite check --rules unix.toml SHORT.cbl` fails with `SUB uses 5 bytes of L, but A has only 2 bytes`; with `CALL "SUB"` nothing is told, and the graph has `not-found`. `SHORT.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(2) VALUE "ab".
       PROCEDURE DIVISION.
           CALL "sub" USING A
           STOP RUN.
       END PROGRAM MAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite check --rules unix.toml SHORT.cbl
```

`find`, `export`, the search of the language server and the rules `SCP003` and `SCP004` of `lint` still take names in any letters under the default (GRF-145).

<a id="a-program-called-by-the-name-of-its-file"></a>
## A program called by the name of its file

**For Micro Focus `CALL` and `CANCEL` also take the name of the source file, without its extension, if nothing else has that name:** no program, no `ENTRY`, no routine and no answer in the description of the input. The program is the first one of the file, whatever its `PROGRAM-ID`. `MAIN.cbl`:

```cobol
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL "ORDERS" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
```

and `ORDERS.cbl`:

```cobol
       PROGRAM-ID. TAKE-ORDER.
       PROCEDURE DIVISION.
           DISPLAY "order"
           GOBACK.
```

```sh
cobaltite run --dialect MF MAIN.cbl ORDERS.cbl
```

The run shows:

```
order
```

- One name in a run: after `CALL "ORDERS"` a `CALL "TAKE-ORDER"` stops the run, as the pages leave open what two names for one file give:

```
not supported: CALL of TAKE-ORDER, the name of a program which this run has under its file name ORDERS: what two names for one file give depends on the operating system (HRLHLHPDF804); use one of the two names in every CALL and CANCEL
```

- **Remedy:** write one of the two names in every `CALL` and `CANCEL`. After a `CANCEL` the program can be called by either.
- A `CANCEL` by the other name stops the same way: `CANCEL "TAKE-ORDER"` after `CALL "ORDERS"`, and `CANCEL "ORDERS"` after `CALL "TAKE-ORDER"`, also after a `CALL` of a pointer or for the main program. A `CANCEL` by a file name which nothing has loaded does nothing.
- If it is not the program which is meant, give the file another name, or leave it out of the command.
- On UNIX the letters of the file count, and without `CASE` the name in a `CALL` is in capitals: `CALL "orders"` finds `ORDERS.cbl` and not `orders.cbl`. On Windows letters count only with `CASE`. Where the rules name no platform it is as on UNIX.
- `SET … TO ENTRY` and `ADDRESS OF PROGRAM` take no name of a file. With `PROGID-INT-NAME`, or `INT`, `GNT` or `OBJ` with another name, given to the command or before `IDENTIFICATION DIVISION`, the file has no name of its own ([directives](directives.md#directives-in-the-middle-of-a-program)).
- Not yet: [`CHAIN`](calls.md#chain) by the name of a file, which is refused; a folder or an extension in the name, as `CALL "FOO.int"`; the index of a project (`find`, `export`) and the language server do not know the name of a file; an `ENTRY` of a program which was not called ends the run; `"active"` and `"finalize"` of an `entryCallback` ask by the program's own name alone; all sources given count as loaded; what is in a phrase of a `CALL` is looked at before the run, and can be refused, also where the phrase is never executed.

<a id="a-copy-of-a-program"></a>
### A copy of a program

**Of several programs with one `PROGRAM-ID`, Micro Focus `CALL`, `CANCEL` and `CHAIN` take the one whose file has that name.** A program which is loaded when it is called is found by the name of its file (`prcall` 2.1.1.1 of Server Express 2.0). The order of the files in the command does not matter. `START.cbl`:

```cobol
       PROGRAM-ID. START-RATES.
       PROCEDURE DIVISION.
           CALL "RATES"
           STOP RUN.
```

`RATES.cbl`:

```cobol
       PROGRAM-ID. RATES.
       PROCEDURE DIVISION.
           DISPLAY "rates"
           GOBACK.
```

and its copy `RATES-OLD.cbl`, with the same `PROGRAM-ID. RATES.`, which shows `old rates`:

```sh
cobaltite run --dialect MF START.cbl RATES.cbl RATES-OLD.cbl
```

The run shows:

```
rates
```

- The copy is called by the name of its file: `CALL "RATES-OLD"`, also after `CALL "RATES"`.
- While the copy is there, a `CALL "RATES"` stops the run, and so does `CANCEL "RATES"`. With `CALL "RATES-OLD"` before the `CALL "RATES"`, the run shows `old rates` and stops:

```
not supported yet: CALL of RATES, the program of the file RATES, while this run has another program RATES, that of the file RATES-OLD: which of the two the name finds then is not followed; give each of them a PROGRAM-ID of its own
```

- **Remedy:** give each a `PROGRAM-ID` of its own, here `PROGRAM-ID. RATES-OLD.` in `RATES-OLD.cbl`. Or write `CANCEL "RATES-OLD"` before the `CALL "RATES"`.
- The main program is there from the start: with the same `PROGRAM-ID` as `RATES.cbl` in a file of another name, a `CALL "RATES"` stops in the same way.
- A program without `PROGRAM-ID` has the name of its file, and counts as the one in the file of that name.
- The run still stops with `there are several programs RATES` where the files do not tell which one it is: no file has the name, or two in different folders have it; or one of the programs has no name of its file, as with `PROGID-INT-NAME`, as a later program of a source, or in `RATES.old.cbl`.
- `SET … TO ENTRY`, `ADDRESS OF PROGRAM`, `"active"` and `"finalize"` of an `entryCallback`, and a service of OpenTP1 name no file: with two programs `RATES` they stop the run.
- Everything that is refused before the run, or by the translation to Java, for a program which is found counts for a `CALL "RATES"` also where the run never reaches it, as with `RATES.cbl` alone. For example, if `RATES.cbl` has the call convention 1024 and the `CALL` has not, nothing is executed:

```
not supported: RATES has the call convention 1024, but is called with 0, by which the COBOL system may become corrupt (HRLHLHPDF804, HRLHLHDPF602)
```

- **Remedy:** correct the `CALL` or `RATES.cbl`. If the copy is the program which is meant, leave `RATES.cbl` out of the command: then `RATES-OLD.cbl` is the only program `RATES`.
- `check`, `lint` and the graph take the same program as the run. So the arguments are compared with its parameters, which can be an error where nothing was told before.

<a id="the-default-on-unix"></a>
## The default on UNIX

**On UNIX, `CASE` is the default of Micro Focus from level 16 on and with `MF` alone (HRCDRHCDIR1R).** On Windows and up to level 15 the default is `NOCASE`. The platform is what turns the default on: a rule file with `platform = "unix"` ([Set the platform](copybooks.md#set-the-platform)), named with `--rules unix.toml` or `rules = ["unix.toml"]` in `cobaltite.toml`. The default is `CASE` with neither `CASE` nor `NOCASE` in the source, on the command line, in `cobol.dir`, in `cobaltite.toml` or in a rule file. `cobaltite rules` shows the rule files only, so it keeps `any-case` for `run.program-names` ([Where a value is from](rule-files.md#where-a-value-is-from)).

`DEFAULT.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

With `unix.toml` it shows `NONE` and `DONE`; with `windows.toml` it shows `IN S` and `DONE`; without a platform it shows `IN S` and `DONE`:

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```toml
format = 1
name = "windows-mf"
extends = ["MF"]
platform = "windows"
```

```toml
format = 1
name = "plain-mf"
extends = ["MF"]
```

```sh
cobaltite run --rules unix.toml DEFAULT.cbl
```

```sh
cobaltite run --rules windows.toml DEFAULT.cbl
```

```sh
cobaltite run --dialect MF DEFAULT.cbl
```

By level on UNIX (`--rules unix.toml`), levels 12 and 15 give `IN S`, and levels 16, 17, 18, 24 and `MF` alone give `NONE`:

```sh
cobaltite run --rules unix.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF:LEVEL-24 DEFAULT.cbl
cobaltite run --rules unix.toml --dialect MF DEFAULT.cbl
```

Windows and no platform stay `IN S` at every level:

```sh
cobaltite run --rules windows.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF:LEVEL-24 DEFAULT.cbl
cobaltite run --rules windows.toml --dialect MF DEFAULT.cbl
cobaltite run --rules plain.toml --dialect MF:SX-4.0-SP2 DEFAULT.cbl
cobaltite run --rules plain.toml --dialect MF:LEVEL-15 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.1 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.2-U1 DEFAULT.cbl
cobaltite run --dialect MF:VC-2.2-U2 DEFAULT.cbl
cobaltite run --dialect MF:LEVEL-24 DEFAULT.cbl
```

Without a platform and with `MF` alone the same program, saved as `ALONE.cbl`, also shows `IN S` and `DONE`, with the warning which names `run.program-names`:

```sh
cobaltite run --dialect MF ALONE.cbl
```

What wins over the default shows `IN S`: `NOCASE` before the program, `--directives NOCASE`, `NOCASE` in `cobaltite.toml`, `NOCASE` in `cobol.dir`, and `run.program-names = "any-case"` in a rule file. `NOCASE.cbl`:

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

```sh
cobaltite run --rules unix.toml NOCASE.cbl
```

```sh
cobaltite run --rules unix.toml --directives NOCASE DEFAULT.cbl
```

```sh
cobaltite run --rules unix.toml --directives CASE DEFAULT.cbl
```

```toml
format = 1
name = "anycase"
extends = ["MF"]
platform = "unix"

[run]
program-names = "any-case"
```

```sh
cobaltite run --rules anycase.toml DEFAULT.cbl
```

With `directives = ["NOCASE"]` under `[source]` in `cobaltite.toml` of a project, and `rules = ["unix.toml"]`, `cobaltite run --project . PROJ.cbl` shows `IN S`; with `NOCASE` in a `cobol.dir` of the folder, `cobaltite run --rules unix.toml COBDIR.cbl` shows `IN S`.

`$SET CASE` before the program, or inside a program, is accepted, as it changes nothing: `INSIDE.cbl` shows `A B` with `unix.toml`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           DISPLAY "A B"
      $SET CASE
           GOBACK.
       END PROGRAM M.
```

```sh
cobaltite run --rules unix.toml INSIDE.cbl
```

A `$SET NOCASE` inside a program is refused: move `NOCASE` before the program or outside it, or keep the default ([directives](directives.md#directives-in-the-middle-of-a-program)).

### What changes

With `platform = "unix"`, level 16 or more or `MF` alone, and no `CASE`, `NOCASE` or rule value of `run.program-names`:

| Source | Before | Now | What to do |
| --- | --- | --- | --- |
| a separate program or `ENTRY` named in other letters, with `ON EXCEPTION` | found | the phrase runs: `there is no program "…"` | the same letters, or `NOCASE` in all files |
| the same without a phrase | found | the run ends: `there is no program "…"` | the same letters, or `NOCASE` |
| `CANCEL` in other letters | cancelled | does nothing | the same letters, or `NOCASE` |
| `SET ... TO ENTRY` in other letters | found | gives the error-procedure address; its `CALL` stops with `P is called, but there was no program "…" when SET gave it the address (HRLHLHPDFC03)` | the same letters, or `NOCASE` |
| `WHENEVER ... DO CALL` (Pro\*COBOL) in other letters | found | `DO CALL` is a `CALL` without a phrase: the run ends with `there is no program "…"` | the same letters, or `NOCASE` |
| a call prototype or a program `AS` name in other letters | found | it counts only for its name as written: `CALL "F"` of prototype `f` does not count, `pp AS "sub"` calls `sub` | the same letters, quotation marks in the prototype, or `NOCASE` |
| `MAPNAME` with `sub-1` and `CALL "sub-1"` or `CALL "SUB-1"` | both found `sub-1` | `CALL "sub-1"` maps to `sub01` and finds it; `CALL "SUB-1"` names `SUB01`, which is not `sub01`: the run ends `there is no program "SUB01"` | `CALL "sub-1"`, or `NOCASE` |
| `TRUNCCALLNAME"8"` with `abcdefghij` | as with `CASE` written | as with `CASE` written: `CALL "abcdefghij"` of `abcdefghij` is refused before the run; with `abcdefgh` only it finds `abcdefgh` | another name, or `NOCASE` |
| `active` and `finalize` of an `entryCallback` in other letters | true by any letters | by the letters of the name as written: `active` of `sub` is true for `"sub"`, false for `"SUB"` | the same letters, or `NOCASE` |
| `CHAIN` in other letters, by a literal or an item | found | not found: `ON EXCEPTION` runs; without it the run ends: `there is no program …` | the same letters, or `NOCASE` |
| `ADDRESS OF PROGRAM` in other letters | found | NULL with the warning `ADDRESS OF PROGRAM "SUB": no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)` | the same letters, or `NOCASE` |
| `CALL` of an item whose value has other letters | found | not found | the value in the same letters, or `NOCASE` |
| a file without `PROGRAM-ID` called in other letters | found | not found (the file name is as written) | the file name as written, or `NOCASE` |
| two programs whose names differ only in letters | stopped: several programs | each by its letters | nothing, or make the names differ in more |
| `PROGRAM-ID. sub.` without quotation marks and `CALL "SUB"` | found | not found: `there is no program "SUB"`; `CALL "sub"` still finds it | `CALL "sub"`, or `NOCASE` |
| `FOLD-CALL-NAME"UPPER"` with `SET ... TO ENTRY "sub"` of `sub` | found | stops at `CALL P` with `P is called, but there was no program "sub" when SET gave it the address (HRLHLHPDFC03)` | the same letters in the `SET`, or `NOFOLDCALLNAME` |
| `FOLD-CALL-NAME"LOWER"` with `SET ... TO ENTRY "SUB"` or `"ENT"` | stopped with `UCA082` | stops at `CALL P` with `P is called, but there was no program "SUB" when SET gave it the address (HRLHLHPDFC03)` | the same letters in the `SET`, or `NOFOLDCALLNAME` |
| `DIALECT"ENTCOBOL"` or `DIALECT"ANS85"` with `SET ... TO ENTRY "s"` of `S` | found | stops at `CALL P` with `P is called, but there was no program "s" when SET gave it the address (HRLHLHPDFC03)` | the same letters in the `SET`, or `NOCASE` after the dialect |
| a description of the input answering the name in other letters | answered | the `CALL` finds no program and the run ends, with `ON EXCEPTION` too, as the description does not tell of that name | the name in the description in the same letters, or `NOCASE` |
| `$SET CASE` behind the start of a program | refused: not before a program | accepted (it changes nothing) | nothing |
| `$SET NOCASE` behind the start of a program | accepted | refused: `not supported: the option NOCASE, which is not before a program: its page lets it be in any $SET (HRCDRHCDIR1R), but only one before a program is done here` | move `NOCASE` before the program or outside it |

The remedies, run as they are written:

- `NOCASE` in every file of the run. `TWO-M.cbl` and `TWO-S.cbl`:

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "s" ON EXCEPTION DISPLAY "NONE" END-CALL
           DISPLAY "DONE"
           STOP RUN.
       END PROGRAM M.
```

```cobol
      $SET NOCASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       PROCEDURE DIVISION.
           DISPLAY "IN S"
           GOBACK.
       END PROGRAM S.
```

```sh
cobaltite run --rules unix.toml TWO-M.cbl TWO-S.cbl
```

The same two files without `$SET NOCASE` show `NONE` with `unix.toml`, and `IN S` without it.

- Quotation marks in `PROGRAM-ID`, with the same letters in the `CALL`. `QSUB.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "sub"
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "sub".
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM "sub".
```

```sh
cobaltite run --rules unix.toml QSUB.cbl
```

- The same letters in the `CALL`. `SAME.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       PROCEDURE DIVISION.
           CALL "sub"
           CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --rules unix.toml SAME.cbl
```

Quotation marks alone do not make `CALL "SUB"` find `sub`.

Other dialects with `platform = "unix"` keep their own rules: GnuCOBOL shows `NONE`, IBM and ISO 1985 show `IN S`, and ACUCOBOL-GT with the rules of Micro Focus shows `NONE`:

```toml
format = 1
name = "gc-unix"
extends = ["GC"]
platform = "unix"
```

```toml
format = 1
name = "ibm-unix"
extends = ["IBM"]
platform = "unix"
```

```toml
format = 1
name = "iso-unix"
extends = ["ISO1985"]
platform = "unix"
```

```sh
cobaltite run --dialect GC --rules gc-unix.toml DEFAULT.cbl
cobaltite run --dialect IBM --rules ibm-unix.toml DEFAULT.cbl
cobaltite run --dialect ISO:1985 --rules iso-unix.toml DEFAULT.cbl
cobaltite run --dialect ACU --rules unix.toml DEFAULT.cbl
```

**`CHAIN` takes a name as `CALL` does.** Under the default, or with `CASE` written, `CHAIN.cbl` shows `none` twice and then ends the run; with `CHAIN "sub"`, or with `$SET NOCASE` before the program, it shows `sub`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC X(3) VALUE "SUB".
       PROCEDURE DIVISION.
           CHAIN "SUB" ON EXCEPTION DISPLAY "none" END-CHAIN
           CHAIN N ON EXCEPTION DISPLAY "none" END-CHAIN
           CHAIN "SUB"
           STOP RUN.
       END PROGRAM M.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       PROCEDURE DIVISION.
           DISPLAY "sub"
           GOBACK.
       END PROGRAM sub.
```

```sh
cobaltite run --rules unix.toml CHAIN.cbl
```

```
there is no program SUB
```

`cobaltite run` takes the names of the generated code: a program whose names come from a generated `.int` is found by its letters there. No page tells what `CASE` does in the phase Generate or for `.int`; a community answer, KB 3791, says that directives of the Generate phase have no effect in `.int`, and is cited with no page for this.

<a id="a-rule-file-without-the-rule"></a>
## A rule file without the rule

**A rule file which extends no dialect needs `finding-programs` for a source with a contained program.** Without it the message has:

```
there is no rule for run.finding-programs
```

- **Remedy:** add the rule, or extend a dialect. With `"gnucobol"` a contained program can have `AS` and always finds itself by its name, as with GnuCOBOL; `"standard"` is for all others:

```toml
[run]
finding-programs = "standard"
```
