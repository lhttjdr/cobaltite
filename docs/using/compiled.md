# When a compiled program differs from an earlier one (`cobaltite compile`)

What to know when a program made with `cobaltite compile` stops or shows something else than one made with an earlier Cobaltite. Except for the last row, `cobaltite run` does the same as before in all these cases; compiled programs now do what it does.

Related: [compiled programs](../translation/native.md) · [the input of a program](input/README.md) · [all docs](../README.md)

| Program | earlier | now | What to do |
| --- | --- | --- | --- |
| It has `EXEC CICS` or `EXEC DLI`, or `DFHCOMMAREA` in the first program, and is started without a description of the input | ran up to the first `EXEC`, and to its end with its own exit code if it never reached one | ends before anything is executed, with exit code 3, also if the run would never reach the `EXEC` | [Give a description](#cics-or-dli-without-a-description) |
| IBM, and Micro Focus with a file of variable format, a device or a process: a record sequential `EXTERNAL` file which one program writes with `ADVANCING` and another without | wrote the file | ends at the `WRITE` without `ADVANCING`, with exit code 3 | [Write `ADVANCING` in all programs](#an-external-file-with-and-without-advancing) |
| A recursive program whose parameter is in the `LOCAL-STORAGE SECTION` of the call before | after a call inside it came back, the parameter had the value `X'00'` | the parameter keeps its value | nothing |
| GnuCOBOL: a record without an address as an argument | ended: `L is used, but it has no address` | the program gets the address `NULL`, as with cobc 3.2 | nothing |
| Compiled by an earlier Cobaltite (version 60 of the runtime) | ran | ends before anything runs, with exit status 3: `the program was compiled for version 60 of the runtime, which is 61`, also without a `LOCAL-STORAGE SECTION` | [Compile the program again](#compiled-by-an-earlier-cobaltite) |

## CICS or DL/I without a description

**The program ends with `EXEC CICS is only executed with a description of the input, which has what it gives`**, and the like for `EXEC DLI`. Name the [description](input/README.md) in the environment variable: `COBALTITE_INPUT=case.toml ./program`. All programs which were compiled together count, also one which this run never calls: compile only those which are needed, or give a description.

A program with `EXEC CICS` or `DFHCOMMAREA` needs `[cics]` in it, with the COMMAREA if it reads one:

```toml
format = 1

[cics]
commarea = { value = '0012' }
```

## The file in a message without a line

**A message about the whole program, with `:0:0:`, names the source as it was given to `cobaltite compile`**, as `cobaltite run` does. Earlier programs showed its whole path, or that of a copybook. Who is affected: scripts which look for that path in the error output. Compile the program again and look for the name as it was given:

```text
sub/orders.cbl:0:0: the program needs CICS, but there is no `cics` in the description of the input
```

## An EXTERNAL file with and without ADVANCING

**If one program of the run writes the file with `ADVANCING`, a `WRITE` without it in another program ends the run for IBM. For Micro Focus it does so only where the file is not on disk, or not of fixed format in every program.**

- IBM: the manual asks for it (Enterprise COBOL 6.4 Language Reference, p. 474).
- Micro Focus: a file on disk is written if every program describes it with [records of fixed format](files.md#a-report-which-has-write-with-and-without-advancing). A `WRITE` without the phrase writes the record area alone (HRLHLHPDFC0E). `UFI052` is not asked for such a file. `cobaltite run` has changed in the same way:
  - without a setting, earlier programs stopped there; now they write the file;
  - with `UFI052=unguaranteed`, each record without the phrase was on a new line, as with `AFTER ADVANCING 1 LINE`, with a warning; now it follows what is there, without a warning. Write `AFTER ADVANCING 1 LINE` in each of these `WRITE`s to keep the lines. `check` and `lint` name them with [`FIL003`](files.md#which-write-it-is) where the programs are in one source file.
- Micro Focus, a file of variable format in one of the programs, a device or a process: no page tells what is written, so it is refused by default (`UFI052`).
  - A file with `ASSIGN TO PRINTER` is not affected: a `WRITE` without the phrase is as `AFTER ADVANCING 1 LINE` there (HRLHLHPDFC0E).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY "OPEN"
           WRITE R FROM "aaaa"
           CALL "S"
           WRITE R FROM "cccc"
           CLOSE F
           DISPLAY "END"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO OUTF.
       DATA DIVISION.
       FILE SECTION.
       FD F EXTERNAL.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           WRITE R FROM "bbbb" AFTER 1
           WRITE R FROM "eeee"
           GOBACK.
       END PROGRAM S.
```

With `--dialect IBM`:

| Result | shown |
| --- | --- |
| now | `OPEN`, then `writing without ADVANCING to the EXTERNAL file F, which another program writes with ADVANCING` |
| earlier | `OPEN`, `END` |

With `--dialect MF`, and `"OUTF"` in place of `OUTF` in both programs, it shows `OPEN` and `END`. The file `OUTF`, with `<LF>` for x"0A":

| Result | bytes |
| --- | --- |
| now | `aaaa<LF>bbbbeeeecccc<LF>` |
| earlier with `UFI052=unguaranteed`, and now with `AFTER ADVANCING 1 LINE` in every `WRITE` without the phrase | `<LF>aaaa<LF>bbbb<LF>eeee<LF>cccc<LF>` |

**What to do:** write `AFTER ADVANCING 1 LINE` in every `WRITE` where the phrase is missing, in all programs, which is what a `WRITE` without it means for IBM.

For Micro Focus the programs which are refused can also stay as they are. The file is then written as before, as with `AFTER ADVANCING 1 LINE`, with a warning:

```
cobaltite compile --dialect MF --unspecified UFI052=unguaranteed program.cbl -o program
```

<a id="compiled-by-an-earlier-cobaltite"></a>
## Compiled by an earlier Cobaltite

**A program made with `cobaltite compile` by an earlier Cobaltite stops before anything runs, with exit status 3 and the message `the program was compiled for version 60 of the runtime, which is 61`** (the version of the binary and its runtime). Every dialect is affected, and also a program without a `LOCAL-STORAGE SECTION`: the metadata written into every compiled program has a version and the new `unset` list. Compile the program again.
