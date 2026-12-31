# A source which executes nothing

What to do when a program of Micro Focus ended with status 0 and showed nothing, and is refused now, or when `check` says that there is no program; and how to check a copybook which is only a part of an entry.

Related: [which program a CALL finds](program-names.md) · [JSON output](json.md) · [the graph export](../ai/graph-export/units.md) · [all docs](../README.md)

**Newly refused is only text before the program: a division, or a part of one, before the header of the program or class with which the run starts.** Micro Focus executed it as a program of its own, which did nothing, and the program behind it never started. **Other sources end as before, except that a `CALL` by the name of a file no longer finds such text; some have a new warning.** A copybook which is only a part of an entry is no error any more.

| Your source has | Dialect | Earlier result | Result | What to do |
| --- | --- | --- | --- | --- |
| Text before the program: anything of the Environment or Data Division before its header `IDENTIFICATION DIVISION`, or that header twice, in the source which starts the run | Micro Focus | status 0, nothing executed; only a `SELECT` or an `FD` without the other was refused | `run`, `compile`, `java`, `check` and `lint` refuse it with status 1 | [Put the text where the message says](#text-before-the-program) |
| The same directly before `PROGRAM-ID`, without that header: `CLASS-CONTROL. … PROGRAM-ID. SHOW.` | Micro Focus | refused, with a message which did not tell the cause; `check` said nothing for `FILE SECTION` and `SCREEN SECTION`. Before the header `ENVIRONMENT DIVISION` alone and the other sections of the Data Division: as in the first row, or in the row for another source | refused; the message tells the cause | [Put the text where the message says](#text-before-the-program) |
| Text between two programs of a source; `CLASS-CONTROL` before the class which needs it | Micro Focus | refused, with a message which did not tell the cause | refused; the message tells the cause | [Put the text where the message says](#text-before-the-program) |
| Text before the program in another source of the run, `LIB.cbl` in `run MAIN.cbl LIB.cbl`, if it is not one of those which were refused before | Micro Focus | the run went on; a `CALL` by the name of the file, `LIB`, found the text and did nothing | the run goes on, with a warning. For a `CALL` there is no program `LIB`: `ON EXCEPTION` is executed, or the run stops there. `check` and `lint` report a problem, status 1 | The same. As before, a `CALL` from another source finds the program behind the text only if that has no header `IDENTIFICATION DIVISION`; with the header it is contained in the text |
| The same with `--rules MF` | another dialect, as `--dialect IBM` | as with Micro Focus | as with Micro Focus; the messages have no page | The same |
| A program `SHOW` without `END PROGRAM`, which ends in a section or paragraph of the Environment Division, in `FILE SECTION` or in `SCREEN SECTION`, directly before the `PROGRAM-ID` of the next one | Micro Focus | refused, with a message which did not tell the cause; `check` said nothing for `FILE SECTION` and `SCREEN SECTION` | refused; the message tells the cause | Write `END PROGRAM SHOW.` before that `PROGRAM-ID` |
| Any other program `SHOW` without a Procedure Division and without `END PROGRAM`, and another one behind it | Micro Focus | status 0, nothing executed | the same, with a warning: `SHOW has neither a PROCEDURE DIVISION nor END PROGRAM before …, so it does nothing` | Write `END PROGRAM SHOW.` if it is to do nothing; otherwise its `PROCEDURE DIVISION` |
| A program `SHOW` without a Procedure Division which contains another one | Micro Focus | status 0, nothing executed | the same, with a warning: `SHOW has no PROCEDURE DIVISION, so it does nothing, and … in it is not executed` | Write its `PROCEDURE DIVISION` before the contained program |
| An Environment or Data Division alone, or with an `END PROGRAM` of its own | Micro Focus | status 0, nothing executed | the same, with a warning: `a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | Nothing if it is a copybook; otherwise give the program its `PROGRAM-ID` and `PROCEDURE DIVISION` |
| Statements behind the last `END PROGRAM`, or text of another program without `PROGRAM-ID` | all | `run` refused it; `check` and `lint` said nothing | `check`, `lint` and `analyze` tell it too | Give the program a `PROGRAM-ID`, or remove the text |
| No program: an empty file, comments, data entries alone | all | `run` refused it; `check`, `lint` and `analyze` said nothing | `check`, `lint` and `analyze` warn: `there is no program; if this is a copybook, …`; the status stays 0 | Nothing for a copybook: name it with an extension of copybooks (`.cpy`), or give its folder with `-I` or in `paths` of `[copybooks]`, and nothing is told. A member of `EXEC SQL INCLUDE` named `.cob` needs that too |
| A copybook which is only a part of an entry or a statement, as `PIC X(20).`, checked itself or with its folder | all | `check` and `lint` refused it: `Could not parse NAMEPIC.cpy`, status 1 | nothing is told, status 0; `--json` has it as `info` | [Check the programs with their copybooks](#a-copybook-which-is-a-part-of-an-entry) |

A script which ran a source of the first row and saw status 0 now sees 1, and so does one which checks or lints a source with text before the program. A run with such a text in another source can stop at a `CALL` which did nothing before. The status of `check`, `lint`, `format`, `unknown` and `detect` for a folder with a copybook which is only a part of an entry was 1 and is 0, if nothing else is wrong. That of `check` and `lint` for a source with [text of a data entry which is not understood](#a-copybook-which-is-a-part-of-an-entry) was 0 and is 1. Nothing else changes the status.

<a id="text-before-the-program"></a>
## Text before the program

**The divisions of a program have one order: Identification, Environment, Data, Procedure** (HRLHLHPDF101). `CLASS-CONTROL` is a paragraph of the Environment Division (HRLHLHOOXT04). `SHOW.cbl` is refused, as the run starts with it:

```cobol
       CLASS-CONTROL.
           Account IS CLASS "account".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```sh
cobaltite run --dialect MF SHOW.cbl
```

```text
SHOW.cbl:1:8: the text before PROGRAM-ID SHOW is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); write it behind PROGRAM-ID SHOW, each part in the division it belongs to, which is there once
```

- **Remedy:** write the text behind `PROGRAM-ID`, as the message says. `SHOW.cbl` then shows `shown`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       CLASS-CONTROL.
           Account IS CLASS "account".
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- **Each division, and each header in it, is there once.** If the program has the division itself, take the headers of the text away and write the rest under those of the program. `DATA DIVISION` goes behind the Environment Division.
- A second header `IDENTIFICATION DIVISION` is left out.
- The header `ENVIRONMENT DIVISION` can stay away behind the Identification Division too, as in examples of the vendor.
- Comments, directives (`$SET`, `$IF`) and `REPLACE` may stand before a program.
- In a copybook, the message names the line of the copybook.

<a id="a-copybook-which-is-a-part-of-an-entry"></a>
## A copybook which is a part of an entry

**A copybook which cannot be read alone is no error of `check` and `lint`.** A `COPY` can stand wherever a word can, and the library text alone does not tell whether it is right (HRLHLHCOMP02). `src/NAMEPIC.cpy` and `src/CUST.cbl`:

```cobol
           PIC X(20).
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTNAME
           COPY NAMEPIC.
       PROCEDURE DIVISION.
           MOVE "Smith" TO CUSTNAME
           DISPLAY CUSTNAME
           GOBACK.
```

```sh
cobaltite check --dialect MF --preprocess src
```

The command says nothing and ends with 0. `--json` has one diagnostic with the severity `info` and the ID `check.syntax.copybook-part`, at the place where the parser stopped.

- **A mistake looks the same alone**, so check the programs with `--preprocess`, or with `--project`, which reads the copybooks unless `expand = false`. A mistake in a statement, as `MVOE 2 TO A.`, is an error of the program which copies it. So is one in a data entry, as `PIC X(20) VALU "A".`: `check` and `lint` name the place in the copybook, `src/NAMEPIC.cpy:1:27: problem: not understood: "A"`, in the words of `run`, and `the length of CUSTNAME is not known: part of this entry was not understood` follows as `uncertain` at the entry of the program. A copybook copied twice is told once.
- **Text of a data entry which is not understood ends `check` and `lint` with 1**, in the program itself and in a copybook; a script which stops on a failed `check` stops on these programs, which `run` refuses too. It is a mistake, or a form which Cobaltite does not take yet, such as `01 D type "System.DateTime".` of managed COBOL. Correct a mistake. A valid form cannot be run or translated: leave the program out of the sources given to `check`, or pass over the ID `check.syntax.not-understood` in the build which reads `--json`.
- **It is only `uncertain`, with status 0,** where Cobaltite reads something in the entry or before it otherwise than the compiler, as the entry can then be right:
  - a `COPY`, `REPLACE`, `EXEC SQL INCLUDE`, `-INC` or `++INCLUDE` which was not done: give `--preprocess` and the folders of the copybooks.
  - a `$IF`, `>>IF` or `>>EVALUATE` whose condition has no value here, so that all its branches are in the text: give the value, for `$IF NOSUCH = 1` with `--directives "CONSTANT NOSUCH(1)"`.
  - a refused directive which tells how the source is read, such as `$SET PREPROCESS(XX)` or `SOURCEFORMAT"TERMINAL"`.
  - debugging lines behind `WITH DEBUGGING MODE`, which `check` takes for comments: `run` tells whether the program is right.
  - bytes which are no character of the encoding, in the entry itself: give the right `--encoding`.
- **Without `--preprocess`** the copybook is not read. The status is 0, and `CUST.cbl` has a warning: `COPY NAMEPIC. in line 6 was not read, so what it brings in is not known here`.
- **What is a copybook:** a file with an extension of copybooks (`.cpy`), or one without `PROGRAM-ID` in a folder in which `COPY` looks: those of `-I`, of `[copybooks]`, and of COBCPY with the dialects that have it, also as `COBOPT` or `COPYPATH` sets them. Any other file which cannot be parsed is an error.
- **Still an error:** a copybook which cannot be parsed and has the beginning of a program, class, function or another source unit: the header of a division, as `PROCEDURE DIVISION USING A.`, or a paragraph such as `PROGRAM-ID`. Micro Focus needs no other heading for a program (HRLHLHPDF101).
- **A program of Micro Focus without any heading, in a folder of copybooks,** is taken for a copybook: a file of sentences alone, or one which begins with `WORKING-STORAGE SECTION`. Its error was told with status 1 and is only information with status 0. Write the header of its first division, `PROCEDURE DIVISION.` or `DATA DIVISION.`, or a `PROGRAM-ID`, or keep it out of the folders of copybooks: then it is an error again.
- **`run`, `compile`, `java` and `check --for` refuse the copybook** if it is given to them as a source, as before; so do `layout`, `flow`, `uses`, `parse`, `query` and `dialects`, and `batch` counts it as failed.
- **`format`, `unknown` and `detect`** name the copybook and end with 0, where they ended with 1: `format` leaves it as it is and counts it as not formatted, `unknown` counts it apart, `detect` has it in the line `Parts`, not `Failed`. The language server and the desktop application show the message as information, not as an error.

## What is still a program

- **Without an Identification Division** a program has the name of its file (HRLHLHPDFX01), with the directive `CASE` [in the letters of the file](program-names.md). When it writes `PROGRAM-ID` directly behind a `COPY` whose text is not there, that is its name (HHCLCHCALL17); not after another division, and not for a prototype (`IS EXTERNAL`, `IS PROTOTYPE`), which keeps the result it had. A `COPY` directly before `IDENTIFICATION DIVISION` of a program without `PROGRAM-ID` is not a unit of its own: the program keeps the name of its file. It needs statements behind `PROCEDURE DIVISION`; other divisions may stand before that.
- **Without a Procedure Division** a program does nothing (HRLHLHPDF601). With a name and with `END PROGRAM`, or alone in its file, it has no warning.
