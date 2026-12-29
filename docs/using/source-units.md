# A source which executes nothing

What to do when a program of Micro Focus ended with status 0 and showed nothing, and is refused now, or when `check` says that there is no program.

Related: [which program a CALL finds](program-names.md) · [JSON output](json.md) · [the graph export](../ai/graph-export/units.md) · [all docs](../README.md)

**A source of Micro Focus is refused only if a division, or a part of one, stands before the header of its program or class.** It was executed as a program of its own, which did nothing, and the program behind it never started. **All other sources run as before; some have a new warning.**

| Your source has | Dialect | Earlier result | Result | What to do |
| --- | --- | --- | --- | --- |
| `CLASS-CONTROL`, `SPECIAL-NAMES`, `REPOSITORY`, `ENVIRONMENT DIVISION`, `DATA DIVISION` or a second `IDENTIFICATION DIVISION` before the header | Micro Focus | status 0, nothing executed | `run`, `compile`, `java`, `check` and `lint` refuse it with status 1 | [Put the text behind `PROGRAM-ID`](#text-before-the-program) |
| A program `SHOW` without a Procedure Division and without `END PROGRAM`, and another one behind it | Micro Focus | status 0, nothing executed | the same, with a warning: `SHOW has neither a PROCEDURE DIVISION nor END PROGRAM before …, so it does nothing` | Write `END PROGRAM SHOW.` if it is to do nothing; otherwise its `PROCEDURE DIVISION` |
| A program `SHOW` without a Procedure Division which contains another one | Micro Focus | status 0, nothing executed | the same, with a warning: `SHOW has no PROCEDURE DIVISION, so it does nothing, and … in it is not executed` | Write its `PROCEDURE DIVISION` before the contained program |
| An Environment or Data Division alone, or with an `END PROGRAM` of its own | Micro Focus | status 0, nothing executed | the same, with a warning: `a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)` | Nothing if it is a copybook; otherwise give the program its `PROGRAM-ID` and `PROCEDURE DIVISION` |
| Statements behind the last `END PROGRAM`, or text of another program without `PROGRAM-ID` | all | `run` refused it; `check` and `lint` said nothing | `check`, `lint` and `analyze` tell it too | Give the program a `PROGRAM-ID`, or remove the text |
| No program: an empty file, comments, data entries alone | all | `run` refused it; `check`, `lint` and `analyze` said nothing | `check`, `lint` and `analyze` warn: `there is no program`; the status stays 0 | Nothing for a copybook: name it with an extension of copybooks (`.cpy`), or give its folder with `-I`, and nothing is told |

A script which ran a source of the first row and saw status 0 now sees 1. No other row changes the status.

<a id="text-before-the-program"></a>
## Text before the program

**The divisions of a program have one order: Identification, Environment, Data, Procedure** (HRLHLHPDF101). `CLASS-CONTROL` is a paragraph of the Environment Division (HRLHLHOOXT04). `SHOW.cbl` is refused:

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
SHOW.cbl:1:8: the text before PROGRAM-ID SHOW is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101), and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04); put it behind PROGRAM-ID SHOW
```

- **Remedy:** put the text behind the `PROGRAM-ID` paragraph, as the message says. `SHOW.cbl` then shows `shown`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       CLASS-CONTROL.
           Account IS CLASS "account".
       PROCEDURE DIVISION.
           DISPLAY "shown"
           GOBACK.
```

- `ENVIRONMENT DIVISION` and `DATA DIVISION` go to the same place. A second header `IDENTIFICATION DIVISION` is left out.
- Comments, directives (`$SET`, `$IF`) and `REPLACE` may stand before a program.
- In a copybook, the message names the line of the copybook.

## What is still a program

- **Without an Identification Division** a program has the name of its file (HRLHLHPDFX01). It needs statements behind `PROCEDURE DIVISION`; other divisions may stand before that.
- **Without a Procedure Division** a program does nothing (HRLHLHPDF601). With a name and with `END PROGRAM`, or alone in its file, it has no warning.
