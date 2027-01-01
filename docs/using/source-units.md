# A source which executes nothing

What to do when a program of Micro Focus ended with status 0 and showed nothing, and is refused now, or when `check` says that there is no program; when a header stands behind the program name or in a comment; and how to check a copybook which is only a part of an entry.

Related: [which program a CALL finds](program-names.md) · [JSON output](json.md) · [the graph export](../ai/graph-export/units.md) · [all docs](../README.md)

**Newly refused is text before the program: a division, or a part of one, before the header of the program or class with which the run starts; and [three kinds of programs](#three-kinds-of-programs-which-are-refused) with text behind the program name or behind `AUTHOR.` and its like.** Micro Focus executed the text before the program as a program of its own, which did nothing, and the program behind it never started. **Other sources end as before, except that a `CALL` by the name of a file no longer finds such text; some have a new warning.** A copybook which is only a part of an entry is no error any more.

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
| A header behind the program name, on its line or from column 12 on in the next one: `PROGRAM-ID. SHOW. PROCEDURE DIVISION.` in fixed or variable format | all | the header was a comment. Micro Focus: status 0, nothing executed; the others refused it: `SHOW has no PROCEDURE DIVISION`. The items of a `LOCAL-STORAGE SECTION` or `LINKAGE SECTION` there were in the WORKING-STORAGE SECTION | the header counts, and the program runs | Nothing: [a header behind the program name](#a-header-behind-the-program-name-or-in-a-comment) |
| A header in a comment: `AUTHOR. ME. PROCEDURE DIVISION.`, or statements behind the program name without a header | all | Micro Focus: status 0, nothing executed, without a word; the others refused it: `SHOW has no PROCEDURE DIVISION` | the same, and a message names the place; for Micro Focus it is a warning | [Begin the header on a line of its own](#a-header-behind-the-program-name-or-in-a-comment) |
| A section, a paragraph of the Environment Division such as `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.`, or an item of level 01, 77 or 78, without the header of its division, in column 8 to 11 behind `AUTHOR. ME.` on the line before | all | it was a comment: `X is not defined`, and the clause did not count | it counts, and the program runs | Nothing |
| A comment behind the program name in the form of a header; a line in column 8 to 11 behind `AUTHOR. ME.` which is no header; `LINKAGE SECTION` behind the program name whose items are no parameters | all; the second not with `OSVS` or `DOSVS` of Micro Focus, nor for Hitachi and Fujitsu | it ran | refused with status 1 | [Three kinds of programs which are refused](#three-kinds-of-programs-which-are-refused) |
| An Environment or Data Division alone, or with an `END PROGRAM` of its own | Micro Focus | status 0, nothing executed | the same, with a warning: `a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | Nothing if it is a copybook; otherwise give the program its `PROGRAM-ID` and `PROCEDURE DIVISION` |
| Statements behind the last `END PROGRAM`, or text of another program without `PROGRAM-ID` | all | `run` refused it; `check` and `lint` said nothing | `check`, `lint` and `analyze` tell it too | Give the program a `PROGRAM-ID`, or remove the text |
| No program: an empty file, comments, data entries alone | all | `run` refused it; `check`, `lint` and `analyze` said nothing | `check`, `lint` and `analyze` warn: `there is no program; if this is a copybook, …`; the status stays 0 | Nothing for a copybook: name it with an extension of copybooks (`.cpy`), or give its folder with `-I` or in `paths` of `[copybooks]`, and nothing is told. A member of `EXEC SQL INCLUDE` named `.cob` needs that too |
| A copybook which is only a part of an entry or a statement, as `PIC X(20).`, checked itself or with its folder | all | `check` and `lint` refused it: `Could not parse NAMEPIC.cpy`, status 1 | nothing is told, status 0; `--json` has it as `info` | [Check the programs with their copybooks](#a-copybook-which-is-a-part-of-an-entry) |

A script which ran a source of the first row and saw status 0 now sees 1, and so does one which checks or lints a source with text before the program. A run with such a text in another source can stop at a `CALL` which did nothing before. The status of `check`, `lint`, `format`, `unknown` and `detect` for a folder with a copybook which is only a part of an entry was 1 and is 0, if nothing else is wrong. That of `check` and `lint` for a source with [text of a data entry which is not understood](#a-copybook-which-is-a-part-of-an-entry) was 0 and is 1. That of the three kinds of programs named above was 0 and is 1. Nothing else changes the status.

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
- **It is only `uncertain`, with status 0,** where Cobaltite found something refused, unclear, missing or not done while reading the source up to the end of the entry, as the entry can then be right: a `COPY` without `--preprocess`, a refused directive, or `$IF NOSUCH = 1` without a value for `NOSUCH`. Correct that first, here with `--directives "CONSTANT NOSUCH(1)"`.
- **Without `--preprocess`** the copybook is not read. The status is 0, and `CUST.cbl` has a warning: `COPY NAMEPIC. in line 6 was not read, so what it brings in is not known here`.
- **What is a copybook:** a file with an extension of copybooks (`.cpy`), or one without `PROGRAM-ID` in a folder in which `COPY` looks: those of `-I`, of `[copybooks]`, and of COBCPY with the dialects that have it, also as `COBOPT` or `COPYPATH` sets them. Any other file which cannot be parsed is an error.
- **Still an error:** a copybook which cannot be parsed and has the beginning of a program, class, function or another source unit: the header of a division, as `PROCEDURE DIVISION USING A.`, or a paragraph such as `PROGRAM-ID`. Micro Focus needs no other heading for a program (HRLHLHPDF101).
- **A program of Micro Focus without any heading, in a folder of copybooks,** is taken for a copybook: a file of sentences alone, or one which begins with `WORKING-STORAGE SECTION`. Its error was told with status 1 and is only information with status 0. Write the header of its first division, `PROCEDURE DIVISION.` or `DATA DIVISION.`, or a `PROGRAM-ID`, or keep it out of the folders of copybooks: then it is an error again.
- **`run`, `compile`, `java` and `check --for` refuse the copybook** if it is given to them as a source, as before; so do `layout`, `flow`, `uses`, `parse`, `query` and `dialects`, and `batch` counts it as failed.
- **`format`, `unknown` and `detect`** name the copybook and end with 0, where they ended with 1: `format` leaves it as it is and counts it as not formatted, `unknown` counts it apart, `detect` has it in the line `Parts`, not `Failed`. The language server and the desktop application show the message as information, not as an error.

<a id="a-header-behind-the-program-name-or-in-a-comment"></a>
## A header behind the program name or in a comment

**A header which stands directly behind the program name begins its division, section or paragraph, on the same line or in the next one, also from column 12 on.** Free format has it so too. `SHOW.cbl` shows `shown`:

```cobol
       PROGRAM-ID. SHOW. PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- **Pages:** a header "may start in area B" (HRLHLHCPRO01U984); a comment behind the program name is only in the format which `PROGID-COMMENT` selects (HRLHLHPDFX02, HRCDRHCDIR94). IBM and ISO 1985 want headers in columns 8 to 11: such a program runs, and `--strict` tells it.
- **What it changes:** a counter in a `LOCAL-STORAGE SECTION` there begins again with each `CALL`, and `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.` there counts. In fixed, variable or TANDEM format, `OPTIONS.` with its clauses on the line of the program name or from column 12 on in the next line is read in GnuCOBOL and in ISO 2002 and later, whose languages have that paragraph; in Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE it stays a comment; for Fujitsu and Hitachi no page says, and it stays a comment there too. On the next line where the comment behind the program name ends (columns 8 to 11; in TANDEM format columns 2 to 11), and in free format behind the program name on the same line or the next one, `OPTIONS.` with its clauses or bare is the OPTIONS paragraph in every dialect: a clause which is none of OPTIONS, or a word after bare `OPTIONS.` which may not follow, stops the program by the parse at that word (`Incomplete parse`), and a missing closing period is reported at the next word (`PROCEDURE DIVISION.`); a clause and bare `OPTIONS.` run, and `--strict` tells Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE `does not have this options paragraph`, and says nothing for GnuCOBOL, ISO 2002 and later, Fujitsu and Hitachi. A `COPY` there whose copybook is missing is told without `--preprocess` too.
- **Still a comment:** words which have not the whole form of a header, as `PROCEDURE DIVISION OF THE OLD PROGRAM.` or `THIS IS A COMMENT.`; and a header whose division, section or paragraph begins further down in columns 8 to 11, as the program has each once.

**What stands behind `AUTHOR.` and its like in column 12 or later is a comment, also a header.** This program does nothing, as before, and now says so; the status stays 0 for Micro Focus:

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH. PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl:2:23: warning: SHOW has no PROCEDURE DIVISION, so it does nothing: this one is in the comment behind AUTHOR (HRLHLHPDFX01); begin it in area A, columns 8 to 11, on a line of its own
```

- Another division or section in a comment is told too, if the program has no other: `LOCAL-STORAGE SECTION is in the comment behind AUTHOR here`.
- The other dialects refuse a program without a Procedure Division, as before; the refusal names the place.
- `check` and `lint` tell it as `uncertain`, with the ID `check.program.lost-header`.

<a id="three-kinds-of-programs-which-are-refused"></a>
### Three kinds of programs which are refused

**These ran, and `run`, `compile` and `java` refuse them now with status 1.**

**1. A section of the Data Division behind the program name whose entries are none of that section.** They were read as items of the WORKING-STORAGE SECTION. An item of the LINKAGE SECTION which is no parameter has no storage (HRLHLHPDF307):

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. LINKAGE SECTION.
       01 WORD PIC X(5).
       PROCEDURE DIVISION.
           MOVE "shown" TO WORD
           DISPLAY WORD
           GOBACK.
```

```text
SHOW.cbl:4:28: not supported: WORD, as it does not have storage of its own
```

- The same holds for `FILE`, `REPORT` and `COMMUNICATION SECTION` with entries without `FD`, `RD` or `CD`, and for `SCREEN SECTION`.
- **Remedy:** write `WORKING-STORAGE SECTION`, or name the item in `PROCEDURE DIVISION USING`:

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. WORKING-STORAGE SECTION.
       01 WORD PIC X(5).
       PROCEDURE DIVISION.
           MOVE "shown" TO WORD
           DISPLAY WORD
           GOBACK.
```

**2. A comment behind the program name in the form of a header, where the program has no such division, section or paragraph further down.** Without `PROGID-COMMENT` no dialect has a comment there (HRLHLHPDFX02):

```cobol
       PROGRAM-ID. SHOW. DATA DIVISION. SEE THE BOOK.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl: error: 1:41: Incomplete parse.
```

- For a paragraph, as `SPECIAL-NAMES. NONE.`, the message is `not understood: NONE`.
- `OPTIONS.` behind the program name, on its line or from column 12 on in the next line, in fixed, variable or TANDEM format in GnuCOBOL and ISO 2002 and later is a header there, as they have the OPTIONS paragraph; in free format, and on the next line where the comment behind the program name ends (columns 8 to 11; in TANDEM format columns 2 to 11), it is read as the OPTIONS paragraph in every dialect. A clause which is none of OPTIONS, or a word after bare `OPTIONS.` which may not follow, stops it by the parse at that word (`Incomplete parse`), as on a line behind `AUTHOR.`; a closing period missing after a clause is reported at the next word (`PROCEDURE DIVISION.`).
- **Remedy:** make it a comment line (`*>` before the line in free format). For Micro Focus in fixed or variable format the directive `PROGID-COMMENT` keeps it as it is:

```cobol
       PROGRAM-ID. SHOW.
      * DATA DIVISION. SEE THE BOOK.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

**3. A line behind `AUTHOR.` and its like which begins in columns 8 to 11 and is no header.** "The next line commencing in area A begins the next non-comment entry" (HRLHLHPDFX01):

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH.
       OF THE LONDON OFFICE.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

```text
SHOW.cbl:3:8: this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header (HRLHLHPDFX01); begin it in column 12, or make it a comment line with * in column 7
```

- With `OSVS` and `DOSVS` of Micro Focus such a line is still a comment, and for Hitachi and Fujitsu, as no page read there says otherwise. A header ends the comment there too.
- `OPTIONS.` with its clauses is a header where the language has the OPTIONS paragraph: GnuCOBOL (measured with cobc 3.2; INTERMEDIATE ROUNDING by its manual alone) and ISO 2002 and later. There the line ends the comment and the paragraph is read; a clause which is none of OPTIONS, or any word after a bare `OPTIONS.` which may not follow it (`OPTIONS. NONE.`), stops the program by the parse at that word, not with this message; a closing period which is missing after a clause is reported at the next word (`PROCEDURE DIVISION.` on the next line: 4:8 in fixed format and 4:1 in free format). Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE have no OPTIONS paragraph: with them the message above is given, as for any other line which is no header. For Fujitsu and Hitachi no page says whether the paragraph exists: behind `AUTHOR.` it stays a comment, as today; on a line of its own after `PROGRAM-ID.` the paragraph is read as with its clauses, also bare `OPTIONS.`, and `--strict` says nothing. `SPECIAL-NAMES`, `SOURCE-COMPUTER`, `OBJECT-COMPUTER` and `REPOSITORY` are headers in every dialect: they are parsed as on a line of its own, their clauses count (`SPECIAL-NAMES. DECIMAL-POINT IS COMMA.`, `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`), and a word which is no clause of them is refused (`SPECIAL-NAMES. NONE.`).
- In free format the comment ends with its line, as before; the message now says why: `in free format the comment-entry of AUTHOR ends with its line`. `OPTIONS.` with its clauses or bare on the next line is read in GnuCOBOL and ISO 2002 and later; in Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop, ILE, Fujitsu and Hitachi the message is the one above for free format. The same holds for a line of free format behind a comment which began in fixed format; it ran before.
- **Remedy:** begin the line in column 12:

```cobol
       PROGRAM-ID. SHOW.
       AUTHOR. SMITH.
           OF THE LONDON OFFICE.
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- `check`, `lint` and the editor tell it as a problem, with the ID `check.syntax.text-behind-comment`.

## What is still a program

- **Without an Identification Division** a program has the name of its file (HRLHLHPDFX01), with the directive `CASE` [in the letters of the file](program-names.md). When it writes `PROGRAM-ID` directly behind a `COPY` whose text is not there, that is its name (HHCLCHCALL17); not after another division, and not for a prototype (`IS EXTERNAL`, `IS PROTOTYPE`), which keeps the result it had. A `COPY` directly before `IDENTIFICATION DIVISION` of a program without `PROGRAM-ID` is not a unit of its own: the program keeps the name of its file. It needs statements behind `PROCEDURE DIVISION`; other divisions may stand before that.
- **Without a Procedure Division** a program does nothing (HRLHLHPDF601). With a name and with `END PROGRAM`, or alone in its file, it has no warning.
